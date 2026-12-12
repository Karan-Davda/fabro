use fabro_core::models::gate_decision::{GateDecision, NewGateDecision};
use sqlx::PgPool;
use uuid::Uuid;

use crate::Result;

pub struct GateDecisionRepository<'a> {
    pub pool: &'a PgPool,
}

impl GateDecisionRepository<'_> {
    pub async fn insert(&self, new: NewGateDecision) -> Result<GateDecision> {
        Ok(sqlx::query_as!(
            GateDecision,
            r#"INSERT INTO gate_decisions
                 (item_id, gate, decision, karan_note, rejection_reason)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING *"#,
            new.item_id,
            new.gate,
            new.decision,
            new.karan_note,
            new.rejection_reason,
        )
        .fetch_one(self.pool)
        .await?)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<GateDecision>> {
        Ok(sqlx::query_as!(
            GateDecision,
            "SELECT * FROM gate_decisions WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?)
    }
}
