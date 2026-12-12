use fabro_core::models::stage::{NewStage, Stage};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct StageRepository<'a> {
    pub pool: &'a PgPool,
}

impl StageRepository<'_> {
    pub async fn insert(&self, new: NewStage) -> Result<Stage> {
        Ok(sqlx::query_as!(
            Stage,
            r#"INSERT INTO stages (item_id, stage, agent, notes)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#,
            new.item_id,
            new.stage,
            new.agent,
            new.notes,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Stage>> {
        Ok(
            sqlx::query_as!(Stage, "SELECT * FROM stages WHERE id = $1", id)
                .fetch_optional(self.pool)
                .await?,
        )
    }
}
