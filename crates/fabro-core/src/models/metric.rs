use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Metric {
    pub id: Uuid,
    pub item_id: Uuid,
    pub platform: String,
    pub captured_at: OffsetDateTime,
    pub views: i64,
    pub likes: i64,
    pub comments: i64,
    pub shares: i64,
    pub follows_gained: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewMetric {
    pub item_id: Uuid,
    pub platform: String,
    pub captured_at: OffsetDateTime,
    pub views: i64,
    pub likes: i64,
    pub comments: i64,
    pub shares: i64,
    pub follows_gained: i32,
}
