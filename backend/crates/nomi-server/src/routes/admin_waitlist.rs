use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::admin_access::require_admin;
use crate::waitlist::{self, Campaign, DraftProblem, Filter, Sent};

const AREA: &str = "waitlist";

type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, code: &str) -> ApiError {
    (status, Json(json!({ "error": code })))
}

fn failed(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "admin waitlist request failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "failed")
}

fn allowed(claims: &nomi_auth::claims::Claims, level: &str) -> Result<(), ApiError> {
    require_admin(claims, AREA, level).map_err(|(status, _)| error(status, "forbidden"))
}

#[derive(Deserialize)]
pub struct Range {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

pub async fn summary(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(range): Query<Range>) -> Result<Json<waitlist::Summary>, ApiError> {
    allowed(&claims, "view")?;
    let to = range.to.unwrap_or_else(|| Utc::now().date_naive());
    let from = range.from.filter(|from| *from <= to && (to - *from).num_days() <= 366).unwrap_or(to - Duration::days(29));
    Ok(Json(waitlist::summary(&state.pool, from, to).await.map_err(failed)?))
}

#[derive(Deserialize)]
pub struct EntryQuery {
    #[serde(flatten)]
    pub filter: Filter,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn entries(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<EntryQuery>) -> Result<Json<waitlist::EntryPage>, ApiError> {
    allowed(&claims, "view")?;
    let page = waitlist::entries(&state.pool, &query.filter, query.page.unwrap_or(1), query.per_page.unwrap_or(50)).await.map_err(failed)?;
    Ok(Json(page))
}

pub async fn entries_csv(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(filter): Query<Filter>) -> Result<Response, ApiError> {
    allowed(&claims, "write")?;
    let rows = waitlist::all_entries(&state.pool, &filter).await.map_err(failed)?;
    let name = format!("attachment; filename=\"nomi-waitlist-{}.csv\"", Utc::now().format("%Y-%m-%d"));
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()), (header::CONTENT_DISPOSITION, name)], waitlist::to_csv(&rows)).into_response())
}

#[derive(Deserialize)]
pub struct SettingsInput {
    pub status: String,
    #[serde(default)]
    pub closed_message: String,
    pub launch_date: NaiveDate,
    #[serde(default)]
    pub hero_asset_url: String,
}

fn valid_asset_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    trimmed.starts_with("https://") || trimmed.starts_with("http://") || trimmed.starts_with('/')
}

pub async fn save_settings(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(input): Json<SettingsInput>) -> Result<Json<waitlist::Settings>, ApiError> {
    allowed(&claims, "manage")?;
    if !["open", "closed"].contains(&input.status.as_str()) {
        return Err(error(StatusCode::BAD_REQUEST, "status_is_open_or_closed"));
    }
    if !valid_asset_url(&input.hero_asset_url) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid_hero_asset_url"));
    }
    let saved = waitlist::save_settings(&state.pool, claims.sub, &input.status, &input.closed_message, input.launch_date, &input.hero_asset_url)
        .await
        .map_err(failed)?;
    Ok(Json(saved))
}

pub async fn campaigns(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Vec<Campaign>>, ApiError> {
    allowed(&claims, "view")?;
    Ok(Json(waitlist::campaigns(&state.pool).await.map_err(failed)?))
}

#[derive(Serialize)]
pub struct Drafted {
    #[serde(flatten)]
    pub campaign: Campaign,
    pub reach: i64,
}

pub async fn create_campaign(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(draft): Json<waitlist::Draft>) -> Result<(StatusCode, Json<Drafted>), ApiError> {
    allowed(&claims, "write")?;
    waitlist::check_draft(&draft).map_err(|problem| {
        error(
            StatusCode::BAD_REQUEST,
            match problem {
                DraftProblem::NoSubject => "subject_required",
                DraftProblem::NoBody => "body_required",
                DraftProblem::BadLink => "link_is_a_page_or_https",
            },
        )
    })?;
    let campaign = waitlist::create_campaign(&state.pool, claims.sub, &draft).await.map_err(failed)?;
    let reach = waitlist::reach(&state.pool, &campaign.audience.0, campaign.opens_nomi).await.map_err(failed)?;
    Ok((StatusCode::CREATED, Json(Drafted { campaign, reach })))
}

pub async fn test_campaign(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    allowed(&claims, "write")?;
    let to: Option<String> = sqlx::query_scalar("SELECT email FROM web_credentials WHERE user_id = $1").bind(claims.sub).fetch_optional(&state.pool).await.map_err(failed)?;
    let Some(to) = to else { return Err(error(StatusCode::BAD_REQUEST, "no_email_on_your_account")) };
    match waitlist::queue_test(&state.pool, id, &to).await.map_err(failed)? {
        true => Ok(StatusCode::ACCEPTED),
        false => Err(error(StatusCode::NOT_FOUND, "not_found")),
    }
}

#[derive(Serialize)]
pub struct Sending {
    pub queued: i64,
}

pub async fn send_campaign(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<Json<Sending>, ApiError> {
    allowed(&claims, "manage")?;
    match waitlist::send_campaign(&state.pool, id, crate::configuration::new_people_a_day().await).await.map_err(failed)? {
        Sent::Queued(queued) => Ok(Json(Sending { queued })),
        Sent::AlreadySent => Err(error(StatusCode::CONFLICT, "already_sent")),
        Sent::Missing => Err(error(StatusCode::NOT_FOUND, "not_found")),
        Sent::TooMany { people, room } => Err((StatusCode::CONFLICT, Json(json!({ "error": "too_many_today", "people": people, "room": room })))),
    }
}

#[derive(Serialize)]
pub struct Beta {
    #[serde(flatten)]
    pub state: waitlist::BetaState,
    #[serde(flatten)]
    pub preview: waitlist::BetaPreview,
}

pub async fn beta(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Beta>, ApiError> {
    allowed(&claims, "view")?;
    Ok(Json(Beta {
        state: waitlist::beta_state(&state.pool).await.map_err(failed)?,
        preview: waitlist::beta_preview(&state.pool).await.map_err(failed)?,
    }))
}

#[derive(Deserialize)]
pub struct BetaInput {
    pub beta: String,
}

#[derive(Serialize)]
pub struct BetaChanged {
    pub beta: String,
    pub moved_to_waitlist: i64,
}

pub async fn set_beta(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(input): Json<BetaInput>) -> Result<Json<BetaChanged>, ApiError> {
    allowed(&claims, "manage")?;
    let moved_to_waitlist = match input.beta.as_str() {
        "closed" => waitlist::close_beta(&state.pool, claims.sub).await.map_err(failed)?,
        "open" => {
            waitlist::open_beta(&state.pool, claims.sub).await.map_err(failed)?;
            0
        }
        _ => return Err(error(StatusCode::BAD_REQUEST, "beta_is_open_or_closed")),
    };
    Ok(Json(BetaChanged { beta: input.beta, moved_to_waitlist }))
}

#[derive(Deserialize)]
pub struct ReferralsQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

pub async fn referrals(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<ReferralsQuery>,
) -> Result<Json<waitlist::AdminReferralsReport>, ApiError> {
    allowed(&claims, "view")?;
    let report = waitlist::admin_referrals(&state.pool, query.q.as_deref(), query.status.as_deref(), query.limit.unwrap_or(100))
        .await
        .map_err(failed)?;
    Ok(Json(report))
}

pub async fn referrals_csv(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<ReferralsQuery>,
) -> Result<Response, ApiError> {
    allowed(&claims, "write")?;
    let report = waitlist::admin_referrals(&state.pool, query.q.as_deref(), query.status.as_deref(), 500)
        .await
        .map_err(failed)?;
    let name = format!("attachment; filename=\"nomi-waitlist-referrals-{}.csv\"", Utc::now().format("%Y-%m-%d"));
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()), (header::CONTENT_DISPOSITION, name)], waitlist::referrals_to_csv(&report.entries)).into_response())
}

#[derive(Deserialize)]
pub struct EligibilityInput {
    pub disqualified: bool,
    #[serde(default)]
    pub reason: String,
}

pub async fn set_referral_eligibility(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
    Json(input): Json<EligibilityInput>,
) -> Result<StatusCode, ApiError> {
    allowed(&claims, "manage")?;
    match waitlist::set_referral_eligibility(&state.pool, id, input.disqualified, &input.reason).await.map_err(failed)? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(error(StatusCode::NOT_FOUND, "not_found")),
    }
}
