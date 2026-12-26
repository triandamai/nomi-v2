use std::future::Future;
use std::time::Duration;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use nomi_agent_core::build::{Delivery, Mode, Origin};
use nomi_agent_core::{handover, TurnError};

use crate::lease::Renewing;

pub const LEASE: Duration = Duration::from_secs(60);
const RENEW_EVERY: Duration = Duration::from_secs(15);
pub(crate) const MAX_ATTEMPTS: i32 = 3;
pub(crate) const UNLEASED_GRACE: Duration = Duration::from_secs(120);
pub(crate) const SERVERS_STOPPED: &str = "its servers stopped before it finished";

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
    Approvals,
}

impl Jobs {
    fn table(self) -> &'static str {
        match self {
            Jobs::Turns => "turn_jobs",
            Jobs::Delegations => "agent_delegations",
            Jobs::Approvals => "approval_resumes",
        }
    }

    fn channel(self) -> &'static str {
        match self {
            Jobs::Turns => "turn_jobs_channel",
            Jobs::Delegations => "agent_delegations_channel",
            Jobs::Approvals => "approval_resumes_channel",
        }
    }
}

pub async fn give_back(pool: &PgPool, jobs: Jobs, job_id: Uuid, attempt: i32) -> Result<(), sqlx::Error> {
    let sql = format!(
        "WITH back AS (UPDATE {} SET status = 'pending', claimed_at = NULL, lease_until = NULL, attempts = attempts - 1 \
         WHERE id = $1 AND attempts = $3 AND status = 'processing' RETURNING id) SELECT pg_notify($2, id::text) FROM back",
        jobs.table()
    );
    sqlx::query(&sql).bind(job_id).bind(jobs.channel()).bind(attempt).execute(pool).await.map(|_| ())
}

pub struct KeptLease {
    pool: PgPool,
    jobs: Jobs,
    job_id: Uuid,
    attempt: i32,
    renewing: Renewing,
}

impl KeptLease {
    pub async fn while_held<T>(&self, work: impl Future<Output = T> + Unpin) -> Option<T> {
        let done = self.renewing.while_held(work).await;
        if done.is_none() {
            tracing::warn!(job_id = %self.job_id, attempt = self.attempt, "a job went to another server while this one ran it: stopping here");
        }
        done
    }

    pub async fn still_ours(&self) -> bool {
        renew(self.pool.clone(), self.jobs, self.job_id, self.attempt).await.unwrap_or(false)
    }
}

pub fn keep_lease(pool: &PgPool, jobs: Jobs, job_id: Uuid, attempt: i32) -> KeptLease {
    let renewing = Renewing::start(LEASE, RENEW_EVERY, {
        let pool = pool.clone();
        move || renew(pool.clone(), jobs, job_id, attempt)
    });
    KeptLease { pool: pool.clone(), jobs, job_id, attempt, renewing }
}

async fn renew(pool: PgPool, jobs: Jobs, job_id: Uuid, attempt: i32) -> Result<bool, sqlx::Error> {
    let sql = format!(
        "UPDATE {} SET lease_until = CASE WHEN status = 'processing' AND lease_until IS NOT NULL THEN now() + make_interval(secs => $2) END \
         WHERE id = $1 AND attempts = $3 AND status NOT IN ('pending', 'failed')",
        jobs.table()
    );
    let renewed = sqlx::query(&sql).bind(job_id).bind(LEASE.as_secs_f64()).bind(attempt).execute(&pool).await?;
    Ok(renewed.rows_affected() == 1)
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
    let mut gave_up: Vec<LostJob> = sqlx::query_as(&format!(
        "UPDATE {table} SET status = 'failed', completed_at = now(), lease_until = NULL, error = $2 \
         WHERE status = 'processing' AND lease_until < now() AND attempts >= $1 RETURNING id, session_id"
    ))
    .bind(MAX_ATTEMPTS)
    .bind(SERVERS_STOPPED)
    .fetch_all(pool)
    .await?;
    if matches!(jobs, Jobs::Turns) {
        gave_up.extend(give_up_unleased_turns(pool).await?);
    }
    Ok(Reclaimed { again, gave_up })
}

async fn give_up_unleased_turns(pool: &PgPool) -> Result<Vec<LostJob>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE turn_jobs SET status = 'failed', completed_at = now(), error = $2 \
         WHERE status = 'processing' AND lease_until IS NULL AND attempts = 0 AND claimed_at < now() - make_interval(secs => $1) RETURNING id, session_id",
    )
    .bind((crate::turn_time_limit().await + UNLEASED_GRACE).as_secs_f64())
    .bind(SERVERS_STOPPED)
    .fetch_all(pool)
    .await
}

pub struct ClaimedJob {
    pub id: Uuid,
    pub attempt: i32,
    pub session_id: Uuid,
    pub sender_channel_identity_id: Uuid,
    pub text: String,
    pub org_id_hint: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ask {
    pub mode: Option<Mode>,
    pub delivery: Delivery,
    pub origin: Origin,
    pub message_id: Option<Uuid>,
}

pub async fn enqueue(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    text: &str,
    org_id_hint: Option<Uuid>,
) -> Result<Uuid, TurnError> {
    enqueue_ask(tx, session_id, sender_channel_identity_id, text, org_id_hint, Ask::default()).await
}

pub async fn enqueue_ask(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    text: &str,
    org_id_hint: Option<Uuid>,
    ask: Ask,
) -> Result<Uuid, TurnError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, org_id_hint, lane, mode, delivery, origin, message_id) \
         VALUES ($1, $2, $3, $4, CASE WHEN chat_project($1) IS NULL THEN 'chat' ELSE 'build' END, \
                 COALESCE($5, (SELECT chat_mode FROM projects WHERE session_id = $1 ORDER BY created_at DESC LIMIT 1), 'build'), $6, $7, $8) RETURNING id",
    )
    .bind(session_id)
    .bind(sender_channel_identity_id)
    .bind(text)
    .bind(org_id_hint)
    .bind(ask.mode)
    .bind(ask.delivery)
    .bind(ask.origin)
    .bind(ask.message_id)
    .fetch_one(&mut **tx)
    .await?;
    nomi_agent_core::journey::prompted(&mut **tx, session_id, id).await?;

    sqlx::query("SELECT pg_notify('turn_jobs_channel', $1)")
        .bind(id.to_string())
        .execute(&mut **tx)
        .await?;

    Ok(id)
}

pub async fn claim_next(pool: &PgPool, lane: Lane) -> Result<Option<ClaimedJob>, TurnError> {
    if handover::requested() {
        return Ok(None);
    }
    let row: Option<(Uuid, i32, Uuid, Uuid, String, Option<Uuid>)> = sqlx::query_as(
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
         RETURNING id, attempts, session_id, sender_channel_identity_id, text, org_id_hint",
    )
    .bind(LEASE.as_secs_f64())
    .bind(lane)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id, attempt, session_id, sender_channel_identity_id, text, org_id_hint)| ClaimedJob {
        id,
        attempt,
        session_id,
        sender_channel_identity_id,
        text,
        org_id_hint,
    }))
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, sqlx::FromRow)]
pub struct Waiting {
    pub lane: String,
    pub people: i64,
    pub longest_seconds: i64,
}

pub async fn waiting(pool: &PgPool) -> Result<Vec<Waiting>, sqlx::Error> {
    sqlx::query_as(
        "WITH waiting AS ( \
             SELECT lane, session_id, created_at FROM turn_jobs j WHERE status = 'pending' \
                AND NOT EXISTS (SELECT 1 FROM turn_jobs r WHERE r.session_id = j.session_id AND r.status = 'processing') \
             UNION ALL \
             SELECT 'background', session_id, created_at FROM agent_delegations d WHERE status = 'pending' \
                AND NOT EXISTS (SELECT 1 FROM agent_delegations busy WHERE busy.session_id = d.session_id \
                                  AND busy.target_agent_type = d.target_agent_type AND busy.status = 'processing') \
         ) \
         SELECT l.lane, COUNT(DISTINCT w.session_id) AS people, \
                COALESCE(EXTRACT(EPOCH FROM now() - MIN(w.created_at)), 0)::bigint AS longest_seconds \
         FROM unnest(ARRAY['chat', 'build', 'background']) WITH ORDINALITY AS l(lane, place) LEFT JOIN waiting w ON w.lane = l.lane \
         GROUP BY l.lane, l.place ORDER BY l.place",
    )
    .fetch_all(pool)
    .await
}

pub async fn is_own_fix(pool: &PgPool, job: Uuid) -> Result<bool, sqlx::Error> {
    let origin: Option<Origin> = sqlx::query_scalar("SELECT origin FROM turn_jobs WHERE id = $1").bind(job).fetch_optional(pool).await?;
    Ok(origin == Some(Origin::SelfFix))
}

pub async fn lane_of(pool: &PgPool, job_id: Uuid) -> Result<Lane, sqlx::Error> {
    let lane: Option<Lane> = sqlx::query_scalar("SELECT lane FROM turn_jobs WHERE id = $1").bind(job_id).fetch_optional(pool).await?;
    Ok(lane.unwrap_or(Lane::Chat))
}

pub async fn mark_completed(pool: &PgPool, job_id: Uuid, attempt: i32) -> Result<bool, TurnError> {
    let ended = sqlx::query("UPDATE turn_jobs SET status = 'completed', completed_at = now() WHERE id = $1 AND attempts = $2 AND status <> 'pending'")
        .bind(job_id)
        .bind(attempt)
        .execute(pool)
        .await?;
    Ok(ended.rows_affected() == 1)
}

pub async fn is_free(pool: &PgPool, job: Uuid) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query_scalar("SELECT free FROM turn_jobs WHERE id = $1").bind(job).fetch_optional(pool).await?.unwrap_or(false))
}

pub async fn mark_failed(pool: &PgPool, job_id: Uuid, attempt: i32, error: &str) -> Result<bool, TurnError> {
    let ended = sqlx::query("UPDATE turn_jobs SET status = 'failed', completed_at = now(), error = $3 WHERE id = $1 AND attempts = $2 AND status <> 'pending'")
        .bind(job_id)
        .bind(attempt)
        .bind(error)
        .execute(pool)
        .await?;
    Ok(ended.rows_affected() == 1)
}
