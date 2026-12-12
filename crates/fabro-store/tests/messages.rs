use fabro_core::models::message::NewMessage;
use fabro_store::messages::MessageRepository;

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_message(pool: sqlx::PgPool) {
    let repo = MessageRepository { pool: &pool };
    let msg = repo
        .insert(NewMessage {
            item_id: None,
            from_agent: "jarvis".into(),
            to_agent: "atlas".into(),
            message_type: "request".into(),
            body: "Research the latest Rust async runtimes.".into(),
            parent_id: None,
        })
        .await
        .unwrap();

    let fetched = repo.get_by_id(msg.id).await.unwrap();
    assert_eq!(fetched.unwrap().from_agent, "jarvis");
}
