use fabro_core::models::item::NewItem;
use fabro_store::items::ItemRepository;

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_item(pool: sqlx::PgPool) {
    let repo = ItemRepository { pool: &pool };
    let new = NewItem {
        title: "Test item".into(),
        source_type: "tool_test".into(),
        content_type: "post".into(),
        platforms: vec!["linkedin".into()],
        raw_url: None,
    };
    let item = repo.insert(new).await.unwrap();
    let fetched = repo.get_by_id(item.id).await.unwrap();
    assert_eq!(fetched.unwrap().title, "Test item");
}
