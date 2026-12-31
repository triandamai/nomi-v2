//! The per-project sandbox rows the reconciler works from.

use crate::support;
use chrono::{Duration, Utc};
use nomi_server::sandbox_store::{self as store, Desired, State};
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

const PROVIDER: &str = "boat";
/// Rows claimed per call in these tests.
const CLAIM_LIMIT: i64 = 10;
/// A runner check-in older than this is stale for the idle tests.
const IDLE_SECS: u64 = 600;
/// How long ago a stale check-in happened.
const STALE_AGE_SECS: i64 = 3600;
/// How long ago a recent check-in happened.
const RECENT_AGE_SECS: i64 = 5;

async fn project(pool: &PgPool, name: &str) -> Uuid {
    let app = App::new(pool.clone());
    let owner = app.person(&format!("{name}@sandbox.test")).await;
    app.project(&owner, name).await.0
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM project_sandboxes").fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn want_running_creates_row_once(pool: PgPool) {
    let p = project(&pool, "one").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    assert_eq!(count(&pool).await, 1);
    let rows = {
        let mut tx = pool.begin().await.unwrap();
        let rows = store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap();
        tx.rollback().await.unwrap();
        rows
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].desired, Desired::Running);
    assert_eq!(rows[0].state, State::None);
    assert_eq!(rows[0].provider, PROVIDER);
}

#[sqlx::test(migrations = "../../migrations")]
async fn claim_due_skips_rows_locked_by_another_claimer(pool: PgPool) {
    let p = project(&pool, "two").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut first = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut first, CLAIM_LIMIT).await.unwrap().len(), 1);
    let mut second = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut second, CLAIM_LIMIT).await.unwrap().is_empty());
    first.rollback().await.unwrap();
    second.rollback().await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn claim_due_honours_retry_at(pool: PgPool) {
    let p = project(&pool, "three").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    store::record_attempt_failure(&mut conn, p, Utc::now() + Duration::hours(1), "boom").await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().is_empty());
    tx.rollback().await.unwrap();

    store::record_attempt_failure(&mut conn, p, Utc::now() - Duration::seconds(1), "boom").await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    let rows = store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].attempts, 2);

    store::set_state(&mut conn, p, State::Running, None).await.unwrap();
    let (attempts, retry): (i32, Option<chrono::DateTime<Utc>>) =
        sqlx::query_as("SELECT attempts, retry_at FROM project_sandboxes WHERE project_id = $1").bind(p).fetch_one(&pool).await.unwrap();
    assert_eq!((attempts, retry), (0, None));
}

#[sqlx::test(migrations = "../../migrations")]
async fn idle_candidates_excludes_projects_with_pending_runs(pool: PgPool) {
    let p = project(&pool, "four").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now() - make_interval(secs => $2) WHERE project_id = $1")
        .bind(p).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    assert_eq!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap(), vec![p]);
    sqlx::query("INSERT INTO project_runs (project_id, command) VALUES ($1, 'npm')").bind(p).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn idle_candidates_excludes_recent_activity(pool: PgPool) {
    let p = project(&pool, "five").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now() - make_interval(secs => $2) WHERE project_id = $1")
        .bind(p).bind(RECENT_AGE_SECS as f64).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn idle_candidates_keep_a_sandbox_koda_woke_or_just_used(pool: PgPool) {
    let p = project(&pool, "koda").await;
    let mut conn = pool.acquire().await.unwrap();
    // Koda woke it a moment ago and no page is open: no command is queued yet.
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty(), "a fresh wake is not idle");
    // Long after the wake, but its last command finished a moment ago: still within the grace.
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now() - make_interval(secs => $2) WHERE project_id = $1")
        .bind(p).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_runs (project_id, command, status, finished_at, ran_in_sandbox) VALUES ($1, 'npm', 'done', now(), true)").bind(p).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty(), "a command just finished");
    // And once that command is old too, it is idle.
    sqlx::query("UPDATE project_runs SET finished_at = now() - make_interval(secs => $2) WHERE project_id = $1").bind(p).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    assert_eq!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap(), vec![p]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn idle_candidates_keep_a_sandbox_up_while_the_crew_works_with_no_page_open(pool: PgPool) {
    let app = App::new(pool.clone());
    let owner = app.person("crew-works@sandbox.test").await;
    let (p, session) = app.project(&owner, "crew-works").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now() - make_interval(secs => $2) WHERE project_id = $1")
        .bind(p).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    let turn: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, claimed_at, lease_until) \
         VALUES ($1, $2, 'make the header blue', 'processing', now() - make_interval(secs => $3), now() + interval '2 minutes') RETURNING id",
    )
    .bind(session).bind(Uuid::new_v4()).bind(STALE_AGE_SECS as f64).fetch_one(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty(), "Koda is still working, with no page open and no command for an hour");

    sqlx::query("UPDATE turn_jobs SET lease_until = now() - interval '1 minute' WHERE id = $1").bind(turn).execute(&pool).await.unwrap();
    assert_eq!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap(), vec![p], "a turn whose worker is gone keeps nothing up");

    sqlx::query("UPDATE turn_jobs SET lease_until = NULL, claimed_at = now() WHERE id = $1").bind(turn).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty(), "a turn claimed without a lease a moment ago is work");

    sqlx::query("UPDATE turn_jobs SET status = 'completed', completed_at = now(), lease_until = NULL WHERE id = $1").bind(turn).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty(), "the turn just finished: the grace still runs");

    sqlx::query("UPDATE turn_jobs SET completed_at = now() - make_interval(secs => $2) WHERE id = $1").bind(turn).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    assert_eq!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap(), vec![p], "after the grace the sandbox stops");
}

#[sqlx::test(migrations = "../../migrations")]
async fn closing_the_page_drops_the_cooldown_of_an_errored_row(pool: PgPool) {
    let p = project(&pool, "cooled").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    store::enter_cooldown(&mut conn, p, Utc::now() + chrono::Duration::minutes(30), "boom").await.unwrap();
    store::want_stopped(&mut conn, p).await.unwrap();
    let retry: Option<chrono::DateTime<Utc>> = sqlx::query_scalar("SELECT retry_at FROM project_sandboxes WHERE project_id = $1").bind(p).fetch_one(&pool).await.unwrap();
    assert_eq!(retry, None, "the stop isn't held back by the cooldown");
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut tx, 10).await.unwrap().len(), 1);
    tx.rollback().await.unwrap();
    // The kill switch does the same.
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    store::enter_cooldown(&mut conn, p, Utc::now() + chrono::Duration::minutes(30), "boom").await.unwrap();
    store::want_all_stopped(&mut conn).await.unwrap();
    let retry: Option<chrono::DateTime<Utc>> = sqlx::query_scalar("SELECT retry_at FROM project_sandboxes WHERE project_id = $1").bind(p).fetch_one(&pool).await.unwrap();
    assert_eq!(retry, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_a_project_cascades_the_row(pool: PgPool) {
    let p = project(&pool, "six").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("DELETE FROM projects WHERE id = $1").bind(p).execute(&pool).await.unwrap();
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn overlapping_claims_do_not_both_walk_a_row(pool: PgPool) {
    let p = project(&pool, "seven").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut first = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut first, CLAIM_LIMIT).await.unwrap().len(), 1);
    first.commit().await.unwrap();
    // The first claimer's transaction is over but its walk is still going: the lease holds.
    let mut second = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut second, CLAIM_LIMIT).await.unwrap().is_empty());
    second.rollback().await.unwrap();

    store::release(&mut conn, p).await.unwrap();
    let mut third = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut third, CLAIM_LIMIT).await.unwrap().len(), 1);
    third.rollback().await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn want_running_clears_backoff_on_a_settled_row_but_not_an_in_flight_lease(pool: PgPool) {
    let p = project(&pool, "backoff").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let retry_at = || async { sqlx::query_scalar::<_, Option<chrono::DateTime<Utc>>>("SELECT retry_at FROM project_sandboxes WHERE project_id = $1").bind(p).fetch_one(&pool).await.unwrap() };
    let set = |state: &'static str, desired: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query("UPDATE project_sandboxes SET state = $2, desired = $3, retry_at = now() + interval '1 hour' WHERE project_id = $1").bind(p).bind(state).bind(desired).execute(&pool).await.unwrap();
        }
    };

    // Settled, desired flips: the user's open/close drops the leftover backoff.
    set("stopped", "stopped").await;
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    assert!(retry_at().await.is_none());
    set("running", "running").await;
    store::want_stopped(&mut conn, p).await.unwrap();
    assert!(retry_at().await.is_none());

    // In flight: backoff stays (the walk lease is separate), even when desired flips.
    set("starting", "stopped").await;
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    assert!(retry_at().await.is_some());
    set("stopping", "running").await;
    store::want_stopped(&mut conn, p).await.unwrap();
    assert!(retry_at().await.is_some());
}

#[sqlx::test(migrations = "../../migrations")]
async fn check_in_does_not_clear_backoff_on_an_error_row(pool: PgPool) {
    let p = project(&pool, "errored").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET state = 'error', retry_at = now() + interval '1 hour' WHERE project_id = $1").bind(p).execute(&pool).await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().is_empty());
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn repeated_want_running_keeps_the_walk_lease(pool: PgPool) {
    let p = project(&pool, "lease").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().len(), 1);
    tx.commit().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().is_empty());
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_flips_during_a_walk_do_not_release_the_lease(pool: PgPool) {
    let p = project(&pool, "flips").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().len(), 1);
    tx.commit().await.unwrap();
    store::want_stopped(&mut conn, p).await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().is_empty());
    tx.rollback().await.unwrap();
    // Once the walk lets go, the row is due again.
    store::release(&mut conn, p).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(store::claim_due(&mut tx, CLAIM_LIMIT).await.unwrap().len(), 1);
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn saved_errors_never_keep_a_url_token_or_signature(pool: PgPool) {
    let p = project(&pool, "redact").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    let leaky = "dev server failed at https://x-5173.on.boat.dev/?_token=prevsecret (signed https://s3.test/u?X-Sig=sigsecret)";
    let last = || async {
        let e: Option<String> = sqlx::query_scalar("SELECT last_error FROM project_sandboxes WHERE project_id = $1").bind(p).fetch_one(&pool).await.unwrap();
        e.unwrap_or_default()
    };
    store::set_state(&mut conn, p, State::Error, Some(leaky)).await.unwrap();
    let saved = last().await;
    assert!(!saved.contains("prevsecret") && saved.contains("x-5173.on.boat.dev"), "{saved}");
    store::record_attempt_failure(&mut conn, p, Utc::now(), leaky).await.unwrap();
    assert!(!last().await.contains("sigsecret"));
    store::enter_cooldown(&mut conn, p, Utc::now(), leaky).await.unwrap();
    assert!(!last().await.contains("prevsecret"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn browser_runs_do_not_keep_the_sandbox_awake(pool: PgPool) {
    let p = project(&pool, "browser-runs").await;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, p, PROVIDER).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now() - make_interval(secs => $2) WHERE project_id = $1")
        .bind(p).bind(STALE_AGE_SECS as f64).execute(&pool).await.unwrap();
    // The person works in the browser: its page is online and runs Koda's commands.
    sqlx::query("UPDATE projects SET runner_seen_at = now() WHERE id = $1").bind(p).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_runs (project_id, command, status, finished_at) VALUES ($1, 'npm', 'done', now())").bind(p).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_runs (project_id, command, status, started_at) VALUES ($1, 'npm', 'running', now())").bind(p).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_runs (project_id, command) VALUES ($1, 'npm')").bind(p).execute(&pool).await.unwrap();
    assert_eq!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap(), vec![p], "the browser's commands are not the sandbox's activity");
    // A command the sandbox itself is running does keep it up.
    sqlx::query("INSERT INTO project_runs (project_id, command, status, started_at, ran_in_sandbox) VALUES ($1, 'npm', 'running', now(), true)").bind(p).execute(&pool).await.unwrap();
    assert!(store::idle_candidates(&mut conn, IDLE_SECS).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn retiring_nirvana_drops_its_saved_settings_and_falls_back_to_the_default(pool: PgPool) {
    for (section, field, value) in [
        ("sandbox", "provider", "nirvana"),
        ("sandbox", "nirvana_vm_id", "vm-1"),
        ("sandbox", "nirvana_enabled", "on"),
        ("sandbox", "api_key", "boat-key"),
        ("build_runner", "primary", "nirvana"),
        ("build_runner", "nirvana_enabled", "on"),
        ("build_runner", "boat_enabled", "on"),
    ] {
        sqlx::query("INSERT INTO app_config (section, field, value) VALUES ($1, $2, $3)").bind(section).bind(field).bind(value).execute(&pool).await.unwrap();
    }
    sqlx::query("UPDATE app_config SET value = 'fly' WHERE section = 'sandbox' AND field = 'provider'").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO app_config (section, field, value) VALUES ('hosting', 'nirvana_note', 'kept')").execute(&pool).await.unwrap();

    sqlx::raw_sql(include_str!("../../../../migrations/0250_retire_nirvana.sql")).execute(&pool).await.unwrap();

    let left: Vec<(String, String, String)> =
        sqlx::query_as("SELECT section, field, value FROM app_config ORDER BY section, field").fetch_all(&pool).await.unwrap();
    assert_eq!(
        left,
        vec![
            ("build_runner".into(), "boat_enabled".into(), "on".into()),
            ("hosting".into(), "nirvana_note".into(), "kept".into()),
            ("sandbox".into(), "api_key".into(), "boat-key".into()),
            ("sandbox".into(), "provider".into(), "fly".into()),
        ],
        "only Nirvana's own settings go; another provider's choice stays"
    );

    sqlx::query("UPDATE app_config SET value = 'nirvana' WHERE section = 'sandbox' AND field = 'provider'").execute(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../../../migrations/0250_retire_nirvana.sql")).execute(&pool).await.unwrap();
    let provider: Option<String> = sqlx::query_scalar("SELECT value FROM app_config WHERE section = 'sandbox' AND field = 'provider'").fetch_optional(&pool).await.unwrap();
    assert_eq!(provider, None, "a sandbox that chose Nirvana falls back to the default provider");
}
