use fabro_core::models::tool::NewTool;
use fabro_store::tools::ToolRepository;

#[sqlx::test(migrations = "../../migrations")]
async fn insert_and_get_tool(pool: sqlx::PgPool) {
    let repo = ToolRepository { pool: &pool };
    let tool = repo
        .insert(NewTool {
            name: "cognee".into(),
            repo_url: Some("https://github.com/topoteretes/cognee".into()),
            license: Some("Apache-2.0".into()),
            call_method: "http".into(),
            pipeline_stage: None,
            notes: Some("Memory sidecar".into()),
        })
        .await
        .unwrap();

    let fetched = repo.get_by_id(tool.id).await.unwrap();
    assert_eq!(fetched.unwrap().name, "cognee");
}
