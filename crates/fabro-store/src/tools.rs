use fabro_core::models::tool::{NewTool, Tool};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct ToolRepository<'a> {
    pub pool: &'a PgPool,
}

impl ToolRepository<'_> {
    pub async fn insert(&self, new: NewTool) -> Result<Tool> {
        Ok(sqlx::query_as!(
            Tool,
            r#"INSERT INTO tools
                 (name, repo_url, license, call_method, pipeline_stage, notes)
               VALUES ($1, $2, $3, $4, $5, $6)
               RETURNING *"#,
            new.name,
            new.repo_url,
            new.license,
            new.call_method,
            new.pipeline_stage,
            new.notes,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Tool>> {
        Ok(
            sqlx::query_as!(Tool, "SELECT * FROM tools WHERE id = $1", id)
                .fetch_optional(self.pool)
                .await?,
        )
    }
}
