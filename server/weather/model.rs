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

impl Weather {
    pub fn starting(mut self, today: NaiveDate) -> Option<Self> {
        self.days.retain(|day| day.date >= today);
        (!self.days.is_empty()).then_some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_days_are_dropped() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let weather = |days: &[u32]| Weather {
            now: Now {
                time: String::new(),
                is_day: true,
                code: 0,
                temperature: 0.0,
                feels_like: 0.0,
                humidity: 0.0,
                rain: 0.0,
                wind: 0.0,
                gusts: 0.0,
            },
            hours: vec![],
            days: days
                .iter()
                .map(|day| Day {
                    date: date(*day),
                    ..Day::default()
                })
                .collect(),
        };
        let kept = weather(&[29, 30, 31]).starting(date(30)).unwrap();
        assert_eq!(kept.days[0].date, date(30));
        assert!(weather(&[28, 29]).starting(date(30)).is_none());
    }
}
