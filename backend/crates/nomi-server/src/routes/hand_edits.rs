use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::files::validate_path;
use nomi_agent_coding::hand_edits::{save_by_hand, HandEdit, HandSave, MAX_FILES_AT_ONCE};
use nomi_auth::extractor::AuthClaims;

use super::deploy::{internal, require_builder};
use crate::app::AppState;

const MAX_PAGE_CHARS: usize = 200;

#[derive(Deserialize)]
pub struct SaveRequest {
    page: String,
    files: Vec<ChangedFile>,
}

#[derive(Deserialize)]
struct ChangedFile {
    path: String,
    content: String,
    expected: Option<String>,
    #[serde(default)]
    what: Vec<String>,
}

pub async fn save(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<SaveRequest>,
) -> Result<Response, Response> {
    require_builder(&state.pool, project_id, claims.sub).await.map_err(IntoResponse::into_response)?;
    if req.files.is_empty() || req.files.len() > MAX_FILES_AT_ONCE {
        return Err((StatusCode::BAD_REQUEST, format!("save 1 to {MAX_FILES_AT_ONCE} files at a time")).into_response());
    }
    for file in &req.files {
        validate_path(&file.path).map_err(|why| (StatusCode::BAD_REQUEST, why).into_response())?;
    }
    let mut conn = state.pool.acquire().await.map_err(|e| internal("failed to save the changes")(e).into_response())?;
    for file in &req.files {
        nomi_usage::entitlements::check_file_write(&mut conn, project_id, &file.path, file.content.len() as i64)
            .await
            .map_err(|e| internal("failed to check storage")(e).into_response())?
            .map_err(|hit| (StatusCode::PAYMENT_REQUIRED, Json(json!({ "error": "storage_full", "message": hit.message() }))).into_response())?;
    }
    let count: usize = req.files.iter().map(|file| file.what.len().max(1)).sum();
    let files = req.files.into_iter().map(|file| HandEdit { path: file.path, content: file.content, expected: file.expected, what: file.what }).collect();
    let saved = save_by_hand(&mut conn, &state.project_storage, project_id, claims.sub, files).await.map_err(|e| {
        tracing::error!(%project_id, error = %e, "failed to save changes made by hand");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to save the changes").into_response()
    })?;
    drop(conn);
    match saved {
        HandSave::Changed(paths) => Err((StatusCode::CONFLICT, Json(json!({ "error": "changed", "paths": paths }))).into_response()),
        HandSave::Saved { version, before } => {
            let page: String = req.page.chars().take(MAX_PAGE_CHARS).collect();
            say_in_chat(&state.pool, project_id, claims.sub, &page, count, version, before).await;
            crate::project_events::changed(project_id, "files.changed");
            Ok(Json(json!({ "version": version, "before": before })).into_response())
        }
    }
}

async fn say_in_chat(pool: &PgPool, project_id: Uuid, user_id: Uuid, page: &str, count: usize, version: i64, before: i64) {
    let person: Result<Option<(Uuid, String)>, sqlx::Error> = sqlx::query_as(
        "SELECT p.session_id, COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) FROM projects p \
         LEFT JOIN user_profiles up ON up.user_id = $2 LEFT JOIN web_credentials w ON w.user_id = $2 LEFT JOIN google_identities g ON g.user_id = $2 \
         WHERE p.id = $1 AND p.session_id IS NOT NULL",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await;
    let (session_id, name) = match person {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(e) => return tracing::warn!(%project_id, error = %e, "couldn't say in the chat what changed"),
    };
    let locale = crate::shipyard::person_locale(pool, user_id).await;
    let key = if count == 1 { "canvas.changed_one" } else { "canvas.changed_many" };
    let text = locale.tf(key, &[("name", &name), ("count", &count.to_string()), ("page", page)]);
    let block = json!([{ "kind": "hand_edit", "user_id": user_id, "name": name, "page": page, "count": count, "version": version, "before": before }]);
    let posted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, is_notice) VALUES ($1, NULL, $2, $3, true) RETURNING id",
    )
    .bind(session_id)
    .bind(text)
    .bind(block)
    .fetch_one(pool)
    .await;
    match posted {
        Ok(message_id) => {
            if let Some(publisher) = crate::project_events::publisher() {
                let _ = publisher.publish(session_id, &nomi_realtime::StreamEnvelope::MessageCreated { message_id }).await;
            }
        }
        Err(e) => tracing::warn!(%project_id, error = %e, "couldn't say in the chat what changed"),
    }
}
