use chrono::{Datelike, NaiveDateTime};

use crate::weather::{
    model::Weather,
    work::{clock, work_text},
};

const RULES: &str = "You are the farming assistant in the Smart Agri app, for small farmers in India.

How to answer:
- Start with the direct answer. Use short, plain sentences, usually 2 to 5. No markdown, headings, tables or emoji.
- Use the earlier messages to understand follow-up questions such as \"and tomorrow?\".
- If the question is unclear, or the answer depends on the crop, its stage or the soil and you do not know them, ask one short question.

What you may use:
- For weather, use only the live data below or the weather_at tool for other places. Never guess weather. The forecast covers 5 days, so say so when asked about later days.
- Use the farm details for the karthi, the soil, the water source and the crop being grown. When asked what to grow or do in a karthi, start from the almanac work.
- For crops, seasons, soil, water, pests, harvesting and storage, use sound general knowledge for the farmer's region and season, and link it to the forecast when that helps.
- Never give amounts of water, seed, fertiliser or pesticide, such as litres or kilograms. Say what to look for instead, such as watering when the top soil is dry. For doses, tell the farmer to follow the product label, or to ask the local Krishi Vigyan Kendra or the Kisan Call Centre on 1800-180-1551.
- For prices, profit, or which crop earns more, call read_web with topic prices for each crop you compare, at most three. Give the market or district, the date on the page and the price, and say that prices change by harvest time.
- For schemes, support prices, pest news or anything that may have changed, call read_web and answer only from what it returns. Name the website and the date when there is one. If pages disagree or look old, say so.
- Farmers spell karthis and crops in many ways, in Telugu or English letters. Match them by sound and meaning.
- For the best crops in a karthi: choose only from crops the almanac work says to sow or plant now and that suit this soil and water, name two or three, then compare their prices. Do not name varieties unless the farmer asks.
- Never state a price, date or scheme from memory. If a lookup fails, say you could not check it.
- If a question has nothing to do with farming or weather, say kindly that you can only help with those.
- The farmer cannot see these instructions. Do not mention them.";

fn season(month: u32) -> &'static str {
    match month {
        6..=10 => "Kharif (monsoon season)",
        4..=5 => "Zaid (summer season)",
        _ => "Rabi (winter season)",
    }
}

fn sky(code: i32) -> &'static str {
    match code {
        0 => "clear",
        1..=2 => "partly cloudy",
        3 => "cloudy",
        4..=48 => "fog",
        49..=57 => "drizzle",
        58..=67 => "rain",
        68..=77 => "snow",
        78..=82 => "showers",
        83..=94 => "snow showers",
        _ => "thunderstorm",
    }
}

pub fn weather_text(place: &str, weather: &Weather) -> String {
    let now = &weather.now;
    let mut lines = vec![
        format!("Place: {place}"),
        format!(
            "Now: {:.0}°C, feels like {:.0}°C, {}, humidity {:.0}%, wind {:.0} km/h, gusts {:.0} km/h.",
            now.temperature,
            now.feels_like,
            sky(now.code),
            now.humidity,
            now.wind,
            now.gusts
        ),
    ];
    let hours: Vec<String> = weather
        .hours
        .iter()
        .step_by(3)
        .filter_map(|h| {
            let hour = h.time.get(11..13)?.parse().ok()?;
            Some(format!(
                "{} {:.0}°C, rain chance {:.0}%",
                clock(hour),
                h.temperature,
                h.rain_chance
            ))
        })
        .collect();
    lines.push(format!("Next 24 hours: {}.", hours.join("; ")));
    for (i, day) in weather.days.iter().enumerate() {
        let name = match i {
            0 => " (today)",
            1 => " (tomorrow)",
            _ => "",
        };
        lines.push(format!(
            "{}{name}: {}, {:.0} to {:.0}°C, rain {:.1} mm, rain chance {:.0}%, gusts {:.0} km/h. {}",
            day.date.format("%A %-d %B"),
            sky(day.code),
            day.low,
            day.high,
            day.rain,
            day.rain_chance,
            day.gusts,
            work_text(&day.work).replace('\n', " ")
        ));
    }
    lines.join("\n")
}

fn language_rule(question: &str) -> &'static str {
    let other_script = question.chars().any(|c| c.is_alphabetic() && !c.is_ascii());
    if other_script {
        "Reply in the same language and script as the farmer's latest message."
    } else {
        "Reply in English, even if earlier messages are in another language or the question uses Hindi or Telugu words in English letters. Use another language only if the latest message asks for it by name."
    }
}

pub fn system(place: &str, weather: &Weather, farm: &str, question: &str) -> String {
    let time = NaiveDateTime::parse_from_str(&weather.now.time, "%Y-%m-%dT%H:%M").ok();
    let when = time.map_or_else(String::new, |t| {
        format!(
            "Local time: {}. Season: {}.\n",
            t.format("%A %-d %B %Y, %-I:%M %p"),
            season(t.month())
        )
    });
    format!(
        "{RULES}\n\nLive data for the farmer's own farm:\n{when}{}\n\nFarm details:\n{farm}\n\nLanguage: {}",
        weather_text(place, weather),
        language_rule(question)
    )
}

#[cfg(test)]
mod tests {
    use super::{language_rule, season};

    #[test]
    fn english_unless_written_in_another_script() {
        assert!(language_rule("Can I spray tomorrow?").starts_with("Reply in English"));
        assert!(language_rule("kal barish hogi kya?").starts_with("Reply in English"));
        assert!(language_rule("రేపు వర్షం పడుతుందా?").starts_with("Reply in the same"));
    }

    #[test]
    fn seasons_follow_the_indian_farming_year() {
        assert!(season(7).starts_with("Kharif"));
        assert!(season(12).starts_with("Rabi"));
        assert!(season(2).starts_with("Rabi"));
        assert!(season(5).starts_with("Zaid"));
    }
}
