use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Tool {
    pub id: Uuid,
    pub name: String,
    pub repo_url: Option<String>,
    pub commit_hash: Option<String>,
    pub license: Option<String>,
    pub status: String,
    pub pipeline_stage: Option<String>,
    pub call_method: String,
    pub sandbox_config: Option<Value>,
    pub trial_started_at: Option<OffsetDateTime>,
    pub promoted_at: Option<OffsetDateTime>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct NewTool {
    pub name: String,
    pub repo_url: Option<String>,
    pub license: Option<String>,
    pub call_method: String,
    pub pipeline_stage: Option<String>,
    pub notes: Option<String>,
}
