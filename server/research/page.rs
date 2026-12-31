use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

const MOST_LINKS: usize = 600;

#[derive(Clone, Serialize, Deserialize)]
pub struct Link {
    pub text: String,
    pub url: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub title: String,
    pub lines: Vec<String>,
    pub links: Vec<Link>,
}

fn select(css: &str) -> Selector {
    Selector::parse(css).expect("valid selector")
}

fn text_of(element: ElementRef) -> String {
    element
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_menu_item(element: ElementRef, text: &str) -> bool {
    let linked: usize = element
        .select(&select("a"))
        .map(|a| text_of(a).chars().count())
        .sum();
    linked * 10 >= text.chars().count() * 9
}

impl Page {
    pub fn from_html(html: &str, address: &Url) -> Self {
        let document = Html::parse_document(html);
        let title = document
            .select(&select("title"))
            .next()
            .map(text_of)
            .unwrap_or_default();
        let mut lines: Vec<String> = vec![];
        for element in document.select(&select("h1, h2, h3, h4, p, li, dd, tr")) {
            let name = element.value().name();
            let line = if name == "tr" {
                element
                    .select(&select("th, td"))
                    .map(text_of)
                    .collect::<Vec<_>>()
                    .join(" | ")
            } else {
                text_of(element)
            };
            if line.is_empty() || (name == "li" && is_menu_item(element, &line)) {
                continue;
            }
            let line = if name.starts_with('h') {
                format!("# {line}")
            } else {
                line
            };
            if lines.last() != Some(&line) {
                lines.push(line);
            }
        }
        let mut links: Vec<Link> = vec![];
        for element in document.select(&select("a[href]")) {
            let text = text_of(element);
            let target = element
                .value()
                .attr("href")
                .and_then(|h| address.join(h).ok());
            if let Some(mut target) = target
                && !text.is_empty()
                && target.scheme() == "https"
                && target.host_str() == address.host_str()
            {
                target.set_fragment(None);
                let url = target.to_string();
                if links.len() < MOST_LINKS && links.iter().all(|l| l.url != url || l.text != text)
                {
                    links.push(Link { text, url });
                }
            }
        }
        Self {
            title,
            lines,
            links,
        }
    }

    pub fn from_feed(feed: &str, address: &Url) -> Self {
        let between = |text: &str, tag: &str| {
            let start = text.find(&format!("<{tag}>"))? + tag.len() + 2;
            let end = start + text[start..].find(&format!("</{tag}>"))?;
            let raw = text[start..end]
                .trim()
                .trim_start_matches("<![CDATA[")
                .trim_end_matches("]]>");
            let once = Html::parse_fragment(raw);
            let plain = text_of(once.root_element());
            Some(text_of(Html::parse_fragment(&plain).root_element()))
        };
        let mut page = Self {
            title: between(feed, "title").unwrap_or_default(),
            ..Self::default()
        };
        for item in feed.split("<item>").skip(1) {
            let (Some(title), Some(link)) = (between(item, "title"), between(item, "link")) else {
                continue;
            };
            let same_site = Url::parse(&link)
                .is_ok_and(|url| url.scheme() == "https" && url.host_str() == address.host_str());
            let date = between(item, "pubDate").unwrap_or_default();
            let about: String = between(item, "description")
                .unwrap_or_default()
                .chars()
                .take(300)
                .collect();
            page.lines.push(format!("{title} ({date}): {about}"));
            if same_site {
                page.links.push(Link {
                    text: title,
                    url: link,
                });
            }
        }
        page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_becomes_lines_and_links() {
        let html = "<title>Tomato</title><ul><li><a href='/menu'>Menu</a></li></ul><h1>Prices</h1>\
            <table><tr><th>District</th><th>Max</th></tr><tr><td>Annamayya</td><td>₹ 3,540</td></tr></table>\
            <a href='/tomato/annamayya/#top'>Annamayya</a><a href='https://other.example/x'>Away</a>";
        let page = Page::from_html(html, &Url::parse("https://a.example/tomato/").unwrap());
        assert_eq!(
            page.lines,
            ["# Prices", "District | Max", "Annamayya | ₹ 3,540"]
        );
        assert!(
            page.links
                .iter()
                .any(|l| l.url == "https://a.example/tomato/annamayya/")
        );
        assert!(page.links.iter().all(|l| l.text != "Away"));
    }

    #[test]
    fn feeds_become_dated_lines() {
        let feed = "<rss><channel><title>News</title><item><title><![CDATA[Onion prices rise]]></title>\
            <link>https://a.example/onion</link><pubDate>Wed, 30 Dec 2026</pubDate>\
            <description>&lt;p&gt;Up &amp;amp; up&lt;/p&gt;</description></item></channel></rss>";
        let page = Page::from_feed(feed, &Url::parse("https://a.example/rss").unwrap());
        assert_eq!(
            page.lines,
            ["Onion prices rise (Wed, 30 Dec 2026): Up & up"]
        );
        assert_eq!(page.links[0].url, "https://a.example/onion");
    }
}
