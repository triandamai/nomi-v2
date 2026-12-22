//! The engine side of stopping agents: a running turn checks between steps whether the user
//! has asked to stop it since it began.

use chrono::{DateTime, Utc};
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

/// The database's clock, so a turn's start time compares cleanly with `requested_at`
/// (`clock_timestamp()`, not `now()`, which is frozen for the length of a transaction).
pub async fn database_clock(conn: &mut PoolConnection<Postgres>) -> Result<DateTime<Utc>, sqlx::Error> {
    sqlx::query_scalar("SELECT clock_timestamp()").fetch_one(&mut **conn).await
}

pub async fn stop_agent_in_chat(conn: &mut sqlx::PgConnection, session_id: Uuid, agent_type: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH stopped AS ( \
             UPDATE agent_sessions a \
             SET status = 'cancelled', ended_at = now(), current_phase = 'waiting', current_phase_detail = NULL \
             FROM channel_identities ci \
             WHERE ci.id = a.sender_channel_identity_id AND a.session_id = $1 AND a.agent_type = $2 AND a.status = 'active' \
             RETURNING ci.user_id \
         ) \
         INSERT INTO agent_stop_requests (user_id, session_id, agent_type) SELECT DISTINCT user_id, $1, $2 FROM stopped WHERE user_id IS NOT NULL",
    )
    .bind(session_id)
    .bind(agent_type)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Whether a stop covering this turn was requested at or after `since`. A failed check reads
/// as "not stopped": a stop is a user convenience, never a reason to fail the turn.
pub async fn is_stop_requested(
    conn: &mut PoolConnection<Postgres>,
    user_id: Uuid,
    session_id: Uuid,
    agent_type: &str,
    since: DateTime<Utc>,
) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM agent_stop_requests \
         WHERE user_id = $1 AND (session_id IS NULL OR session_id = $2) \
           AND (agent_type IS NULL OR agent_type = $3) \
           AND (exempt_agent_type IS NULL OR exempt_agent_type <> $3) AND requested_at >= $4)",
    )
    .bind(user_id)
    .bind(session_id)
    .bind(agent_type)
    .bind(since)
    .fetch_one(&mut **conn)
    .await
    .unwrap_or(false)
}
