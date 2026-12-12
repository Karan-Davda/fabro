use fabro_core::models::item::{Item, NewItem};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct ItemRepository<'a> {
    pub pool: &'a PgPool,
}

impl ItemRepository<'_> {
    pub async fn insert(&self, new: NewItem) -> Result<Item> {
        Ok(sqlx::query_as!(
            Item,
            r#"INSERT INTO items (title, source_type, content_type, platforms, raw_url)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING *"#,
            new.title,
            new.source_type,
            new.content_type,
            &new.platforms,
            new.raw_url,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Item>> {
        Ok(
            sqlx::query_as!(Item, "SELECT * FROM items WHERE id = $1", id)
                .fetch_optional(self.pool)
                .await?,
        )
    }
}
