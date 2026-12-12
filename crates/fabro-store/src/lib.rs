pub mod gate_decisions;
pub mod items;
pub mod messages;
pub mod metrics;
pub mod stages;
pub mod tools;

use sqlx::PgPool;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
}

pub type Result<T> = std::result::Result<T, StoreError>;

pub async fn connect(url: &str) -> Result<PgPool> {
    Ok(PgPool::connect(url).await?)
}
