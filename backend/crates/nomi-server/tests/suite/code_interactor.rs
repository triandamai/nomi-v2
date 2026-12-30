//! End-to-end verification that `AgentCodeInteractor` (`RoutingCodeInteractor` wrapping
//! `WebContainerInteractor`, `BoatCodeInteractor`, and `NirvanaCodeInteractor`) preserves
//! files, dev mode, and preview URLs across environment switches.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use nomi_agent_core::app_check::{PageProblem, Viewport};
use nomi_agent_core::code_interactor::{
    AgentCodeInteractor, CodeContext, CodeEnvironmentKind, DevModeState, FileEditRequest,
    ReadFileResult,
};
use nomi_render::pages::{AppVisit, PageLook};
use nomi_sandbox::{CreateSpec, ExecOutput, FakeProvider, SandboxProvider, Size, Ttl};
use nomi_server::app_check::PageOpener;
use nomi_server::code_interactor::{
    BoatCodeInteractor, FlyCodeInteractor, NirvanaCodeInteractor, RoutingCodeInteractor,
    WebContainerInteractor,
};
use nomi_server::configuration::{Rollout, SandboxBackend, SandboxConfig};
use nomi_server::sandbox_steps::ServerSteps;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::App;

const FAST_POLL: Duration = Duration::from_millis(10);
const FAST_CAP: Duration = Duration::from_secs(2);

#[sqlx::test(migrations = "../../migrations")]
async fn routing_interactor_preserves_files_and_preview_across_webcontainer_boat_and_nirvana(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app.person(&format!("interactor-{}@test.local", Uuid::new_v4())).await;
    let project_id = app.project(&owner, "interactor-demo").await.0;
    let storage = nomi_test_support::test_project_storage();
    let ctx = CodeContext::new(project_id, owner.id);

    // 1. Start in WebContainer (project runtime = browser).
    let wc = WebContainerInteractor::new(pool.clone(), storage.clone());
    assert_eq!(wc.environment_kind(project_id).await, CodeEnvironmentKind::WebContainer);
    wc.write_file(ctx, "src/routes/+page.svelte", "<h1>V1</h1>").await.unwrap();
    let wc_dev = wc.ensure_dev_mode(ctx, FAST_CAP).await.unwrap();
    assert_eq!(wc_dev.kind, CodeEnvironmentKind::WebContainer);
    assert_eq!(wc_dev.state, DevModeState::NotOpen);
    let wc_preview = wc.get_preview_url(ctx).await.unwrap();
    assert!(wc_preview.hosted_in_browser);
    assert!(!wc_preview.ready);

    // 2. Switch project to sandbox with Boat active.
    sqlx::query("UPDATE projects SET runtime = 'sandbox' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO project_sandboxes (project_id, provider, desired, state, preview_url) \
         VALUES ($1, 'boat', 'running', 'running', 'https://boat-preview.test')",
    )
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();

    let boat_router = RoutingCodeInteractor::new(pool.clone(), storage.clone())
        .for_tests(SandboxBackend::Boat, FAST_POLL, FAST_CAP);
    assert_eq!(boat_router.environment_kind(project_id).await, CodeEnvironmentKind::BoatSandbox);

    // Files written on WebContainer are immediately readable and editable through Boat.
    let edited = boat_router
        .edit_file(
            ctx,
            FileEditRequest {
                path: "src/routes/+page.svelte".into(),
                old_string: "V1".into(),
                new_string: "V2".into(),
                replace_all: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(edited.content, "<h1>V2</h1>");

    let boat_dev = boat_router.ensure_dev_mode(ctx, FAST_CAP).await.unwrap();
    assert_eq!(boat_dev.kind, CodeEnvironmentKind::BoatSandbox);
    assert_eq!(boat_dev.state, DevModeState::Running);
    assert_eq!(boat_dev.preview_url.as_deref(), Some("https://boat-preview.test"));

    let boat_preview = boat_router.get_preview_url(ctx).await.unwrap();
    assert!(boat_preview.ready);
    assert_eq!(boat_preview.url.as_deref(), Some("https://boat-preview.test"));

    // 3. Admin switches backend to Nirvana; Koda continues seamlessly on the exact same workspace.
    sqlx::query("UPDATE project_sandboxes SET provider = 'nirvana', preview_url = 'https://nirvana-preview.test' WHERE project_id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();

    let nirvana_router = RoutingCodeInteractor::new(pool.clone(), storage.clone()).for_tests(
        SandboxBackend::Nirvana { vm_id: "vm-1".into(), image: "node:22".into() },
        FAST_POLL,
        FAST_CAP,
    );
    assert_eq!(nirvana_router.environment_kind(project_id).await, CodeEnvironmentKind::NirvanaSandbox);

    let read = nirvana_router.read_file(ctx, "src/routes/+page.svelte").await.unwrap();
    assert_eq!(read.format_for_agent("src/routes/+page.svelte"), "<h1>V2</h1>");

    let nirvana_preview = nirvana_router.get_preview_url(ctx).await.unwrap();
    assert_eq!(nirvana_preview.kind, CodeEnvironmentKind::NirvanaSandbox);
    assert!(nirvana_preview.ready);
    assert_eq!(nirvana_preview.url.as_deref(), Some("https://nirvana-preview.test"));

    // 4. Admin switches backend to Fly.io Sprites; files and preview URL remain seamless.
    sqlx::query("UPDATE project_sandboxes SET provider = 'fly', preview_url = 'https://fly-demo.sprites.app' WHERE project_id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();

    let fly_router = RoutingCodeInteractor::new(pool.clone(), storage.clone()).for_tests(
        SandboxBackend::Fly { image: None },
        FAST_POLL,
        FAST_CAP,
    );
    assert_eq!(fly_router.environment_kind(project_id).await, CodeEnvironmentKind::FlySandbox);
    let fly_preview = fly_router.get_preview_url(ctx).await.unwrap();
    assert_eq!(fly_preview.kind, CodeEnvironmentKind::FlySandbox);
    assert!(fly_preview.ready);
    assert_eq!(fly_preview.url.as_deref(), Some("https://fly-demo.sprites.app"));

    // Explicit provider interactors also share canonical workspace state.
    let boat = BoatCodeInteractor::new(pool.clone(), storage.clone());
    let nirvana = NirvanaCodeInteractor::new(pool.clone(), storage.clone());
    let fly = FlyCodeInteractor::new(pool.clone(), storage);
    assert_eq!(boat.read_file(ctx, "src/routes/+page.svelte").await.unwrap().format_for_agent("src/routes/+page.svelte"), "<h1>V2</h1>");
    assert_eq!(fly.read_file(ctx, "src/routes/+page.svelte").await.unwrap().format_for_agent("src/routes/+page.svelte"), "<h1>V2</h1>");
    let deleted = nirvana.delete_file(ctx, "src/routes/+page.svelte").await.unwrap();
    assert!(deleted.existed);
    assert_eq!(wc.read_file(ctx, "src/routes/+page.svelte").await.unwrap(), ReadFileResult::NotFound);
}

#[sqlx::test(migrations = "../../migrations")]
async fn checkpoint_tools_verify_project_access_before_queueing_provider_actions(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app
        .person(&format!("checkpoint-owner-{}@test.local", Uuid::new_v4()))
        .await;
    let other = app
        .person(&format!("checkpoint-other-{}@test.local", Uuid::new_v4()))
        .await;
    let project_id = app.project(&owner, "checkpoint-auth").await.0;
    let config = SandboxConfig {
        backend: SandboxBackend::Fly { image: None },
        api_base: "https://sprites.invalid".to_string(),
        api_key: "test-token".to_string(),
        network_policy: None,
        size: nomi_sandbox::Size::Small,
        idle_stop_secs: 600,
        auto_stop_secs: 3600,
        rollout: Rollout::All,
        starts_per_minute: 100,
        starts_per_hour: 100,
        monthly_minutes_per_user: 10_000,
        reaper_mode: nomi_server::configuration::ReaperMode::DryRun,
        lanes: 4,
        warm_min: 1,
    };
    let interactor =
        FlyCodeInteractor::new(pool.clone(), nomi_test_support::test_project_storage())
            .with_config(config);
    let create_result = interactor
        .create_checkpoint(CodeContext::new(project_id, other.id), "unauthorized", None)
        .await;
    let restore_result = interactor
        .restore_checkpoint(
            CodeContext::new(project_id, other.id),
            "existing-checkpoint",
        )
        .await;

    assert!(
        create_result.is_err() && restore_result.is_err(),
        "an unrelated organization cannot create or restore another organization's workspace checkpoint"
    );
    let queued: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM project_runs WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        queued, 0,
        "authorization fails before an operation is queued"
    );
}

#[derive(Default)]
struct Opened(Mutex<Vec<AppVisit>>);

#[async_trait::async_trait]
impl PageOpener for Opened {
    async fn open(&self, visit: AppVisit) -> Result<Vec<PageLook>, String> {
        let looks = visit.paths.iter().map(|path| PageLook { path: path.clone(), asked_for: true, status: Some(if path == "/stok" { 500 } else { 200 }), text: "Kasir".into(), ..PageLook::default() }).collect();
        self.0.lock().unwrap().push(visit);
        Ok(looks)
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_check_only_opens_this_projects_app(pool: PgPool) {
    let app = App::new(pool.clone());
    let (owner, stranger) = (app.person("pages-owner@test.local").await, app.person("pages-stranger@test.local").await);
    let (mine, theirs) = (app.project(&owner, "kasir").await.0, app.project(&stranger, "toko").await.0);
    for (project, address, state) in [(mine, "https://mine.preview.test", "running"), (theirs, "https://theirs.preview.test", "running")] {
        sqlx::query("INSERT INTO project_sandboxes (project_id, provider, desired, state, preview_url) VALUES ($1, 'boat', 'running', $3, $2)").bind(project).bind(address).bind(state).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO project_publishes (project_id, environment, status, manifest, files_version, created_by, url) SELECT id, 'production', 'succeeded', '{}', 1, user_id, 'https://live.example.test' FROM projects WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    }
    let opened = Arc::new(Opened::default());
    let router = RoutingCodeInteractor::new(pool.clone(), nomi_test_support::test_project_storage()).with_page_opener(opened.clone());
    let me = CodeContext::new(mine, owner.id);

    let check = router.check_app(me, &["/".into(), "stok".into()]).await.unwrap();
    assert_eq!(check.pages.iter().map(|page| (page.path.as_str(), page.ok())).collect::<Vec<_>>(), [("/", true), ("/stok", false)]);
    assert!(matches!(&check.pages[1].problems[..], [PageProblem::DoesNotOpen { .. }]));
    assert!(router.open_page(me, "/", Viewport::Desktop).await.unwrap().ok());
    assert!(router.check_app(CodeContext::new(theirs, owner.id), &["/".into()]).await.unwrap_err().contains("not found"));

    sqlx::query("UPDATE project_sandboxes SET state = 'stopped' WHERE project_id = $1").bind(mine).execute(&pool).await.unwrap();
    assert!(router.check_app(me, &["/".into()]).await.unwrap_err().contains("isn't running"), "the published app is not the one to check");

    let visits = opened.0.lock().unwrap();
    assert_eq!(
        visits.iter().map(|visit| (visit.address.as_str(), visit.viewport, visit.second_viewport)).collect::<Vec<_>>(),
        [("https://mine.preview.test", (390, 844), Some((1280, 640))), ("https://mine.preview.test", (1280, 800), None)],
        "the check looks on a phone and on a low laptop"
    );
}

async fn an_app_that_is_open(pool: &PgPool) -> (Uuid, CodeContext, Arc<Opened>, RoutingCodeInteractor) {
    let app = App::new(pool.clone());
    let owner = app.person("app-owner@test.local").await;
    let project = app.project(&owner, "kasir").await.0;
    sqlx::query("INSERT INTO project_sandboxes (project_id, provider, desired, state, preview_url, synced_version) SELECT id, 'boat', 'running', 'running', 'https://mine.preview.test', files_version FROM projects WHERE id = $1")
        .bind(project)
        .execute(pool)
        .await
        .unwrap();
    let opened = Arc::new(Opened::default());
    let router = RoutingCodeInteractor::new(pool.clone(), nomi_test_support::test_project_storage()).with_page_opener(opened.clone());
    (project, CodeContext::new(project, owner.id), opened, router)
}

struct WithoutItsPictures;

#[async_trait::async_trait]
impl PageOpener for WithoutItsPictures {
    async fn open(&self, _: AppVisit) -> Result<Vec<PageLook>, String> {
        let missing_pictures = ["/menu/espresso.jpg", "/images/teh.jpg", "/images/roti.jpg", "/foto/warung.jpg"].map(String::from).to_vec();
        Ok(vec![PageLook { path: "/".into(), asked_for: true, status: Some(200), text: "Kasir".into(), missing_pictures, ..PageLook::default() }])
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_picture_that_doesnt_show_comes_with_where_it_really_is(pool: PgPool) {
    let (project, me, _, router) = an_app_that_is_open(&pool).await;
    for (name, state) in [("espresso", "made"), ("teh", "making"), ("roti", "failed")] {
        sqlx::query("INSERT INTO app_pictures (batch_id, project_id, user_id, paid_by, path, prompt, alt, shape, state) VALUES (gen_random_uuid(), $1, $2, $2, $3, 'x', 'x', '1:1', $4)")
            .bind(project)
            .bind(me.user_id)
            .bind(format!("static/images/{name}.jpg"))
            .bind(state)
            .execute(&pool)
            .await
            .unwrap();
    }
    let check = router.with_page_opener(Arc::new(WithoutItsPictures)).check_app(me, &["/".into()]).await.unwrap();
    let what = ["/menu/espresso.jpg (it is at /images/espresso.jpg)", "/images/roti.jpg (it couldn't be made, so do without it)", "/foto/warung.jpg"];
    assert_eq!(check.pages[0].problems, [PageProblem::PicturesNotThere { what: what.map(String::from).to_vec() }], "one that is still being made is not a mistake");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_that_fails_comes_with_what_the_app_printed(pool: PgPool) {
    let (project, me, _, router) = an_app_that_is_open(&pool).await;
    let provider = Arc::new(FakeProvider::new());
    let sandbox = provider.create(CreateSpec { size: Size::Small, ttl: Ttl::ProviderDefault, from_snapshot: None, idempotency_key: "k".into(), labels: Default::default() }).await.unwrap().id;
    let process = provider.exec_detached(&sandbox, "npm run dev").await.unwrap();
    provider.set_process_logs("VITE ready\n", "\u{1b}[31mError: Can't find meta/_journal.json file\u{1b}[39m\n    at migrateDb (src/lib/server/db/index.ts:21:8)\n500 GET /stok\n");
    sqlx::query("UPDATE project_sandboxes SET sandbox_id = $2, devserver_process = $3 WHERE project_id = $1").bind(project).bind(&sandbox.0).bind(&process.process_id).execute(&pool).await.unwrap();
    let found = "WRONG {\"file\":\"src/routes/+page.svelte\",\"line\":47,\"says\":\"You are referencing `globalThis.onsubmit`\"}\n";
    provider.on_exec("svelte-check", ExecOutput { exit_code: Some(0), stdout: found.into(), stderr: String::new() });
    let steps = ServerSteps::new(pool.clone(), nomi_test_support::test_project_storage(), provider);
    let worker = tokio::spawn(async move {
        loop {
            steps.execute_pending(project, &sandbox).await;
            tokio::time::sleep(FAST_POLL).await;
        }
    });

    let page = router.open_page(me, "/stok", Viewport::Phone).await.unwrap();
    let app = router.check_app(me, &["/".into()]).await.unwrap();
    worker.abort();
    assert_eq!(app.code_mistakes, ["src/routes/+page.svelte line 47: You are referencing `globalThis.onsubmit`"]);

    let [PageProblem::DoesNotOpen { why }] = &page.problems[..] else { panic!("{:?}", page.problems) };
    assert_eq!(why, "it answers with status 500. The app printed: Error: Can't find meta/_journal.json file, at migrateDb (src/lib/server/db/index.ts:21:8)");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_is_opened_once_the_app_has_the_newest_files(pool: PgPool) {
    let (project, me, opened, router) = an_app_that_is_open(&pool).await;
    sqlx::query("UPDATE projects SET files_version = files_version + 1 WHERE id = $1").bind(project).execute(&pool).await.unwrap();

    let looking = tokio::spawn(async move { router.open_page(me, "/", Viewport::Phone).await });
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(opened.0.lock().unwrap().is_empty(), "the app still shows the files from before");

    sqlx::query("UPDATE project_sandboxes SET synced_version = synced_version + 1 WHERE project_id = $1").bind(project).execute(&pool).await.unwrap();
    assert!(looking.await.unwrap().unwrap().ok());
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_works_in_the_sandbox_even_with_an_older_project_open_in_a_browser_tab(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app.person(&format!("sandbox-only-{}@test.local", Uuid::new_v4())).await;
    let project_id = app.project(&owner, "older-project").await.0;
    sqlx::query("UPDATE projects SET runtime = 'browser', stack = 'sveltekit' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    app.get(&format!("/api/projects/{project_id}/runtime?wait=0"), &owner).await;

    let router = RoutingCodeInteractor::new(pool.clone(), nomi_test_support::test_project_storage()).for_tests(SandboxBackend::Boat, FAST_POLL, FAST_CAP);
    assert_eq!(router.environment_kind(project_id).await, CodeEnvironmentKind::BoatSandbox);
    let runtime: String = sqlx::query_scalar("SELECT runtime FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(runtime, "sandbox", "it moved in for good");

    sqlx::query("UPDATE projects SET runtime = 'browser', stack = 'static' WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    router.environment_kind(project_id).await;
    let runtime: String = sqlx::query_scalar("SELECT runtime FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(runtime, "browser", "a site of plain files needs no sandbox");
}
