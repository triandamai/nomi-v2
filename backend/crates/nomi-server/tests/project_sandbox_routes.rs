//! The sandbox API the project page uses: status, start/stop, logs, and where new projects run.

mod support;

use std::collections::BTreeMap;

use axum::http::StatusCode;
use nomi_server::sandbox_store::{self as store, Desired, State};
use serde_json::json;
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;

/// `sandbox_config()` reads through the process-wide settings cache and pool, so the tests that
/// set it take turns.
static GLOBALS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const PREVIEW: &str = "https://preview.example.test";

/// Turns the admin switch on (with the rollout given) or off, as the admin page would.
async fn switch(pool: &PgPool, owner: Uuid, on: bool, rollout: &str) {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
    nomi_settings::config::install(pool.clone());
    let values: BTreeMap<String, String> = [
        ("enabled", if on { "on" } else { "off" }),
        ("api_key", "boat-key-123"),
        ("rollout", rollout),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    nomi_settings::config::save(pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::SANDBOX, &values, owner).await.unwrap();
    nomi_settings::config::forget();
}

async fn sandbox_project(app: &App, owner: &Person, runtime: &str) -> Uuid {
    let (project, _) = app.project(owner, "Todo").await;
    sqlx::query("UPDATE projects SET runtime = $2 WHERE id = $1").bind(project).bind(runtime).execute(&app.pool).await.unwrap();
    project
}

async fn set_state(pool: &PgPool, project: Uuid, state: State) {
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, project, "boat").await.unwrap();
    store::set_state(&mut conn, project, state, None).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET preview_url = $2 WHERE project_id = $1").bind(project).bind(PREVIEW).execute(&mut *conn).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn non_member_gets_404(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let stranger = app.person("stranger@other.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, true, "all").await;
    for (method, path) in [("GET", ""), ("POST", "/start"), ("POST", "/stop"), ("GET", "/logs")] {
        let (status, _) = app.call(method, &format!("/api/projects/{project}/sandbox{path}"), Some(&stranger.token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn preview_url_absent_unless_running(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, true, "all").await;
    let uri = format!("/api/projects/{project}/sandbox");

    set_state(&pool, project, State::Starting).await;
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!(body["phase"], "waking");
    assert_eq!(body["preview_url"], json!(null));

    set_state(&pool, project, State::Running).await;
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["state"].as_str(), body["phase"].as_str()), (Some("running"), Some("running")));
    assert_eq!(body["preview_url"], PREVIEW);

    set_state(&pool, project, State::Stopped).await;
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!(body["phase"], "stopped");
    assert_eq!(body["preview_url"], json!(null));
}

#[sqlx::test(migrations = "../../migrations")]
async fn start_sets_desired_running_and_returns_phase(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, true, "all").await;

    let (status, body) = app.call("POST", &format!("/api/projects/{project}/sandbox/start"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["phase"].as_str(), body["available"].as_bool()), (Some("idle"), Some(true)));
    let row = store::get(&mut pool.acquire().await.unwrap(), project).await.unwrap().unwrap();
    assert_eq!(row.desired, Desired::Running);

    let (status, _) = app.call("POST", &format!("/api/projects/{project}/sandbox/stop"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::OK);
    let row = store::get(&mut pool.acquire().await.unwrap(), project).await.unwrap().unwrap();
    assert_eq!(row.desired, Desired::Stopped);
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_person_leaving_does_not_stop_the_sandbox_someone_else_is_using(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let teammate = app.person("teammate@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, true, "all").await;
    set_state(&pool, project, State::Running).await;

    here(&pool, project, owner.id, 0.0, false).await;
    here(&pool, project, teammate.id, 0.0, false).await;
    assert_eq!(stop(&app, project, &owner).await, Desired::Running, "the teammate is still looking at the same sandbox");

    here(&pool, project, teammate.id, 0.0, true).await;
    assert_eq!(stop(&app, project, &owner).await, Desired::Stopped, "the teammate left, so nobody else needs it");

    sqlx::query("UPDATE project_sandboxes SET desired = 'running' WHERE project_id = $1").bind(project).execute(&pool).await.unwrap();
    here(&pool, project, teammate.id, 3600.0, false).await;
    assert_eq!(stop(&app, project, &owner).await, Desired::Stopped, "a page that went quiet long ago doesn't count");
}

/// `person` was last seen in the project `secs_ago`, and has `left` it or still has it open.
async fn here(pool: &PgPool, project: Uuid, person: Uuid, secs_ago: f64, left: bool) {
    sqlx::query(
        "INSERT INTO project_presence (project_id, user_id, last_seen, left_at) \
         VALUES ($1, $2, now() - make_interval(secs => $3), CASE WHEN $4 THEN now() END) \
         ON CONFLICT (project_id, user_id) DO UPDATE SET last_seen = EXCLUDED.last_seen, left_at = EXCLUDED.left_at",
    )
    .bind(project)
    .bind(person)
    .bind(secs_ago)
    .bind(left)
    .execute(pool)
    .await
    .unwrap();
}

/// Asks to stop the sandbox, and returns what the project then wants it to be doing.
async fn stop(app: &App, project: Uuid, who: &Person) -> Desired {
    let (status, body) = app.call("POST", &format!("/api/projects/{project}/sandbox/stop"), Some(&who.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut conn = app.pool.acquire().await.unwrap();
    store::get(&mut conn, project).await.unwrap().unwrap().desired
}

#[sqlx::test(migrations = "../../migrations")]
async fn available_false_when_kill_switch_off(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    switch(&pool, owner.id, false, "all").await;
    let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(body["available"], false);

    // On, but the rollout leaves the person out.
    switch(&pool, owner.id, true, "off").await;
    let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(body["available"], false);

    switch(&pool, owner.id, true, "all").await;
    let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(body["available"], true);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sandbox_project_reports_webcontainer_when_switch_off(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, false, "all").await;
    let (status, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((body["runtime"].as_str(), body["available"].as_bool()), (Some("sandbox"), Some(false)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn start_is_refused_when_switch_off(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, false, "all").await;
    let (status, body) = app.call("POST", &format!("/api/projects/{project}/sandbox/start"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(store::get(&mut pool.acquire().await.unwrap(), project).await.unwrap().is_none(), "nothing was started");
}

#[sqlx::test(migrations = "../../migrations")]
async fn logs_endpoint_pages_by_offset(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    let uri = format!("/api/projects/{project}/sandbox/logs");

    // No dev server output yet.
    let (status, body) = app.get(&uri, &owner).await;
    assert_eq!((status, body["text"].as_str(), body["next_offset"].as_u64()), (StatusCode::OK, Some(""), Some(0)));

    // The worker (maybe in another process) saves the dev server's output on the row.
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, project, "boat").await.unwrap();
    store::append_log(&mut conn, project, "hello ", nomi_server::sandbox_devserver::LOG_KEPT).await.unwrap();
    let (_, first) = app.get(&uri, &owner).await;
    assert_eq!((first["text"].as_str(), first["next_offset"].as_u64()), (Some("hello "), Some(6)));

    store::append_log(&mut conn, project, "world", nomi_server::sandbox_devserver::LOG_KEPT).await.unwrap();
    let (_, rest) = app.get(&format!("{uri}?offset=6"), &owner).await;
    assert_eq!((rest["text"].as_str(), rest["next_offset"].as_u64()), (Some("world"), Some(11)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn new_project_gets_sandbox_runtime_only_when_switch_on_and_rollout_includes_user(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let org: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1 LIMIT 1").bind(owner.id).fetch_one(&pool).await.unwrap();
    let create = || async {
        let (status, body) = app.call("POST", "/api/projects", Some(&owner.token), Some(json!({ "org_id": org }))).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let id: Uuid = body["project_id"].as_str().unwrap().parse().unwrap();
        sqlx::query_scalar::<_, String>("SELECT runtime FROM projects WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap()
    };

    switch(&pool, owner.id, false, "all").await;
    assert_eq!(create().await, "browser");
    switch(&pool, owner.id, true, "off").await;
    assert_eq!(create().await, "browser");
    switch(&pool, owner.id, true, "all").await;
    assert_eq!(create().await, "sandbox");
}

async fn runtime_of(pool: &PgPool, project: Uuid) -> String {
    sqlx::query_scalar("SELECT runtime FROM projects WHERE id = $1").bind(project).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn opening_a_project_made_before_sandboxes_moves_it_into_one(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    sqlx::query("UPDATE projects SET files_version = 3 WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    switch(&pool, owner.id, true, "all").await;

    let (status, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["runtime"].as_str(), body["available"].as_bool()), (Some("sandbox"), Some(true)));
    assert_eq!(runtime_of(&pool, project).await, "sandbox");

    let (status, body) = app.call("POST", &format!("/api/projects/{project}/sandbox/start"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let row = store::get(&mut pool.acquire().await.unwrap(), project).await.unwrap().unwrap();
    assert_eq!(row.desired, Desired::Running);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_older_project_stays_in_the_browser_while_its_owner_has_no_sandbox(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    let uri = format!("/api/projects/{project}/sandbox");
    for (on, rollout) in [(false, "all"), (true, "off"), (true, "allowlist")] {
        switch(&pool, owner.id, on, rollout).await;
        let (_, body) = app.get(&uri, &owner).await;
        assert_eq!(body["runtime"], "browser", "on: {on}, rollout: {rollout}");
        assert_eq!(runtime_of(&pool, project).await, "browser");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_older_static_site_keeps_its_own_preview(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    sqlx::query("UPDATE projects SET stack = 'static' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    switch(&pool, owner.id, true, "all").await;
    let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
    assert_eq!(body["runtime"], "browser", "a static site needs no server to preview");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_stranger_opening_a_project_moves_nothing(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let stranger = app.person("stranger@other.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    switch(&pool, owner.id, true, "all").await;
    let (status, _) = app.get(&format!("/api/projects/{project}/sandbox"), &stranger).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(runtime_of(&pool, project).await, "browser");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_running_sandbox_whose_preview_failed_shows_why_and_can_retry(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    switch(&pool, owner.id, true, "all").await;
    let uri = format!("/api/projects/{project}/sandbox");
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, project, "boat").await.unwrap();
    store::set_state(&mut conn, project, State::Running, Some("installing dependencies failed: ERESOLVE")).await.unwrap();
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!(body["phase"], "running");
    assert_eq!(body["preview_url"], json!(null));
    assert!(body["error"].as_str().is_some_and(|e| e.contains("ERESOLVE")), "{body}");

    let (status, _) = app.send("POST", &format!("{uri}/start"), &owner, json!({})).await;
    assert_eq!(status, StatusCode::OK);
    let error: Option<String> = sqlx::query_scalar("SELECT last_error FROM project_sandboxes WHERE project_id = $1").bind(project).fetch_one(&pool).await.unwrap();
    assert_eq!(error, None, "retrying clears the failure, so the worker tries the preview again");
}

async fn switch_with(pool: &PgPool, owner: Uuid, extra: &[(&str, &str)]) {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
    nomi_settings::config::install(pool.clone());
    let mut values: BTreeMap<String, String> = [
        ("enabled", "on"),
        ("api_key", "boat-key-123"),
        ("rollout", "all"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    for (k, v) in extra {
        values.insert((*k).to_string(), (*v).to_string());
    }
    nomi_settings::config::save(pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::SANDBOX, &values, owner).await.unwrap();
    nomi_settings::config::forget();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_collaborator_in_the_rollout_moves_an_older_shared_project_into_a_sandbox(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let collaborator = app.person("collab@acme.test").await;
    let project = sandbox_project(&app, &owner, "browser").await;
    app.joins(&collaborator, project, "member").await;
    let allowlist = collaborator.id.to_string();
    switch_with(&pool, owner.id, &[("rollout", "allowlist"), ("rollout_allowlist", &allowlist)]).await;

    let (status, body) = app.get(&format!("/api/projects/{project}/sandbox"), &collaborator).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((body["runtime"].as_str(), body["available"].as_bool()), (Some("sandbox"), Some(true)), "{body}");
    assert_eq!(runtime_of(&pool, project).await, "sandbox");
}

#[sqlx::test(migrations = "../../migrations")]
async fn unavailable_reason_explains_disabled_allowance_and_cooldown(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    let uri = format!("/api/projects/{project}/sandbox");

    switch(&pool, owner.id, false, "all").await;
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(false), Some("disabled")), "{body}");

    switch_with(&pool, owner.id, &[("monthly_minutes_per_user", "1")]).await;
    sqlx::query("INSERT INTO sandbox_sessions (project_id, user_id, started_at, stopped_at) VALUES ($1, $2, now() - interval '2 minutes', now())")
        .bind(project)
        .bind(owner.id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(false), Some("allowance_exceeded")), "{body}");

    sqlx::query("DELETE FROM sandbox_sessions WHERE project_id = $1").bind(project).execute(&pool).await.unwrap();
    switch(&pool, owner.id, true, "all").await;
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(true), None), "{body}");

    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, project, "boat").await.unwrap();
    store::enter_cooldown(&mut conn, project, chrono::Utc::now() + chrono::Duration::minutes(30), "provider down").await.unwrap();
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(false), Some("cooling_down")), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn someone_opening_the_project_joins_the_running_sandbox_after_the_minutes_ran_out(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    sqlx::query("UPDATE projects SET files_version = 3 WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    let uri = format!("/api/projects/{project}/sandbox");
    switch_with(&pool, owner.id, &[("monthly_minutes_per_user", "1")]).await;
    sqlx::query("INSERT INTO sandbox_sessions (project_id, user_id, started_at) VALUES ($1, $2, now() - interval '5 minutes')").bind(project).bind(owner.id).execute(&pool).await.unwrap();
    store::want_running(&mut pool.acquire().await.unwrap(), project, "boat").await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET state = 'running', sandbox_id = 'sb-1', preview_url = 'https://preview.example.test', last_active_at = now() - interval '5 minutes' WHERE project_id = $1")
        .bind(project)
        .execute(&pool)
        .await
        .unwrap();

    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(true), None), "{body}");
    assert_eq!(body["preview_url"], "https://preview.example.test", "{body}");

    for start in ["start", "start?retry=true"] {
        let (status, body) = app.call("POST", &format!("{uri}/{start}"), Some(&owner.token), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let idle: bool = sqlx::query_scalar("SELECT last_active_at < now() - interval '4 minutes' FROM project_sandboxes WHERE project_id = $1").bind(project).fetch_one(&pool).await.unwrap();
    assert!(idle, "joining doesn't keep it awake past the allowance");

    sqlx::query("UPDATE project_sandboxes SET state = 'stopped', preview_url = NULL WHERE project_id = $1").bind(project).execute(&pool).await.unwrap();
    let (_, body) = app.get(&uri, &owner).await;
    assert_eq!((body["available"].as_bool(), body["unavailable_reason"].as_str()), (Some(false), Some("allowance_exceeded")), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn explicit_retry_wakes_a_cooling_down_sandbox_and_respects_allowance_and_switch(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    sqlx::query("UPDATE projects SET files_version = 3 WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    let uri = format!("/api/projects/{project}/sandbox");

    {
        let mut conn = pool.acquire().await.unwrap();
        store::want_running(&mut conn, project, "boat").await.unwrap();
        sqlx::query("UPDATE project_sandboxes SET sandbox_id = 'sprite-1' WHERE project_id = $1").bind(project).execute(&mut *conn).await.unwrap();
        store::want_stopped(&mut conn, project).await.unwrap();
        store::enter_cooldown(&mut conn, project, chrono::Utc::now() + chrono::Duration::minutes(30), "boom").await.unwrap();
    }

    switch(&pool, owner.id, false, "all").await;
    let (status, _) = app.call("POST", &format!("{uri}/start?retry=true"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "switch off still refuses explicit retry");

    switch_with(&pool, owner.id, &[("monthly_minutes_per_user", "1")]).await;
    sqlx::query("INSERT INTO sandbox_sessions (project_id, user_id, started_at, stopped_at) VALUES ($1, $2, now() - interval '2 minutes', now())")
        .bind(project)
        .bind(owner.id)
        .execute(&pool)
        .await
        .unwrap();
    let (status, _) = app.call("POST", &format!("{uri}/start?retry=true"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "over allowance still refuses explicit retry");

    sqlx::query("DELETE FROM sandbox_sessions WHERE project_id = $1").bind(project).execute(&pool).await.unwrap();
    switch(&pool, owner.id, true, "all").await;
    let (status, _) = app.call("POST", &format!("{uri}/start"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "plain start preserves automatic cooldown protection");

    let (status, body) = app.call("POST", &format!("{uri}/start?retry=true"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["available"], true, "{body}");

    let mut conn = pool.acquire().await.unwrap();
    let row = store::get(&mut conn, project).await.unwrap().unwrap();
    assert_eq!((row.desired, row.state, row.attempts, row.last_error.as_deref()), (Desired::Running, State::Stopped, 0, None));
    let retry_at: Option<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar("SELECT retry_at FROM project_sandboxes WHERE project_id = $1").bind(project).fetch_one(&mut *conn).await.unwrap();
    assert_eq!(retry_at, None);
    let due = store::claim_due(&mut conn, 10).await.unwrap();
    assert_eq!(due.iter().map(|r| r.project_id).collect::<Vec<_>>(), vec![project]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn explicit_retry_on_a_running_row_flags_immediate_liveness_and_clears_restart_gap(pool: PgPool) {
    let _g = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let owner = app.person("owner@acme.test").await;
    let project = sandbox_project(&app, &owner, "sandbox").await;
    sqlx::query("UPDATE projects SET files_version = 3 WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    switch(&pool, owner.id, true, "all").await;

    {
        let mut conn = pool.acquire().await.unwrap();
        store::want_running(&mut conn, project, "boat").await.unwrap();
        store::set_state(&mut conn, project, State::Running, None).await.unwrap();
        sqlx::query("UPDATE project_sandboxes SET sandbox_id = 'sprite-1', preview_url = $2, alive_checked_at = now(), devserver_restarted_at = now() WHERE project_id = $1")
            .bind(project)
            .bind(PREVIEW)
            .execute(&mut *conn)
            .await
            .unwrap();
    }

    let (status, body) = app.call("POST", &format!("/api/projects/{project}/sandbox/start?retry=true"), Some(&owner.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let mut conn = pool.acquire().await.unwrap();
    let urgent = store::alive_due_urgent(&mut conn, 10, 0.0, 600.0).await.unwrap();
    assert_eq!(urgent.len(), 1);
    assert_eq!((urgent[0].project_id, urgent[0].may_restart_dev_server), (project, true));
}

/// The live preview of a project in a Fly workspace, through Nomi's proxy. The provider is a
/// server on this machine: its API base is loopback, which is the only time a loopback preview
/// address is accepted.
mod preview {
    use std::time::Duration;

    use axum::body::Body;
    use axum::http::{header, Request, Response};
    use futures_util::{SinkExt, StreamExt};
    use http_body_util::BodyExt;
    use tokio_tungstenite::tungstenite;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tower::ServiceExt;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    const GRANT: &str = "x-nomi-preview-grant";
    const STATE: &str = "x-nomi-preview-state";
    const FLY_TOKEN: &str = "sprites-org-token";

    async fn fly(pool: &PgPool, owner: Uuid, api_base: &str) {
        std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
        nomi_settings::config::install(pool.clone());
        let values: BTreeMap<String, String> = [
            ("enabled", "on"),
            ("rollout", "all"),
            ("provider", "fly"),
            ("fly_enabled", "on"),
            ("fly_api_token", FLY_TOKEN),
            ("fly_api_base", api_base),
            ("fly_egress_domains", "registry.npmjs.org"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        nomi_settings::config::save(pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::SANDBOX, &values, owner).await.unwrap();
        nomi_settings::config::forget();
    }

    async fn running(pool: &PgPool, project: Uuid, url: &str) {
        let mut conn = pool.acquire().await.unwrap();
        store::want_running(&mut conn, project, "fly").await.unwrap();
        store::set_state(&mut conn, project, State::Running, None).await.unwrap();
        sqlx::query("UPDATE project_sandboxes SET preview_url = $2 WHERE project_id = $1").bind(project).bind(url).execute(&mut *conn).await.unwrap();
    }

    async fn grant(app: &App, project: Uuid, who: &Person) -> String {
        let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), who).await;
        body["preview_grant"].as_str().unwrap_or_else(|| panic!("no grant: {body}")).to_string()
    }

    async fn open(app: &App, project: Uuid, at: &str, grant: Option<&str>) -> Response<Body> {
        let mut request = Request::get(format!("/api/projects/{project}/sandbox/preview{at}")).header("accept", "text/html");
        if let Some(grant) = grant {
            request = request.header(GRANT, grant);
        }
        app.router.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap()
    }

    async fn text(response: Response<Body>) -> String {
        String::from_utf8(response.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn serves_the_root_and_keeps_the_provider_credential_server_side(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let upstream = MockServer::start().await;
        Mock::given(method("GET")).and(path("/")).and(query_param("q", "a b"))
            .and(wiremock::matchers::header("authorization", format!("Bearer {FLY_TOKEN}")))
            .and(wiremock::matchers::header("cookie", "app=1"))
            .and(wiremock::matchers::header("x-sveltekit-action", "true"))
            .and(wiremock::matchers::header("origin", upstream.uri()))
            .respond_with(ResponseTemplate::new(200).set_body_raw("<h1>hi</h1>", "text/html").insert_header("set-cookie", "s=1; Path=/; Domain=sprites.app; HttpOnly"))
            .expect(1).mount(&upstream).await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, &upstream.uri()).await;
        running(&pool, project, &upstream.uri()).await;
        let grant = grant(&app, project, &owner).await;

        let request = Request::get(format!("/api/projects/{project}/sandbox/preview/?q=a%20b"))
            .header(GRANT, &grant).header("cookie", "app=1").header("x-sveltekit-action", "true").header("origin", "https://preview.nomi.test")
            .body(Body::empty()).unwrap();
        let response = app.router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::SET_COOKIE], "s=1; Path=/; HttpOnly");
        assert!(!format!("{:?}", response.headers()).contains(FLY_TOKEN));
        assert_eq!(text(response).await, "<h1>hi</h1>");
        let seen = upstream.received_requests().await.unwrap();
        assert!(seen[0].headers.get(GRANT).is_none(), "the grant never reaches the app");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn redirects_stay_on_the_preview_and_are_not_followed(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let upstream = MockServer::start().await;
        Mock::given(method("GET")).and(path("/old")).respond_with(ResponseTemplate::new(302).insert_header("location", format!("{}/new?x=1", upstream.uri()))).mount(&upstream).await;
        Mock::given(method("GET")).and(path("/new")).respond_with(ResponseTemplate::new(200)).expect(0).mount(&upstream).await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, &upstream.uri()).await;
        running(&pool, project, &upstream.uri()).await;
        let grant = grant(&app, project, &owner).await;
        let response = open(&app, project, "/old", Some(&grant)).await;
        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers()[header::LOCATION], "/new?x=1");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn every_request_needs_a_grant_for_this_project_and_current_access(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let upstream = MockServer::start().await;
        Mock::given(method("GET")).respond_with(ResponseTemplate::new(200)).expect(1).mount(&upstream).await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let stranger = app.person("stranger@other.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        let other = sandbox_project(&app, &stranger, "sandbox").await;
        fly(&pool, owner.id, &upstream.uri()).await;
        running(&pool, project, &upstream.uri()).await;
        running(&pool, other, &upstream.uri()).await;
        let mine = grant(&app, project, &owner).await;
        let theirs = grant(&app, other, &stranger).await;
        assert_eq!(mine, grant(&app, project, &owner).await, "asking again must not reload the frame");

        let refused = open(&app, project, "/", None).await;
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(refused.headers()[STATE], "expired", "told apart from the app's own answers");
        assert_eq!(open(&app, project, "/", Some("junk")).await.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(open(&app, project, "/", Some(&theirs)).await.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(open(&app, project, "/", Some(&mine)).await.status(), StatusCode::OK);

        sqlx::query("UPDATE projects SET user_id = $2, org_id = (SELECT org_id FROM projects WHERE id = $3) WHERE id = $1").bind(project).bind(stranger.id).bind(other).execute(&pool).await.unwrap();
        sqlx::query("DELETE FROM project_members WHERE project_id = $1 AND user_id = $2").bind(project).bind(owner.id).execute(&pool).await.unwrap();
        let ended = open(&app, project, "/", Some(&mine)).await;
        assert_eq!(ended.status(), StatusCode::NOT_FOUND, "losing access ends the preview while the grant is still good");
        assert_eq!(ended.headers()[STATE], "closed");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn opening_a_stopped_workspace_wakes_it_through_the_reconciler(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, "http://127.0.0.1:9").await;
        running(&pool, project, "http://127.0.0.1:9").await;
        let grant = grant(&app, project, &owner).await;
        let mut conn = pool.acquire().await.unwrap();
        store::set_state(&mut conn, project, State::Stopped, None).await.unwrap();
        store::want_stopped(&mut conn, project).await.unwrap();

        let response = open(&app, project, "/", Some(&grant)).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(response.headers()[STATE], "waking");
        assert_eq!(response.headers()[header::RETRY_AFTER], "3");
        let due = store::claim_due(&mut conn, 10).await.unwrap();
        assert_eq!(due.iter().map(|row| row.project_id).collect::<Vec<_>>(), vec![project], "the reconciler picks it up");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_workspace_that_keeps_failing_is_not_woken_again(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, "http://127.0.0.1:9").await;
        running(&pool, project, "http://127.0.0.1:9").await;
        let grant = grant(&app, project, &owner).await;
        let mut conn = pool.acquire().await.unwrap();
        store::enter_cooldown(&mut conn, project, chrono::Utc::now() + chrono::Duration::minutes(5), "HTTP 500 from provider").await.unwrap();
        store::want_stopped(&mut conn, project).await.unwrap();
        sqlx::query("UPDATE project_sandboxes SET retry_at = now() + interval '5 minutes' WHERE project_id = $1").bind(project).execute(&mut *conn).await.unwrap();

        let response = open(&app, project, "/", Some(&grant)).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(response.headers()[STATE], "failed");
        assert!(response.headers().get(header::RETRY_AFTER).is_none());
        assert!(!text(response).await.contains("500"), "no provider detail");
        assert_eq!(store::get(&mut conn, project).await.unwrap().unwrap().desired, Desired::Stopped);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn an_unreachable_or_foreign_upstream_is_a_plain_bad_gateway(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, "http://127.0.0.1:9").await;
        running(&pool, project, "http://127.0.0.1:9").await;
        let grant = grant(&app, project, &owner).await;
        let response = tokio::time::timeout(Duration::from_secs(20), open(&app, project, "/", Some(&grant))).await.expect("bounded");
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(response.headers()[STATE], "unanswered");
        assert!(!text(response).await.contains("127.0.0.1"), "no provider address");

        running(&pool, project, "https://attacker.example").await;
        assert_eq!(open(&app, project, "/", Some(&grant)).await.status(), StatusCode::BAD_GATEWAY);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn an_app_that_does_not_answer_is_looked_at_soon(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, "http://127.0.0.1:9").await;
        running(&pool, project, "http://127.0.0.1:9").await;
        let grant = grant(&app, project, &owner).await;
        let checked = |ago: &'static str| {
            let pool = pool.clone();
            async move {
                sqlx::query(&format!("UPDATE project_sandboxes SET sandbox_id = 'demo', alive_checked_at = now() - interval '{ago}' WHERE project_id = $1")).bind(project).execute(&pool).await.unwrap();
            }
        };
        let due = || async {
            let mut conn = pool.acquire().await.unwrap();
            store::alive_due(&mut conn, 120.0, 10, 0.0, 600.0).await.unwrap().len()
        };

        checked("30 seconds").await;
        assert_eq!(due().await, 0);
        assert_eq!(open(&app, project, "/", Some(&grant)).await.headers()[STATE], "unanswered");
        assert_eq!(due().await, 1, "its dev server may be gone: the worker looks now, not in two minutes");

        checked("1 second").await;
        open(&app, project, "/", Some(&grant)).await;
        assert_eq!(due().await, 0, "a page asking for many files doesn't make it look all the time");
    }

    /// A request wakes a cold sprite by itself, but not the dev server that ran in it.
    #[sqlx::test(migrations = "../../migrations")]
    async fn flys_own_error_is_never_shown_as_the_app(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let upstream = MockServer::start().await;
        let fly_says = json!({ "error": { "code": "service_unreachable", "message": "nothing listens on port 5173", "details": {}, "request_id": null } });
        Mock::given(path("/")).respond_with(ResponseTemplate::new(502).set_body_json(fly_says)).mount(&upstream).await;
        Mock::given(path("/own")).respond_with(ResponseTemplate::new(503).set_body_string("the shop is closed")).mount(&upstream).await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, &upstream.uri()).await;
        running(&pool, project, &upstream.uri()).await;
        let grant = grant(&app, project, &owner).await;

        let response = open(&app, project, "/", Some(&grant)).await;
        assert_eq!(response.headers()[STATE], "unanswered");
        assert!(!text(response).await.contains("service_unreachable"));

        let own = open(&app, project, "/own", Some(&grant)).await;
        assert_eq!((own.status(), own.headers().get(STATE)), (StatusCode::SERVICE_UNAVAILABLE, None), "the app's own error stays the app's");
        assert_eq!(text(own).await, "the shop is closed");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn relays_a_websocket_both_ways_with_its_protocol(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = format!("http://{}", listener.local_addr().unwrap());
        let dev_server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut asked = (String::new(), String::new());
            #[allow(clippy::result_large_err)]
            let mut ws = tokio_tungstenite::accept_hdr_async(stream, |request: &tungstenite::handshake::server::Request, mut response: tungstenite::handshake::server::Response| {
                asked = (request.uri().to_string(), request.headers()["authorization"].to_str().unwrap().to_string());
                response.headers_mut().insert("sec-websocket-protocol", "vite-hmr".parse().unwrap());
                Ok(response)
            })
            .await
            .unwrap();
            ws.send(tungstenite::Message::Text("connected".into())).await.unwrap();
            let got = ws.next().await.unwrap().unwrap();
            ws.send(got).await.unwrap();
            ws.close(None).await.unwrap();
            asked
        });
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        fly(&pool, owner.id, &upstream).await;
        running(&pool, project, &upstream).await;
        let grant = grant(&app, project, &owner).await;
        let nomi = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = nomi.local_addr().unwrap();
        let router = app.router.clone();
        tokio::spawn(async move { axum::serve(nomi, router).await.unwrap() });
        let dial = |grant: Option<String>| {
            let mut request = format!("ws://{at}/api/projects/{project}/sandbox/preview/?token=abc").into_client_request().unwrap();
            request.headers_mut().insert("sec-websocket-protocol", "vite-hmr".parse().unwrap());
            if let Some(grant) = grant {
                request.headers_mut().insert(GRANT, grant.parse().unwrap());
            }
            tokio_tungstenite::connect_async(request)
        };
        assert!(matches!(dial(None).await, Err(tungstenite::Error::Http(r)) if r.status() == 401));

        let (mut ws, response) = dial(Some(grant)).await.unwrap();
        assert_eq!(response.headers()["sec-websocket-protocol"], "vite-hmr");
        assert_eq!(ws.next().await.unwrap().unwrap(), tungstenite::Message::Text("connected".into()));
        ws.send(tungstenite::Message::Binary(vec![1, 2, 3])).await.unwrap();
        assert_eq!(ws.next().await.unwrap().unwrap(), tungstenite::Message::Binary(vec![1, 2, 3]));
        assert!(matches!(ws.next().await, Some(Ok(tungstenite::Message::Close(_)))));
        let (uri, auth) = dev_server.await.unwrap();
        assert_eq!((uri.as_str(), auth), ("/?token=abc", format!("Bearer {FLY_TOKEN}")));
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn a_provider_with_its_own_preview_address_gets_no_grant(pool: PgPool) {
        let _g = GLOBALS.lock().await;
        let app = App::new(pool.clone());
        let owner = app.person("owner@acme.test").await;
        let project = sandbox_project(&app, &owner, "sandbox").await;
        switch(&pool, owner.id, true, "all").await;
        set_state(&pool, project, State::Running).await;
        let (_, body) = app.get(&format!("/api/projects/{project}/sandbox"), &owner).await;
        assert_eq!((body["preview_url"].as_str(), &body["preview_grant"]), (Some(PREVIEW), &json!(null)));
    }
}
