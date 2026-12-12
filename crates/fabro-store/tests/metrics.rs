use fabro_core::models::{item::NewItem, metric::NewMetric};
use fabro_store::{items::ItemRepository, metrics::MetricRepository};
use time::OffsetDateTime;

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_metric(pool: sqlx::PgPool) {
    let item = ItemRepository { pool: &pool }
        .insert(NewItem {
            title: "Metrics test item".into(),
            source_type: "tool_test".into(),
            content_type: "post".into(),
            platforms: vec!["linkedin".into()],
            raw_url: None,
        })
        .await
        .unwrap();

    let repo = MetricRepository { pool: &pool };
    let metric = repo
        .insert(NewMetric {
            item_id: item.id,
            platform: "linkedin".into(),
            captured_at: OffsetDateTime::now_utc(),
            views: 1000,
            likes: 42,
            comments: 7,
            shares: 3,
            follows_gained: 1,
        })
        .await
        .unwrap();

    let fetched = repo.get_by_id(metric.id).await.unwrap();
    assert_eq!(fetched.unwrap().views, 1000);
}
