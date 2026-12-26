mod picture_maker;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::{catalog_tools, CodingAgent};
use nomi_agent_core::app_check::{AppCheck, LayoutFault, PageCheck, PageProblem, Viewport};
use nomi_agent_core::code_interactor::{CodeEnvironmentKind, InMemoryCodeInteractor};
use nomi_agent_core::design_library::{DesignLibrary, DesignNote};
use nomi_agent_core::sandbox_ops::{SandboxOps, WakeOutcome};
use nomi_agent_core::{ContentBlock, Db, SubAgent, ToolContext, ToolMedia, ToolOutcome};
use nomi_llm::{ContentBlock as Said, LlmProvider, LlmResponse, StopReason};
use nomi_storage::ProjectStore;
use nomi_test_support::FakeLlmProvider;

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
        if let Some(done) = self.runs(&mut Db::new(&self.pool), session, agent_session, None, name, &input).await {
            return done;
        }
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.execute_tool(&mut conn, session, agent_session, self.user, name, input).await
    }

    async fn runs(&self, db: &mut Db, session: Uuid, seat: Uuid, provider: Option<&dyn LlmProvider>, name: &str, input: &Value) -> Option<Result<ToolOutcome, String>> {
        let ctx = ToolContext { provider, ..ToolContext::new(session, seat, self.user, "coding", "Koda") };
        self.koda.execute_long_tool(db, &ctx, name, input).await
    }

    async fn opening(pool: &PgPool, checks: impl IntoIterator<Item = AppCheck>) -> (Build, Arc<InMemoryCodeInteractor>) {
        let app = Arc::new(InMemoryCodeInteractor::new(CodeEnvironmentKind::BoatSandbox));
        app.set_app_checks(checks);
        let mut build = Build::new(pool, "build_first").await;
        build.koda = CodingAgent::new(build.storage.clone()).with_code_interactor(app.clone());
        build.sandbox("running").await;
        (build, app)
    }

    async fn asks(&self, text: &str) -> Uuid {
        let sender: Uuid = sqlx::query_scalar("SELECT sender_channel_identity_id FROM agent_sessions WHERE id = $1").bind(self.seat).fetch_one(&self.pool).await.unwrap();
        sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, $3)").bind(self.session).bind(sender).bind(text).execute(&self.pool).await.unwrap();
        sqlx::query_scalar("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status) VALUES ($1, $2, $3, 'completed') RETURNING id")
            .bind(self.session)
            .bind(sender)
            .bind(text)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn says_ready(&self, turn: Uuid, iris: &FakeLlmProvider) -> Result<ToolOutcome, String> {
        self.runs(&mut Db::for_turn(&self.pool, turn), self.session, self.seat, Some(iris), "build_ready", &pages()).await.unwrap()
    }

    async fn writes(&self, files: &[(&str, &str)]) {
        let files: Vec<Value> = files.iter().map(|(path, content)| json!({ "path": path, "content": content })).collect();
        let mut conn = self.pool.acquire().await.unwrap();
        nomi_agent_coding::write_files(&mut conn, &self.storage, self.user, json!({ "project_id": self.project, "files": files })).await.unwrap();
    }

    async fn shows(&self, posted: &ToolOutcome) {
        sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'x', $2, 'Koda')")
            .bind(self.session)
            .bind(json!([posted.block]))
            .execute(&self.pool)
            .await
            .unwrap();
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

fn app(menu: Vec<PageProblem>) -> AppCheck {
    let page = |path: &str, text: &str, problems| PageCheck { path: path.into(), title: "Kasir".into(), text: text.into(), picture: Some(b"png".to_vec()), picture_on_computer: Some(b"wide".to_vec()), problems, ..PageCheck::default() };
    AppCheck { pages: vec![page("/menu", "Es kopi susu Rp 18.000", menu), page("/laporan", "Penjualan hari ini Rp 1.250.000", vec![])], ..AppCheck::default() }
}

fn till_without_pictures() -> AppCheck {
    let mut till = app(vec![]);
    till.pages[0].products_without_picture = vec!["Es kopi susu".into(), "Roti bakar".into()];
    till
}

fn broken() -> AppCheck {
    app(vec![PageProblem::ScriptError { error: "total is not defined".into() }])
}

fn says(text: &str) -> FakeLlmProvider {
    FakeLlmProvider::success(LlmResponse { content: vec![Said::Text { text: text.into() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 })
}

fn problems_of(posted: &ToolOutcome) -> Vec<String> {
    match &posted.block {
        Some(ContentBlock::BuildReady { problems, .. }) => problems.clone(),
        other => panic!("{other:?}"),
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

    build.shows(&posted).await;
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
async fn the_app_is_not_ready_while_it_opens_on_the_empty_starter_page(pool: PgPool) {
    let (build, _) = Build::opening(&pool, [AppCheck::default(), AppCheck::default(), AppCheck::default()]).await;
    let mut conn = pool.acquire().await.unwrap();
    assert!(nomi_agent_coding::scaffolds::ensure_seeded(&mut conn, &build.storage, build.project).await.unwrap());
    sqlx::query("UPDATE projects SET name = 'Kasir Warung' WHERE id = $1").bind(build.project).execute(&pool).await.unwrap();
    build.writes(&[("src/routes/kasir/+page.svelte", "<h1>Kasir</h1>")]).await;

    let refused = build.uses("build_ready", pages()).await.unwrap_err();
    assert!(refused.contains("still the empty starter page"), "{refused}");

    build.writes(&[("src/routes/+page.server.ts", "import { redirect } from '@sveltejs/kit';\nexport const load = () => redirect(307, '/kasir');")]).await;
    assert!(build.uses("build_ready", pages()).await.is_ok(), "a front page that sends them on is fine");

    sqlx::query("DELETE FROM project_files WHERE project_id = $1 AND path = 'src/routes/+page.server.ts'").bind(build.project).execute(&pool).await.unwrap();
    assert!(build.uses("build_ready", pages()).await.is_err());
    build.writes(&[("src/routes/+page.svelte", "<h1>Kasir Warung</h1>")]).await;
    assert!(build.uses("build_ready", pages()).await.is_ok());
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
        provider: None,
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

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_with_a_script_error_is_not_ready(pool: PgPool) {
    let (build, app_opened) = Build::opening(&pool, [broken(), app(vec![])]).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("OK");
    let refused = build.says_ready(turn, &iris).await.unwrap_err();
    assert!(refused.contains("/menu has a script error: total is not defined"), "{refused}");
    assert_eq!(build.status().await, "planning");
    assert!(iris.received_requests.lock().unwrap().is_empty(), "nobody looks at an app that is broken");

    let posted = build.says_ready(turn, &iris).await.unwrap();
    assert!(problems_of(&posted).is_empty());
    assert_eq!((build.status().await.as_str(), app_opened.app_checks_left()), ("ready", 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn after_three_rounds_the_open_problems_are_named(pool: PgPool) {
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(broken(), 5)).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("OK");
    for _ in 0..3 {
        assert!(build.says_ready(turn, &iris).await.is_err());
    }
    let posted = build.says_ready(turn, &iris).await.unwrap();
    assert_eq!(problems_of(&posted), ["Ada yang rusak di Menu"]);
    assert_eq!(build.status().await, "planning");
    let kept: Vec<(Vec<String>, bool)> = sqlx::query_as("SELECT problems, sent_back FROM app_checks WHERE project_id = $1 ORDER BY created_at").bind(build.project).fetch_all(&pool).await.unwrap();
    assert_eq!(kept.iter().map(|(problems, back)| (problems.len(), *back)).collect::<Vec<_>>(), [(1, true), (1, true), (1, true), (1, false)]);

    let next = build.asks("Benerin menunya").await;
    assert!(build.says_ready(next, &iris).await.is_err(), "a new message starts over");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_layout_mistake_goes_back_once_and_never_to_the_person(pool: PgPool) {
    let untidy = || app(vec![PageProblem::Layout { fault: LayoutFault::TouchesTheEdge, on: Viewport::Desktop, what: vec!["div class=\"order\" \"Pesanan\"".into()] }]);
    let (build, _) = Build::opening(&pool, [untidy(), untidy()]).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("OK");
    let refused = build.says_ready(turn, &iris).await.unwrap_err();
    assert!(refused.contains("on a computer: something touches the edge of its box") && refused.contains("class=\"order\""), "{refused}");
    assert!(iris.received_requests.lock().unwrap().is_empty());

    let posted = build.says_ready(turn, &iris).await.unwrap();
    assert!(problems_of(&posted).is_empty(), "the app works, so the person isn't told it is broken");
    assert_eq!(build.status().await, "ready");
    assert_eq!(iris.received_requests.lock().unwrap().len(), 1, "a layout mistake doesn't take Iris's look away");
    let kept: Vec<(i32, bool)> = sqlx::query_as("SELECT cardinality(problems), sent_back FROM app_checks WHERE project_id = $1 AND looked_by = 'browser' ORDER BY created_at").bind(build.project).fetch_all(&pool).await.unwrap();
    assert_eq!(kept, [(1, true), (1, false)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_only_shows_in_a_used_app_is_checked_from_its_code(pool: PgPool) {
    let chart = "{#if hours.length}\n\t<div class=\"flex h-44 min-w-[30rem] items-end\">\n\t\t{#each hours as hour}<i></i>{/each}\n\t</div>\n{/if}\n";
    let (build, _) = Build::opening(&pool, [app(vec![])]).await;
    build.writes(&[("src/routes/laporan/+page.svelte", chart), ("src/lib/components/ui/sheet/sheet-content.svelte", chart)]).await;
    let turn = build.asks("Bikin kasir buat warung").await;

    let sent_back = build.says_ready(turn, &says("OK")).await.unwrap_err();
    assert!(sent_back.contains("src/routes/laporan/+page.svelte line 2") && sent_back.contains("min-w-[30rem]") && sent_back.contains("480px"), "{sent_back}");
    assert!(!sent_back.contains("sheet-content"), "the starter's own parts are left alone: {sent_back}");
    build.says_ready(turn, &says("OK")).await.expect("said once, like every layout mistake");
}

#[sqlx::test(migrations = "../../migrations")]
async fn nomis_badge_stays_in_the_page_koda_rewrites(pool: PgPool) {
    let badge = "<!-- nomi:badge:start -->\n<a href=\"https://nomi.build\">Built with Nomi</a>\n<!-- nomi:badge:end -->";
    let build = Build::new(&pool, "build_first").await;
    let html = |inside: &str| format!("<html><body>\n<div>%sveltekit.body%</div>\n{inside}</body></html>");
    let saved = || async { String::from_utf8(build.storage.get_bytes(&nomi_agent_coding::project_file_key(build.project, "src/app.html")).await.unwrap().unwrap()).unwrap() };
    let change = |content: String| json!({ "project_id": build.project, "path": "src/app.html", "content": content });

    build.writes(&[("src/app.html", &html(""))]).await;
    assert_eq!(saved().await, html(""), "nothing is added to a page that had none");
    build.writes(&[("src/app.html", &html(&format!("{badge}\n")))]).await;

    build.writes(&[("src/app.html", &html(""))]).await;
    assert_eq!(saved().await, html(&format!("{badge}\n")), "written with others");
    build.uses("write_file", change(html("<p>Warung</p>\n"))).await.unwrap();
    assert_eq!(saved().await, html(&format!("<p>Warung</p>\n{badge}\n")), "written alone");
    build.uses("edit_file", json!({ "project_id": build.project, "path": "src/app.html", "old_string": format!("{badge}\n"), "new_string": "" })).await.unwrap();
    assert_eq!(saved().await, html(&format!("<p>Warung</p>\n{badge}\n")), "edited out");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_line_that_loads_the_design_stays_in_the_file_koda_rewrites(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    let layout = "src/routes/+layout.svelte";
    let page = |script: &str| format!("<script lang=\"ts\">\n{script}\tlet {{ children }} = $props();\n</script>\n\n{{@render children()}}\n");
    let with_design = page("\timport './layout.css';\n");
    let saved = |path: &'static str| {
        let build = &build;
        async move { String::from_utf8(build.storage.get_bytes(&nomi_agent_coding::project_file_key(build.project, path)).await.unwrap().unwrap()).unwrap() }
    };
    let change = |path: &str, content: &str| json!({ "project_id": build.project, "path": path, "content": content });

    build.writes(&[("src/routes/layout.css", "@import 'tailwindcss';"), (layout, &with_design)]).await;
    build.writes(&[(layout, &page(""))]).await;
    assert_eq!(saved(layout).await, with_design, "written with others");
    build.uses("write_file", change(layout, "<slot />\n")).await.unwrap();
    assert_eq!(saved(layout).await, "<script>\n\timport './layout.css';\n</script>\n\n<slot />\n", "written alone, without a script");
    build.uses("edit_file", json!({ "project_id": build.project, "path": layout, "old_string": "\timport './layout.css';\n", "new_string": "" })).await.unwrap();
    assert!(saved(layout).await.contains("import './layout.css';"), "edited out");

    build.uses("write_file", change(layout, &page("\timport '../layout.css';\n"))).await.unwrap();
    assert_eq!(saved(layout).await, with_design, "a line that points at nothing is put right");

    build.writes(&[("src/app.css", "body {}")]).await;
    let another = page("\timport '../app.css';\n");
    build.uses("write_file", change(layout, &another)).await.unwrap();
    assert_eq!(saved(layout).await, another, "another CSS file is Koda's own choice");
    build.uses("delete_file", json!({ "project_id": build.project, "path": "src/app.css" })).await.unwrap();
    build.uses("write_file", change(layout, &page(""))).await.unwrap();
    assert_eq!(saved(layout).await, page(""), "a file that is gone is not loaded again");

    build.writes(&[("src/index.css", "body {}"), ("src/main.tsx", "import './index.css'\nstart()\n")]).await;
    build.uses("write_file", change("src/main.tsx", "start('kasir')\n")).await.unwrap();
    assert_eq!(saved("src/main.tsx").await, "import './index.css'\nstart('kasir')\n", "in React too");
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_looks_again_at_what_koda_made_of_a_first_version_and_then_lets_it_go(pool: PgPool) {
    let mut in_use = app(vec![]);
    in_use.pages[0].picture_in_use = Some(b"a full cart".to_vec());
    let (build, _) = Build::opening(&pool, [in_use, app(vec![]), app(vec![])]).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("+ Menu, HP: harga sama besar dengan nama, jadikan 20 px tebal\n+ Laporan: angka hari ini paling besar\n+ Menu: tiga\n+ Menu: empat");
    let refused = build.says_ready(turn, &iris).await.unwrap_err();
    assert!(refused.contains("lift the look") && refused.contains("jadikan 20 px tebal") && refused.contains("Menu: tiga") && !refused.contains("Menu: empat"), "{refused}");
    assert!(!refused.contains("saw this"), "nothing is wrong, so nothing is called wrong: {refused}");
    assert_eq!(build.status().await, "planning");

    let later = says("+ Laporan: beri warna");
    assert!(build.says_ready(turn, &later).await.unwrap_err().contains("beri warna"));
    let shown = format!("{:?}", later.received_requests.lock().unwrap()[0].messages);
    assert!(shown.contains("You looked before and said") && shown.contains("jadikan 20 px tebal"), "{shown}");

    let posted = build.says_ready(turn, &later).await.unwrap();
    assert!(problems_of(&posted).is_empty());
    assert_eq!(later.received_requests.lock().unwrap().len(), 1, "she looks twice at most");
    let asked = iris.received_requests.lock().unwrap();
    assert!(!format!("{:?}", asked[0].messages).contains("You looked before"));
    let pictures: Vec<&str> = asked[0].messages[0].content.iter().filter_map(|block| if let Said::Media { name, .. } = block { Some(name.as_str()) } else { None }).collect();
    assert_eq!(pictures, ["/menu on a phone", "/menu on a computer", "/menu with something chosen on a phone", "/laporan on a phone", "/laporan on a computer"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_looks_once_when_nothing_is_left_to_say_or_it_is_a_later_version(pool: PgPool) {
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(app(vec![]), 4)).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("OK");
    let first = build.says_ready(turn, &iris).await.unwrap();
    build.shows(&first).await;
    assert_eq!(iris.received_requests.lock().unwrap().len(), 1);

    build.writes(&[("src/routes/login/+page.svelte", "<h1>Masuk</h1>")]).await;
    let later = says("+ Masuk: judul lebih besar");
    let turn = build.asks("Tambah halaman masuk").await;
    assert!(build.says_ready(turn, &later).await.is_err());
    assert!(build.says_ready(turn, &later).await.is_ok(), "one round is enough for a change");
}

#[sqlx::test(migrations = "../../migrations")]
async fn products_left_without_a_picture_next_to_others_are_sent_back_even_when_none_are_left(pool: PgPool) {
    let mut till = till_without_pictures();
    till.pages[0].products_with_picture = 8;
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(till, 2)).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let refused = build.says_ready(turn, &says("OK")).await.unwrap_err();
    assert!(refused.contains("/menu: 8 products show a picture and these don't: Es kopi susu, Roti bakar") && refused.contains("out of the example list"), "{refused}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_mistake_in_the_menu_of_every_page_is_said_once(pool: PgPool) {
    let bare = PageProblem::Layout { fault: LayoutFault::WithoutWords, on: Viewport::Phone, what: vec!["nav \"Menu\"".into()] };
    let mut every_page = app(vec![bare.clone()]);
    every_page.pages[1].problems = vec![bare];
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(every_page, 2)).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let refused = build.says_ready(turn, &says("OK")).await.unwrap_err();
    assert_eq!(refused.matches("icons without words").count(), 1, "{refused}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_till_without_pictures_is_sent_back_once_and_only_when_they_can_be_made(pool: PgPool) {
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(till_without_pictures(), 6)).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    assert!(build.says_ready(turn, &says("OK")).await.is_ok(), "nobody can make them here");

    picture_maker::is_set_up(&pool).await;
    let turn = build.asks("Bikin lagi").await;
    let refused = build.says_ready(turn, &says("OK")).await.unwrap_err();
    assert!(refused.contains("/menu") && refused.contains("make_pictures") && refused.contains("Es kopi susu, Roti bakar"), "{refused}");
    assert!(build.says_ready(turn, &says("OK")).await.is_ok(), "said once");

    sqlx::query("INSERT INTO app_pictures (batch_id, project_id, user_id, paid_by, path, prompt, alt, shape, state) VALUES (gen_random_uuid(), $1, $2, $2, 'static/images/kopi.jpg', 'x', 'x', '1:1', 'made')")
        .bind(build.project)
        .bind(build.user)
        .execute(&pool)
        .await
        .unwrap();
    assert!(build.says_ready(build.asks("Sekali lagi").await, &says("OK")).await.is_ok(), "he already asked for some");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_mistake_in_the_code_goes_back_once_and_never_to_the_person(pool: PgPool) {
    let wrong = |line: &str| AppCheck { code_mistakes: vec![format!("src/routes/+page.svelte line {line}: You are referencing `globalThis.onsubmit`")], ..app(vec![]) };
    let (build, _) = Build::opening(&pool, [wrong("47"), wrong("49")]).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let refused = build.says_ready(turn, &says("OK")).await.unwrap_err();
    assert!(refused.contains("In the code, src/routes/+page.svelte line 47: You are referencing `globalThis.onsubmit`"), "{refused}");
    let posted = build.says_ready(turn, &says("OK")).await.unwrap();
    assert!(problems_of(&posted).is_empty(), "the pages work, so the person isn't told anything is broken");
}

struct OnePicture;

#[async_trait]
impl DesignLibrary for OnePicture {
    async fn designs(&self) -> Arc<Vec<DesignNote>> {
        Arc::default()
    }
    async fn picture(&self, design_id: &str, name: String) -> Option<ToolMedia> {
        Some(ToolMedia { media_type: "image/jpeg".into(), data: format!("picture of {design_id}"), name })
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_puts_the_app_next_to_the_design_koda_learned_from(pool: PgPool) {
    let (mut build, app_seen) = Build::opening(&pool, [app(vec![])]).await;
    build.koda = CodingAgent::new(build.storage.clone()).with_code_interactor(app_seen).with_design_library(Arc::new(OnePicture));
    sqlx::query("INSERT INTO project_designs (project_id, place, design_id, lesson) VALUES ($1, 0, 'red', 'Look: red'), ($1, 1, 'blue', 'Look: one big field of blue')").bind(build.project).execute(&pool).await.unwrap();
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("OK");
    let mut ready = pages();
    ready["learned_from"] = json!("B");
    build.runs(&mut Db::for_turn(&pool, turn), build.session, build.seat, Some(&iris), "build_ready", &ready).await.unwrap().unwrap();
    let asked = iris.received_requests.lock().unwrap();
    let shown = &asked[0].messages[0].content;
    assert!(matches!(shown.last(), Some(Said::Media { data, .. }) if data == "picture of blue"), "{shown:?}");
    assert!(matches!(&shown[0], Said::Text { text } if text.contains("one big field of blue") && !text.contains("Look: red")), "{shown:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_looks_at_the_look_even_after_every_round_of_repairs(pool: PgPool) {
    let (build, _) = Build::opening(&pool, [broken(), broken(), broken(), app(vec![]), broken()]).await;
    let turn = build.asks("Bikin web kasir buat warung kopi").await;
    let iris = says("- Menu: harga kosong\n+ Menu: judul lebih besar");
    for _ in 0..3 {
        assert!(build.says_ready(turn, &iris).await.unwrap_err().contains("script error"));
    }
    let refused = build.says_ready(turn, &iris).await.unwrap_err();
    assert!(refused.contains("harga kosong") && refused.contains("judul lebih besar") && refused.contains("lift the look"), "{refused}");
    let posted = build.says_ready(turn, &iris).await.unwrap();
    assert_eq!(problems_of(&posted), ["Ada yang rusak di Menu"], "the repairs had their rounds");
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_changes_nothing(pool: PgPool) {
    let (build, _) = Build::opening(&pool, [app(vec![])]).await;
    build.writes(&[("src/routes/+page.svelte", "<h1>Kasir</h1>")]).await;
    let before: (i64, i64) = sqlx::query_as("SELECT version, files_version FROM projects WHERE id = $1").bind(build.project).fetch_one(&pool).await.unwrap();
    let turn = build.asks("Bikin web kasir buat warung kopi, ada halaman stok").await;
    let iris = says("- Stok: halaman stok belum ada di mana pun\n\nSemoga membantu");
    let refused = build.says_ready(turn, &iris).await.unwrap_err();
    assert!(refused.contains("halaman stok belum ada") && !refused.contains("Semoga"), "{refused}");
    let asked = iris.received_requests.lock().unwrap();
    assert!(asked[0].tools.is_empty());
    let shown = format!("{:?}", asked[0].messages);
    for part in ["ada halaman stok", "/menu", "Es kopi susu Rp 18.000", "Stok bahan"] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert!(asked[0].messages[0].content.iter().any(|block| matches!(block, Said::Media { .. })));
    let after: (i64, i64) = sqlx::query_as("SELECT version, files_version FROM projects WHERE id = $1").bind(build.project).fetch_one(&pool).await.unwrap();
    assert_eq!(before, after);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_small_change_calls_no_other_agent(pool: PgPool) {
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(app(vec![]), 4)).await;
    build.writes(&[("src/routes/+page.svelte", "<h1>Kasir</h1>")]).await;
    let first = build.says_ready(build.asks("Bikin web kasir").await, &says("OK")).await.unwrap();
    build.shows(&first).await;

    build.writes(&[("src/routes/bantuan/+page.svelte", "<h1>Bantuan</h1>")]).await;
    let small = says("OK");
    build.says_ready(build.asks("Tambah halaman bantuan").await, &small).await.unwrap();
    assert!(small.received_requests.lock().unwrap().is_empty());

    build.writes(&[("src/routes/login/+page.svelte", "<h1>Masuk</h1>")]).await;
    let large = says("OK");
    build.says_ready(build.asks("Tambah halaman masuk").await, &large).await.unwrap();
    assert_eq!(large.received_requests.lock().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn iris_stays_out_when_she_is_switched_off_or_out_of_reach(pool: PgPool) {
    let (build, _) = Build::opening(&pool, std::iter::repeat_n(app(vec![]), 2)).await;
    let turn = build.asks("Bikin web kasir").await;
    assert!(problems_of(&build.says_ready(turn, &FakeLlmProvider::failure("down")).await.unwrap()).is_empty());

    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_core::personal_crew::set_enabled(&mut conn, build.user, "inspector", false).await.unwrap();
    let iris = says("- Menu: harga salah");
    let turn = build.asks("Bikin web kasir lagi").await;
    assert!(build.says_ready(turn, &iris).await.is_ok());
    assert!(iris.received_requests.lock().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_can_look_at_one_page_himself(pool: PgPool) {
    let build = Build::new(&pool, "build_first").await;
    let mut conn = pool.acquire().await.unwrap();
    let tools: Vec<String> = build.koda.chat_tools(&mut conn, build.session, build.user, &[]).await.into_iter().map(|t| t.name).collect();
    assert!(tools.contains(&"open_app_page".to_string()) && !build.koda.tool_needs_approval("open_app_page"), "{tools:?}");
    let input = json!({ "project_id": build.project, "path": "menu", "viewport": "phone" });
    let refused = build.uses("open_app_page", input).await.unwrap_err();
    assert!(refused.contains("can't be opened from here"), "{refused}");
}

const FIRST_PAGE: &str = "src/routes/(app)/kasir/+page.svelte";

fn seen(problems: Vec<PageProblem>) -> PageCheck {
    PageCheck { path: "/kasir".into(), title: "Kasir".into(), text: "Es kopi susu Rp 18.000".into(), picture: Some(b"png".to_vec()), picture_on_computer: None, problems, ..PageCheck::default() }
}

fn does_not_open(why: &str) -> PageCheck {
    PageCheck { picture: None, ..seen(vec![PageProblem::DoesNotOpen { why: why.into() }]) }
}

async fn first_page_written(pool: &PgPool, looks: PageCheck) -> (Build, Arc<InMemoryCodeInteractor>) {
    let (build, app) = Build::opening(pool, []).await;
    sqlx::query("INSERT INTO build_journeys (project_id) VALUES ($1)").bind(build.project).execute(pool).await.unwrap();
    build.writes(&[("src/routes/+page.svelte", "<h1>Mulai</h1>")]).await;
    build.writes(&[(FIRST_PAGE, "<h1>Kasir</h1>")]).await;
    app.set_page(Some(looks));
    (build, app)
}

impl Build {
    async fn writes_as_koda(&self, path: &str) -> ToolOutcome {
        self.uses("write_file", json!({ "project_id": self.project, "path": path, "content": "<h1>Kasir</h1>" })).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_sees_his_first_page_as_soon_as_it_is_written(pool: PgPool) {
    let tight = PageProblem::Layout { fault: LayoutFault::TouchesTheEdge, on: Viewport::Phone, what: vec!["div class=\"order\" \"Pesanan\"".into()] };
    let (build, app) = first_page_written(&pool, seen(vec![tight])).await;

    let written = build.writes_as_koda(FIRST_PAGE).await;
    assert_eq!(app.opened_pages(), [("/kasir".to_string(), Viewport::Phone), ("/kasir".to_string(), Viewport::Desktop)]);
    assert!(written.display_text.contains("something touches the edge of its box"), "{}", written.display_text);
    assert_eq!(written.display_text.matches("class=\"order\"").count(), 1, "the same mistake is named once");
    assert_eq!(written.media.iter().map(|picture| picture.name.as_str()).collect::<Vec<_>>(), ["/kasir on a phone", "/kasir on a computer"]);
    assert!(matches!(written.block, Some(ContentBlock::FileWrite { .. })), "the person sees the file as always");
    assert!(build.koda.tool_output_is_failure("write_file", &written.display_text), "Koda thinks about what is wrong");

    let next = build.writes_as_koda("src/lib/Struk.svelte").await;
    assert!(next.media.is_empty() && !build.koda.tool_output_is_failure("write_file", &next.display_text));
    assert_eq!(app.opened_pages().len(), 2, "only the first page is shown this way");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_first_page_that_looks_right_does_not_make_koda_stop_to_think(pool: PgPool) {
    let (build, _) = first_page_written(&pool, seen(vec![])).await;
    let written = build.writes_as_koda(FIRST_PAGE).await;
    assert_eq!(written.media.len(), 2);
    assert!(!build.koda.tool_output_is_failure("write_file", &written.display_text), "{}", written.display_text);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_still_waiting_for_one_of_its_parts_is_opened_after_the_next_file(pool: PgPool) {
    let unfinished = does_not_open("it answers with status 500. The app printed: Failed to resolve import \"$lib/Struk.svelte\" from \"src/routes/(app)/kasir/+page.svelte\"");
    let (build, app) = first_page_written(&pool, unfinished).await;
    let written = build.writes_as_koda(FIRST_PAGE).await;
    assert!(!written.display_text.contains("Failed to resolve"), "{}", written.display_text);

    app.set_page(Some(seen(vec![])));
    assert_eq!(build.writes_as_koda("src/lib/Struk.svelte").await.media.len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_first_page_that_does_not_open_says_why_at_most_six_times(pool: PgPool) {
    let (build, _) = first_page_written(&pool, does_not_open("it answers with status 500. The app printed: no such table: menu")).await;
    for _ in 0..6 {
        let written = build.writes_as_koda(FIRST_PAGE).await;
        assert!(written.display_text.contains("no such table: menu"), "{}", written.display_text);
    }
    assert!(!build.writes_as_koda(FIRST_PAGE).await.display_text.contains("no such table"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_write_never_fails_because_the_page_could_not_be_opened(pool: PgPool) {
    let (build, app) = first_page_written(&pool, seen(vec![])).await;
    app.set_page(None);
    let written = build.writes_as_koda(FIRST_PAGE).await;
    assert!(written.media.is_empty());
    app.set_page(Some(seen(vec![])));
    assert_eq!(build.writes_as_koda(FIRST_PAGE).await.media.len(), 2, "it is opened as soon as it can be");
}

async fn page_lists(pool: &PgPool, session: Uuid) -> Vec<Vec<(String, String)>> {
    let lists: Vec<Value> = sqlx::query_scalar("SELECT content_blocks->0->'items' FROM messages WHERE session_id = $1 AND content_blocks @> '[{\"kind\": \"todo_list\"}]' ORDER BY created_at")
        .bind(session)
        .fetch_all(pool)
        .await
        .unwrap();
    let said = |item: &Value, field: &str| item[field].as_str().unwrap_or_default().to_string();
    lists.iter().map(|items| items.as_array().unwrap().iter().map(|item| (said(item, "text"), said(item, "status"))).collect()).collect()
}

fn listed(pages: &[(&str, &str)]) -> Vec<Vec<(String, String)>> {
    vec![pages.iter().map(|(name, status)| (name.to_string(), status.to_string())).collect()]
}

async fn started(pool: &PgPool) -> Build {
    let (build, _) = Build::opening(pool, []).await;
    sqlx::query("INSERT INTO build_journeys (project_id) VALUES ($1)").bind(build.project).execute(pool).await.unwrap();
    build.asks("Bikinin kasir buat warung kopi saya ya").await;
    build
}

impl Build {
    async fn writes_page(&self, path: &str, content: &str) {
        self.uses("write_file", json!({ "project_id": self.project, "path": path, "content": content })).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_person_sees_a_list_of_the_pages_while_koda_writes_them(pool: PgPool) {
    let build = started(&pool).await;
    build.writes_page("src/lib/Struk.svelte", "<p>Struk</p>").await;
    assert!(page_lists(&pool, build.session).await.is_empty(), "a part of a page is not a page");

    build.writes_page("src/routes/+page.svelte", "<h1>Kasir</h1>").await;
    assert_eq!(page_lists(&pool, build.session).await, listed(&[("Halaman depan", "in_progress")]));

    let menu = "<svelte:head><title>Menu · Warung Kopi</title></svelte:head>";
    let report = "<svelte:head>\n<title>\n  Laporan harian — Warung Kopi\n</title></svelte:head>";
    let files = json!([{ "path": "src/routes/menu/+page.svelte", "content": menu }, { "path": "src/routes/laporan/+page.svelte", "content": report }]);
    build.uses("write_files", json!({ "project_id": build.project, "files": files })).await.unwrap();
    let written = listed(&[("Halaman depan", "done"), ("Menu", "done"), ("Laporan harian", "in_progress")]);
    assert_eq!(page_lists(&pool, build.session).await, written);

    build.writes_page("src/routes/menu/+page.svelte", menu).await;
    assert_eq!(page_lists(&pool, build.session).await, written, "a page written again is not a new page");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_without_a_name_of_its_own_is_listed_by_its_address(pool: PgPool) {
    let build = started(&pool).await;
    build.writes_page("src/routes/menu/+page.svelte", "<title>Warung Kopi</title>").await;
    build.writes_page("src/routes/laporan/+page.svelte", "<title>Warung Kopi</title>").await;
    build.writes_page("src/routes/stok/+page.svelte", "<title>{data.title}</title>").await;
    build.writes_page("src/routes/pesanan/[id]/+page.svelte", "<title>Pesanan</title>").await;
    assert_eq!(page_lists(&pool, build.session).await, listed(&[("Warung Kopi", "done"), ("/laporan", "done"), ("/stok", "in_progress")]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_finished_build_ticks_every_page_with_the_name_koda_gave_it(pool: PgPool) {
    let build = started(&pool).await;
    build.writes_page("src/routes/menu/+page.svelte", "<title>Daftar</title>").await;
    build.writes_page("src/routes/stok/+page.svelte", "<title>Stok</title>").await;
    let ready = json!({ "pages": [{ "name": "Menu warung", "path": "/menu" }], "problems": ["Struk belum bisa dicetak"] });
    build.uses("build_ready", ready).await.unwrap();
    assert_eq!(page_lists(&pool, build.session).await, listed(&[("Menu warung", "done"), ("Stok", "done")]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn nomi_keeps_no_list_when_the_person_already_has_one(pool: PgPool) {
    let mine = json!([{ "kind": "todo_list", "items": [{ "id": "1", "text": "Bikin kasir", "status": "in_progress" }] }]);
    let build = started(&pool).await;
    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'x', $2, 'Koda')").bind(build.session).bind(mine).execute(&pool).await.unwrap();
    build.writes_page("src/routes/menu/+page.svelte", "<title>Menu</title>").await;
    build.uses("build_ready", json!({ "pages": [{ "name": "Menu", "path": "/menu" }], "problems": ["Belum rapi"] })).await.unwrap();
    assert_eq!(page_lists(&pool, build.session).await, listed(&[("Bikin kasir", "in_progress")]));

    let planned = started(&pool).await;
    sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version) VALUES ($1, $2, $3, 'Rencana', 'Rencana', 1)")
        .bind(planned.session)
        .bind(planned.seat)
        .bind(planned.user)
        .execute(&pool)
        .await
        .unwrap();
    planned.writes_page("src/routes/menu/+page.svelte", "<title>Menu</title>").await;
    assert!(page_lists(&pool, planned.session).await.is_empty(), "the plan already lists the pages");

    let finished = started(&pool).await;
    sqlx::query("UPDATE build_journeys SET first_version_at = now() WHERE project_id = $1").bind(finished.project).execute(&pool).await.unwrap();
    finished.writes_page("src/routes/menu/+page.svelte", "<title>Menu</title>").await;
    assert!(page_lists(&pool, finished.session).await.is_empty(), "a change to a finished app is not a build");
}
