use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use nomi_agent_coding::pictures::{self, Asked, ByHand, Refused};
use nomi_auth::extractor::AuthClaims;

use super::deploy::{internal, project_role, require_builder};
use crate::app::AppState;

#[derive(Serialize)]
pub struct Shelf {
    available: bool,
    limit: i32,
    left: i64,
    pictures: Vec<Asked>,
}

pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<Shelf>, Response> {
    project_role(&state.pool, project_id, claims.sub).await.map_err(IntoResponse::into_response)?;
    let failed = |e: sqlx::Error| internal("failed to list the pictures")(e).into_response();
    let mut conn = state.pool.acquire().await.map_err(failed)?;
    let (_, month) = pictures::month_of(&mut conn, project_id, claims.sub).await.map_err(failed)?;
    let available = nomi_tools_images::is_ready(&mut conn).await && month.limit > 0;
    let pictures = pictures::asked_in(&mut conn, project_id).await.map_err(failed)?;
    Ok(Json(Shelf { available, limit: month.limit, left: month.left(), pictures }))
}

pub async fn ask(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>, Json(asked): Json<ByHand>) -> Result<Response, Response> {
    require_builder(&state.pool, project_id, claims.sub).await.map_err(IntoResponse::into_response)?;
    let mut conn = state.pool.acquire().await.map_err(|e| internal("failed to ask for the picture")(e).into_response())?;
    let refused = |status: StatusCode, error: &str| (status, Json(json!({ "error": error }))).into_response();
    match pictures::ask_by_hand(&mut conn, &state.project_storage, project_id, claims.sub, asked).await {
        Ok(picture) => Ok((StatusCode::CREATED, Json(picture)).into_response()),
        Err(Refused::NotSetUp) => Err(refused(StatusCode::SERVICE_UNAVAILABLE, "pictures_not_set_up")),
        Err(Refused::UsedUp) => Err(refused(StatusCode::PAYMENT_REQUIRED, "pictures_used_up")),
        Err(Refused::NoSuchPicture) => Err(refused(StatusCode::NOT_FOUND, "no_such_picture")),
        Err(Refused::NoWords) => Err(refused(StatusCode::BAD_REQUEST, "no_words")),
        Err(Refused::Failed(e)) => Err(internal("failed to ask for the picture")(e).into_response()),
    }
}
