use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use nomi_auth::extractor::AuthClaims;
use nomi_turn::queue::Waiting;
use serde::Serialize;
use sqlx::PgPool;

use crate::app::AppState;

const FIRST_WORD_MINUTES: i32 = 15;
const REFUSED_MINUTES: i32 = 5;

#[derive(Serialize)]
pub struct Metrics {
    pub first_word_seconds: FirstWord,
    pub waiting: Vec<Waiting>,
    pub refused: Vec<Refused>,
    pub sandboxes: Sandboxes,
    pub connections: Connections,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct FirstWord {
    pub half: Option<f64>,
    pub slowest: Option<f64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Refused {
    pub provider: String,
    pub refused: i64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Sandboxes {
    pub free: i64,
    pub in_use: i64,
    pub waiting: i64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Connections {
    pub in_use: i64,
    pub most: i64,
}

async fn now(pool: &PgPool) -> Result<Metrics, sqlx::Error> {
    let first_word_seconds = sqlx::query_as(
        "SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY seconds) AS half, percentile_cont(0.95) WITHIN GROUP (ORDER BY seconds) AS slowest \
         FROM (SELECT EXTRACT(EPOCH FROM first_word_at - prompted_at)::float8 AS seconds FROM build_journeys \
               WHERE prompted_at > now() - make_interval(mins => $1) AND first_word_at IS NOT NULL) recent",
    )
    .bind(FIRST_WORD_MINUTES)
    .fetch_one(pool)
    .await?;
    let refused = sqlx::query_as(
        "SELECT provider, SUM(refused)::bigint AS refused FROM provider_refusals WHERE minute > now() - make_interval(mins => $1) \
         GROUP BY provider ORDER BY 2 DESC, 1",
    )
    .bind(REFUSED_MINUTES)
    .fetch_all(pool)
    .await?;
    let sandboxes = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM warm_sandboxes WHERE state = 'ready') AS free, \
                COUNT(*) FILTER (WHERE state = 'running') AS in_use, \
                COUNT(*) FILTER (WHERE desired = 'running' AND state <> 'running') AS waiting \
         FROM project_sandboxes",
    )
    .fetch_one(pool)
    .await?;
    let connections = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM pg_stat_activity WHERE backend_type = 'client backend') AS in_use, current_setting('max_connections')::bigint AS most",
    )
    .fetch_one(pool)
    .await?;
    Ok(Metrics { first_word_seconds, waiting: nomi_turn::queue::waiting(pool).await?, refused, sandboxes, connections })
}

pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Metrics>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    now(&state.pool).await.map(Json).map_err(|e| {
        tracing::error!(error = %e, "failed to read how busy Nomi is");
        (StatusCode::INTERNAL_SERVER_ERROR, "metrics_failed")
    })
}
