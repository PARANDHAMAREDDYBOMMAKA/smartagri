use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use texting_robots::Robot;
use url::Url;

use super::page::Page;
use crate::redis::Redis;

const NAME: &str = "SmartAgriBot";
const AGENT: &str = "SmartAgriBot/1.0";
const LARGEST_PAGE: usize = 3_000_000;
const DAY: Duration = Duration::from_secs(86_400);
const LONGEST_PAUSE: Duration = Duration::from_secs(10);
const TWO_HOURS: Duration = Duration::from_secs(2 * 3600);

pub struct Crawler {
    http: reqwest::Client,
    cache: Arc<Redis>,
    next_reads: Mutex<HashMap<String, Instant>>,
}

impl Crawler {
    pub fn new(cache: Arc<Redis>) -> reqwest::Result<Self> {
        let same_site = reqwest::redirect::Policy::custom(|attempt| {
            let first = attempt.previous().first().and_then(|url| url.host_str());
            if attempt.previous().len() < 4 && attempt.url().host_str() == first {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let http = reqwest::Client::builder()
            .user_agent(AGENT)
            .redirect(same_site)
            .timeout(Duration::from_secs(12))
            .build()?;
        Ok(Self {
            http,
            cache,
            next_reads: Mutex::default(),
        })
    }

    async fn rules(&self, address: &Url) -> Option<String> {
        let robots = address.join("/robots.txt").ok()?;
        let key = format!("robots:{}", address.host_str()?);
        if let Some(rules) = self.cache.get(&key).await {
            return Some(rules);
        }
        let reply = self.http.get(robots).send().await.ok()?;
        let rules = match reply.status().as_u16() {
            200 => reply.text().await.ok()?,
            404 | 410 => String::new(),
            _ => return None,
        };
        self.cache.put(&key, &rules, DAY).await;
        Some(rules)
    }

    async fn may_read(&self, address: &Url) -> bool {
        let Some(rules) = self.rules(address).await else {
            return false;
        };
        let pause = match Robot::new(NAME, rules.as_bytes()) {
            Ok(robot) if robot.allowed(address.as_str()) => robot.delay.unwrap_or(0.0),
            _ => return false,
        };
        let pause = Duration::try_from_secs_f32(pause).unwrap_or(LONGEST_PAUSE);
        self.wait_turn(address, pause.min(LONGEST_PAUSE)).await;
        true
    }

    async fn wait_turn(&self, address: &Url, pause: Duration) {
        let host = address.host_str().unwrap_or_default().to_owned();
        let turn = {
            let mut next_reads = self.next_reads.lock().unwrap();
            let now = Instant::now();
            let turn = next_reads.get(&host).copied().unwrap_or(now).max(now);
            next_reads.insert(host, turn + pause);
            turn
        };
        tokio::time::sleep_until(turn.into()).await;
    }

    async fn download(&self, address: &Url) -> reqwest::Result<String> {
        let mut reply = self
            .http
            .get(address.clone())
            .send()
            .await?
            .error_for_status()?;
        let mut bytes = vec![];
        while let Some(chunk) = reply.chunk().await? {
            if bytes.len() + chunk.len() > LARGEST_PAGE {
                break;
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub async fn read(&self, url: &str) -> Option<Page> {
        let key = format!("page:{url}");
        if let Some(page) = self.cache.get(&key).await {
            return Some(page);
        }
        let address = Url::parse(url).ok().filter(|a| a.scheme() == "https")?;
        if !self.may_read(&address).await {
            tracing::warn!("{} does not allow reading", address.host_str()?);
            return None;
        }
        let body = self
            .download(&address)
            .await
            .inspect_err(|e| tracing::warn!("page failed: {} {:?}", address, e.status()))
            .ok()?;
        let start: String = body.chars().take(400).collect();
        let page = if start.contains("<rss") || start.contains("<?xml") {
            Page::from_feed(&body, &address)
        } else {
            Page::from_html(&body, &address)
        };
        self.cache.put(&key, &page, TWO_HOURS).await;
        Some(page)
    }
}
