use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::http::StatusCode;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    config,
    error::{AppError, Result},
};

pub struct Redis {
    remote: Option<config::Redis>,
    http: reqwest::Client,
    local: Mutex<HashMap<String, (Value, Instant)>>,
}

impl Redis {
    pub fn new(remote: Option<config::Redis>, http: reqwest::Client) -> Self {
        Self {
            remote,
            http,
            local: Mutex::default(),
        }
    }

    async fn transaction(&self, remote: &config::Redis, commands: Value) -> Result<Vec<Value>> {
        let replies: Vec<Value> = self
            .http
            .post(format!("{}/multi-exec", remote.url))
            .bearer_auth(&remote.token)
            .timeout(Duration::from_secs(4))
            .json(&commands)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        replies
            .into_iter()
            .map(|mut r| match r.get("error") {
                Some(e) => Err(AppError::Internal(format!("redis: {e}"))),
                None => Ok(r["result"].take()),
            })
            .collect()
    }

    async fn increment(&self, key: &str, window: Duration) -> Result<i64> {
        if let Some(remote) = &self.remote {
            let replies = self
                .transaction(
                    remote,
                    json!([["SET", key, 0, "EX", window.as_secs(), "NX"], ["INCR", key]]),
                )
                .await?;
            return replies
                .get(1)
                .and_then(Value::as_i64)
                .ok_or_else(|| AppError::Internal("redis: unexpected reply".into()));
        }
        let now = Instant::now();
        let mut local = self.local.lock().unwrap();
        local.retain(|_, (_, expires)| *expires > now);
        let entry = local
            .entry(key.to_owned())
            .or_insert_with(|| (json!(0), now + window));
        let count = entry.0.as_i64().unwrap_or(0) + 1;
        entry.0 = json!(count);
        Ok(count)
    }

    pub async fn limit(&self, key: &str, max: i64, window: Duration) -> Result<()> {
        if self.increment(&format!("limit:{key}"), window).await? > max {
            return Err(AppError::User(
                StatusCode::TOO_MANY_REQUESTS,
                "Too many attempts. Wait a few minutes, then try again.",
            ));
        }
        Ok(())
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        if let Some(remote) = &self.remote {
            let replies = self.transaction(remote, json!([["GET", key]])).await;
            return match replies {
                Ok(replies) => serde_json::from_str(replies.first()?.as_str()?).ok(),
                Err(_) => {
                    tracing::warn!("redis: cache read failed");
                    None
                }
            };
        }
        let local = self.local.lock().unwrap();
        let (value, expires) = local.get(key)?;
        (*expires > Instant::now())
            .then(|| serde_json::from_value(value.clone()).ok())
            .flatten()
    }

    pub async fn put<T: Serialize>(&self, key: &str, value: &T, ttl: Duration) {
        let Ok(value) = serde_json::to_value(value) else {
            return;
        };
        if let Some(remote) = &self.remote {
            let command = json!([["SET", key, value.to_string(), "EX", ttl.as_secs()]]);
            if self.transaction(remote, command).await.is_err() {
                tracing::warn!("redis: cache write failed");
            }
            return;
        }
        let mut local = self.local.lock().unwrap();
        local.insert(key.to_owned(), (value, Instant::now() + ttl));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn blocks_after_the_limit() {
        let redis = Redis::new(None, reqwest::Client::new());
        for _ in 0..3 {
            redis.limit("k", 3, Duration::from_secs(60)).await.unwrap();
        }
        assert!(redis.limit("k", 3, Duration::from_secs(60)).await.is_err());
        assert!(
            redis
                .limit("other", 3, Duration::from_secs(60))
                .await
                .is_ok()
        );
    }
}
