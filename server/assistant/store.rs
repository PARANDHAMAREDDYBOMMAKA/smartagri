use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::Result;

const TITLE_LETTERS: usize = 80;

#[derive(Serialize, sqlx::FromRow)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    pub id: Uuid,
    pub title: String,
    pub open: bool,
    pub updated_at: DateTime<Utc>,
}

pub struct ChatStore {
    db: PgPool,
}

impl ChatStore {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn list(&self, user_id: Uuid) -> Result<Vec<Chat>> {
        Ok(sqlx::query_as(
            "SELECT id, title, open, updated_at FROM chats WHERE user_id = $1
             ORDER BY updated_at DESC LIMIT 100",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn open_chat(&self, user_id: Uuid) -> Result<Option<Uuid>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM chats WHERE user_id = $1 AND open ORDER BY updated_at DESC LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn reopen(&self, user_id: Uuid, chat_id: Uuid) -> Result<bool> {
        let changed =
            sqlx::query("UPDATE chats SET open = (id = $1) WHERE user_id = $2 AND EXISTS (SELECT 1 FROM chats WHERE id = $1 AND user_id = $2)")
                .bind(chat_id)
                .bind(user_id)
                .execute(&self.db)
                .await?;
        Ok(changed.rows_affected() > 0)
    }

    pub async fn turns(&self, chat_id: Option<Uuid>) -> Result<Vec<Turn>> {
        Ok(
            sqlx::query_as(
                "SELECT role, content FROM chat_messages WHERE chat_id = $1 ORDER BY id",
            )
            .bind(chat_id)
            .fetch_all(&self.db)
            .await?,
        )
    }

    pub async fn add(
        &self,
        user_id: Uuid,
        chat_id: Option<Uuid>,
        question: &str,
        answer: &str,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let chat_id: Uuid = match chat_id {
            Some(id) => sqlx::query_scalar(
                "UPDATE chats SET updated_at = now() WHERE id = $1 AND user_id = $2 RETURNING id",
            )
            .bind(id)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?,
            None => {
                let title: String = question.chars().take(TITLE_LETTERS).collect();
                sqlx::query_scalar(
                    "INSERT INTO chats (user_id, title) VALUES ($1, $2) RETURNING id",
                )
                .bind(user_id)
                .bind(title)
                .fetch_one(&mut *tx)
                .await?
            }
        };
        sqlx::query(
            "INSERT INTO chat_messages (chat_id, role, content)
             VALUES ($1, 'user', $2), ($1, 'assistant', $3)",
        )
        .bind(chat_id)
        .bind(question)
        .bind(answer)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn close(&self, user_id: Uuid) -> Result<()> {
        sqlx::query("UPDATE chats SET open = false WHERE user_id = $1 AND open")
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, user_id: Uuid, chat_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM chats WHERE id = $1 AND user_id = $2")
            .bind(chat_id)
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
