use std::time::Duration;

use serde_json::json;

use crate::{
    config,
    emails::Email,
    error::{AppError, Result},
};

pub struct EmailSender {
    config: Option<config::Email>,
    http: reqwest::Client,
}

impl EmailSender {
    pub fn new(config: Option<config::Email>, http: reqwest::Client) -> Self {
        Self { config, http }
    }

    pub async fn send(&self, to: &str, email: &Email) -> Result<()> {
        let Some(config) = &self.config else {
            println!(
                "\n--- Email to {to} ---\n{}\n\n{}\n---\n",
                email.subject,
                email.text()
            );
            return Ok(());
        };
        let response = self
            .http
            .post("https://api.brevo.com/v3/smtp/email")
            .header("api-key", &config.api_key)
            .timeout(Duration::from_secs(15))
            .json(&json!({
                "sender": { "name": "Smart Agri", "email": config.from },
                "to": [{ "email": to }],
                "subject": email.subject,
                "textContent": email.text(),
                "htmlContent": email.html(config.site.as_deref()),
            }))
            .send()
            .await?;
        if !response.status().is_success() {
            let status = response.status();
            let reason = response.text().await.unwrap_or_default();
            return Err(AppError::Internal(format!("brevo {status}: {reason}")));
        }
        Ok(())
    }

    pub async fn send_or_log(&self, to: &str, email: &Email) {
        if let Err(e) = self.send(to, email).await {
            tracing::error!("email not sent: {e:?}");
        }
    }
}

pub struct WhatsAppSender {
    http: reqwest::Client,
}

impl WhatsAppSender {
    pub fn new(http: reqwest::Client) -> Self {
        Self { http }
    }

    pub async fn send(&self, phone: &str, key: &str, text: &str) -> Result<()> {
        let response = self
            .http
            .get("https://api.callmebot.com/whatsapp.php")
            .query(&[("phone", phone), ("text", text), ("apikey", key)])
            .timeout(Duration::from_secs(25))
            .send()
            .await?;
        let status = response.status();
        let page = response.text().await?.to_lowercase();
        if !status.is_success() || page.contains("apikey is invalid") || page.contains("error") {
            return Err(AppError::Internal(format!("callmebot refused: {status}")));
        }
        Ok(())
    }
}
