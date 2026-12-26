//! The asks waiting for the crew in a chat (Build together → Asks in line): two people, one
//! Koda, one change at a time. Who asked what, which one is running, which is next, and moving
//! one up to be answered next.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use nomi_agent_core::build::Delivery;
use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;

#[derive(Serialize)]
pub struct QueuedAsk {
    pub id: Uuid,
    pub message_id: Option<Uuid>,
    pub text: String,
    pub who: String,
    pub mine: bool,
    /// running, next or queued.
    pub state: &'static str,
    pub when: Delivery,
    pub created_at: DateTime<Utc>,
    /// When the worker picked the ask up; only a running ask has one.
    pub started_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Fixing {
    pub free: bool,
}

#[derive(Serialize)]
pub struct Queue {
    pub asks: Vec<QueuedAsk>,
    pub ahead: Option<i64>,
    pub fixing: Option<Fixing>,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    message_id: Option<Uuid>,
    text: String,
    who: String,
    user_id: Uuid,
    status: String,
    delivery: Delivery,
    created_at: DateTime<Utc>,
    claimed_at: Option<DateTime<Utc>>,
    joins_running: Option<bool>,
}

impl Row {
    fn when(&self) -> Delivery {
        match self.joins_running {
            Some(joins) if !joins || !nomi_agent_core::steer::is_for_the_builder(&self.text) => Delivery::After,
            _ => self.delivery,
        }
    }
}

pub async fn ahead_of(pool: &sqlx::PgPool, session_id: Uuid) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "WITH mine AS (SELECT lane, priority, created_at FROM turn_jobs WHERE session_id = $1 AND status = 'pending' ORDER BY priority DESC, created_at LIMIT 1) \
         SELECT (SELECT count(DISTINCT j.session_id) FROM turn_jobs j \
                 WHERE j.status = 'pending' AND j.lane = mine.lane AND j.session_id <> $1 AND (j.priority, mine.created_at) > (mine.priority, j.created_at) \
                   AND NOT EXISTS (SELECT 1 FROM turn_jobs r WHERE r.session_id = j.session_id AND r.status = 'processing')) \
         FROM mine WHERE NOT EXISTS (SELECT 1 FROM turn_jobs r WHERE r.session_id = $1 AND r.status = 'processing')",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await
}

async fn answer(state: &AppState, me: Uuid, session_id: Uuid) -> Result<Json<Queue>, (StatusCode, &'static str)> {
    let failed = |_: sqlx::Error| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load the queue");
    let asks = queue_of(&state.pool, me, session_id).await.map_err(failed)?;
    let ahead = ahead_of(&state.pool, session_id).await.map_err(failed)?;
    let fixing = own_fix(&state.pool, session_id).await.map_err(failed)?;
    Ok(Json(Queue { asks, ahead, fixing }))
}

async fn own_fix(pool: &sqlx::PgPool, session_id: Uuid) -> Result<Option<Fixing>, sqlx::Error> {
    sqlx::query_as("SELECT free FROM turn_jobs WHERE session_id = $1 AND origin = 'self_fix' AND status IN ('pending', 'processing') ORDER BY created_at LIMIT 1")
        .bind(session_id)
        .fetch_optional(pool)
        .await
}

/// The asks still waiting or running in the chat, in the order they'll be answered.
pub async fn queue_of(pool: &sqlx::PgPool, me: Uuid, session_id: Uuid) -> Result<Vec<QueuedAsk>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT j.id, j.message_id, j.text, \
                COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) AS who, \
                ci.user_id, j.status, j.delivery, j.created_at, j.claimed_at, \
                CASE WHEN j.status = 'pending' THEN \
                    (SELECT r.mode = 'build' AND j.mode = 'build' AND EXISTS (SELECT 1 FROM projects p WHERE p.session_id = $1 AND p.kind = 'web' AND p.build_order = 'build_first') \
                     FROM turn_jobs r WHERE r.session_id = $1 AND r.status = 'processing' LIMIT 1) END AS joins_running \
         FROM turn_jobs j \
         JOIN channel_identities ci ON ci.id = j.sender_channel_identity_id \
         LEFT JOIN user_profiles up ON up.user_id = ci.user_id \
         LEFT JOIN web_credentials w ON w.user_id = ci.user_id \
         LEFT JOIN google_identities g ON g.user_id = ci.user_id \
         WHERE j.session_id = $1 AND j.status IN ('pending', 'processing') AND j.origin = 'person' \
         ORDER BY (j.status = 'processing') DESC, j.priority DESC, j.created_at",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;
    let mut next_given = false;
    Ok(rows
        .into_iter()
        .map(|row| {
            let state = if row.status == "processing" {
                "running"
            } else if !next_given {
                next_given = true;
                "next"
            } else {
                "queued"
            };
            QueuedAsk {
                when: row.when(),
                id: row.id,
                message_id: row.message_id,
                text: row.text,
                who: row.who,
                mine: row.user_id == me,
                state,
                created_at: row.created_at,
                started_at: if state == "running" { row.claimed_at } else { None },
            }
        })
        .collect())
}

/// `GET /api/sessions/:id/queue`
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(session_id): Path<Uuid>) -> Result<Json<Queue>, (StatusCode, &'static str)> {
    super::sessions::authorize_session_access(&state.pool, claims.sub, session_id).await?;
    answer(&state, claims.sub, session_id).await
}

/// `POST /api/sessions/:id/queue/:job_id/first`: answer this waiting ask next. Anyone who can
/// write in the chat may reorder it; an ask already running can't move.
pub async fn move_first(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, job_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Queue>, (StatusCode, &'static str)> {
    super::sessions::authorize_session_access(&state.pool, claims.sub, session_id).await?;
    super::sessions::refuse_project_viewer(&state.pool, claims.sub, session_id).await?;
    let moved = sqlx::query(
        "UPDATE turn_jobs SET delivery = 'next', priority = (SELECT COALESCE(MAX(priority), 0) + 1 FROM turn_jobs WHERE session_id = $1 AND status = 'pending') \
         WHERE id = $2 AND session_id = $1 AND status = 'pending'",
    )
    .bind(session_id)
    .bind(job_id)
    .execute(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to move the ask"))?;
    if moved.rows_affected() == 0 {
        return Err((StatusCode::CONFLICT, "that ask isn't waiting any more"));
    }
    if let Some(publisher) = crate::project_events::publisher() {
        let _ = publisher.try_publish_to(&format!("chat/{session_id}/stream"), &nomi_realtime::StreamEnvelope::QueueChanged);
    }
    answer(&state, claims.sub, session_id).await
}

/// `DELETE /api/sessions/:id/queue/:job_id`: remove a waiting ask from the line. Anyone who can
/// write in the chat may remove a waiting ask; an ask already running can't be removed.
pub async fn remove(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, job_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Queue>, (StatusCode, &'static str)> {
    super::sessions::authorize_session_access(&state.pool, claims.sub, session_id).await?;
    super::sessions::refuse_project_viewer(&state.pool, claims.sub, session_id).await?;
    let failed = |_: sqlx::Error| (StatusCode::INTERNAL_SERVER_ERROR, "failed to remove the ask");
    let mut tx = state.pool.begin().await.map_err(failed)?;
    let removed: Option<Option<Uuid>> = sqlx::query_scalar(
        "UPDATE turn_jobs j SET status = 'cancelled', completed_at = now(), error = 'Removed from queue' \
         WHERE id = $2 AND session_id = $1 AND status = 'pending' \
         RETURNING CASE WHEN EXISTS (SELECT 1 FROM projects p WHERE p.session_id = $1 AND p.build_order = 'build_first') THEN j.message_id END",
    )
    .bind(session_id)
    .bind(job_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(failed)?;
    let taken_back = removed.ok_or((StatusCode::CONFLICT, "that ask isn't waiting any more"))?;
    let blobs = match taken_back {
        Some(message_id) => Some(super::message_delete::remove_only(&mut tx, message_id).await?),
        None => None,
    };
    let plan_card = nomi_agent_core::plan_parts::yes_taken_back(&mut tx, session_id, job_id).await.map_err(failed)?;
    tx.commit().await.map_err(failed)?;
    if let Some(blobs) = blobs {
        super::message_delete::drop_blobs(blobs).await;
        crate::chat_events::messages_deleted(claims.sub, session_id, taken_back.into_iter().collect());
    }
    if let Some(card) = plan_card {
        crate::chat_events::message_updated(claims.sub, session_id, card);
    }
    if let Some(publisher) = crate::project_events::publisher() {
        let _ = publisher.try_publish_to(&format!("chat/{session_id}/stream"), &nomi_realtime::StreamEnvelope::QueueChanged);
    }
    answer(&state, claims.sub, session_id).await
}
