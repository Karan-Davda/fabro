use fabro_core::models::message::{Message, NewMessage};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct MessageRepository<'a> {
    pub pool: &'a PgPool,
}

impl MessageRepository<'_> {
    pub async fn insert(&self, new: NewMessage) -> Result<Message> {
        Ok(sqlx::query_as!(
            Message,
            r#"INSERT INTO messages
                 (item_id, from_agent, to_agent, message_type, body, parent_id)
               VALUES ($1, $2, $3, $4, $5, $6)
               RETURNING *"#,
            new.item_id,
            new.from_agent,
            new.to_agent,
            new.message_type,
            new.body,
            new.parent_id,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Message>> {
        Ok(
            sqlx::query_as!(Message, "SELECT * FROM messages WHERE id = $1", id)
                .fetch_optional(self.pool)
                .await?,
        )
    }
}
