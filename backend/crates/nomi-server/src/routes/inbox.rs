use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use super::orgs::{self, MyInvite};
use super::project_transfers::{self, TransferRequest};
use super::publish_requests::{self, WaitingPublish};
use crate::app::AppState;

type ApiError = (StatusCode, String);

const LIST_LIMIT: i64 = 200;

const WAITING_APPROVALS: &str = "FROM agent_sessions a \
     JOIN channel_identities ci ON ci.id = a.sender_channel_identity_id \
     JOIN messages m ON m.id = (a.state->>'pending_approval_message_id')::uuid \
     JOIN sessions s ON s.id = a.session_id \
     WHERE ci.user_id = $1 AND a.status IN ('active', 'awaiting_approval') \
       AND (a.state->>'paused_for_approval')::boolean = true \
       AND m.content_blocks->0->>'status' = 'pending'";

#[derive(Serialize, sqlx::FromRow)]
pub struct WaitingApproval {
    pub session_id: Uuid,
    pub message_id: Uuid,
    pub chat: Option<String>,
    pub agent: String,
    pub agent_name: Option<String>,
    pub tool_name: Option<String>,
    pub description: Option<String>,
    pub input: Option<Value>,
    pub at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct InboxRequests {
    pub approvals: Vec<WaitingApproval>,
    pub publish_requests: Vec<WaitingPublish>,
    pub invites: Vec<MyInvite>,
    pub transfers: Vec<TransferRequest>,
    pub count: i64,
}

fn internal(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "failed to load what waits on the person");
    (StatusCode::INTERNAL_SERVER_ERROR, "failed to load requests".to_string())
}

async fn waiting_approvals(pool: &sqlx::PgPool, user_id: Uuid) -> Result<Vec<WaitingApproval>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT a.session_id, m.id AS message_id, s.title AS chat, a.agent_type AS agent, m.agent_display_name AS agent_name, \
                m.content_blocks->0->>'tool_name' AS tool_name, m.content_blocks->0->>'description' AS description, \
                m.content_blocks->0->'input' AS input, m.created_at AS at \
         {WAITING_APPROVALS} ORDER BY m.created_at DESC LIMIT $2"
    ))
    .bind(user_id)
    .bind(LIST_LIMIT)
    .fetch_all(pool)
    .await
}

pub(crate) async fn count_waiting(pool: &sqlx::PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    let publishes = publish_requests::WAITING_ON_ADMIN;
    let invites = orgs::OPEN_INVITES;
    let transfers = project_transfers::WAITING_ON_OWNER;
    sqlx::query_scalar(&format!(
        "SELECT (SELECT count(*) {WAITING_APPROVALS}) + (SELECT count(*) {publishes}) + (SELECT count(*) {invites}) \
              + (SELECT count(*) {transfers})"
    ))
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn requests(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<InboxRequests>, ApiError> {
    let pool = &state.pool;
    let person = claims.sub;
    let (approvals, publish_requests, invites, transfers, count) = tokio::try_join!(
        waiting_approvals(pool, person),
        publish_requests::waiting_on(pool, person, LIST_LIMIT),
        orgs::open_invites(pool, person),
        project_transfers::waiting_on(pool, person, LIST_LIMIT),
        count_waiting(pool, person),
    )
    .map_err(internal)?;
    Ok(Json(InboxRequests { approvals, publish_requests, invites, transfers, count }))
}
