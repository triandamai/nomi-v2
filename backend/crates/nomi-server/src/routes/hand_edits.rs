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
use crate::project_line::teller;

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
    let said = async {
        let Some(teller) = teller(pool, project_id, user_id).await? else { return Ok(()) };
        let key = if count == 1 { "canvas.changed_one" } else { "canvas.changed_many" };
        let text = teller.locale.tf(key, &[("name", &teller.name), ("count", &count.to_string()), ("page", page)]);
        let block = json!({ "kind": "hand_edit", "user_id": user_id, "name": teller.name, "page": page, "count": count, "version": version, "before": before });
        teller.say(pool, &text, block).await
    };
    if let Err(e) = said.await as Result<(), sqlx::Error> {
        tracing::warn!(%project_id, error = %e, "couldn't say in the chat what changed");
    }
}
