use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_usage::playground::{self, Settings};

use crate::app::AppState;
use crate::routes::auth::TokenPairResponse;

type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, code: &str) -> ApiError {
    (status, Json(json!({ "error": code })))
}

fn failed(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "playground request failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "failed")
}

#[derive(Deserialize, Default)]
pub struct Start {
    pub locale: Option<String>,
}

#[derive(Serialize)]
pub struct Status {
    pub open: bool,
    pub full: bool,
    pub used_tokens: i64,
    pub budget_tokens: i64,
    pub model: Option<String>,
    pub keep_days: i64,
}

struct Standing {
    demo: Settings,
    model: Option<Uuid>,
    used_tokens: i64,
}

impl Standing {
    async fn now(pool: &PgPool) -> Result<Self, sqlx::Error> {
        let demo = Settings::saved(pool).await?;
        let model = playground::model(pool, &demo).await?;
        let used_tokens = playground::used_tokens(pool).await?;
        Ok(Self { demo, model, used_tokens })
    }

    fn on(&self) -> bool {
        self.demo.enabled && self.model.is_some()
    }

    fn full(&self) -> bool {
        self.used_tokens >= self.demo.token_budget
    }
}

pub async fn status(State(state): State<AppState>) -> Result<Json<Status>, ApiError> {
    let standing = Standing::now(&state.pool).await.map_err(failed)?;
    let model = match standing.model {
        Some(id) => nomi_settings::llm_models::get_admin_llm_model(&state.pool, id).await.map_err(failed)?.map(|model| model.label),
        None => None,
    };
    Ok(Json(Status {
        open: standing.on() && !standing.full(),
        full: standing.full(),
        used_tokens: standing.used_tokens,
        budget_tokens: standing.demo.token_budget,
        model,
        keep_days: standing.demo.keep_days,
    }))
}

pub async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Option<Json<Start>>,
) -> Result<(StatusCode, Json<TokenPairResponse>), ApiError> {
    let standing = Standing::now(&state.pool).await.map_err(failed)?;
    if !standing.on() {
        return Err(error(StatusCode::SERVICE_UNAVAILABLE, "playground_off"));
    }
    if standing.full() {
        return Err(error(StatusCode::CONFLICT, "playground_full"));
    }
    let ip_hash = crate::waitlist::address_hash(super::waitlist::client_address(&headers).as_deref());
    let language = match body.and_then(|Json(start)| start.locale).as_deref() {
        Some("en") => "en",
        _ => "id",
    };
    let Some(user_id) = create_visitor(&state.pool, &ip_hash, language, standing.demo.sessions_per_address).await.map_err(failed)? else {
        return Err(error(StatusCode::TOO_MANY_REQUESTS, "rate_limited"));
    };
    let signed_in = nomi_auth::login::issue_sign_in_token(&state.pool, user_id, &state.jwt_secret).await.map_err(failed)?;
    let refresh_token = nomi_auth::refresh_token::issue_refresh_token(&state.pool, user_id).await.map_err(failed)?;
    Ok((StatusCode::CREATED, Json(TokenPairResponse { access_token: signed_in.access_token, refresh_token, restored: false })))
}

async fn create_visitor(pool: &PgPool, ip_hash: &str, language: &str, per_day: i64) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))").bind(format!("playground:{ip_hash}")).execute(&mut *tx).await?;
    let today: i64 = sqlx::query_scalar("SELECT count(*) FROM playground_visitors WHERE ip_hash = $1 AND created_at > now() - interval '1 day'")
        .bind(ip_hash)
        .fetch_one(&mut *tx)
        .await?;
    if today >= per_day {
        return Ok(None);
    }
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users (is_playground) VALUES (true) RETURNING id").fetch_one(&mut *tx).await?;
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal, created_by) VALUES ('Demo', true, $1) RETURNING id")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')").bind(org_id).bind(user_id).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO user_preferences (user_id, project_org_id, language) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(org_id)
        .bind(language)
        .execute(&mut *tx)
        .await?;
    let on_plan = sqlx::query("INSERT INTO user_subscriptions (user_id, plan_id) SELECT $1, id FROM plans WHERE slug = $2")
        .bind(user_id)
        .bind(playground::PLAN)
        .execute(&mut *tx)
        .await?;
    if on_plan.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound);
    }
    sqlx::query("INSERT INTO playground_visitors (user_id, ip_hash) VALUES ($1, $2)").bind(user_id).bind(ip_hash).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Some(user_id))
}
