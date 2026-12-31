use chrono::NaiveDate;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::rules::Alert;
use crate::error::Result;

#[derive(sqlx::FromRow)]
pub struct Watch {
    pub user_id: Uuid,
    pub place: String,
    pub latitude: f64,
    pub longitude: f64,
    pub daily_summary: bool,
}

#[derive(sqlx::FromRow)]
pub struct Message {
    pub channel: String,
    pub attempts: i32,
    pub name: String,
    pub place: Option<String>,
    pub kind: String,
    pub severity: String,
    pub for_date: NaiveDate,
    pub title: String,
    pub body: String,
    pub email: String,
    pub email_enabled: bool,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_key: Option<String>,
}

#[derive(Clone)]
pub struct AlertStore {
    db: PgPool,
}

impl AlertStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn watches(&self, only: Option<Uuid>) -> Result<Vec<Watch>> {
        Ok(sqlx::query_as(
            "SELECT f.user_id, f.place, f.latitude, f.longitude, c.daily_summary
             FROM farms f JOIN channels c ON c.user_id = f.user_id
             WHERE $1::uuid IS NULL OR f.user_id = $1",
        )
        .bind(only)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn save(&self, user_id: Uuid, alerts: &[Alert]) -> Result<Vec<Uuid>> {
        if alerts.is_empty() {
            return Ok(vec![]);
        }
        Ok(sqlx::query_scalar(
            "WITH a AS (
                INSERT INTO alerts (user_id, kind, for_date, severity, title, body)
                SELECT $1, * FROM UNNEST($2::text[], $3::date[], $4::text[], $5::text[], $6::text[])
                ON CONFLICT (user_id, kind, for_date) DO NOTHING RETURNING id
             )
             INSERT INTO deliveries (alert_id, channel)
             SELECT a.id, ch.name FROM a JOIN channels c ON c.user_id = $1
             CROSS JOIN LATERAL (VALUES
                ('email', c.email_enabled), ('whatsapp', c.whatsapp_phone IS NOT NULL)
             ) AS ch(name, wanted) WHERE ch.wanted
             RETURNING id",
        )
        .bind(user_id)
        .bind(alerts.iter().map(|a| a.kind).collect::<Vec<_>>())
        .bind(alerts.iter().map(|a| a.date).collect::<Vec<_>>())
        .bind(alerts.iter().map(|a| a.severity).collect::<Vec<_>>())
        .bind(alerts.iter().map(|a| a.title.as_str()).collect::<Vec<_>>())
        .bind(alerts.iter().map(|a| a.body.as_str()).collect::<Vec<_>>())
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn recent(&self, user_id: Uuid) -> Result<Value> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(jsonb_agg(jsonb_build_object(
                'id', id, 'kind', kind, 'severity', severity, 'title', title, 'body', body,
                'date', for_date, 'createdAt', created_at) ORDER BY created_at DESC, for_date), '[]')
             FROM (SELECT * FROM alerts WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50) a",
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn claim(&self, delivery_id: Uuid) -> Result<Option<Message>> {
        Ok(sqlx::query_as(
            "WITH d AS (
                UPDATE deliveries
                SET status = 'sending', attempts = attempts + 1, updated_at = now()
                WHERE id = $1 AND (status = 'pending'
                    OR (status = 'sending' AND updated_at < now() - interval '10 minutes'))
                RETURNING alert_id, channel, attempts
             )
             SELECT d.channel, d.attempts, u.name, f.place, a.kind, a.severity,
                    a.for_date, a.title, a.body, u.email, c.email_enabled,
                    c.whatsapp_phone, c.whatsapp_key
             FROM d JOIN alerts a ON a.id = d.alert_id JOIN users u ON u.id = a.user_id
             JOIN channels c ON c.user_id = u.id LEFT JOIN farms f ON f.user_id = u.id",
        )
        .bind(delivery_id)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn set_status(&self, delivery_id: Uuid, status: &str) -> Result<()> {
        sqlx::query("UPDATE deliveries SET status = $1, updated_at = now() WHERE id = $2")
            .bind(status)
            .bind(delivery_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn stuck(&self) -> Result<Vec<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM deliveries WHERE status IN ('pending', 'sending')
             AND updated_at BETWEEN now() - interval '1 day' AND now() - interval '45 minutes'",
        )
        .fetch_all(&self.db)
        .await?)
    }
}
