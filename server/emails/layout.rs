const WHITE: &str = "#FFFFFF";
const INK: &str = "#18241D";
const MUTED: &str = "#586A5F";
const LINE: &str = "#DCE3DB";
const LEAF: &str = "#1D5A3E";
const LEAF_WASH: &str = "#E2EBE2";
const PAPER: &str = "#F4F6F2";
const DANGER: &str = "#A03427";
const TURMERIC: &str = "#7A5310";
const FONT: &str = "Mukta,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Calm,
    Watch,
    Severe,
}

impl Tone {
    pub fn of(severity: &str) -> Self {
        match severity {
            "severe" => Self::Severe,
            "watch" => Self::Watch,
            _ => Self::Calm,
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Calm => INK,
            Self::Watch => TURMERIC,
            Self::Severe => DANGER,
        }
    }
}

pub enum Block {
    Heading(Tone, String),
    Note(String),
    Paragraph(String),
    Subheading(String),
    Rows(Vec<String>),
    Code(String),
    Button { label: String, path: &'static str },
    Footer(String),
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\n', "<br>")
}

fn paragraph(style: &str, text: &str) -> String {
    format!(r#"<p style="margin:0 0 16px;{style}">{}</p>"#, escape(text))
}

impl Block {
    fn html(&self, site: Option<&str>) -> String {
        match self {
            Self::Heading(tone, text) => format!(
                r#"<h1 style="margin:0 0 10px;font-size:26px;line-height:32px;font-weight:600;color:{}">{}</h1>"#,
                tone.color(),
                escape(text)
            ),
            Self::Note(text) => paragraph(
                &format!("font-size:15px;line-height:22px;color:{MUTED}"),
                text,
            ),
            Self::Paragraph(text) => paragraph("", text),
            Self::Subheading(text) => format!(
                r#"<h2 style="margin:24px 0 6px;font-size:18px;line-height:26px;font-weight:600;color:{INK}">{}</h2>"#,
                escape(text)
            ),
            Self::Rows(rows) => {
                let rows: String = rows
                    .iter()
                    .map(|row| {
                        format!(
                            r#"<tr><td style="padding:12px 0;border-top:1px solid {LINE};font-size:17px;line-height:26px;color:{INK}">{}</td></tr>"#,
                            escape(row)
                        )
                    })
                    .collect();
                format!(
                    r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="margin:8px 0 20px;border-bottom:1px solid {LINE}">{rows}</table>"#
                )
            }
            Self::Code(code) => format!(
                r#"<table role="presentation" cellpadding="0" cellspacing="0" style="margin:4px 0 20px"><tr><td bgcolor="{LEAF_WASH}" style="padding:14px 18px 14px 24px;border-radius:10px;font-size:34px;line-height:42px;font-weight:600;letter-spacing:6px;color:{LEAF}">{}</td></tr></table>"#,
                escape(code)
            ),
            Self::Button { label, path } => site.map_or_else(String::new, |site| {
                format!(
                    r#"<table role="presentation" cellpadding="0" cellspacing="0" style="margin:24px 0 8px"><tr><td bgcolor="{LEAF}" style="border-radius:24px"><a href="{}{path}" style="display:inline-block;padding:12px 26px;font-size:17px;line-height:24px;font-weight:600;color:#FFFFFF;text-decoration:none">{}</a></td></tr></table>"#,
                    escape(site),
                    escape(label)
                )
            }),
            Self::Footer(_) => String::new(),
        }
    }

    fn text(&self) -> Option<String> {
        match self {
            Self::Heading(_, text)
            | Self::Note(text)
            | Self::Paragraph(text)
            | Self::Subheading(text)
            | Self::Code(text)
            | Self::Footer(text) => Some(text.clone()),
            Self::Rows(rows) => Some(rows.join("\n")),
            Self::Button { .. } => None,
        }
    }
}

pub fn text(blocks: &[Block]) -> String {
    let parts: Vec<String> = blocks.iter().filter_map(Block::text).collect();
    parts.join("\n\n")
}

pub fn html(preview: &str, blocks: &[Block], site: Option<&str>) -> String {
    let body: String = blocks.iter().map(|block| block.html(site)).collect();
    let footer: String = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Footer(text) => Some(escape(text)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("<br>");
    let scene = site.map_or_else(String::new, |site| {
        format!(
            r#"<img src="{}/email/field.png" width="560" alt="" style="display:block;width:100%;height:auto;border:0">"#,
            escape(site)
        )
    });
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light"><meta name="supported-color-schemes" content="light"><title>Smart Agri</title></head><body style="margin:0;padding:0;background:{PAPER}"><div style="display:none;max-height:0;overflow:hidden;opacity:0">{preview}</div><table role="presentation" width="100%" cellpadding="0" cellspacing="0" bgcolor="{PAPER}" style="font-family:{FONT}"><tr><td align="center" style="padding:24px 12px"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:560px;text-align:left"><tr><td bgcolor="{LEAF}" style="border-radius:14px 14px 0 0;overflow:hidden">{scene}</td></tr><tr><td bgcolor="{LEAF}" style="padding:4px 28px 14px;font-size:19px;line-height:26px;font-weight:600;color:#FFFFFF">Smart Agri</td></tr><tr><td bgcolor="{WHITE}" style="padding:28px 28px 24px;border-radius:0 0 14px 14px;font-size:17px;line-height:27px;color:{INK}">{body}</td></tr><tr><td style="padding:18px 28px;font-size:14px;line-height:21px;color:{MUTED}">{footer}</td></tr></table></td></tr></table></body></html>"#,
        preview = escape(preview)
    )
}
