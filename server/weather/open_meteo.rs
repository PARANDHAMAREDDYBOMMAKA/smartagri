use std::time::Duration;

use chrono::{NaiveDate, NaiveDateTime, Timelike};
use reqwest::{Client, RequestBuilder};
use serde::Deserialize;

use super::{
    model::{Day, Hour, Now, Weather},
    work::{FieldHour, work_for},
};
use crate::config;

const LONGEST_WAIT: Duration = Duration::from_secs(12);
const FORECAST_DAYS: &str = "5";
const CURRENT: &str = "temperature_2m,relative_humidity_2m,apparent_temperature,is_day,\
    precipitation,weather_code,wind_speed_10m,wind_gusts_10m";
const HOURLY: &str = "temperature_2m,weather_code,is_day,precipitation_probability,wind_speed_10m";
const DAILY: &str = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,\
    precipitation_probability_max,wind_gusts_10m_max";

type Series = Vec<Option<f64>>;

#[derive(Deserialize)]
struct Raw {
    current: RawNow,
    hourly: RawHours,
    daily: RawDays,
}

#[derive(Deserialize)]
struct RawNow {
    time: String,
    is_day: i32,
    weather_code: i32,
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: f64,
    precipitation: f64,
    wind_speed_10m: f64,
    wind_gusts_10m: f64,
}

#[derive(Deserialize)]
struct RawHours {
    time: Vec<String>,
    temperature_2m: Series,
    weather_code: Series,
    is_day: Series,
    precipitation_probability: Series,
    wind_speed_10m: Series,
}

#[derive(Deserialize)]
struct RawDays {
    time: Vec<NaiveDate>,
    weather_code: Series,
    temperature_2m_max: Series,
    temperature_2m_min: Series,
    precipitation_sum: Series,
    precipitation_probability_max: Series,
    wind_gusts_10m_max: Series,
}

fn at(series: &Series, i: usize) -> f64 {
    series.get(i).copied().flatten().unwrap_or(0.0)
}

impl From<RawNow> for Now {
    fn from(raw: RawNow) -> Self {
        Self {
            time: raw.time,
            is_day: raw.is_day > 0,
            code: raw.weather_code,
            temperature: raw.temperature_2m,
            feels_like: raw.apparent_temperature,
            humidity: raw.relative_humidity_2m,
            rain: raw.precipitation,
            wind: raw.wind_speed_10m,
            gusts: raw.wind_gusts_10m,
        }
    }
}

impl RawHours {
    fn index_of(&self, time: &str) -> usize {
        let hour = time.get(..13).unwrap_or_default();
        self.time
            .iter()
            .position(|t| t.starts_with(hour))
            .unwrap_or(0)
    }

    fn next_day(&self, start: usize) -> Vec<Hour> {
        self.time
            .iter()
            .enumerate()
            .skip(start)
            .take(24)
            .map(|(i, time)| Hour {
                time: time.clone(),
                code: at(&self.weather_code, i) as i32,
                is_day: at(&self.is_day, i) > 0.0,
                temperature: at(&self.temperature_2m, i),
                rain_chance: at(&self.precipitation_probability, i),
            })
            .collect()
    }

    fn field_hours(&self, start: usize) -> Vec<FieldHour> {
        self.time
            .iter()
            .enumerate()
            .skip(start)
            .filter_map(|(i, time)| {
                let time = NaiveDateTime::parse_from_str(time, "%Y-%m-%dT%H:%M").ok()?;
                Some(FieldHour {
                    date: time.date(),
                    hour: time.hour(),
                    temperature: at(&self.temperature_2m, i),
                    wind: at(&self.wind_speed_10m, i),
                    rain_chance: at(&self.precipitation_probability, i),
                })
            })
            .collect()
    }
}

impl RawDays {
    fn days(&self, hours: &[FieldHour]) -> Vec<Day> {
        self.time
            .iter()
            .enumerate()
            .map(|(i, date)| {
                let high = at(&self.temperature_2m_max, i);
                let rain = at(&self.precipitation_sum, i);
                let rain_chance = at(&self.precipitation_probability_max, i);
                Day {
                    date: *date,
                    code: at(&self.weather_code, i) as i32,
                    high,
                    low: at(&self.temperature_2m_min, i),
                    rain,
                    rain_chance,
                    gusts: at(&self.wind_gusts_10m_max, i),
                    work: work_for(hours, *date, high, rain, rain_chance),
                }
            })
            .collect()
    }
}

impl From<Raw> for Weather {
    fn from(raw: Raw) -> Self {
        let start = raw.hourly.index_of(&raw.current.time);
        Self {
            hours: raw.hourly.next_day(start),
            days: raw.daily.days(&raw.hourly.field_hours(start)),
            now: raw.current.into(),
        }
    }
}

async fn read(request: RequestBuilder) -> std::result::Result<Weather, String> {
    let reply = request
        .timeout(LONGEST_WAIT)
        .send()
        .await
        .map_err(|e| format!("{:?}", e.without_url()))?;
    let status = reply.status();
    if !status.is_success() {
        let reason = reply.text().await.unwrap_or_default();
        let reason: String = reason.chars().take(200).collect();
        return Err(format!("{status}: {reason}"));
    }
    let raw: Raw = reply
        .json()
        .await
        .map_err(|e| e.without_url().to_string())?;
    Ok(raw.into())
}

pub struct OpenMeteo {
    config: config::Weather,
    http: Client,
}

impl OpenMeteo {
    pub fn new(config: config::Weather, http: Client) -> Self {
        Self { config, http }
    }

    fn request(&self, url: &str, latitude: f64, longitude: f64) -> RequestBuilder {
        self.http
            .get(url)
            .query(&[("latitude", latitude), ("longitude", longitude)])
            .query(&[
                ("timezone", "auto"),
                ("forecast_days", FORECAST_DAYS),
                ("current", CURRENT),
                ("hourly", HOURLY),
                ("daily", DAILY),
            ])
    }

    pub async fn forecast(&self, latitude: f64, longitude: f64) -> Option<Weather> {
        match read(self.request(&self.config.url, latitude, longitude)).await {
            Ok(weather) => return Some(weather),
            Err(reason) => tracing::warn!("open-meteo refused a direct call: {reason}"),
        }
        let relay = self.config.relay.as_ref()?;
        let request = self
            .request(&relay.url, latitude, longitude)
            .header("x-edge-secret", &relay.secret);
        match read(request).await {
            Ok(weather) => Some(weather),
            Err(reason) => {
                tracing::error!("open-meteo refused the relay too: {reason}");
                None
            }
        }
    }
}
