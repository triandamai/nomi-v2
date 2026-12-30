use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::require_admin;

pub const AREA: &str = "organizations";

type Refused = (StatusCode, &'static str);

fn failed(what: &'static str) -> impl Fn(sqlx::Error) -> Refused {
    move |e| {
        tracing::error!(error = %e, "admin organizations: {what}");
        (StatusCode::INTERNAL_SERVER_ERROR, what)
    }
}

#[derive(Deserialize)]
pub struct OrganizationListQuery {
    pub query: Option<String>,
    pub kind: Option<String>,
    pub active_only: Option<bool>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminOrganization {
    pub id: Uuid,
    pub name: String,
    pub is_personal: bool,
    pub owner_email: Option<String>,
    pub member_count: i64,
    pub project_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct OrganizationListResponse {
    pub organizations: Vec<AdminOrganization>,
    pub total: i64,
}

pub async fn list(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<OrganizationListQuery>,
) -> Result<Json<OrganizationListResponse>, Refused> {
    require_admin(&claims, AREA, "view").or_else(|_| require_admin(&claims, "projects", "write"))?;

    let is_personal: Option<bool> = match q.kind.as_deref().map(str::trim) {
        None | Some("") | Some("all") => None,
        Some("team") => Some(false),
        Some("personal") => Some(true),
        Some(_) => return Err((StatusCode::BAD_REQUEST, "kind must be all, team, or personal")),
    };

    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * page_size;
    let search = q.query.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let active_only = q.active_only.unwrap_or(false);

    let organizations: Vec<AdminOrganization> = sqlx::query_as(
        "SELECT o.id, o.name, o.is_personal, owner.email AS owner_email, \
                (SELECT COUNT(*) FROM memberships m WHERE m.org_id = o.id AND m.status = 'active') AS member_count, \
                (SELECT COUNT(*) FROM projects p WHERE p.org_id = o.id) AS project_count, \
                o.created_at \
         FROM organizations o \
         LEFT JOIN LATERAL ( \
             SELECT COALESCE(wc.email, g.email) AS email \
             FROM memberships m \
             LEFT JOIN web_credentials wc ON wc.user_id = m.user_id \
             LEFT JOIN google_identities g ON g.user_id = m.user_id \
             WHERE m.org_id = o.id AND m.status = 'active' \
             ORDER BY (m.role = 'owner') DESC, (m.role = 'admin') DESC, m.created_at ASC \
             LIMIT 1 \
         ) owner ON true \
         WHERE o.deleted_at IS NULL \
           AND ($1::text IS NULL OR o.name ILIKE '%' || $1 || '%' OR COALESCE(owner.email, '') ILIKE '%' || $1 || '%') \
           AND ($2::bool IS NULL OR o.is_personal = $2) \
           AND (NOT $3::bool OR EXISTS (SELECT 1 FROM memberships m WHERE m.org_id = o.id AND m.status = 'active')) \
         ORDER BY o.created_at DESC, o.name ASC \
         LIMIT $4 OFFSET $5",
    )
    .bind(&search)
    .bind(is_personal)
    .bind(active_only)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.pool)
    .await
    .map_err(failed("failed to list organizations"))?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) \
         FROM organizations o \
         LEFT JOIN LATERAL ( \
             SELECT COALESCE(wc.email, g.email) AS email \
             FROM memberships m \
             LEFT JOIN web_credentials wc ON wc.user_id = m.user_id \
             LEFT JOIN google_identities g ON g.user_id = m.user_id \
             WHERE m.org_id = o.id AND m.status = 'active' \
             ORDER BY (m.role = 'owner') DESC, (m.role = 'admin') DESC, m.created_at ASC \
             LIMIT 1 \
         ) owner ON true \
         WHERE o.deleted_at IS NULL \
           AND ($1::text IS NULL OR o.name ILIKE '%' || $1 || '%' OR COALESCE(owner.email, '') ILIKE '%' || $1 || '%') \
           AND ($2::bool IS NULL OR o.is_personal = $2) \
           AND (NOT $3::bool OR EXISTS (SELECT 1 FROM memberships m WHERE m.org_id = o.id AND m.status = 'active'))",
    )
    .bind(&search)
    .bind(is_personal)
    .bind(active_only)
    .fetch_one(&state.pool)
    .await
    .map_err(failed("failed to count organizations"))?;

    Ok(Json(OrganizationListResponse { organizations, total }))
}
