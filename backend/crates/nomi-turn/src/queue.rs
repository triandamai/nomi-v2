use std::time::Duration;

use sqlx::{PgPool, Postgres, Transaction};
use tokio::task::JoinHandle;
use uuid::Uuid;

use nomi_agent_core::{handover, TurnError};

pub const LEASE: Duration = Duration::from_secs(60);
const RENEW_EVERY: Duration = Duration::from_secs(15);
const MAX_ATTEMPTS: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
pub enum Lane {
    Chat,
    Build,
}

#[derive(Debug, Clone, Copy)]
pub enum Jobs {
    Turns,
    Delegations,
}

impl Jobs {
    fn table(self) -> &'static str {
        match self {
            Jobs::Turns => "turn_jobs",
            Jobs::Delegations => "agent_delegations",
        }
    }

    fn channel(self) -> &'static str {
        match self {
            Jobs::Turns => "turn_jobs_channel",
            Jobs::Delegations => "agent_delegations_channel",
        }
    }
}

pub async fn give_back(pool: &PgPool, jobs: Jobs, job_id: Uuid) -> Result<(), sqlx::Error> {
    let sql = format!(
        "WITH back AS (UPDATE {} SET status = 'pending', claimed_at = NULL, lease_until = NULL, attempts = attempts - 1 \
         WHERE id = $1 AND status = 'processing' RETURNING id) SELECT pg_notify($2, id::text) FROM back",
        jobs.table()
    );
    sqlx::query(&sql).bind(job_id).bind(jobs.channel()).execute(pool).await.map(|_| ())
}

pub struct KeptLease(JoinHandle<()>);

impl Drop for KeptLease {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub fn keep_lease(pool: &PgPool, jobs: Jobs, job_id: Uuid) -> KeptLease {
    let pool = pool.clone();
    KeptLease(tokio::spawn(async move {
        loop {
            tokio::time::sleep(RENEW_EVERY).await;
            if let Err(e) = renew(&pool, jobs, job_id).await {
                tracing::warn!(%job_id, error = %e, "couldn't renew a running job's lease; trying again");
            }
        }
    }))
}

pub async fn renew(pool: &PgPool, jobs: Jobs, job_id: Uuid) -> Result<(), sqlx::Error> {
    let sql = format!(
        "UPDATE {} SET lease_until = now() + make_interval(secs => $2) WHERE id = $1 AND status = 'processing' AND lease_until IS NOT NULL",
        jobs.table()
    );
    sqlx::query(&sql).bind(job_id).bind(LEASE.as_secs_f64()).execute(pool).await.map(|_| ())
}

#[derive(Debug, sqlx::FromRow)]
pub struct LostJob {
    pub id: Uuid,
    pub session_id: Uuid,
}

#[derive(Debug, Default)]
pub struct Reclaimed {
    pub again: u64,
    pub gave_up: Vec<LostJob>,
}

pub async fn reclaim_lost(pool: &PgPool, jobs: Jobs) -> Result<Reclaimed, sqlx::Error> {
    let table = jobs.table();
    let again = sqlx::query(&format!(
        "UPDATE {table} SET status = 'pending', claimed_at = NULL, lease_until = NULL WHERE status = 'processing' AND lease_until < now() AND attempts < $1"
    ))
    .bind(MAX_ATTEMPTS)
    .execute(pool)
    .await?
    .rows_affected();
    let gave_up = sqlx::query_as(&format!(
        "UPDATE {table} SET status = 'failed', completed_at = now(), lease_until = NULL, error = 'its servers stopped before it finished' \
         WHERE status = 'processing' AND lease_until < now() AND attempts >= $1 RETURNING id, session_id"
    ))
    .bind(MAX_ATTEMPTS)
    .fetch_all(pool)
    .await?;
    Ok(Reclaimed { again, gave_up })
}

pub struct ClaimedJob {
    pub id: Uuid,
    pub session_id: Uuid,
    pub sender_channel_identity_id: Uuid,
    pub text: String,
    pub org_id_hint: Option<Uuid>,
}

pub async fn enqueue(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    text: &str,
    org_id_hint: Option<Uuid>,
) -> Result<Uuid, TurnError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, org_id_hint, lane) \
         VALUES ($1, $2, $3, $4, CASE WHEN chat_project($1) IS NULL THEN 'chat' ELSE 'build' END) RETURNING id",
    )
    .bind(session_id)
    .bind(sender_channel_identity_id)
    .bind(text)
    .bind(org_id_hint)
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query("SELECT pg_notify('turn_jobs_channel', $1)")
        .bind(id.to_string())
        .execute(&mut **tx)
        .await?;

    Ok(id)
}

/// The lane's next pending job (moved up first, then the oldest), marked 'processing'. A chat with a turn still running is skipped, so
/// workers can run different chats at once while each chat's messages are answered in order.
pub async fn claim_next(pool: &PgPool, lane: Lane) -> Result<Option<ClaimedJob>, TurnError> {
    if handover::requested() {
        return Ok(None);
    }
    let row: Option<(Uuid, Uuid, Uuid, String, Option<Uuid>)> = sqlx::query_as(
        "WITH claimed AS ( \
             SELECT id FROM turn_jobs j \
             WHERE status = 'pending' AND lane = $2 \
               AND NOT EXISTS (SELECT 1 FROM turn_jobs r WHERE r.session_id = j.session_id AND r.status = 'processing') \
             ORDER BY priority DESC, created_at \
             FOR UPDATE SKIP LOCKED \
             LIMIT 1 \
         ) \
         UPDATE turn_jobs SET status = 'processing', claimed_at = now(), attempts = attempts + 1, lease_until = now() + make_interval(secs => $1) \
         WHERE id IN (SELECT id FROM claimed) \
         RETURNING id, session_id, sender_channel_identity_id, text, org_id_hint",
    )
    .bind(LEASE.as_secs_f64())
    .bind(lane)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id, session_id, sender_channel_identity_id, text, org_id_hint)| ClaimedJob {
        id,
        session_id,
        sender_channel_identity_id,
        text,
        org_id_hint,
    }))
}

pub async fn lane_of(pool: &PgPool, job_id: Uuid) -> Result<Lane, sqlx::Error> {
    let lane: Option<Lane> = sqlx::query_scalar("SELECT lane FROM turn_jobs WHERE id = $1").bind(job_id).fetch_optional(pool).await?;
    Ok(lane.unwrap_or(Lane::Chat))
}

pub async fn mark_completed(pool: &PgPool, job_id: Uuid) -> Result<(), TurnError> {
    sqlx::query("UPDATE turn_jobs SET status = 'completed', completed_at = now() WHERE id = $1")
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn mark_failed(pool: &PgPool, job_id: Uuid, error: &str) -> Result<(), TurnError> {
    sqlx::query("UPDATE turn_jobs SET status = 'failed', completed_at = now(), error = $2 WHERE id = $1")
        .bind(job_id)
        .bind(error)
        .execute(pool)
        .await?;
    Ok(())
}
