use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::Result;

#[derive(Serialize, sqlx::FromRow)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

pub struct ChatStore {
    db: PgPool,
}

impl ChatStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn turns(&self, user_id: Uuid) -> Result<Vec<Turn>> {
        Ok(
            sqlx::query_as(
                "SELECT role, content FROM chat_messages WHERE user_id = $1 ORDER BY id",
            )
            .bind(user_id)
            .fetch_all(&self.db)
            .await?,
        )
    }

    pub async fn add(&self, user_id: Uuid, question: &str, answer: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_messages (user_id, role, content)
             VALUES ($1, 'user', $2), ($1, 'assistant', $3)",
        )
        .bind(user_id)
        .bind(question)
        .bind(answer)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn clear(&self, user_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM chat_messages WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
