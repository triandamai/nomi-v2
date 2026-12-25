use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::{guess_content_type, CodingAgent};
use nomi_agent_core::SubAgent;
use nomi_storage::ProjectStore;

/// A fresh, isolated temp directory per test so concurrently-running tests never share files.
fn test_storage() -> ProjectStore {
    let dir = std::env::temp_dir().join(format!("nomi-agent-coding-test-{}", Uuid::new_v4()));
    ProjectStore::at(dir)
}

async fn seed_project(pool: &PgPool) -> (Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    // sessions has no user_id column (migration 0004_sessions.sql: org_id, channel, chat_id) —
    // seed an org first, matching nomi-agent-supervisor's tests/supervisor_agent.rs::seed_session.
    // chat_id is randomized since (channel, chat_id) is unique and this helper may be called more
    // than once per test.
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Todo app') RETURNING id",
    )
    .bind(user_id)
    .bind(session_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (user_id, project_id)
}

#[test]
fn guess_content_type_covers_common_extensions() {
    assert_eq!(guess_content_type("index.html"), "text/html");
    assert_eq!(guess_content_type("styles.css"), "text/css");
    assert_eq!(guess_content_type("app.js"), "application/javascript");
    assert_eq!(guess_content_type("data.json"), "application/json");
    assert_eq!(guess_content_type("README"), "text/plain");
}

fn ctx_for(user_id: Uuid) -> nomi_agent_core::ToolContext<'static> {
    nomi_agent_core::ToolContext {
        session_id: Uuid::new_v4(),
        agent_session_id: Uuid::new_v4(),
        user_id,
        agent_type: "coding",
        agent_name: "Koda",
        mqtt: None,
        builtin_skills: &[],
        embedder: None,
        provider: None,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn write_file_then_read_file_round_trips(pool: PgPool) {
    let (user_id, project_id) = seed_project(&pool).await;
    let agent = CodingAgent::new(test_storage());
    let mut conn = pool.acquire().await.unwrap();

    let write_result = agent
        .execute_tool(
            &mut conn,
            Uuid::new_v4(),
            Uuid::new_v4(),
            user_id,
            "write_file",
            serde_json::json!({"project_id": project_id.to_string(), "path": "index.html", "content": "<h1>hi</h1>"}),
        )
        .await;
    assert!(write_result.is_ok());

    let read_result = agent
        .execute_tool(
            &mut conn,
            Uuid::new_v4(),
            Uuid::new_v4(),
            user_id,
            "read_file",
            serde_json::json!({"project_id": project_id.to_string(), "path": "index.html"}),
        )
        .await
        .unwrap();
    assert_eq!(read_result.display_text, "<h1>hi</h1>");
}

#[sqlx::test(migrations = "../../migrations")]
async fn write_file_for_a_project_you_do_not_own_is_rejected(pool: PgPool) {
    let (_owner_id, project_id) = seed_project(&pool).await;
    let other_user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let agent = CodingAgent::new(test_storage());
    let mut conn = pool.acquire().await.unwrap();

    let result = agent
        .execute_tool(
            &mut conn,
            Uuid::new_v4(),
            Uuid::new_v4(),
            other_user_id,
            "write_file",
            serde_json::json!({"project_id": project_id.to_string(), "path": "index.html", "content": "<h1>hi</h1>"}),
        )
        .await;
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "project not found");
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_files_on_an_empty_project_says_so(pool: PgPool) {
    let (user_id, project_id) = seed_project(&pool).await;
    let agent = CodingAgent::new(test_storage());
    let mut conn = pool.acquire().await.unwrap();

    let result = agent
        .execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), user_id, "list_files", serde_json::json!({"project_id": project_id.to_string()}))
        .await
        .unwrap();
    assert_eq!(result.display_text, "Stack: sveltekit\nno files yet");
}

#[sqlx::test(migrations = "../../migrations")]
async fn unknown_tool_name_returns_an_error(pool: PgPool) {
    let (user_id, project_id) = seed_project(&pool).await;
    let agent = CodingAgent::new(test_storage());
    let mut conn = pool.acquire().await.unwrap();
    let result = agent
        .execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), user_id, "run_shell", serde_json::json!({"project_id": project_id.to_string()}))
        .await;
    assert!(result.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn webcontainer_interactor_and_coding_agent_cover_full_workspace_lifecycle(pool: PgPool) {
    use nomi_agent_coding::{
        WebContainerInteractor, ENSURE_DEV_MODE_TOOL_NAME, GET_PREVIEW_URL_TOOL_NAME,
    };
    use nomi_agent_core::code_interactor::{
        AgentCodeInteractor, AttachmentAddRequest, CodeContext, CodeEnvironmentKind, CommandRequest,
        CommandStatus, DevModeState, FileEditRequest, FileWriteSpec, ReadFileResult,
        SearchFilesRequest,
    };
    use std::time::Duration;

    let (user_id, project_id) = seed_project(&pool).await;
    let storage = test_storage();
    let interactor = WebContainerInteractor::new(pool.clone(), storage.clone());
    let ctx = CodeContext::new(project_id, user_id);

    assert_eq!(interactor.environment_kind(project_id).await, CodeEnvironmentKind::WebContainer);
    assert!(!interactor.capabilities(project_id).await.headless);

    // File lifecycle through WebContainerInteractor -> ProjectWorkspaceStore.
    interactor.write_file(ctx, "src/index.ts", "export const v = 1;\n").await.unwrap();
    interactor
        .write_files(
            ctx,
            vec![
                FileWriteSpec { path: "src/a.ts".into(), content: "export const a = 'hello';\n".into() },
                FileWriteSpec { path: "src/b.ts".into(), content: "export const b = 'world';\n".into() },
            ],
        )
        .await
        .unwrap();
    interactor
        .edit_file(
            ctx,
            FileEditRequest {
                path: "src/index.ts".into(),
                old_string: "v = 1".into(),
                new_string: "v = 2".into(),
                replace_all: false,
            },
        )
        .await
        .unwrap();

    let listing = interactor.list_files(ctx).await.unwrap();
    assert_eq!(listing.files.len(), 3);

    let read = interactor.read_file(ctx, "src/index.ts").await.unwrap();
    assert_eq!(read.format_for_agent("src/index.ts"), "export const v = 2;\n");

    let matches = interactor
        .search_files(ctx, SearchFilesRequest { query: "hello".into(), path_prefix: Some("src".into()) })
        .await
        .unwrap();
    assert_eq!(matches.matches.len(), 1);
    assert_eq!(matches.matches[0].path, "src/a.ts");

    // Missing attachment returns an error cleanly via add_attachment path.
    assert!(interactor
        .add_attachment(ctx, AttachmentAddRequest { attachment_id: Uuid::new_v4(), path: "static/a.txt".into() })
        .await
        .is_err());

    let deleted = interactor.delete_file(ctx, "src/b.ts").await.unwrap();
    assert!(deleted.existed);
    assert_eq!(interactor.read_file(ctx, "src/b.ts").await.unwrap(), ReadFileResult::NotFound);

    // Offline dev mode, preview URL, and command handling.
    let dev_offline = interactor.ensure_dev_mode(ctx, Duration::from_secs(5)).await.unwrap();
    assert_eq!(dev_offline.state, DevModeState::NotOpen);
    let preview_offline = interactor.get_preview_url(ctx).await.unwrap();
    assert!(!preview_offline.ready && preview_offline.hosted_in_browser);
    let cmd_offline = interactor
        .run_command(ctx, CommandRequest { command: "npm run check".into(), timeout: Duration::from_secs(10) })
        .await
        .unwrap();
    assert_eq!(cmd_offline, CommandStatus::NotOpen);

    // Online browser runner: dev mode & preview report running; run_command queues and completes.
    sqlx::query("UPDATE projects SET runner_seen_at = now() WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let dev_online = interactor.ensure_dev_mode(ctx, Duration::from_secs(5)).await.unwrap();
    assert_eq!(dev_online.state, DevModeState::Running);
    let preview_online = interactor.get_preview_url(ctx).await.unwrap();
    assert!(preview_online.ready);

    let finish_pool = pool.clone();
    let runner = tokio::spawn(async move {
        loop {
            let done: Option<Uuid> = sqlx::query_scalar(
                "UPDATE project_runs SET status = 'done', exit_code = 0, output = 'checked' \
                 WHERE project_id = $1 AND status = 'pending' RETURNING id",
            )
            .bind(project_id)
            .fetch_optional(&finish_pool)
            .await
            .unwrap();
            if done.is_some() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    let cmd_online = interactor
        .run_command(ctx, CommandRequest { command: "npm run check".into(), timeout: Duration::from_secs(10) })
        .await
        .unwrap();
    runner.await.unwrap();
    assert_eq!(cmd_online.format_for_agent("npm run check"), "$ npm run check\nexit code 0\nchecked");

    // CodingAgent wired with WebContainerInteractor routes tools through AgentCodeInteractor.
    let agent = CodingAgent::new(storage.clone()).with_code_interactor(WebContainerInteractor::shared(pool.clone(), storage.clone()));
    let mut db = nomi_agent_core::Db::new(&pool);
    let dev_out = agent
        .execute_long_tool(&mut db, &ctx_for(user_id), ENSURE_DEV_MODE_TOOL_NAME, &serde_json::json!({"project_id": project_id.to_string()}))
        .await
        .expect("the workspace runs it")
        .unwrap();
    assert!(dev_out.display_text.contains("running"));
    let preview_out = agent
        .execute_long_tool(&mut db, &ctx_for(user_id), GET_PREVIEW_URL_TOOL_NAME, &serde_json::json!({"project_id": project_id.to_string()}))
        .await
        .expect("the workspace runs it")
        .unwrap();
    assert!(preview_out.display_text.contains("Ready: yes"));

    // Fallback CodingAgent (without code_interactor) also supports ensure_dev_mode and get_preview_url.
    drop(db);
    let mut conn = pool.acquire().await.unwrap();
    let fallback = CodingAgent::new(storage);
    let fb_dev = fallback
        .execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), user_id, ENSURE_DEV_MODE_TOOL_NAME, serde_json::json!({"project_id": project_id.to_string()}))
        .await
        .unwrap();
    assert!(fb_dev.display_text.contains("running"));
    let fb_prev = fallback
        .execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), user_id, GET_PREVIEW_URL_TOOL_NAME, serde_json::json!({"project_id": project_id.to_string()}))
        .await
        .unwrap();
    assert!(fb_prev.display_text.contains("Ready: yes"));

    // Also test catalog `execute` fallback for both new tools.
    let cat_dev = nomi_agent_coding::execute(&mut conn, &test_storage(), user_id, ENSURE_DEV_MODE_TOOL_NAME, serde_json::json!({"project_id": project_id.to_string()})).await.unwrap();
    assert!(cat_dev.display_text.contains("running"));
    let cat_prev = nomi_agent_coding::execute(&mut conn, &test_storage(), user_id, GET_PREVIEW_URL_TOOL_NAME, serde_json::json!({"project_id": project_id.to_string()})).await.unwrap();
    assert!(cat_prev.display_text.contains("Ready: yes"));
}
