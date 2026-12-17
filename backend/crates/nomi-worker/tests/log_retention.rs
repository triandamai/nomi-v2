//! Operational logs are kept for a limited time, as the Privacy Policy says: the crew's activity
//! log (`agent_events`) goes after 180 days unless configured otherwise.

use chrono::{Duration, Utc};
use nomi_worker::retention_worker::{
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
