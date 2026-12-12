use fabro_core::models::{gate_decision::NewGateDecision, item::NewItem};
use fabro_store::{gate_decisions::GateDecisionRepository, items::ItemRepository};

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_gate_decision(pool: sqlx::PgPool) {
    let item = ItemRepository { pool: &pool }
        .insert(NewItem {
            title: "Gate test item".into(),
            source_type: "inbox_link".into(),
            content_type: "post".into(),
            platforms: vec!["x".into()],
            raw_url: Some("https://example.com".into()),
        })
        .await
        .unwrap();

    let repo = GateDecisionRepository { pool: &pool };
    let decision = repo
        .insert(NewGateDecision {
            item_id: item.id,
            gate: "gate_1".into(),
            decision: "approved".into(),
            karan_note: Some("good angle".into()),
            rejection_reason: None,
        })
        .await
        .unwrap();

    let fetched = repo.get_by_id(decision.id).await.unwrap();
    assert_eq!(fetched.unwrap().decision, "approved");
}
