use chrono::NaiveDate;
use serde_json::Value;
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use super::advisor::CropGuide;
use crate::error::Result;

#[derive(sqlx::FromRow)]
pub struct Field {
    pub place: String,
    pub latitude: f64,
    pub longitude: f64,
    pub soil_type: Option<String>,
    pub water_source: Option<String>,
    pub crop_guide: Option<Json<CropGuide>>,
    pub sown_on: Option<NaiveDate>,
}

pub struct FieldStore {
    db: PgPool,
}

impl FieldStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn field(&self, user_id: Uuid) -> Result<Option<Field>> {
        Ok(sqlx::query_as(
            "SELECT place, latitude, longitude, soil_type, water_source, crop_guide, sown_on
             FROM farms WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn save_ground(
        &self,
        user_id: Uuid,
        soil: Option<&str>,
        water: Option<&str>,
    ) -> Result<()> {
        sqlx::query("UPDATE farms SET soil_type = $1, water_source = $2 WHERE user_id = $3")
            .bind(soil)
            .bind(water)
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn save_crop(
        &self,
        user_id: Uuid,
        crop: Option<(&CropGuide, NaiveDate)>,
    ) -> Result<()> {
        let (guide, sown_on) = crop.unzip();
        sqlx::query("UPDATE farms SET crop_guide = $1, sown_on = $2 WHERE user_id = $3")
            .bind(guide.map(Json))
            .bind(sown_on)
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn move_sowing(&self, user_id: Uuid, sown_on: NaiveDate) -> Result<bool> {
        let changed = sqlx::query(
            "UPDATE farms SET sown_on = $1 WHERE user_id = $2 AND crop_guide IS NOT NULL",
        )
        .bind(sown_on)
        .bind(user_id)
        .execute(&self.db)
        .await?;
        Ok(changed.rows_affected() > 0)
    }

    pub async fn warnings(&self, user_id: Uuid, today: NaiveDate) -> Result<Value> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(jsonb_agg(jsonb_build_object(
                'id', id, 'kind', kind, 'severity', severity, 'title', title, 'body', body,
                'date', for_date, 'createdAt', created_at) ORDER BY for_date), '[]')
             FROM alerts WHERE user_id = $1 AND severity <> 'info' AND for_date >= $2",
        )
        .bind(user_id)
        .bind(today)
        .fetch_one(&self.db)
        .await?)
    }
}
