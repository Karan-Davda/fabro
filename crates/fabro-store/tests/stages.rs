use fabro_core::models::{item::NewItem, stage::NewStage};
use fabro_store::{items::ItemRepository, stages::StageRepository};

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_stage(pool: sqlx::PgPool) {
    let item = ItemRepository { pool: &pool }
        .insert(NewItem {
            title: "Stage test item".into(),
            source_type: "build".into(),
            content_type: "post".into(),
            platforms: vec![],
            raw_url: None,
        })
        .await
        .unwrap();

    let repo = StageRepository { pool: &pool };
    let stage = repo
        .insert(NewStage {
            item_id: item.id,
            stage: "research".into(),
            agent: Some("atlas".into()),
            notes: None,
        })
        .await
        .unwrap();

    let fetched = repo.get_by_id(stage.id).await.unwrap();
    assert_eq!(fetched.unwrap().stage, "research");
}
