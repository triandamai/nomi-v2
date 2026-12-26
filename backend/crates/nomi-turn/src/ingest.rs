use sqlx::PgPool;
use uuid::Uuid;

use super::bootstrap;
use super::queue;
use nomi_agent_core::build::{Delivery, Mode};
use nomi_agent_core::build_intent::wants_plan;
use nomi_agent_core::TurnError;

#[derive(Debug, Clone, PartialEq)]
pub struct IngestResult {
    pub session_id: Uuid,
    pub sender_channel_identity_id: Uuid,
    pub user_message_id: Uuid,
    pub turn_job_id: Uuid,
}

pub async fn ingest_inbound_message(
    pool: &PgPool,
    channel: &str,
    chat_type: &str,
    chat_id: &str,
    sender_channel_user_id: &str,
    text: &str,
    org_id_hint: Option<Uuid>,
) -> Result<IngestResult, TurnError> {
    ingest_inbound_message_with(pool, channel, chat_type, chat_id, sender_channel_user_id, text, org_id_hint, Sent::default()).await
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Sent<'a> {
    pub left_out: Option<&'a serde_json::Value>,
    pub mode: Option<Mode>,
    pub when: Delivery,
}

#[allow(clippy::too_many_arguments)]
pub async fn ingest_inbound_message_with(
    pool: &PgPool,
    channel: &str,
    chat_type: &str,
    chat_id: &str,
    sender_channel_user_id: &str,
    text: &str,
    org_id_hint: Option<Uuid>,
    sent: Sent<'_>,
) -> Result<IngestResult, TurnError> {
    let bootstrap::BootstrapResult { sender_channel_identity_id, session_id, .. } =
        bootstrap::bootstrap_identity_and_session(pool, channel, chat_type, chat_id, sender_channel_user_id, org_id_hint)
            .await?;

    let mode = if wants_plan(text) { Some(Mode::Plan) } else { sent.mode };
    let mut tx = pool.begin().await?;

    let user_message_id: Uuid = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, left_out) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(session_id)
    .bind(sender_channel_identity_id)
    .bind(text)
    .bind(sent.left_out)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(mode) = mode {
        sqlx::query("UPDATE projects SET chat_mode = $2 WHERE session_id = $1 AND chat_mode <> $2").bind(session_id).bind(mode).execute(&mut *tx).await?;
    }
    let ask = queue::Ask { mode, delivery: sent.when, message_id: Some(user_message_id), ..queue::Ask::default() };
    let turn_job_id = queue::enqueue_ask(&mut tx, session_id, sender_channel_identity_id, text, org_id_hint, ask).await?;

    tx.commit().await?;

    Ok(IngestResult { session_id, sender_channel_identity_id, user_message_id, turn_job_id })
}

pub async fn insert_inbound_message(pool: &PgPool, session_id: Uuid, sender_channel_identity_id: Uuid, text: &str) -> Result<Uuid, TurnError> {
    let message_id = sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, $3) RETURNING id")
        .bind(session_id)
        .bind(sender_channel_identity_id)
        .bind(text)
        .fetch_one(pool)
        .await?;
    Ok(message_id)
}
