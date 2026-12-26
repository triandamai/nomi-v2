use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use nomi_agent_coding::{files, scaffolds};
use nomi_agent_core::build::{Delivery, Mode, Origin, PlanParts};
use nomi_agent_core::build_flow::{app_exists, build_first_project};
use nomi_agent_core::plan_parts::{self, CurrentPlan, Edit, Refused, PLAN_FILE};
use nomi_agent_core::{chat_locale, project_name, Locale};
use nomi_auth::extractor::AuthClaims;
use nomi_storage::ProjectStore;
use nomi_turn::queue::{enqueue_ask, Ask};
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

use super::plan_run::RunPlanResponse;
use super::sessions::{announce_sent, authorize_session_access, get_message, refuse_project_viewer, MessageItem};
use crate::app::AppState;

type ApiError = (StatusCode, String);

#[derive(Deserialize)]
pub struct EditPlanRequest {
    pub version: i32,
    pub title: String,
    pub parts: PlanParts,
}

#[derive(Deserialize)]
pub struct BuildPlanRequest {
    pub version: i32,
}

fn failed(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "couldn't change or build a plan");
    (StatusCode::INTERNAL_SERVER_ERROR, "failed to save the plan".to_string())
}

fn refused(why: Refused) -> ApiError {
    match why {
        Refused::NoPlan => (StatusCode::NOT_FOUND, "this chat has no plan".to_string()),
        Refused::OldVersion => (StatusCode::CONFLICT, "the plan was changed; look at its newest version first".to_string()),
        Refused::NotAPlan(what) => (StatusCode::BAD_REQUEST, what),
        Refused::Failed(e) => failed(e),
    }
}

async fn may_change(state: &AppState, user_id: Uuid, session_id: Uuid) -> Result<(), ApiError> {
    let said = |(status, text): (StatusCode, &'static str)| (status, text.to_string());
    authorize_session_access(&state.pool, user_id, session_id).await.map_err(said)?;
    refuse_project_viewer(&state.pool, user_id, session_id).await.map_err(said)
}

pub async fn edit(
    state: State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EditPlanRequest>,
) -> Result<Json<MessageItem>, ApiError> {
    may_change(&state, claims.sub, session_id).await?;
    let mut conn = state.pool.acquire().await.map_err(failed)?;
    let locale = chat_locale(&mut conn, claims.sub, session_id).await;
    let edit = Edit { session_id, user_id: claims.sub, version: request.version, title: request.title, parts: request.parts, locale };
    let message_id = plan_parts::edit(&mut conn, edit).await.map_err(refused)?.ok_or_else(|| refused(Refused::NoPlan))?;
    drop(conn);
    crate::chat_events::message_updated(claims.sub, session_id, message_id);
    get_message(state, AuthClaims(claims), Path((session_id, message_id))).await.map_err(|(status, text)| (status, text.to_string()))
}

pub async fn build(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(request): Json<BuildPlanRequest>,
) -> Result<(StatusCode, Json<RunPlanResponse>), ApiError> {
    may_change(&state, claims.sub, session_id).await?;
    let sender = nomi_turn::bootstrap::ensure_web_channel_identity(&state.pool, claims.sub).await.map_err(failed)?;
    let mut tx = state.pool.begin().await.map_err(failed)?;
    let project_id = build_first_project(&mut tx, session_id).await.ok_or_else(|| refused(Refused::NoPlan))?;
    let plan = plan_parts::hold_version(&mut tx, session_id, request.version).await.map_err(refused)?;
    if let Some(started) = already_started(&mut tx, &plan).await.map_err(failed)? {
        return Ok((StatusCode::ACCEPTED, Json(started)));
    }
    let locale = chat_locale(&mut tx, claims.sub, session_id).await;
    if !app_exists(&mut tx, project_id).await.map_err(failed)? {
        project_name::rename(&mut tx, session_id, claims.sub, &serde_json::json!({ "name": plan.title })).await.map_err(failed)?;
    }
    if let Err(e) = keep_in_project(&mut tx, &state.project_storage, project_id, &plan, locale).await {
        tracing::warn!(error = %e, %project_id, "couldn't keep the plan among the project's files");
    }
    let words = locale.t("plan.build_it");
    let user_message_id: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, sender_channel_identity_id, content) VALUES ($1, $2, $3) RETURNING id")
        .bind(session_id)
        .bind(sender)
        .bind(&words)
        .fetch_one(&mut *tx)
        .await
        .map_err(failed)?;
    sqlx::query("UPDATE projects SET chat_mode = 'build' WHERE id = $1").bind(project_id).execute(&mut *tx).await.map_err(failed)?;
    let ask = Ask { mode: Some(Mode::Build), delivery: Delivery::After, origin: Origin::Person, message_id: Some(user_message_id) };
    let turn_job_id = enqueue_ask(&mut tx, session_id, sender, &words, Some(claims.active_org_id), ask).await.map_err(failed)?;
    let card = plan_parts::started_by(&mut tx, session_id, plan, Some(turn_job_id)).await.map_err(failed)?;
    tx.commit().await.map_err(failed)?;
    let title: Option<String> = sqlx::query_scalar("SELECT title FROM sessions WHERE id = $1").bind(session_id).fetch_one(&state.pool).await.map_err(failed)?;
    announce_sent(&state.pool, claims.sub, session_id, title, [user_message_id]).await;
    if let Some(card) = card {
        crate::chat_events::message_updated(claims.sub, session_id, card);
    }
    Ok((StatusCode::ACCEPTED, Json(RunPlanResponse { user_message_id, turn_job_id })))
}

async fn already_started(conn: &mut PgConnection, plan: &CurrentPlan) -> Result<Option<RunPlanResponse>, sqlx::Error> {
    let started: Option<(Uuid, Uuid)> = sqlx::query_as("SELECT message_id, id FROM turn_jobs WHERE id = $1 AND message_id IS NOT NULL AND status IN ('pending', 'processing')")
        .bind(plan.build_job_id)
        .fetch_optional(conn)
        .await?;
    Ok(started.map(|(user_message_id, turn_job_id)| RunPlanResponse { user_message_id, turn_job_id }))
}

async fn keep_in_project(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid, plan: &CurrentPlan, locale: Locale) -> Result<(), String> {
    scaffolds::ensure_seeded(conn, storage, project_id).await?;
    files::save_file(conn, storage, project_id, PLAN_FILE, &plan_parts::as_text(&plan.title, &plan.parts, locale)).await?;
    Ok(())
}
