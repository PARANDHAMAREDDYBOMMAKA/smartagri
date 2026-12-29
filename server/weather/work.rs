use chrono::NaiveDate;

use super::model::{Water, Window, Work};

const SPRAY_WIND_KMH: std::ops::RangeInclusive<f64> = 3.0..=15.0;
const SPRAY_HOTTEST_C: f64 = 32.0;
const LOW_RAIN_CHANCE: f64 = 30.0;
const DRY_HOURS_AFTER_SPRAY: usize = 2;
const SHORTEST_WINDOW_HOURS: usize = 2;
const DAYLIGHT: std::ops::Range<u32> = 6..18;
const SOAKING_RAIN_MM: f64 = 10.0;
const LIKELY_RAIN_CHANCE: f64 = 60.0;
const HOT_DAY_C: f64 = 35.0;
const DRY_DAY_MM: f64 = 1.0;

pub struct FieldHour {
    pub date: NaiveDate,
    pub hour: u32,
    pub temperature: f64,
    pub wind: f64,
    pub rain_chance: f64,
}

fn can_spray(hours: &[FieldHour], i: usize) -> bool {
    let now = &hours[i];
    let after = (i + DRY_HOURS_AFTER_SPRAY + 1).min(hours.len());
    DAYLIGHT.contains(&now.hour)
        && SPRAY_WIND_KMH.contains(&now.wind)
        && now.temperature <= SPRAY_HOTTEST_C
        && hours[i..after]
            .iter()
            .all(|h| h.rain_chance < LOW_RAIN_CHANCE)
}

fn spray_window(hours: &[FieldHour], date: NaiveDate) -> Option<Window> {
    let mut best: Option<(usize, usize)> = None;
    let mut start = None;
    for i in 0..=hours.len() {
        let good = i < hours.len() && hours[i].date == date && can_spray(hours, i);
        match (good, start) {
            (true, None) => start = Some(i),
            (false, Some(from)) => {
                if best.is_none_or(|(a, b)| i - from > b - a) {
                    best = Some((from, i));
                }
                start = None;
            }
            _ => {}
        }
    }
    let (from, to) = best.filter(|(a, b)| b - a >= SHORTEST_WINDOW_HOURS)?;
    Some(Window {
        from: hours[from].hour,
        to: hours[to - 1].hour + 1,
    })
}

pub fn work_for(
    hours: &[FieldHour],
    date: NaiveDate,
    high: f64,
    rain: f64,
    rain_chance: f64,
) -> Work {
    let water = if rain >= SOAKING_RAIN_MM && rain_chance >= LIKELY_RAIN_CHANCE {
        Water::Skip
    } else if high >= HOT_DAY_C {
        Water::Early
    } else {
        Water::Normal
    };
    Work {
        spray: spray_window(hours, date),
        water,
        harvest: rain < DRY_DAY_MM && rain_chance < LOW_RAIN_CHANCE,
    }
}

pub fn clock(hour: u32) -> String {
    let half = if hour % 24 < 12 { "am" } else { "pm" };
    match hour % 12 {
        0 => format!("12 {half}"),
        h => format!("{h} {half}"),
    }
}

pub fn work_text(work: &Work) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 30).unwrap()
    }

    fn hours(change: impl Fn(&mut FieldHour)) -> Vec<FieldHour> {
        (0..24)
            .map(|hour| {
                let mut h = FieldHour {
                    date: day(),
                    hour,
                    temperature: 28.0,
                    wind: 20.0,
                    rain_chance: 0.0,
                };
                change(&mut h);
                h
            })
            .collect()
    }

    fn window(hours: &[FieldHour]) -> Option<(u32, u32)> {
        spray_window(hours, day()).map(|w| (w.from, w.to))
    }

    #[test]
    fn picks_the_longest_calm_dry_time() {
        let calm = hours(|h| {
            if matches!(h.hour, 6..9 | 12..17) {
                h.wind = 8.0;
            }
        });
        assert_eq!(window(&calm), Some((12, 17)));
        assert_eq!(window(&hours(|_| {})), None);
        assert_eq!(window(&hours(|h| h.wind = 1.0)), None);
    }

    #[test]
    fn keeps_two_dry_hours_after_spraying() {
        let rain_at_ten = hours(|h| {
            h.wind = if h.hour < 10 { 8.0 } else { 20.0 };
            h.rain_chance = if h.hour == 10 { 80.0 } else { 0.0 };
        });
        assert_eq!(window(&rain_at_ten), Some((6, 8)));
    }

    #[test]
    fn ignores_night_and_single_hours() {
        assert_eq!(window(&hours(|h| h.wind = 8.0)), Some((6, 18)));
        let one_hour = hours(|h| {
            if h.hour == 7 {
                h.wind = 8.0;
            }
        });
        assert_eq!(window(&one_hour), None);
    }

    #[test]
    fn water_and_harvest_follow_the_rain() {
        let work = |high, rain, chance| work_for(&[], day(), high, rain, chance);
        assert_eq!(work(30.0, 12.0, 80.0).water, Water::Skip);
        assert_eq!(work(30.0, 12.0, 40.0).water, Water::Normal);
        assert_eq!(work(36.0, 0.0, 0.0).water, Water::Early);
        assert!(work(30.0, 0.0, 10.0).harvest);
        assert!(!work(30.0, 0.0, 50.0).harvest);
        assert!(!work(30.0, 3.0, 10.0).harvest);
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
}
