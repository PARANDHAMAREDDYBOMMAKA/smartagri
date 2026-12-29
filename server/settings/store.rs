use sqlx::PgPool;
use uuid::Uuid;

use super::{Channels, Farm};
use crate::error::Result;

pub struct SettingsStore {
    db: PgPool,
}

impl SettingsStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn farm(&self, user_id: Uuid) -> Result<Option<(String, f64, f64)>> {
        Ok(
            sqlx::query_as("SELECT place, latitude, longitude FROM farms WHERE user_id = $1")
                .bind(user_id)
                .fetch_optional(&self.db)
                .await?,
        )
    }

    pub async fn save_farm(&self, user_id: Uuid, farm: &Farm) -> Result<()> {
        sqlx::query(
            "WITH outdated AS (
                DELETE FROM alerts a USING farms f
                WHERE a.user_id = $1 AND f.user_id = $1 AND a.for_date >= current_date
                    AND (f.latitude <> $3 OR f.longitude <> $4)
             )
             INSERT INTO farms (user_id, place, latitude, longitude)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id) DO UPDATE
             SET place = $2, latitude = $3, longitude = $4, updated_at = now()",
        )
        .bind(user_id)
        .bind(farm.place.trim())
        .bind(farm.latitude)
        .bind(farm.longitude)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn save_channels(&self, user_id: Uuid, channels: &Channels) -> Result<()> {
        sqlx::query(
            "UPDATE channels SET email_enabled = $1, daily_summary = $2 WHERE user_id = $3",
        )
        .bind(channels.email)
        .bind(channels.daily_summary)
        .bind(user_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn save_whatsapp(&self, user_id: Uuid, contact: Option<(&str, &str)>) -> Result<()> {
        let (phone, key) = contact.unzip();
        sqlx::query(
            "UPDATE channels SET whatsapp_phone = $1, whatsapp_key = $2 WHERE user_id = $3",
        )
        .bind(phone)
        .bind(key)
        .bind(user_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
