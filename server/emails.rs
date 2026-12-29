const PARAGRAPH: &str = "margin:0 0 16px";
const CODE: &str = "margin:0 0 16px;font-size:30px;line-height:38px;letter-spacing:3px";
const NOTE: &str = "margin:28px 0 0;font-size:13px;line-height:19px;color:#6B7770";

pub struct Email {
    pub subject: String,
    pub text: String,
    pub html: String,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\n', "<br>")
}

fn letter(subject: String, parts: &[(&str, &str)]) -> Email {
    let text: Vec<&str> = parts.iter().map(|(_, text)| *text).collect();
    let body: String = parts
        .iter()
        .map(|(style, text)| format!("<p style=\"{style}\">{}</p>", escape(text)))
        .collect();
    Email {
        subject,
        text: text.join("\n\n"),
        html: format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"></head>\
<body style=\"margin:0;padding:24px 20px;background:#FFFFFF\">\
<div style=\"max-width:540px;font-family:-apple-system,'Segoe UI',Roboto,Arial,sans-serif;font-size:16px;line-height:24px;color:#1B211D\">{body}</div>\
</body></html>"
        ),
    }
}

impl Email {
    fn code(purpose: &str, code: &str, minutes: i32) -> Self {
        letter(
            format!("{code} is your Smart Agri code"),
            &[
                (PARAGRAPH, "Hi,"),
                (PARAGRAPH, &format!("Here is your code to {purpose}:")),
                (CODE, code),
                (
                    PARAGRAPH,
                    &format!(
                        "Type it into the app within {minutes} minutes. If you did not ask for it, just ignore this email."
                    ),
                ),
                (PARAGRAPH, "Smart Agri"),
            ],
        )
    }

    pub fn sign_up_code(code: &str, minutes: i32) -> Self {
        Self::code("finish creating your account", code, minutes)
    }

    pub fn reset_code(code: &str, minutes: i32) -> Self {
        Self::code("set a new password", code, minutes)
    }

    pub fn existing_account() -> Self {
        letter(
            "You already have a Smart Agri account".into(),
            &[
                (PARAGRAPH, "Hi,"),
                (
                    PARAGRAPH,
                    "Someone just tried to create an account with this email address, but you already have one.",
                ),
                (
                    PARAGRAPH,
                    "If that was you, open the app and sign in. You can choose Forgot password if you need a new one. If it was not you, there is nothing to do.",
                ),
                (PARAGRAPH, "Smart Agri"),
            ],
        )
    }

    pub fn alert(name: &str, title: &str, body: &str) -> Self {
        letter(
            title.into(),
            &[
                (PARAGRAPH, &format!("Hi {name},")),
                (PARAGRAPH, &format!("{title}.")),
                (PARAGRAPH, body),
                (PARAGRAPH, "Smart Agri"),
                (
                    NOTE,
                    "To stop these emails, open Settings in the app. Weather data by Open-Meteo.com.",
                ),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Email;

    #[test]
    fn code_is_in_every_version() {
        let email = Email::sign_up_code("012345", 10);
        for part in [&email.subject, &email.text, &email.html] {
            assert!(part.contains("012345"));
        }
    }

    #[test]
    fn names_cannot_add_html() {
        let email = Email::alert("<img src=x>", "Rain & wind", "One\nTwo");
        assert!(!email.html.contains("<img"));
        assert!(email.html.contains("Rain &amp; wind"));
        assert!(email.html.contains("One<br>Two"));
    }
}
