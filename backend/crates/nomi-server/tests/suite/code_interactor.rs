//! End-to-end verification that `AgentCodeInteractor` (`RoutingCodeInteractor` wrapping
//! `WebContainerInteractor`, `BoatCodeInteractor`, and `NirvanaCodeInteractor`) preserves
//! files, dev mode, and preview URLs across environment switches.

use std::time::Duration;

use nomi_agent_core::code_interactor::{
    AgentCodeInteractor, CodeContext, CodeEnvironmentKind, DevModeState, FileEditRequest,
    ReadFileResult,
};
use nomi_server::code_interactor::{
    BoatCodeInteractor, FlyCodeInteractor, NirvanaCodeInteractor, RoutingCodeInteractor,
    WebContainerInteractor,
};
use nomi_server::configuration::{Rollout, SandboxBackend, SandboxConfig};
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
