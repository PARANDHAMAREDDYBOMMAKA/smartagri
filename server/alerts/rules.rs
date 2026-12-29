use chrono::{NaiveDate, NaiveDateTime, Timelike};

use crate::weather::model::{Day, Water, Weather, Work};

const RAIN_MM: f64 = 10.0;
const RAIN_CHANCE: f64 = 60.0;
const HEAVY_RAIN_MM: f64 = 64.5;
const VERY_HEAVY_RAIN_MM: f64 = 115.6;
const STRONG_GUST_KMH: f64 = 50.0;
const HOT_C: f64 = 40.0;
const VERY_HOT_C: f64 = 45.0;
const COLD_C: f64 = 4.0;
const THUNDERSTORM_CODE: i32 = 95;

pub struct Alert {
    pub kind: &'static str,
    pub date: NaiveDate,
    pub severity: &'static str,
    pub title: String,
    pub body: String,
}

pub fn alerts_for(weather: &Weather) -> Vec<Alert> {
    weather
        .days
        .iter()
        .enumerate()
        .flat_map(|(i, day)| {
            let when = match i {
                0 => "today".into(),
                1 => "tomorrow".into(),
                _ => day.date.format("on %A").to_string(),
            };
            [
                rain(day, &when),
                thunderstorm(day, &when),
                wind(day, &when),
                heat(day, &when),
                cold(day, &when),
            ]
        })
        .flatten()
        .collect()
}

fn clock(hour: u32) -> String {
    let half = if hour % 24 < 12 { "am" } else { "pm" };
    match hour % 12 {
        0 => format!("12 {half}"),
        h => format!("{h} {half}"),
    }
}

fn work_text(work: &Work) -> String {
    let spray: String = work.spray.as_ref().map_or_else(
        || "There is no good time to spray.".into(),
        |w| format!("Best time to spray: {} to {}.", clock(w.from), clock(w.to)),
    );
    let water = match work.water {
        Water::Skip => "Skip watering, as rain is likely.",
        Water::Early => "Water early in the morning or in the evening.",
        Water::Normal => "Water as usual.",
    };
    let harvest = if work.harvest {
        "It is dry enough to harvest."
    } else {
        "Keep harvested crops covered."
    };
    [spray.as_str(), water, harvest].join("\n")
}

pub fn daily_summary(weather: &Weather, place: &str) -> Option<Alert> {
    let time = NaiveDateTime::parse_from_str(&weather.now.time, "%Y-%m-%dT%H:%M").ok()?;
    if !(6..12).contains(&time.hour()) {
        return None;
    }
    let today = weather.days.first()?;
    let rain = if today.rain >= 1.0 {
        format!(
            "About {:.0} mm of rain is expected ({:.0}% chance).",
            today.rain, today.rain_chance
        )
    } else {
        "Little or no rain is expected.".into()
    };
    let name = place.split(',').next().unwrap_or(place);
    Some(Alert {
        kind: "daily",
        date: today.date,
        severity: "info",
        title: format!("Today in {name}: {:.0}° to {:.0}°", today.low, today.high),
        body: format!("{rain}\n{}", work_text(&today.work)),
    })
}

fn rain(day: &Day, when: &str) -> Option<Alert> {
    let amount = day.rain.round();
    let (kind, severity, title, body) = if day.rain >= VERY_HEAVY_RAIN_MM {
        (
            "very_heavy_rain",
            "severe",
            format!("Very heavy rain {when}"),
            format!(
                "About {amount} mm is expected. Clear drainage channels, and move harvested crops, animals and equipment to higher ground."
            ),
        )
    } else if day.rain >= HEAVY_RAIN_MM {
        (
            "heavy_rain",
            "severe",
            format!("Heavy rain {when}"),
            format!(
                "About {amount} mm is expected. Clear drainage channels and cover harvested crops."
            ),
        )
    } else if day.rain >= RAIN_MM && day.rain_chance >= RAIN_CHANCE {
        (
            "rain",
            "info",
            format!("Rain likely {when}"),
            format!(
                "About {amount} mm is expected, with a {:.0}% chance of rain. You may be able to skip watering, and spraying could wash off.",
                day.rain_chance
            ),
        )
    } else {
        return None;
    };
    Some(Alert {
        kind,
        date: day.date,
        severity,
        title,
        body,
    })
}

fn thunderstorm(day: &Day, when: &str) -> Option<Alert> {
    (day.code >= THUNDERSTORM_CODE).then(|| Alert {
        kind: "thunderstorm",
        date: day.date,
        severity: "watch",
        title: format!("Thunderstorms {when}"),
        body: "Stay out of open fields and away from trees while you can hear thunder.".into(),
    })
}

fn wind(day: &Day, when: &str) -> Option<Alert> {
    (day.gusts >= STRONG_GUST_KMH).then(|| Alert {
        kind: "wind",
        date: day.date,
        severity: "watch",
        title: format!("Strong wind {when}"),
        body: format!(
            "Gusts may reach {:.0} km/h. Support tall crops, tie down covers and avoid spraying.",
            day.gusts
        ),
    })
}

fn heat(day: &Day, when: &str) -> Option<Alert> {
    (day.high >= HOT_C).then(|| Alert {
        kind: "heat",
        date: day.date,
        severity: if day.high >= VERY_HOT_C {
            "severe"
        } else {
            "watch"
        },
        title: format!("Extreme heat {when}"),
        body: format!(
            "It may reach {:.0}°C. Water early in the morning or in the evening, and avoid field work around midday.",
            day.high
        ),
    })
}

fn cold(day: &Day, when: &str) -> Option<Alert> {
    (day.low <= COLD_C).then(|| Alert {
        kind: "cold",
        date: day.date,
        severity: "watch",
        title: format!("Frost risk {when}"),
        body: format!(
            "It may drop to {:.0}°C. Cover young plants overnight.",
            day.low
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::model::{Now, Window};

    fn weather(time: &str, days: Vec<Day>) -> Weather {
        Weather {
            now: Now {
                time: time.into(),
                is_day: true,
                code: 0,
                temperature: 30.0,
                feels_like: 30.0,
                humidity: 50.0,
                rain: 0.0,
                wind: 5.0,
                gusts: 9.0,
            },
            hours: vec![],
            days,
        }
    }

    fn mild() -> Day {
        Day {
            high: 30.0,
            low: 20.0,
            ..Day::default()
        }
    }

    fn rainy(rain: f64, rain_chance: f64) -> Day {
        Day {
            rain,
            rain_chance,
            ..mild()
        }
    }

    fn kinds(day: Day) -> Vec<&'static str> {
        alerts_for(&weather("", vec![day]))
            .iter()
            .map(|a| a.kind)
            .collect()
    }

    #[test]
    fn rain_limits_are_exact() {
        assert!(kinds(mild()).is_empty());
        assert!(kinds(rainy(20.0, 40.0)).is_empty());
        assert_eq!(kinds(rainy(64.4, 90.0)), ["rain"]);
        assert_eq!(kinds(rainy(64.5, 0.0)), ["heavy_rain"]);
        assert_eq!(kinds(rainy(115.6, 0.0)), ["very_heavy_rain"]);
    }

    #[test]
    fn other_limits_are_exact() {
        let hot = Day {
            high: 40.0,
            ..mild()
        };
        let cold = Day { low: 4.0, ..mild() };
        let storm = Day {
            code: 95,
            gusts: 50.0,
            ..mild()
        };
        assert_eq!(kinds(hot), ["heat"]);
        assert_eq!(kinds(cold), ["cold"]);
        assert_eq!(kinds(storm), ["thunderstorm", "wind"]);
    }

    #[test]
    fn all_five_days_are_named() {
        let hot = |day| Day {
            date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            high: 42.0,
            ..mild()
        };
        let alerts = alerts_for(&weather("", (27..32).map(hot).collect()));
        let titles: Vec<&str> = alerts.iter().map(|a| a.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Extreme heat today",
                "Extreme heat tomorrow",
                "Extreme heat on Tuesday",
                "Extreme heat on Wednesday",
                "Extreme heat on Thursday",
            ]
        );
    }

    #[test]
    fn work_is_described_in_plain_words() {
        let work = Work {
            spray: Some(Window { from: 10, to: 12 }),
            water: Water::Skip,
            harvest: false,
        };
        assert_eq!(
            work_text(&work),
            "Best time to spray: 10 am to 12 pm.\nSkip watering, as rain is likely.\nKeep harvested crops covered."
        );
    }

    #[test]
    fn summary_only_in_the_morning() {
        let at = |t| daily_summary(&weather(t, vec![mild()]), "Guntur, Andhra Pradesh");
        assert!(at("2026-12-29T05:59").is_none());
        assert_eq!(
            at("2026-12-29T06:00").unwrap().title,
            "Today in Guntur: 20° to 30°"
        );
        assert!(at("2026-12-29T12:00").is_none());
    }
}
