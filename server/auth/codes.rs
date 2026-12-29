use sqlx::PgPool;
use uuid::Uuid;

use super::crypto;
use crate::error::{Result, bad};

pub const CODE_MINUTES: i32 = 10;
const MAX_ATTEMPTS: i32 = 5;

pub struct NewCode<'a> {
    pub kind: &'a str,
    pub email: &'a str,
    pub name: Option<&'a str>,
    pub password_hash: Option<&'a str>,
}

#[derive(sqlx::FromRow)]
pub struct Redeemed {
    pub email: String,
    pub name: Option<String>,
    pub password_hash: Option<String>,
    code_hash: String,
}

pub struct CodeStore {
    db: PgPool,
}

impl CodeStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(&self, new: NewCode<'_>) -> Result<(Uuid, String)> {
        let id = Uuid::new_v4();
        let code = crypto::new_code();
        sqlx::query(
            "WITH expired AS (DELETE FROM auth_codes WHERE expires_at < now())
             INSERT INTO auth_codes (id, kind, email, name, password_hash, code_hash, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6, now() + make_interval(mins => $7))",
        )
        .bind(id)
        .bind(new.kind)
        .bind(new.email)
        .bind(new.name)
        .bind(new.password_hash)
        .bind(crypto::sha256(&format!("{id}:{code}")))
        .bind(CODE_MINUTES)
        .execute(&self.db)
        .await?;
        Ok((id, code))
    }

    pub async fn redeem(&self, id: Uuid, kind: &str, code: &str) -> Result<Redeemed> {
        let wrong =
            || bad("That code is wrong or has expired. Check your email or ask for a new code.");
        let row: Redeemed = sqlx::query_as(
            "UPDATE auth_codes SET attempts = attempts + 1
             WHERE id = $1 AND kind = $2 AND expires_at > now() AND attempts < $3
             RETURNING email, name, password_hash, code_hash",
        )
        .bind(id)
        .bind(kind)
        .bind(MAX_ATTEMPTS)
        .fetch_optional(&self.db)
        .await?
        .ok_or_else(wrong)?;
        let given = crypto::sha256(&format!("{id}:{}", code.trim()));
        if !crypto::same(&row.code_hash, &given) {
            return Err(wrong());
        }
        let deleted = sqlx::query("DELETE FROM auth_codes WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        if deleted.rows_affected() == 0 {
            return Err(wrong());
        }
        Ok(row)
    }
}
