use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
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

pub(crate) fn client_address(headers: &HeaderMap) -> Option<String> {
    ["x-forwarded-for", "x-real-ip"]
        .iter()
        .find_map(|name| headers.get(*name).and_then(|value| value.to_str().ok()))
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_string)
}

pub async fn join(State(state): State<AppState>, headers: HeaderMap, Json(input): Json<waitlist::Join>) -> Result<StatusCode, ApiError> {
    let remote_ip = client_address(&headers);
    match crate::turnstile::verify(&state.http_client, &input.turnstile_token, remote_ip.as_deref()).await {
        Ok(true) => {}
        Ok(false) => return Err(error(StatusCode::BAD_REQUEST, "captcha_failed")),
        Err(e) => {
            tracing::warn!(error = %e, "turnstile verification failed");
            return Err(error(StatusCode::SERVICE_UNAVAILABLE, "captcha_unavailable"));
        }
    }
    let email = input.email.trim().to_lowercase();
    if !super::orgs::valid_email(&email) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid_email"));
    }
    if crate::disposable_email::is_blocked(&email) {
        return Err(error(StatusCode::BAD_REQUEST, "disposable_email"));
    }
    if let Some((_, domain)) = email.rsplit_once('@') {
        if crate::dns::resolver().has_mx(domain).await == crate::dns::MxCheck::Missing {
            return Err(error(StatusCode::BAD_REQUEST, "invalid_email_domain"));
        }
    }
    let ip_hash = waitlist::address_hash(remote_ip.as_deref());
    match waitlist::join(&state.pool, &input, &ip_hash).await.map_err(failed)? {
        Joined::Added { id, .. } | Joined::Resend { id } => {
            waitlist::spawn_verification(state.pool.clone(), id);
            Ok(StatusCode::ACCEPTED)
        }
        Joined::AlreadyOn => Ok(StatusCode::ACCEPTED),
        Joined::Closed => Err(error(StatusCode::CONFLICT, "waitlist_closed")),
        Joined::TooMany => Err(error(StatusCode::TOO_MANY_REQUESTS, "rate_limited")),
    }
}

#[derive(Deserialize)]
pub struct VerifyInput {
    pub token: String,
}

pub async fn verify(State(state): State<AppState>, Json(input): Json<VerifyInput>) -> Result<Json<waitlist::VerifiedEntry>, ApiError> {
    let token = input.token.trim();
    if token.is_empty() {
        return Err(error(StatusCode::NOT_FOUND, "invalid_token"));
    }
    match waitlist::verify(&state.pool, token).await.map_err(failed)? {
        Some(entry) => {
            if !entry.already_verified {
                waitlist::spawn_welcome(state.pool.clone(), entry.id);
            }
            Ok(Json(entry))
        }
        None => Err(error(StatusCode::NOT_FOUND, "invalid_token")),
    }
}

pub async fn leaderboard(State(state): State<AppState>) -> Result<Json<waitlist::PublicLeaderboard>, ApiError> {
    Ok(Json(waitlist::public_leaderboard(&state.pool, None).await.map_err(failed)?))
}

pub async fn referrer(State(state): State<AppState>, Path(code): Path<String>) -> Result<Json<waitlist::ReferrerInfo>, ApiError> {
    Ok(Json(waitlist::lookup_referrer(&state.pool, &code).await.map_err(failed)?))
}

#[derive(Deserialize)]
pub struct UpdateProfileInput {
    pub token: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Serialize)]
pub struct UpdatedProfile {
    pub display_name: String,
}

pub async fn update_profile(State(state): State<AppState>, Json(input): Json<UpdateProfileInput>) -> Result<Json<UpdatedProfile>, ApiError> {
    let token = input.token.trim();
    if token.is_empty() {
        return Err(error(StatusCode::NOT_FOUND, "invalid_token"));
    }
    match waitlist::update_display_name(&state.pool, token, &input.display_name).await.map_err(failed)? {
        Some(display_name) => Ok(Json(UpdatedProfile { display_name })),
        None => Err(error(StatusCode::NOT_FOUND, "invalid_token")),
    }
}

#[derive(Serialize)]
pub struct Status {
    pub open: bool,
    pub closed_message: String,
    pub launch_date: NaiveDate,
    pub hero_asset_url: String,
    pub beta: String,
}

pub async fn status(State(state): State<AppState>) -> Result<Json<Status>, ApiError> {
    let settings = waitlist::settings(&state.pool).await.map_err(failed)?;
    let beta = waitlist::beta_state(&state.pool).await.map_err(failed)?;
    Ok(Json(Status {
        open: settings.status == "open",
        closed_message: settings.closed_message,
        launch_date: settings.launch_date,
        hero_asset_url: settings.hero_asset_url,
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
    pub playground: bool,
    pub launch_date: NaiveDate,
    pub story: Option<waitlist::BetaStory>,
    pub community: Option<String>,
}

pub async fn access(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Access>, ApiError> {
    let beta = waitlist::beta_state(&state.pool).await.map_err(failed)?;
    let blocked = nomi_usage::beta_blocks(&state.pool, claims.sub).await.map_err(failed)?;
    let playground = nomi_usage::playground::is_visitor(&state.pool, claims.sub).await.map_err(failed)?;
    let launch_date = waitlist::settings(&state.pool).await.map_err(failed)?.launch_date;
    let story = match blocked {
        true => Some(waitlist::beta_story(&state.pool).await.map_err(failed)?),
        false => None,
    };
    Ok(Json(Access { beta: beta.beta, blocked, playground, launch_date, story, community: crate::configuration::community_url().await }))
}
