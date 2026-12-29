pub mod store;

use std::time::Duration;

use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    AppState,
    auth::session::Session,
    error::{Result, bad},
    locations::check_point,
};

#[derive(Deserialize)]
pub struct Farm {
    place: String,
    latitude: f64,
    longitude: f64,
}

impl Farm {
    fn check(&self) -> Result<()> {
        check_point(self.latitude, self.longitude)?;
        if !(1..=200).contains(&self.place.trim().chars().count()) {
            return Err(bad("Choose a place for your farm."));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channels {
    email: bool,
    daily_summary: bool,
}

#[derive(Deserialize)]
pub struct WhatsApp {
    phone: String,
    key: String,
}

impl WhatsApp {
    fn clean_phone(&self) -> Option<String> {
        let digits: String = self
            .phone
            .chars()
            .filter(|c| !matches!(c, ' ' | '-' | '(' | ')'))
            .collect();
        let digits = digits.strip_prefix('+').unwrap_or(&digits);
        if digits.starts_with('0') || !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        match digits.len() {
            10 => Some(format!("+91{digits}")),
            11..=15 => Some(format!("+{digits}")),
            _ => None,
        }
    }

    fn clean_key(&self) -> Option<&str> {
        let key = self.key.trim();
        let valid = (4..=20).contains(&key.len()) && key.chars().all(|c| c.is_ascii_alphanumeric());
        valid.then_some(key)
    }
}

pub async fn save_farm(
    State(state): State<AppState>,
    session: Session,
    Json(farm): Json<Farm>,
) -> Result<Json<Value>> {
    farm.check()?;
    state.settings.save_farm(session.user_id, &farm).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn save_channels(
    State(state): State<AppState>,
    session: Session,
    Json(channels): Json<Channels>,
) -> Result<Json<Value>> {
    state
        .settings
        .save_channels(session.user_id, &channels)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn connect_whatsapp(
    State(state): State<AppState>,
    session: Session,
    Json(contact): Json<WhatsApp>,
) -> Result<Json<Value>> {
    let phone = contact.clean_phone().ok_or(bad(
        "Enter a 10-digit mobile number, or include the country code.",
    ))?;
    let key = contact.clean_key().ok_or(bad(
        "Enter the key CallMeBot sent you on WhatsApp. It is usually a short number.",
    ))?;
    let limit_key = format!("whatsapp:{}", session.user_id);
    state
        .redis
        .limit(&limit_key, 5, Duration::from_secs(3600))
        .await?;
    let greeting = "Smart Agri is connected. Weather alerts will arrive here.";
    state
        .whatsapp
        .send(&phone, key, greeting)
        .await
        .map_err(|e| {
            tracing::warn!("whatsapp test failed: {e:?}");
            bad("WhatsApp did not accept that number and key. Check both and try again.")
        })?;
    state
        .settings
        .save_whatsapp(session.user_id, Some((&phone, key)))
        .await?;
    Ok(Json(json!({ "phone": phone })))
}

pub async fn disconnect_whatsapp(
    State(state): State<AppState>,
    session: Session,
) -> Result<Json<Value>> {
    state.settings.save_whatsapp(session.user_id, None).await?;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::WhatsApp;

    fn clean(phone: &str) -> Option<String> {
        WhatsApp {
            phone: phone.into(),
            key: String::new(),
        }
        .clean_phone()
    }

    #[test]
    fn phones_become_international() {
        assert_eq!(clean("98765 43210").as_deref(), Some("+919876543210"));
        assert_eq!(clean("+91 98765-43210").as_deref(), Some("+919876543210"));
        for wrong in ["", "12345", "0987654321", "98765abcde", "+1234567890123456"] {
            assert_eq!(clean(wrong), None, "{wrong}");
        }
    }
}
