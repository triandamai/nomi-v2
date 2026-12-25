use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use super::auth::{json_error, JsonError};
use crate::app::AppState;
use nomi_auth::extractor::AuthClaims;
use nomi_auth::onboarding::{self, ChangeError, Changes, LaterAnswers, Onboarding};

fn refused(error: ChangeError) -> JsonError {
    match error {
        ChangeError::Invalid(code) => json_error(StatusCode::BAD_REQUEST, code),
        ChangeError::NoOnboarding => json_error(StatusCode::NOT_FOUND, "no_onboarding"),
        ChangeError::Completed => json_error(StatusCode::CONFLICT, "onboarding_completed"),
        ChangeError::NotFinished => json_error(StatusCode::CONFLICT, "onboarding_not_finished"),
        ChangeError::Db(e) => failed(e),
    }
}

fn failed(error: sqlx::Error) -> JsonError {
    tracing::error!(%error, "onboarding");
    json_error(StatusCode::INTERNAL_SERVER_ERROR, "internal")
}

pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Onboarding>, JsonError> {
    onboarding::load(&state.pool, claims.sub).await.map(Json).map_err(failed)
}

pub async fn put(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(changes): Json<Changes>) -> Result<Json<Onboarding>, JsonError> {
    onboarding::save(&state.pool, claims.sub, changes).await.map(Json).map_err(refused)
}

pub async fn answer_later(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(answers): Json<LaterAnswers>) -> Result<Json<Onboarding>, JsonError> {
    onboarding::answer_later(&state.pool, claims.sub, answers).await.map(Json).map_err(refused)
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct CompleteRequest {
    pub skipped: bool,
}

pub async fn complete(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<CompleteRequest>,
) -> Result<Json<Onboarding>, JsonError> {
    onboarding::complete(&state.pool, claims.sub, req.skipped).await.map(Json).map_err(refused)
}
