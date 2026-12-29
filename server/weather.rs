pub mod model;
mod open_meteo;
mod work;

use std::{sync::Arc, time::Duration};

use axum::{Json, extract::State};

use crate::{
    AppState,
    auth::session::Session,
    error::{Result, bad, unavailable},
    redis::Redis,
};
use model::Weather;
use open_meteo::OpenMeteo;

const FRESH: Duration = Duration::from_secs(15 * 60);
const STALE: Duration = Duration::from_secs(6 * 60 * 60);

pub struct WeatherService {
    source: OpenMeteo,
    cache: Arc<Redis>,
}

impl WeatherService {
    pub fn new(http: reqwest::Client, cache: Arc<Redis>) -> Self {
        Self {
            source: OpenMeteo::new(http),
            cache,
        }
    }

    pub async fn forecast(&self, latitude: f64, longitude: f64) -> Result<Weather> {
        let fresh = format!("weather:{latitude:.2},{longitude:.2}");
        let stale = format!("weather-old:{latitude:.2},{longitude:.2}");
        if let Some(weather) = self.cache.get(&fresh).await {
            return Ok(weather);
        }
        match self.source.forecast(latitude, longitude).await {
            Ok(weather) => {
                tokio::join!(
                    self.cache.put(&fresh, &weather, FRESH),
                    self.cache.put(&stale, &weather, STALE)
                );
                Ok(weather)
            }
            Err(e) => {
                tracing::warn!("forecast failed: {e:?}");
                self.cache.get(&stale).await.ok_or(unavailable(
                    "The weather service is not answering. Try again in a few minutes.",
                ))
            }
        }
    }
}

pub async fn get(State(state): State<AppState>, session: Session) -> Result<Json<Weather>> {
    let (latitude, longitude) = state
        .settings
        .farm_location(session.user_id)
        .await?
        .ok_or(bad("Set your farm's location to see its weather."))?;
    Ok(Json(state.weather.forecast(latitude, longitude).await?))
}
