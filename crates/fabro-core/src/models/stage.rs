use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Stage {
    pub id: Uuid,
    pub item_id: Uuid,
    pub stage: String,
    pub agent: Option<String>,
    pub entered_at: OffsetDateTime,
    pub exited_at: Option<OffsetDateTime>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewStage {
    pub item_id: Uuid,
    pub stage: String,
    pub agent: Option<String>,
    pub notes: Option<String>,
}
