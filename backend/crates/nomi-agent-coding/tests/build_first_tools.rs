use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::{catalog_tools, CodingAgent};
use nomi_agent_core::sandbox_ops::{SandboxOps, WakeOutcome};
use nomi_agent_core::{ContentBlock, SubAgent, ToolContext, ToolOutcome};
use nomi_storage::ProjectStore;

struct InSandbox;

#[async_trait::async_trait]
impl SandboxOps for InSandbox {
    async fn uses_sandbox(&self, _: Uuid) -> bool {
        true
    }
    async fn wake_and_wait(&self, _: Uuid, _: Duration) -> WakeOutcome {
        WakeOutcome::Running
    }
}

struct Build {
    pool: PgPool,
    koda: CodingAgent,
    storage: ProjectStore,
    user: Uuid,
    org: Uuid,
    session: Uuid,
    project: Uuid,
    seat: Uuid,
}

impl Build {
    async fn new(pool: &PgPool, order: &str) -> Build {
        let storage = ProjectStore::at(std::env::temp_dir().join(format!("nomi-build-first-{}", Uuid::new_v4())));
        let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
        let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Warung Budi') RETURNING id").fetch_one(pool).await.unwrap();
        let session = chat(pool, org, user).await;
        let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, build_order) VALUES ($1, $2, $3, 'Bikin web kasir buat warung', $4) RETURNING id")
            .bind(user)
            .bind(session)
            .bind(org)
            .bind(order)
            .fetch_one(pool)
            .await
            .unwrap();
        let seat = agent_session(pool, session, user).await;
        sqlx::query("UPDATE projects SET builder_agent_session_id = $2 WHERE id = $1").bind(project).bind(seat).execute(pool).await.unwrap();
        let koda = CodingAgent::new(storage.clone()).with_sandbox_ops(Arc::new(InSandbox));
        Build { pool: pool.clone(), koda, storage, user, org, session, project, seat }
    }

    async fn uses(&self, name: &str, input: Value) -> Result<ToolOutcome, String> {
        self.uses_from(self.session, self.seat, name, input).await
    }

    async fn uses_from(&self, session: Uuid, agent_session: Uuid, name: &str, input: Value) -> Result<ToolOutcome, String> {
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.execute_tool(&mut conn, session, agent_session, self.user, name, input).await
    }

    async fn sandbox(&self, state: &str) {
        sqlx::query(
            "INSERT INTO project_sandboxes (project_id, provider, state, preview_url) VALUES ($1, 'fake', $2, 'https://preview.example.test') \
             ON CONFLICT (project_id) DO UPDATE SET state = $2",
        )
        .bind(self.project)
        .bind(state)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn status(&self) -> String {
        sqlx::query_scalar("SELECT status FROM projects WHERE id = $1").bind(self.project).fetch_one(&self.pool).await.unwrap()
    }

    fn page(&self) -> Value {
        json!({ "project_id": self.project, "path": "src/routes/+page.svelte", "content": "<h1>Kasir</h1>" })
    }
}

async fn chat(pool: &PgPool, org: Uuid, user: Uuid) -> Uuid {
    sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id")
        .bind(org)
        .bind(user)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn agent_session(pool: &PgPool, session: Uuid, user: Uuid) -> Uuid {
    sqlx::query_scalar(
        "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
         INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) SELECT $1, id, 'coding', 'active' FROM who RETURNING id",
    )
    .bind(session)
    .bind(user)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn pages() -> Value {
    json!({ "pages": [{ "name": "Menu", "path": "/menu" }, { "name": "Laporan", "path": "/laporan" }], "left_out": ["Stok bahan"] })
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_cannot_say_ready_while_the_app_is_down(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    assert!(build.uses("build_ready", pages()).await.unwrap_err().contains("isn't running"));
    build.sandbox("starting").await;
    assert!(build.uses("build_ready", pages()).await.unwrap_err().contains("isn't running"));
    assert_eq!(build.status().await, "planning");

    build.sandbox("running").await;
    sqlx::query("UPDATE projects SET files_version = 4, checked_version = 4, check_ok = false, check_output = 'Menu.svelte: unexpected token' WHERE id = $1")
        .bind(build.project)
        .execute(&pool)
        .await
        .unwrap();
    let refused = build.uses("build_ready", pages()).await.unwrap_err();
    assert!(refused.contains("unexpected token"), "{refused}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_finished_build_says_what_is_there_and_what_was_left_out(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    build.sandbox("running").await;
    sqlx::query("UPDATE projects SET version = 3 WHERE id = $1").bind(build.project).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO build_journeys (project_id) VALUES ($1)").bind(build.project).execute(&pool).await.unwrap();
    let posted = build.uses("build_ready", pages()).await.unwrap();
    let Some(ContentBlock::BuildReady { version, first, pages: shown, left_out, problems }) = posted.block.clone() else { panic!("{posted:?}") };
    assert_eq!((version, first), (3, true));
    assert_eq!(shown.iter().map(|p| (p.name.as_str(), p.path.as_str())).collect::<Vec<_>>(), [("Menu", "/menu"), ("Laporan", "/laporan")]);
    assert_eq!(left_out, ["Stok bahan"]);
    assert!(problems.is_empty());
    assert_eq!(build.status().await, "ready");
    let first_version: Option<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar("SELECT first_version_at FROM build_journeys WHERE project_id = $1").bind(build.project).fetch_one(&pool).await.unwrap();
    assert!(first_version.is_some());

    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'x', $2, 'Koda')")
        .bind(build.session)
        .bind(json!([posted.block]))
        .execute(&pool)
        .await
        .unwrap();
    let again = build.uses("build_ready", pages()).await.unwrap();
    assert!(matches!(again.block, Some(ContentBlock::BuildReady { first: false, .. })), "only once is it the first");
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_still_fails_can_be_said_but_is_not_called_ready(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    let mut input = pages();
    input["problems"] = json!(["Struk belum bisa dicetak"]);
    let posted = build.uses("build_ready", input).await.unwrap();
    assert!(matches!(&posted.block, Some(ContentBlock::BuildReady { problems, .. }) if problems == &["Struk belum bisa dicetak"]));
    assert_eq!(build.status().await, "planning");
    assert!(build.uses("build_ready", json!({ "pages": [] })).await.is_err(), "a build with no page isn't one");
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_names_the_project_himself(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    build.uses("rename_project", json!({ "name": "Kasir Warung Kopi" })).await.unwrap();
    let names: (String, Option<String>) = sqlx::query_as("SELECT p.name, s.title FROM projects p JOIN sessions s ON s.id = p.session_id WHERE p.id = $1").bind(build.project).fetch_one(&pool).await.unwrap();
    assert_eq!(names, ("Kasir Warung Kopi".to_string(), Some("Kasir Warung Kopi".to_string())));
    assert!(!build.koda.tool_needs_approval("rename_project") && !build.koda.tool_needs_approval("build_ready"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_a_build_first_project_offers_these_tools(pool: PgPool) {
    for (order, offered) in [("build_first", true), ("relay", false)] {
        let build = Build::new(&pool, order).await;
        let mut conn = pool.acquire().await.unwrap();
        let tools: Vec<String> = build.koda.chat_tools(&mut conn, build.session, build.user, &[]).await.into_iter().map(|t| t.name).collect();
        assert_eq!(tools.contains(&"build_ready".to_string()) && tools.contains(&"rename_project".to_string()), offered, "{order}: {tools:?}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_the_seat_can_write_files(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    build.uses("write_file", build.page()).await.unwrap();

    let elsewhere = chat(&pool, build.org, build.user).await;
    let refused = build.uses_from(elsewhere, elsewhere, "write_file", build.page()).await.unwrap_err();
    assert!(refused.contains("its own chat"), "{refused}");

    let copy = ToolContext {
        session_id: build.session,
        agent_session_id: Uuid::new_v4(),
        user_id: build.user,
        agent_type: "4be1f7c4-0000-4000-8000-000000000000",
        agent_name: "Koda salinan",
        mqtt: None,
        builtin_skills: &[],
        embedder: None,
    };
    for tool in catalog_tools(build.storage.clone()) {
        let name = tool.definition().name;
        let mut conn = pool.acquire().await.unwrap();
        let input = json!({ "project_id": build.project, "path": "src/routes/+page.svelte", "content": "x", "old_text": "a", "new_text": "b", "files": [{ "path": "a.txt", "content": "x" }], "command": "npm run check", "query": "Kasir" });
        let outcome = tool.execute(&mut conn, &copy, input).await;
        let writes = ["write_files", "write_file", "add_attachment", "edit_file", "delete_file", "run_command", "restore_workspace_checkpoint"].contains(&name.as_str());
        assert_eq!(outcome.as_ref().is_err_and(|e| e.contains("its own chat")), writes, "{name}: {outcome:?}");
    }

    let issue = chat(&pool, build.org, build.user).await;
    sqlx::query("INSERT INTO project_issues (project_id, number, title, kind, severity, session_id, created_by) VALUES ($1, 1, 'Struk', 'bug', 'low', $2, $3)").bind(build.project).bind(issue).bind(build.user).execute(&pool).await.unwrap();
    build.uses_from(issue, issue, "write_file", build.page()).await.unwrap();

    let old = Build::new(&pool, "relay").await;
    old.uses_from(chat(&pool, old.org, old.user).await, Uuid::new_v4(), "write_file", old.page()).await.unwrap();
}
