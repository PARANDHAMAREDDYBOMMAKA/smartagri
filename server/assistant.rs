mod model;
mod prompt;
mod store;

use std::{sync::Arc, time::Duration};

use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    AppState,
    auth::session::Session,
    config,
    error::{Result, bad, unavailable},
    locations::PlaceService,
    weather::WeatherService,
};
use model::{ModelClient, ToolCall};
use store::{ChatStore, Turn};

const LONGEST_CHAT: usize = 60;
const LONGEST_QUESTION: usize = 500;
const MOST_STEPS: usize = 3;
const DAY: Duration = Duration::from_secs(86_400);

#[derive(Deserialize)]
struct WeatherAt {
    place: String,
}

fn tools() -> Value {
    json!([{
        "type": "function",
        "function": {
            "name": "weather_at",
            "description": "Live weather and the 5-day forecast for a place in India other than the farmer's own farm",
            "parameters": {
                "type": "object",
                "properties": {
                    "place": { "type": "string", "description": "Village, town or district, in English" }
                },
                "required": ["place"]
            }
        }
    }])
}

pub struct AssistantService {
    chats: ChatStore,
    model: ModelClient,
    weather: Arc<WeatherService>,
    places: Arc<PlaceService>,
}

impl AssistantService {
    pub fn new(
        db: PgPool,
        http: reqwest::Client,
        config: Option<config::Model>,
        weather: Arc<WeatherService>,
        places: Arc<PlaceService>,
    ) -> Self {
        Self {
            chats: ChatStore::new(db),
            model: ModelClient::new(config, http),
            weather,
            places,
        }
    }

    async fn weather_at(&self, user_id: Uuid, place: &str) -> Result<String> {
        let Some(found) = self.places.search(user_id, place).await?.into_iter().next() else {
            return Ok(
                "No such place was found in India. Ask the farmer to check the name.".into(),
            );
        };
        let weather = self
            .weather
            .forecast(found.latitude, found.longitude)
            .await?;
        Ok(prompt::weather_text(&found.place, &weather))
    }

    async fn run_tool(&self, user_id: Uuid, call: &ToolCall) -> String {
        let Ok(input) = serde_json::from_str::<WeatherAt>(&call.function.arguments) else {
            return "The place name is missing.".into();
        };
        if call.function.name != "weather_at" {
            return "There is no such tool.".into();
        }
        self.weather_at(user_id, &input.place)
            .await
            .unwrap_or_else(|_| "The weather for that place could not be loaded.".into())
    }

    async fn answer(&self, user_id: Uuid, mut messages: Vec<Value>) -> Result<String> {
        let tools = tools();
        for _ in 0..MOST_STEPS {
            let reply = self.model.ask(&messages, &tools).await?;
            let calls = reply.tool_calls.unwrap_or_default();
            if calls.is_empty() {
                let text = reply.content.unwrap_or_default().replace("**", "");
                if !text.trim().is_empty() {
                    return Ok(text.trim().to_owned());
                }
                break;
            }
            messages.push(json!({ "role": "assistant", "content": "", "tool_calls": calls }));
            for call in &calls {
                let result = self.run_tool(user_id, call).await;
                messages.push(json!({
                    "role": "tool", "tool_call_id": call.id, "content": result
                }));
            }
        }
        Err(unavailable(
            "The assistant could not answer that. Try asking in a different way.",
        ))
    }

    async fn ask(
        &self,
        user_id: Uuid,
        (place, latitude, longitude): (String, f64, f64),
        question: &str,
    ) -> Result<String> {
        let (turns, weather) = tokio::try_join!(
            self.chats.turns(user_id),
            self.weather.forecast(latitude, longitude)
        )?;
        if turns.len() >= LONGEST_CHAT {
            return Err(bad("This chat is full. Start a new chat to keep asking."));
        }
        let mut messages = vec![json!({
            "role": "system", "content": prompt::system(&place, &weather, question)
        })];
        messages.extend(turns.iter().map(|turn| json!(turn)));
        messages.push(json!({ "role": "user", "content": question }));
        let answer = self.answer(user_id, messages).await?;
        self.chats.add(user_id, question, &answer).await?;
        Ok(answer)
    }
}

#[derive(Deserialize)]
pub struct Question {
    text: String,
}

pub async fn ask(
    State(state): State<AppState>,
    session: Session,
    Json(question): Json<Question>,
) -> Result<Json<Turn>> {
    let text = question.text.trim();
    if !(1..=LONGEST_QUESTION).contains(&text.chars().count()) {
        return Err(bad("Ask a question of up to 500 characters."));
    }
    let farm = state
        .settings
        .farm(session.user_id)
        .await?
        .ok_or(bad("Set your farm's location first."))?;
    let (burst, daily) = (
        format!("ask:{}", session.user_id),
        format!("ask-day:{}", session.user_id),
    );
    tokio::try_join!(
        state.redis.limit(&burst, 15, Duration::from_secs(300)),
        state.redis.limit(&daily, 60, DAY)
    )?;
    let content = state.assistant.ask(session.user_id, farm, text).await?;
    Ok(Json(Turn {
        role: "assistant".into(),
        content,
    }))
}

pub async fn list(State(state): State<AppState>, session: Session) -> Result<Json<Vec<Turn>>> {
    Ok(Json(state.assistant.chats.turns(session.user_id).await?))
}

pub async fn clear(State(state): State<AppState>, session: Session) -> Result<Json<Value>> {
    state.assistant.chats.clear(session.user_id).await?;
    Ok(Json(json!({ "ok": true })))
}
