use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Now {
    pub time: String,
    pub is_day: bool,
    pub code: i32,
    pub temperature: f64,
    pub feels_like: f64,
    pub humidity: f64,
    pub rain: f64,
    pub wind: f64,
    pub gusts: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hour {
    pub time: String,
    pub code: i32,
    pub is_day: bool,
    pub temperature: f64,
    pub rain_chance: f64,
}

#[derive(Serialize, Deserialize)]
pub struct Window {
    pub from: u32,
    pub to: u32,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Water {
    Skip,
    Early,
    #[default]
    Normal,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Work {
    pub spray: Option<Window>,
    pub water: Water,
    pub harvest: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub date: NaiveDate,
    pub code: i32,
    pub high: f64,
    pub low: f64,
    pub rain: f64,
    pub rain_chance: f64,
    pub gusts: f64,
    pub work: Work,
}

#[derive(Serialize, Deserialize)]
pub struct Weather {
    pub now: Now,
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
}
