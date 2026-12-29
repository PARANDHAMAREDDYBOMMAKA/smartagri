use std::time::Duration;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::{config, error::Result};

pub struct QStash {
    pub config: config::QStash,
    pub http: reqwest::Client,
}

#[derive(Deserialize)]
struct Claims {
    body: String,
}

impl QStash {
    fn endpoint(&self, path: &str) -> String {
        format!("{}/api{path}", self.config.public_url)
    }

    fn post(&self, action: &str, path: &str) -> reqwest::RequestBuilder {
        self.http
            .post(format!(
                "{}/v2/{action}/{}",
                self.config.url,
                self.endpoint(path)
            ))
            .bearer_auth(&self.config.token)
            .timeout(Duration::from_secs(10))
    }

    pub async fn publish(&self, path: &str, body: &Value) -> Result<()> {
        self.post("publish", path)
            .header("Upstash-Retries", "3")
            .json(body)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    pub async fn schedule_hourly(&self, path: &str) -> Result<()> {
        self.post("schedules", path)
            .header("Upstash-Cron", "5 * * * *")
            .header("Upstash-Schedule-Id", "smart-agri-hourly")
            .header("Upstash-Retries", "2")
            .json(&Value::Object(Default::default()))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    pub fn verify(&self, path: &str, signature: &str, body: &[u8]) -> bool {
        let mut rules = Validation::new(Algorithm::HS256);
        rules.set_issuer(&["Upstash"]);
        rules.set_required_spec_claims(&["exp", "iss", "sub", "nbf"]);
        rules.sub = Some(self.endpoint(path));
        rules.validate_nbf = true;
        rules.validate_aud = false;
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(body));
        self.config.signing_keys.iter().any(|key| {
            decode::<Claims>(signature, &DecodingKey::from_secret(key.as_bytes()), &rules)
                .is_ok_and(|token| {
                    let signed = token.claims.body.trim_end_matches('=');
                    bool::from(signed.as_bytes().ct_eq(expected.as_bytes()))
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE;
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::json;

    fn qstash() -> QStash {
        QStash {
            config: config::QStash {
                url: "https://qstash.test".into(),
                token: "t".into(),
                signing_keys: vec!["current".into(), "next".into()],
                public_url: "https://farm.test".into(),
            },
            http: reqwest::Client::new(),
        }
    }

    fn sign(key: &str, sub: &str, body: &[u8], expires_in: i64) -> String {
        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "iss": "Upstash", "sub": sub, "nbf": now - 5, "iat": now,
            "exp": now + expires_in, "body": URL_SAFE.encode(Sha256::digest(body)),
        });
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(key.as_bytes()),
        )
        .unwrap()
    }

    #[test]
    fn only_genuine_calls_pass() {
        let q = qstash();
        let url = "https://farm.test/api/jobs/check";
        for key in ["current", "next"] {
            assert!(q.verify("/jobs/check", &sign(key, url, b"{}", 300), b"{}"));
        }
        assert!(!q.verify("/jobs/check", &sign("forged", url, b"{}", 300), b"{}"));
        assert!(!q.verify(
            "/jobs/check",
            &sign("current", url, b"{}", 300),
            b"{\"x\":1}"
        ));
        assert!(!q.verify("/jobs/deliver", &sign("current", url, b"{}", 300), b"{}"));
        assert!(!q.verify("/jobs/check", &sign("current", url, b"{}", -300), b"{}"));
        assert!(!q.verify("/jobs/check", "", b"{}"));
    }
}
