use std::time::Duration;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    config,
    error::{AppError, Result, unavailable},
};

#[derive(Deserialize)]
struct Reply {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
pub struct Message {
    pub content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type", default = "function_type")]
    pub kind: String,
    pub function: Function,
}

#[derive(Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub arguments: String,
}

fn function_type() -> String {
    "function".into()
}

fn busy() -> AppError {
    unavailable("The assistant cannot answer right now. Try again in a minute.")
}

fn used_up() -> AppError {
    unavailable(
        "The AI has used its free limit for today. It works again tomorrow morning. Weather and your saved crop plan still work.",
    )
}

pub struct ModelClient {
    config: Option<config::Edge>,
    http: reqwest::Client,
}

impl ModelClient {
    pub fn new(config: Option<config::Edge>, http: reqwest::Client) -> Self {
        Self { config, http }
    }

    async fn request(
        &self,
        config: &config::Edge,
        body: &Value,
        seconds: u64,
    ) -> reqwest::Result<Reply> {
        self.http
            .post(&config.url)
            .header("x-edge-secret", &config.secret)
            .timeout(Duration::from_secs(seconds))
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn send(&self, body: &Value, seconds: u64) -> Result<Message> {
        let config = self.config.as_ref().ok_or_else(busy)?;
        let reply = self.request(config, body, seconds).await.map_err(|e| {
            let limited = e.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS);
            tracing::warn!("model failed: {}", e.without_url());
            if limited { used_up() } else { busy() }
        })?;
        reply
            .choices
            .into_iter()
            .next()
            .map(|choice| choice.message)
            .ok_or_else(busy)
    }

    pub async fn ask(&self, messages: &[Value], tools: &Value) -> Result<Message> {
        let body = json!({
            "messages": messages,
            "tools": tools,
            "max_tokens": 1500,
            "temperature": 0.3,
            "reasoning_effort": "low",
        });
        self.send(&body, 30).await
    }

    pub async fn generate<T: DeserializeOwned>(
        &self,
        system: &str,
        request: &str,
        schema: &Value,
        effort: &str,
    ) -> Result<T> {
        let body = json!({
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": request },
            ],
            "max_tokens": 4000,
            "temperature": 0.1,
            "reasoning_effort": effort,
            "response_format": {
                "type": "json_schema",
                "json_schema": { "name": "answer", "strict": true, "schema": schema },
            },
        });
        let message = self.send(&body, 50).await?;
        serde_json::from_str(message.content.as_deref().unwrap_or_default()).map_err(|e| {
            tracing::warn!("model returned unusable data: {e}");
            busy()
        })
    }
}
