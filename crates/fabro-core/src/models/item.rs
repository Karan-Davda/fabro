use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub title: String,
    pub source_type: String,
    pub content_type: String,
    pub platforms: Vec<String>,
    pub current_stage: String,
    pub karan_take: Option<String>,
    pub raw_url: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewItem {
    pub title: String,
    pub source_type: String,
    pub content_type: String,
    pub platforms: Vec<String>,
    pub raw_url: Option<String>,
}
