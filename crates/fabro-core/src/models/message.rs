use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Message {
    pub id: Uuid,
    pub item_id: Option<Uuid>,
    pub from_agent: String,
    pub to_agent: String,
    pub message_type: String,
    pub body: String,
    pub parent_id: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewMessage {
    pub item_id: Option<Uuid>,
    pub from_agent: String,
    pub to_agent: String,
    pub message_type: String,
    pub body: String,
    pub parent_id: Option<Uuid>,
}
