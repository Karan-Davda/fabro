use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct GateDecision {
    pub id: Uuid,
    pub item_id: Uuid,
    pub gate: String,
    pub decision: String,
    pub karan_note: Option<String>,
    pub rejection_reason: Option<String>,
    pub decided_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewGateDecision {
    pub item_id: Uuid,
    pub gate: String,
    pub decision: String,
    pub karan_note: Option<String>,
    pub rejection_reason: Option<String>,
}
