use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    config,
    error::{Result, unavailable},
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

pub struct ModelClient {
    config: Option<config::Model>,
    http: reqwest::Client,
}

impl ModelClient {
    pub fn new(config: Option<config::Model>, http: reqwest::Client) -> Self {
        Self { config, http }
    }

    async fn request(&self, config: &config::Model, body: &Value) -> reqwest::Result<Reply> {
        self.http
            .post(&config.url)
            .header("x-edge-secret", &config.secret)
            .timeout(Duration::from_secs(25))
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn ask(&self, messages: &[Value], tools: &Value) -> Result<Message> {
        let busy = || unavailable("The assistant cannot answer right now. Try again in a minute.");
        let config = self.config.as_ref().ok_or_else(busy)?;
        let body = json!({
            "messages": messages,
            "tools": tools,
            "max_tokens": 1500,
            "temperature": 0.3,
            "reasoning_effort": "low",
        });
        let reply = self.request(config, &body).await.map_err(|e| {
            tracing::warn!("assistant model failed: {}", e.without_url());
            busy()
        })?;
        reply
            .choices
            .into_iter()
            .next()
            .map(|choice| choice.message)
            .ok_or_else(busy)
    }
}
