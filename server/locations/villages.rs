use sqlx::PgPool;

use super::{Place, label};
use crate::error::Result;

const MOST: i64 = 8;
const NEARBY_DEGREES: f64 = 0.12;

#[derive(Clone, sqlx::FromRow)]
pub struct Village {
    pub name: String,
    pub mandal: Option<String>,
    pub district: Option<String>,
    pub state: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(sqlx::FromRow)]
struct Candidate {
    office: i64,
    #[sqlx(flatten)]
    village: Village,
}

impl Village {
    pub fn into_place(self) -> Option<Place> {
        Some(Place {
            place: label([
                Some(self.name),
                self.mandal,
                self.district,
                Some(self.state),
            ])?,
            latitude: self.latitude,
            longitude: self.longitude,
        })
    }
}

pub struct VillageStore {
    db: PgPool,
}

impl VillageStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn named(&self, text: &str) -> Result<Vec<Village>> {
        Ok(sqlx::query_as(
            "SELECT name, mandal, district, state, latitude, longitude FROM villages
             WHERE name % $1 OR name ILIKE $2 OR telugu LIKE $2
                OR ($1 LIKE '% %' AND name % split_part($1, ' ', 1))
             ORDER BY (lower(name) = lower($1) OR coalesce(telugu, '') = $1) DESC,
                (name ILIKE $2 OR coalesce(telugu, '') LIKE $2) DESC,
                similarity(concat_ws(' ', name, mandal, district), $1) + similarity(name, $1)
                    + CASE kind WHEN 'city' THEN 0.2 WHEN 'town' THEN 0.1 ELSE 0 END DESC
             LIMIT $3",
        )
        .bind(text)
        .bind(format!("{}%", text.replace(['%', '_', '\\'], "")))
        .bind(MOST)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn near(&self, latitude: f64, longitude: f64) -> Result<Vec<Village>> {
        Ok(sqlx::query_as(
            "SELECT name, mandal, district, state, latitude, longitude FROM villages
             WHERE latitude BETWEEN $1 - $3 AND $1 + $3
                AND longitude BETWEEN $2 - $3 AND $2 + $3
             ORDER BY (latitude - $1) ^ 2 + ((longitude - $2) * cos(radians($1))) ^ 2
             LIMIT $4",
        )
        .bind(latitude)
        .bind(longitude)
        .bind(NEARBY_DEGREES)
        .bind(MOST)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn like_offices(&self, names: &[String], state: &str) -> Result<Vec<Vec<Village>>> {
        let candidates: Vec<Candidate> = sqlx::query_as(
            "SELECT o.n AS office, v.* FROM unnest($1::text[]) WITH ORDINALITY AS o(name, n)
             CROSS JOIN LATERAL (
                SELECT name, mandal, district, state, latitude, longitude FROM villages
                WHERE state = $2 AND villages.name % o.name
                ORDER BY similarity(villages.name, o.name) DESC LIMIT 40
             ) v",
        )
        .bind(names)
        .bind(state)
        .fetch_all(&self.db)
        .await?;
        let mut groups = vec![vec![]; names.len()];
        for candidate in candidates {
            groups[candidate.office as usize - 1].push(candidate.village);
        }
        Ok(groups)
    }
}
