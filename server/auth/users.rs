use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::Result;

pub struct UserStore {
    db: PgPool,
}

impl UserStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn exists(&self, email: &str) -> Result<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE email = $1)")
                .bind(email)
                .fetch_one(&self.db)
                .await?,
        )
    }

    pub async fn create(
        &self,
        name: Option<&str>,
        email: &str,
        password_hash: Option<&str>,
    ) -> Result<Option<Uuid>> {
        Ok(sqlx::query_scalar(
            "WITH u AS (
                INSERT INTO users (name, email, password_hash) VALUES ($1, $2, $3)
                ON CONFLICT (email) DO NOTHING RETURNING id
             ), c AS (INSERT INTO channels (user_id) SELECT id FROM u)
             SELECT id FROM u",
        )
        .bind(name)
        .bind(email)
        .bind(password_hash)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn credentials(&self, email: &str) -> Result<Option<(Uuid, String)>> {
        Ok(
            sqlx::query_as("SELECT id, password_hash FROM users WHERE email = $1")
                .bind(email)
                .fetch_optional(&self.db)
                .await?,
        )
    }

    pub async fn password_hash(&self, id: Uuid) -> Result<String> {
        Ok(
            sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
                .bind(id)
                .fetch_one(&self.db)
                .await?,
        )
    }

    pub async fn reset_password(&self, email: &str, password_hash: &str) -> Result<Option<Uuid>> {
        Ok(sqlx::query_scalar(
            "WITH u AS (
                UPDATE users SET password_hash = $1 WHERE email = $2 RETURNING id
             ), s AS (DELETE FROM sessions WHERE user_id IN (SELECT id FROM u))
             SELECT id FROM u",
        )
        .bind(password_hash)
        .bind(email)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn profile(&self, id: Uuid) -> Result<Value> {
        Ok(sqlx::query_scalar(
            "SELECT jsonb_build_object(
                'name', u.name, 'email', u.email,
                'farm', CASE WHEN f.user_id IS NULL THEN NULL ELSE jsonb_build_object(
                    'place', f.place, 'latitude', f.latitude, 'longitude', f.longitude) END,
                'channels', jsonb_build_object(
                    'email', c.email_enabled, 'dailySummary', c.daily_summary,
                    'whatsappPhone', c.whatsapp_phone))
             FROM users u JOIN channels c ON c.user_id = u.id
             LEFT JOIN farms f ON f.user_id = u.id
             WHERE u.id = $1",
        )
        .bind(id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn delete(&self, id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
