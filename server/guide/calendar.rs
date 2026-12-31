use chrono::{Days, NaiveDate};
use serde::Serialize;

pub const KARTHIS: usize = 27;

#[derive(Serialize)]
pub struct Karthi {
    pub number: usize,
    pub name: Option<String>,
    pub from: NaiveDate,
    pub to: NaiveDate,
}

fn number_on(date: NaiveDate) -> usize {
    let j2000 = NaiveDate::from_ymd_opt(2000, 1, 1).expect("valid date");
    let days = (date - j2000).num_days() as f64 + 0.021;
    let anomaly = (357.528 + 0.985_600_3 * days).to_radians();
    let sun = 280.460 + 0.985_647_4 * days + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin();
    let precession = 23.853 + 0.013_969 * days / 365.25;
    let among_stars = (sun - precession).rem_euclid(360.0);
    (among_stars / (360.0 / KARTHIS as f64)) as usize % KARTHIS + 1
}

impl Karthi {
    pub fn on(date: NaiveDate) -> Self {
        let number = number_on(date);
        let walk = |step: fn(&NaiveDate) -> Option<NaiveDate>| {
            std::iter::successors(Some(date), step)
                .take_while(|d| number_on(*d) == number)
                .last()
                .unwrap_or(date)
        };
        Self {
            number,
            name: None,
            from: walk(|d| d.checked_sub_days(Days::new(1))),
            to: walk(|d| d.checked_add_days(Days::new(1))),
        }
    }

    pub fn next(&self) -> Self {
        Self::on(self.to + Days::new(1))
    }

    pub fn describe(&self) -> String {
        format!(
            "{}, number {} of {KARTHIS} in the year, from {} to {}",
            self.name.as_deref().unwrap_or("name not known"),
            self.number,
            self.from.format("%-d %B %Y"),
            self.to.format("%-d %B %Y")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_match_the_published_calendar() {
        let published = [
            (4, 14),
            (4, 27),
            (5, 11),
            (5, 25),
            (6, 8),
            (6, 22),
            (7, 6),
            (7, 20),
            (8, 3),
            (8, 17),
        ];
        for (i, (month, day)) in published.into_iter().enumerate() {
            let start = NaiveDate::from_ymd_opt(2026, month, day).unwrap();
            let karthi = Karthi::on(start + Days::new(4));
            assert_eq!(karthi.number, i + 1);
            assert!((karthi.from - start).num_days().abs() <= 1, "{month}/{day}");
        }
    }

    #[test]
    fn a_year_has_27_karthis_in_order() {
        let mut karthi = Karthi::on(NaiveDate::from_ymd_opt(2026, 4, 20).unwrap());
        for expected in 1..=KARTHIS {
            assert_eq!(karthi.number, expected);
            assert!((12..=15).contains(&((karthi.to - karthi.from).num_days() + 1)));
            karthi = karthi.next();
        }
    }
}
