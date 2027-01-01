//! Operational logs are kept for a limited time, as the Privacy Policy says: the crew's activity
//! log (`agent_events`) goes after 180 days unless configured otherwise.

use chrono::{Duration, Utc};
use nomi_worker::retention_worker::{prune_agent_steps, prune_observability, AGENT_STEPS_RETENTION_DAYS, OBSERVABILITY_RETENTION_DAYS,
    prune_product_events, retention_days, run_once, DEFAULT_RETENTION_DAYS,
    PRODUCT_EVENTS_RETENTION_DAYS,
};
use sqlx::PgPool;

async fn event(pool: &PgPool, days_ago: i64) {
    sqlx::query("INSERT INTO agent_events (event_type, created_at) VALUES ('ToolCalled', now() - make_interval(days => $1))")
        .bind(days_ago as i32)
        .execute(pool)
        .await
        .unwrap();
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM agent_events").fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn events_older_than_the_limit_go_and_newer_ones_stay(pool: PgPool) {
    for days in [0, 10, 179, 181, 400] {
        event(&pool, days).await;
    }
    let removed = run_once(&pool, Utc::now(), DEFAULT_RETENTION_DAYS, 2).await.unwrap();
    assert_eq!(removed, 2, "in batches of two, until none is left");
    assert_eq!(count(&pool).await, 3);
    let oldest: chrono::DateTime<Utc> = sqlx::query_scalar("SELECT min(created_at) FROM agent_events").fetch_one(&pool).await.unwrap();
    assert!(oldest > Utc::now() - Duration::days(180));
    assert_eq!(run_once(&pool, Utc::now(), DEFAULT_RETENTION_DAYS, 2).await.unwrap(), 0, "a second pass has nothing to do");
}

#[sqlx::test(migrations = "../../migrations")]
async fn many_old_events_go_in_several_batches(pool: PgPool) {
    sqlx::query("INSERT INTO agent_events (event_type, created_at) SELECT 'ToolCalled', now() - interval '200 days' FROM generate_series(1, 25)").execute(&pool).await.unwrap();
    event(&pool, 1).await;
    assert_eq!(run_once(&pool, Utc::now(), DEFAULT_RETENTION_DAYS, 10).await.unwrap(), 25);
    assert_eq!(count(&pool).await, 1);
}

#[test]
fn the_limit_is_180_days_unless_set_to_a_sensible_number() {
    assert_eq!(DEFAULT_RETENTION_DAYS, 180);
    assert_eq!(retention_days(None), 180);
    assert_eq!(retention_days(Some("90")), 90);
    for unusable in ["", "0", "-5", "ninety", "6"] {
        assert_eq!(retention_days(Some(unusable)), 180, "{unusable:?} isn't used");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn product_events_older_than_90_days_are_pruned(pool: PgPool) {
    let user_id: uuid::Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    for days in [1, 45, 89, 95, 180] {
        sqlx::query(
            "INSERT INTO product_events (user_id, surface, event_name, viewport, created_at) \
             VALUES ($1, 'home', 'home.view', 'desktop', now() - make_interval(days => $2))",
        )
        .bind(user_id)
        .bind(days)
        .execute(&pool)
        .await
        .unwrap();
    }
    let removed = prune_product_events(&pool, Utc::now(), PRODUCT_EVENTS_RETENTION_DAYS, 2).await.unwrap();
    assert_eq!(removed, 2);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM product_events").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 3);
    assert_eq!(prune_product_events(&pool, Utc::now(), PRODUCT_EVENTS_RETENTION_DAYS, 2).await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_agents_steps_are_kept_for_30_days(pool: PgPool) {
    let org: uuid::Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let chat: uuid::Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', 'c') RETURNING id").bind(org).fetch_one(&pool).await.unwrap();
    for days in [1, 29, 31, 90] {
        sqlx::query("INSERT INTO agent_steps (session_id, agent_session_id, agent_type, turn_job_id, messages, created_at) VALUES ($1, $1, 'coding', $1, '[]', now() - make_interval(days => $2))")
            .bind(chat)
            .bind(days)
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(prune_agent_steps(&pool, Utc::now(), AGENT_STEPS_RETENTION_DAYS, 1).await.unwrap(), 2);
    sqlx::query("DELETE FROM sessions WHERE id = $1").bind(chat).execute(&pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM agent_steps").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0, "they go with the chat");
}

#[sqlx::test(migrations = "../../migrations")]
async fn sandbox_history_and_turn_problems_are_kept_for_30_days(pool: PgPool) {
    let org: uuid::Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(&pool).await.unwrap();
    let user: uuid::Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let session: uuid::Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', 'c') RETURNING id").bind(org).fetch_one(&pool).await.unwrap();
    let project: uuid::Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, org_id, session_id, name) VALUES ($1, $2, $3, 'roti') RETURNING id").bind(user).bind(org).bind(session).fetch_one(&pool).await.unwrap();
    for days in [0, 29, 31, 32, 90] {
        sqlx::query("INSERT INTO sandbox_events (project_id, provider, from_state, state, attempts, created_at) VALUES ($1, 'fly', 'none', 'starting', 0, now() - make_interval(days => $2))").bind(project).bind(days).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO turn_problems (session_id, agent_type, kind, detail, created_at) VALUES ($1, 'coding', 'no_answer', 'x', now() - make_interval(days => $2))").bind(session).bind(days).execute(&pool).await.unwrap();
    }
    assert_eq!(prune_observability(&pool, Utc::now(), OBSERVABILITY_RETENTION_DAYS, 2).await.unwrap(), 6, "in batches of two, until none is left");
    let left: (i64, i64) = sqlx::query_as("SELECT (SELECT count(*) FROM sandbox_events), (SELECT count(*) FROM turn_problems)").fetch_one(&pool).await.unwrap();
    assert_eq!(left, (2, 2));
}
