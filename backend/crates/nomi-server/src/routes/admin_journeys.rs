use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;

const DEFAULT_DAYS: i32 = 7;
const MAX_DAYS: i32 = 90;

#[derive(Deserialize)]
pub struct JourneysQuery {
    days: Option<i32>,
    project: Option<Uuid>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Journeys {
    pub projects: i64,
    pub stops: Option<f64>,
    pub cost_per_first_version_usd: Option<f64>,
    #[sqlx(json)]
    pub moments: Vec<MomentTime>,
}

#[derive(Serialize, Deserialize)]
pub struct MomentTime {
    pub moment: String,
    pub reached: i64,
    pub seconds: Option<f64>,
}

pub async fn get_journeys(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<JourneysQuery>,
) -> Result<Json<Journeys>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let days = q.days.unwrap_or(DEFAULT_DAYS).clamp(1, MAX_DAYS);
    let journeys = sqlx::query_as(
        "WITH journeys AS ( \
             SELECT b.*, l.first_link_at, \
                    (SELECT SUM(u.cost_usd) FROM llm_usage u WHERE u.session_id = p.session_id AND u.source = 'nomi' \
                       AND u.created_at BETWEEN b.prompted_at AND b.first_version_at) AS cost \
             FROM build_journeys b JOIN projects p ON p.id = b.project_id \
             LEFT JOIN LATERAL ( \
                 SELECT MIN(COALESCE(d.finished_at, d.created_at)) AS first_link_at FROM project_publishes d \
                 WHERE d.project_id = b.project_id AND d.environment = 'production' AND d.status = 'succeeded' AND d.url IS NOT NULL \
             ) l ON true \
             WHERE b.prompted_at > now() - make_interval(days => $1) AND ($2::uuid IS NULL OR b.project_id = $2) \
         ), times AS ( \
             SELECT m.place, m.moment, COUNT(m.at) AS reached, \
                    percentile_cont(0.5) WITHIN GROUP (ORDER BY EXTRACT(EPOCH FROM m.at - j.prompted_at)::float8) AS seconds \
             FROM journeys j CROSS JOIN LATERAL (VALUES \
                 (1, 'first_word', j.first_word_at), (2, 'opened', j.opened_at), (3, 'preview_running', j.preview_at), \
                 (4, 'first_page', j.first_page_at), (5, 'first_version', j.first_version_at), (6, 'first_link', j.first_link_at) \
             ) AS m(place, moment, at) GROUP BY m.place, m.moment \
         ) \
         SELECT (SELECT COUNT(*) FROM journeys) AS projects, \
                (SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY stops::float8) FROM journeys WHERE first_version_at IS NOT NULL) AS stops, \
                (SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY cost::float8) FROM journeys WHERE first_version_at IS NOT NULL) AS cost_per_first_version_usd, \
                COALESCE((SELECT jsonb_agg(jsonb_build_object('moment', moment, 'reached', reached, 'seconds', seconds) ORDER BY place) FROM times), '[]') AS moments",
    )
    .bind(days)
    .bind(q.project)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to load build journeys");
        (StatusCode::INTERNAL_SERVER_ERROR, "journeys_failed")
    })?;
    Ok(Json(journeys))
}
