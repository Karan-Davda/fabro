use fabro_core::models::metric::{Metric, NewMetric};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct MetricRepository<'a> {
    pub pool: &'a PgPool,
}

impl MetricRepository<'_> {
    pub async fn insert(&self, new: NewMetric) -> Result<Metric> {
        Ok(sqlx::query_as!(
            Metric,
            r#"INSERT INTO metrics
                 (item_id, platform, captured_at, views, likes,
                  comments, shares, follows_gained)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING *"#,
            new.item_id,
            new.platform,
            new.captured_at,
            new.views,
            new.likes,
            new.comments,
            new.shares,
            new.follows_gained,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Metric>> {
        Ok(
            sqlx::query_as!(Metric, "SELECT * FROM metrics WHERE id = $1", id)
                .fetch_optional(self.pool)
                .await?,
        )
    }
}
