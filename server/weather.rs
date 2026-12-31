pub mod model;
mod open_meteo;
pub mod work;

use std::{sync::Arc, time::Duration};

use axum::{Json, extract::State};
use chrono::{NaiveDate, TimeDelta, Utc};

use crate::{
    AppState,
    auth::session::Session,
    config,
    error::{Result, bad, unavailable},
    redis::Redis,
};
use model::Weather;
use open_meteo::OpenMeteo;

const FRESH: Duration = Duration::from_secs(15 * 60);
const STALE: Duration = Duration::from_secs(12 * 60 * 60);

pub fn india_today() -> NaiveDate {
    (Utc::now() + TimeDelta::minutes(330)).date_naive()
}

pub struct WeatherService {
    source: OpenMeteo,
    cache: Arc<Redis>,
}

impl WeatherService {
    pub fn new(config: config::Weather, http: reqwest::Client, cache: Arc<Redis>) -> Self {
        Self {
            source: OpenMeteo::new(config, http),
            cache,
        }
    }

    pub async fn forecast(&self, latitude: f64, longitude: f64) -> Result<Weather> {
        let fresh = format!("weather:{latitude:.2},{longitude:.2}");
        let stale = format!("weather-old:{latitude:.2},{longitude:.2}");
        if let Some(weather) = self.cache.get(&fresh).await {
            return Ok(weather);
        }
        if let Some(weather) = self.source.forecast(latitude, longitude).await {
            tokio::join!(
                self.cache.put(&fresh, &weather, FRESH),
                self.cache.put(&stale, &weather, STALE)
            );
            return Ok(weather);
        }
        let last: Option<Weather> = self.cache.get(&stale).await;
        last.and_then(|weather| weather.starting(india_today()))
            .ok_or(unavailable(
                "The weather could not be loaded. Try again in a few minutes.",
            ))
    }
}

pub async fn get(State(state): State<AppState>, session: Session) -> Result<Json<Weather>> {
    let (_, latitude, longitude) = state
        .settings
        .farm(session.user_id)
        .await?
        .ok_or(bad("Set your farm's location to see its weather."))?;
    Ok(Json(state.weather.forecast(latitude, longitude).await?))
}
