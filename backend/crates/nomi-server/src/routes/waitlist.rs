use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::NaiveDate;
use serde::Serialize;
use serde_json::{json, Value};

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::waitlist::{self, Joined};

type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, code: &str) -> ApiError {
    (status, Json(json!({ "error": code })))
}

fn failed(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "waitlist request failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "failed")
}

fn client_address(headers: &HeaderMap) -> Option<String> {
    ["x-forwarded-for", "x-real-ip"]
        .iter()
        .find_map(|name| headers.get(*name).and_then(|value| value.to_str().ok()))
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_string)
}

pub async fn join(State(state): State<AppState>, headers: HeaderMap, Json(input): Json<waitlist::Join>) -> Result<StatusCode, ApiError> {
    let email = input.email.trim().to_lowercase();
    if !super::orgs::valid_email(&email) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid_email"));
    }
    if crate::disposable_email::is_blocked(&email) {
        return Err(error(StatusCode::BAD_REQUEST, "disposable_email"));
    }
    let ip_hash = waitlist::address_hash(client_address(&headers).as_deref());
    match waitlist::join(&state.pool, &input, &ip_hash).await.map_err(failed)? {
        Joined::Added { id, .. } => {
            waitlist::spawn_welcome(state.pool.clone(), id);
            Ok(StatusCode::ACCEPTED)
        }
        Joined::AlreadyOn => Ok(StatusCode::ACCEPTED),
        Joined::Closed => Err(error(StatusCode::CONFLICT, "waitlist_closed")),
        Joined::TooMany => Err(error(StatusCode::TOO_MANY_REQUESTS, "rate_limited")),
    }
}

#[derive(Serialize)]
pub struct Status {
    pub open: bool,
    pub closed_message: String,
    pub launch_date: NaiveDate,
    pub beta: String,
}

pub async fn status(State(state): State<AppState>) -> Result<Json<Status>, ApiError> {
    let settings = waitlist::settings(&state.pool).await.map_err(failed)?;
    let beta = waitlist::beta_state(&state.pool).await.map_err(failed)?;
    Ok(Json(Status {
        open: settings.status == "open",
        closed_message: settings.closed_message,
        launch_date: settings.launch_date,
        beta: beta.beta,
    }))
}

pub async fn event(State(state): State<AppState>, Json(event): Json<waitlist::Event>) -> Result<StatusCode, ApiError> {
    match waitlist::record_event(&state.pool, &event).await.map_err(failed)? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(error(StatusCode::BAD_REQUEST, "unknown_event")),
    }
}

#[derive(Serialize)]
pub struct Access {
    pub beta: String,
    pub blocked: bool,
    pub launch_date: NaiveDate,
    pub story: Option<waitlist::BetaStory>,
}

pub async fn access(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Access>, ApiError> {
    let beta = waitlist::beta_state(&state.pool).await.map_err(failed)?;
    let blocked = nomi_usage::beta_blocks(&state.pool, claims.sub).await.map_err(failed)?;
    let launch_date = waitlist::settings(&state.pool).await.map_err(failed)?.launch_date;
    let story = match blocked {
        true => Some(waitlist::beta_story(&state.pool).await.map_err(failed)?),
        false => None,
    };
    Ok(Json(Access { beta: beta.beta, blocked, launch_date, story }))
}
