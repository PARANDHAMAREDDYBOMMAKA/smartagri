mod layout;

use chrono::NaiveDate;
use layout::{Block, Tone};

const DAILY: &str = "daily";

pub struct Notice<'a> {
    pub name: &'a str,
    pub place: Option<&'a str>,
    pub kind: &'a str,
    pub severity: &'a str,
    pub date: NaiveDate,
    pub title: &'a str,
    pub body: &'a str,
}

pub struct Email {
    pub subject: String,
    preview: String,
    blocks: Vec<Block>,
}

impl Email {
    pub fn text(&self) -> String {
        layout::text(&self.blocks)
    }

    pub fn html(&self, site: Option<&str>) -> String {
        layout::html(&self.preview, &self.blocks, site)
    }

    fn code(title: &str, purpose: &str, code: &str, minutes: i32) -> Self {
        Self {
            subject: format!("{code} is your Smart Agri code"),
            preview: format!("Type it into the app within {minutes} minutes."),
            blocks: vec![
                Block::Heading(Tone::Calm, title.into()),
                Block::Paragraph(format!("Type this code into the app to {purpose}.")),
                Block::Code(code.into()),
                Block::Paragraph(format!(
                    "It works for {minutes} minutes. Never share it with anyone, even if they say they are from Smart Agri."
                )),
                Block::Footer(
                    "Did not ask for this code? You can ignore this email. Nothing will change."
                        .into(),
                ),
            ],
        }
    }

    pub fn sign_up_code(code: &str, minutes: i32) -> Self {
        Self::code(
            "Welcome to Smart Agri",
            "finish your account",
            code,
            minutes,
        )
    }

    pub fn reset_code(code: &str, minutes: i32) -> Self {
        Self::code("Set a new password", "choose a new password", code, minutes)
    }

    pub fn existing_account() -> Self {
        Self {
            subject: "You already have a Smart Agri account".into(),
            preview: "Sign in with this email address.".into(),
            blocks: vec![
                Block::Heading(Tone::Calm, "You already have an account".into()),
                Block::Paragraph(
                    "Someone tried to sign up with this email address, but it already has a Smart Agri account."
                        .into(),
                ),
                Block::Paragraph(
                    "If it was you, sign in instead. If you do not remember your password, choose Forgot password."
                        .into(),
                ),
                Block::Button {
                    label: "Sign in".into(),
                    path: "/sign-in",
                },
                Block::Footer(
                    "Was it not you? You can ignore this email. Your account is safe.".into(),
                ),
            ],
        }
    }

    pub fn notice(notice: &Notice) -> Self {
        let mut blocks = vec![
            Block::Heading(Tone::of(notice.severity), notice.title.into()),
            Block::Note(match notice.place {
                Some(place) => format!("{}, {}", place, notice.date.format("%A %-d %B")),
                None => notice.date.format("%A %-d %B").to_string(),
            }),
        ];
        if notice.kind == DAILY {
            blocks.push(Block::Paragraph(format!(
                "Good morning, {}. Here is your day on the farm.",
                notice.name
            )));
            blocks.push(Block::Rows(
                notice.body.lines().map(str::to_owned).collect(),
            ));
        } else {
            let (expected, actions) = notice.body.split_once(". ").unwrap_or(("", notice.body));
            if !expected.is_empty() {
                blocks.push(Block::Paragraph(format!("{expected}.")));
            }
            blocks.push(Block::Subheading("What to do".into()));
            blocks.push(Block::Paragraph(actions.into()));
        }
        blocks.push(Block::Button {
            label: "See today's plan".into(),
            path: "/",
        });
        blocks.push(Block::Footer(
            "You get these emails because email alerts are on. Turn them off in Settings in the app."
                .into(),
        ));
        blocks.push(Block::Footer("Weather data by Open-Meteo.com.".into()));
        Self {
            subject: notice.title.into(),
            preview: notice.body.replace('\n', " "),
            blocks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: Option<&str> = Some("https://farm.example");

    fn notice<'a>(kind: &'a str, severity: &'a str, title: &'a str, body: &'a str) -> Notice<'a> {
        Notice {
            name: "Ravi",
            place: Some("Nadimicherla"),
            kind,
            severity,
            date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            title,
            body,
        }
    }

    #[test]
    fn code_is_in_every_version() {
        let email = Email::sign_up_code("012345", 10);
        for part in [&email.subject, &email.text(), &email.html(SITE)] {
            assert!(part.contains("012345"));
        }
        assert!(email.text().lines().any(|line| line == "012345"));
    }

    #[test]
    fn names_cannot_add_html() {
        let mut daily = notice("daily", "info", "Rain & wind", "One\nTwo");
        daily.name = "<img src=x>";
        let html = Email::notice(&daily).html(None);
        assert!(!html.contains("<img"));
        assert!(html.contains("Rain &amp; wind"));
        assert!(html.contains(">One</td>") && html.contains(">Two</td>"));
    }

    #[test]
    fn warnings_say_what_to_do() {
        let body = "About 80 mm is expected. Clear drains. Cover crops.";
        let text = Email::notice(&notice("heavy_rain", "severe", "Heavy rain today", body)).text();
        assert!(
            text.contains("About 80 mm is expected.\n\nWhat to do\n\nClear drains. Cover crops.")
        );
        let one = notice(
            "thunderstorm",
            "watch",
            "Thunderstorms today",
            "Stay inside.",
        );
        assert!(
            Email::notice(&one)
                .text()
                .contains("What to do\n\nStay inside.")
        );
    }

    #[test]
    fn links_need_a_website() {
        assert!(
            Email::existing_account()
                .html(SITE)
                .contains("https://farm.example/sign-in")
        );
        assert!(!Email::existing_account().html(None).contains("href"));
    }
}
