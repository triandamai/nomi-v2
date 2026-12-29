//! Keeps operational logs only as long as the Privacy Policy says: the crew's activity log
//! (`agent_events`: tools called, steps taken, what each turn did) is deleted once it's older than
//! the limit, 180 days unless `AGENT_EVENTS_RETENTION_DAYS` sets another (7 days at the least).
//! Once a day, in batches, so a long backlog never holds a long lock.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

/// How long the activity log is kept unless configured otherwise.
pub const DEFAULT_RETENTION_DAYS: i64 = 180;
/// How long raw product analytics UI events are kept.
pub const PRODUCT_EVENTS_RETENTION_DAYS: i64 = 90;
pub const AGENT_STEPS_RETENTION_DAYS: i64 = 30;
/// How long sandboxes' history and the reasons turns went badly are kept (Admin → Observability).
pub const OBSERVABILITY_RETENTION_DAYS: i64 = 30;
/// Below this, a configured limit is taken for a mistake.
const MIN_RETENTION_DAYS: i64 = 7;
/// Rows deleted per statement.
const BATCH: i64 = 5_000;
/// How often the loop looks.
const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// The limit from the environment's value, or the default when it's missing or not sensible.
pub fn retention_days(configured: Option<&str>) -> i64 {
    configured.and_then(|value| value.trim().parse::<i64>().ok()).filter(|days| *days >= MIN_RETENTION_DAYS).unwrap_or(DEFAULT_RETENTION_DAYS)
}

/// Deletes activity older than `days` before `now`, `batch` rows at a time, and says how many went.
pub async fn run_once(pool: &PgPool, now: DateTime<Utc>, days: i64, batch: i64) -> Result<u64, sqlx::Error> {
    let cutoff = now - chrono::Duration::days(days);
    let mut removed = 0;
    loop {
        let done = sqlx::query("DELETE FROM agent_events WHERE id IN (SELECT id FROM agent_events WHERE created_at < $1 LIMIT $2)")
            .bind(cutoff)
            .bind(batch)
            .execute(pool)
            .await?
            .rows_affected();
        removed += done;
        if done < batch as u64 {
            return Ok(removed);
        }
    }
}

/// Deletes raw product analytics events older than `days` before `now` in batches.
pub async fn prune_product_events(pool: &PgPool, now: DateTime<Utc>, days: i64, batch: i64) -> Result<u64, sqlx::Error> {
    let cutoff = now - chrono::Duration::days(days);
    let mut removed = 0;
    loop {
        let done = sqlx::query("DELETE FROM product_events WHERE id IN (SELECT id FROM product_events WHERE created_at < $1 LIMIT $2)")
            .bind(cutoff)
            .bind(batch)
            .execute(pool)
            .await?
            .rows_affected();
        removed += done;
        if done < batch as u64 {
            return Ok(removed);
        }
    }
}

pub async fn prune_agent_steps(pool: &PgPool, now: DateTime<Utc>, days: i64, batch: i64) -> Result<u64, sqlx::Error> {
    let cutoff = now - chrono::Duration::days(days);
    let mut removed = 0;
    loop {
        let done = sqlx::query("DELETE FROM agent_steps WHERE seq IN (SELECT seq FROM agent_steps WHERE created_at < $1 LIMIT $2)")
            .bind(cutoff)
            .bind(batch)
            .execute(pool)
            .await?
            .rows_affected();
        removed += done;
        if done < batch as u64 {
            return Ok(removed);
        }
    }
}

/// Deletes sandbox history and turn problems older than `days` before `now` in batches.
pub async fn prune_observability(pool: &PgPool, now: DateTime<Utc>, days: i64, batch: i64) -> Result<u64, sqlx::Error> {
    let cutoff = now - chrono::Duration::days(days);
    let mut removed = 0;
    for delete in [
        "DELETE FROM sandbox_events WHERE id IN (SELECT id FROM sandbox_events WHERE created_at < $1 LIMIT $2)",
        "DELETE FROM turn_problems WHERE id IN (SELECT id FROM turn_problems WHERE created_at < $1 LIMIT $2)",
    ] {
        loop {
            let done = sqlx::query(delete).bind(cutoff).bind(batch).execute(pool).await?.rows_affected();
            removed += done;
            if done < batch as u64 {
                break;
            }
        }
    }
    Ok(removed)
}

pub async fn run(pool: PgPool) {
    let days = retention_days(std::env::var("AGENT_EVENTS_RETENTION_DAYS").ok().as_deref());
    tracing::info!(days, "retention worker: started");
    loop {
        match run_once(&pool, Utc::now(), days, BATCH).await {
            Ok(0) => {}
            Ok(removed) => tracing::info!(removed, days, "retention worker: old activity deleted"),
            Err(e) => tracing::error!(error = %e, "retention worker: pass failed"),
        }
        match prune_product_events(&pool, Utc::now(), PRODUCT_EVENTS_RETENTION_DAYS, BATCH).await {
            Ok(0) => {}
            Ok(removed) => tracing::info!(removed, days = PRODUCT_EVENTS_RETENTION_DAYS, "retention worker: old product events deleted"),
            Err(e) => tracing::error!(error = %e, "retention worker: product events pass failed"),
        }
        match prune_agent_steps(&pool, Utc::now(), AGENT_STEPS_RETENTION_DAYS, BATCH).await {
            Ok(0) => {}
            Ok(removed) => tracing::info!(removed, days = AGENT_STEPS_RETENTION_DAYS, "retention worker: old agent steps deleted"),
            Err(e) => tracing::error!(error = %e, "retention worker: agent steps pass failed"),
        }
        match prune_observability(&pool, Utc::now(), OBSERVABILITY_RETENTION_DAYS, BATCH).await {
            Ok(0) => {}
            Ok(removed) => tracing::info!(removed, days = OBSERVABILITY_RETENTION_DAYS, "retention worker: old sandbox history and turn problems deleted"),
            Err(e) => tracing::error!(error = %e, "retention worker: observability pass failed"),
        }
        tokio::time::sleep(INTERVAL).await;
    }
}
