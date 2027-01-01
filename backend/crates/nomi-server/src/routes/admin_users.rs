use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use nomi_auth::catalog;
use nomi_auth::claims::Claims;
use nomi_auth::extractor::AuthClaims;
use nomi_auth::grants::{grant_permission, list_grants_for_user, revoke_permission, set_admin_access, GrantError, NewGrant};
use nomi_auth::permissions::compute_permissions;

fn require_user_permission(claims: &Claims, action: &str) -> Result<(), (StatusCode, &'static str)> {
    if claims.has_permission("admin", "user", action) {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "not authorized to manage users"))
    }
}

pub(crate) fn require_user_or_people_permission(claims: &Claims, action: &str) -> Result<(), (StatusCode, &'static str)> {
    if claims.has_permission("admin", "user", action) || claims.has_permission("admin", "people", action) {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "not authorized to access users"))
    }
}

fn grant_error_to_response(e: GrantError) -> (StatusCode, String) {
    match e {
        GrantError::InvalidResource
        | GrantError::InvalidActions
        | GrantError::UnknownAdminArea
        | GrantError::InvalidLevel
        | GrantError::OrgRequiredForOrgScope
        | GrantError::OrgNotAllowedForAdminScope => {
            (StatusCode::BAD_REQUEST, e.to_string())
        }
        GrantError::Db(err) => {
            tracing::error!(error = %err, "grant operation failed");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to save permission grant".to_string())
        }
    }
}

async fn require_grant_within_ceiling(
    pool: &sqlx::PgPool,
    granter_id: Uuid,
    scope: &str,
    resource: &str,
    actions: &[String],
) -> Result<(), (StatusCode, String)> {
    // Platform admins are unrestricted by design (they're already full platform admins, not
    // subject to the "manage the roster without being a full admin" ceiling this check exists
    // for) and compute_permissions() only hardcodes their admin:user:*/admin:system_config:*
    // grants, not a wildcard over arbitrary admin-scope resources — so without this bypass a
    // platform admin granting e.g. `admin:billing:[view]` would incorrectly be blocked.
    let is_platform_admin: bool = sqlx::query_scalar("SELECT is_platform_admin FROM users WHERE id = $1")
        .bind(granter_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to check platform admin status for ceiling check");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to verify granting permissions".to_string())
        })?;
    if is_platform_admin {
        return Ok(());
    }

    let granter_permissions = compute_permissions(pool, granter_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to compute granter permissions for ceiling check");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to verify granting permissions".to_string())
    })?;
    let granter_claims = Claims::new(granter_id, Uuid::nil(), granter_permissions, 0);
    let within_ceiling = actions.iter().all(|action| granter_claims.has_permission(scope, resource, action));
    if within_ceiling {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "cannot grant a permission you do not already hold yourself".to_string()))
    }
}

#[derive(Serialize)]
pub struct UserSummary {
    pub id: Uuid,
    pub email: String,
    pub is_platform_admin: bool,
    pub is_staff: bool,
    pub org_count: i64,
    pub plan_name: String,
    /// Their allowance is an admin's override.
    pub custom_quota: bool,
    /// Tokens a month on Nomi's models (the override, else the plan's).
    pub monthly_tokens: i64,
    /// Tokens used on Nomi's models this calendar month (UTC).
    pub tokens_used: i64,
}

#[derive(Serialize)]
pub struct UserListResponse {
    pub users: Vec<UserSummary>,
    pub total: i64,
}

#[derive(Deserialize)]
pub struct UserListQuery {
    pub query: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[tracing::instrument(skip(state, claims, q))]
pub async fn list_users(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<UserListQuery>,
) -> Result<Json<UserListResponse>, (StatusCode, &'static str)> {
    require_user_or_people_permission(&claims, "view")?;

    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * page_size;
    let search = q.query.filter(|s| !s.trim().is_empty());

    #[allow(clippy::type_complexity)]
    let rows: Vec<(Uuid, String, bool, bool, i64, String, bool, i64, i64)> = sqlx::query_as(&format!(
        "SELECT u.id, COALESCE(wc.email, g.email, '') AS email, u.is_platform_admin, \
                EXISTS(SELECT 1 FROM user_permissions up WHERE up.user_id = u.id AND up.scope_type = 'admin') AS has_admin_grant, \
                (SELECT COUNT(*) FROM memberships m WHERE m.user_id = u.id AND m.status = 'active') AS org_count, \
                p.name, \
                (s.quota_override IS NOT NULL AND (s.override_until IS NULL OR s.override_until > now())) AS custom_quota, \
                CASE WHEN s.quota_override IS NOT NULL AND (s.override_until IS NULL OR s.override_until > now()) \
                     THEN s.quota_override ELSE p.monthly_tokens END AS monthly_tokens, \
                (SELECT COALESCE(ROUND(SUM({counted})), 0)::bigint FROM llm_usage l \
                  WHERE l.user_id = u.id AND l.source = 'nomi' AND NOT l.not_charged AND l.created_at >= date_trunc('month', now())) AS tokens_used \
         FROM users u \
         LEFT JOIN web_credentials wc ON wc.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id \
         LEFT JOIN user_subscriptions s ON s.user_id = u.id \
         JOIN plans p ON p.id = COALESCE(s.plan_id, (SELECT id FROM plans ORDER BY is_default DESC, sort_order LIMIT 1)) \
         WHERE (wc.user_id IS NOT NULL OR g.user_id IS NOT NULL) \
           AND ($1::text IS NULL OR COALESCE(wc.email, g.email, '') ILIKE '%' || $1 || '%') \
         ORDER BY COALESCE(wc.email, g.email, '') ASC \
         LIMIT $2 OFFSET $3",
        counted = nomi_usage::counted_tokens_sql("l.")
    ))
    .bind(&search)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to list users");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to list users")
    })?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users u \
         LEFT JOIN web_credentials wc ON wc.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id \
         WHERE (wc.user_id IS NOT NULL OR g.user_id IS NOT NULL) \
           AND ($1::text IS NULL OR COALESCE(wc.email, g.email, '') ILIKE '%' || $1 || '%')",
    )
    .bind(&search)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to count users");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to count users")
    })?;

    let users = rows
        .into_iter()
        .map(|(id, email, is_platform_admin, has_admin_grant, org_count, plan_name, custom_quota, monthly_tokens, tokens_used)| UserSummary {
            id,
            email,
            is_platform_admin,
            is_staff: is_platform_admin || has_admin_grant,
            org_count,
            plan_name,
            custom_quota,
            monthly_tokens,
            tokens_used,
        })
        .collect();

    Ok(Json(UserListResponse { users, total }))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct MembershipRow {
    pub org_id: Uuid,
    pub org_name: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct UserDetailResponse {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub is_platform_admin: bool,
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub plan_name: String,
    pub custom_quota: bool,
    pub monthly_tokens: i64,
    pub tokens_used: i64,
    pub tokens_all_time: i64,
    pub project_count: i64,
    pub permissions: Vec<nomi_auth::grants::PermissionGrant>,
    pub memberships: Vec<MembershipRow>,
}

async fn load_user_detail(pool: &sqlx::PgPool, user_id: Uuid, include_permissions: bool) -> Result<UserDetailResponse, (StatusCode, &'static str)> {
    #[allow(clippy::type_complexity)]
    let row: Option<(
        String,
        DateTime<Utc>,
        bool,
        Option<String>,
        Option<String>,
        String,
        bool,
        i64,
        i64,
        i64,
        i64,
    )> = sqlx::query_as(&format!(
        "SELECT COALESCE(wc.email, g.email, '') AS email, u.created_at, u.is_platform_admin, up.display_name, up.username, \
                p.name, \
                (s.quota_override IS NOT NULL AND (s.override_until IS NULL OR s.override_until > now())) AS custom_quota, \
                CASE WHEN s.quota_override IS NOT NULL AND (s.override_until IS NULL OR s.override_until > now()) \
                     THEN s.quota_override ELSE p.monthly_tokens END AS monthly_tokens, \
                (SELECT COALESCE(ROUND(SUM({counted})), 0)::bigint FROM llm_usage l \
                  WHERE l.user_id = u.id AND l.source = 'nomi' AND NOT l.not_charged AND l.created_at >= date_trunc('month', now())) AS tokens_used, \
                (SELECT COALESCE(ROUND(SUM({counted})), 0)::bigint FROM llm_usage l \
                  WHERE l.user_id = u.id) AS tokens_all_time, \
                (SELECT COUNT(*) FROM projects pr WHERE pr.user_id = u.id) AS project_count \
         FROM users u \
         LEFT JOIN web_credentials wc ON wc.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id \
         LEFT JOIN user_profiles up ON up.user_id = u.id \
         LEFT JOIN user_subscriptions s ON s.user_id = u.id \
         JOIN plans p ON p.id = COALESCE(s.plan_id, (SELECT id FROM plans ORDER BY is_default DESC, sort_order LIMIT 1)) \
         WHERE u.id = $1 AND (wc.user_id IS NOT NULL OR g.user_id IS NOT NULL)",
        counted = nomi_usage::counted_tokens_sql("l.")
    ))
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to load user");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load user")
    })?;

    let (
        email,
        created_at,
        is_platform_admin,
        display_name,
        username,
        plan_name,
        custom_quota,
        monthly_tokens,
        tokens_used,
        tokens_all_time,
        project_count,
    ) = row.ok_or((StatusCode::NOT_FOUND, "user not found"))?;

    let permissions = if include_permissions {
        list_grants_for_user(pool, user_id).await.map_err(|e| {
            tracing::error!(error = %e, "failed to load permissions");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load permissions")
        })?
    } else {
        Vec::new()
    };
    let memberships = load_memberships(pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to load memberships");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load memberships")
    })?;

    Ok(UserDetailResponse {
        id: user_id,
        email,
        created_at,
        is_platform_admin,
        display_name,
        username,
        plan_name,
        custom_quota,
        monthly_tokens,
        tokens_used,
        tokens_all_time,
        project_count,
        permissions,
        memberships,
    })
}

async fn load_memberships(pool: &sqlx::PgPool, user_id: Uuid) -> Result<Vec<MembershipRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT m.org_id, o.name AS org_name, m.role \
         FROM memberships m JOIN organizations o ON o.id = m.org_id \
         WHERE m.user_id = $1 AND m.status = 'active' \
         ORDER BY o.name ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[tracing::instrument(skip(state, claims))]
pub async fn get_user_detail(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
) -> Result<Json<UserDetailResponse>, (StatusCode, &'static str)> {
    require_user_or_people_permission(&claims, "view")?;
    let include_permissions = claims.has_permission("admin", "user", "view");
    Ok(Json(load_user_detail(&state.pool, user_id, include_permissions).await?))
}

#[derive(Deserialize)]
pub struct UpdateUserProfileRequest {
    pub display_name: Option<String>,
    pub username: Option<String>,
}

#[tracing::instrument(skip(state, claims, req))]
pub async fn update_user_profile(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UpdateUserProfileRequest>,
) -> Result<Json<UserDetailResponse>, (StatusCode, String)> {
    require_user_or_people_permission(&claims, "write").map_err(|(status, msg)| (status, msg.to_string()))?;

    if let Some(username) = &req.username {
        if !username.is_empty() && !username.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
            return Err((
                StatusCode::BAD_REQUEST,
                "username may only contain letters, numbers, underscores, and periods".to_string(),
            ));
        }
    }

    sqlx::query(
        "INSERT INTO user_profiles (user_id, display_name, username) VALUES ($1, $2, $3) \
         ON CONFLICT (user_id) DO UPDATE SET \
             display_name = COALESCE($2, user_profiles.display_name), \
             username = COALESCE($3, user_profiles.username), \
             updated_at = now()",
    )
    .bind(user_id)
    .bind(req.display_name.as_deref().filter(|s| !s.is_empty()))
    .bind(req.username.as_deref().filter(|s| !s.is_empty()))
    .execute(&state.pool)
    .await
    .map_err(|e| {
        if let Some(db_err) = e.as_database_error() {
            if db_err.is_unique_violation() {
                return (StatusCode::CONFLICT, "that username is already taken".to_string());
            }
        }
        tracing::error!(error = %e, "failed to save user profile");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to save user profile".to_string())
    })?;

    let include_permissions = claims.has_permission("admin", "user", "view");
    let detail = load_user_detail(&state.pool, user_id, include_permissions)
        .await
        .map_err(|(status, msg)| (status, msg.to_string()))?;

    Ok(Json(detail))
}

#[derive(Deserialize)]
pub struct GrantPermissionRequest {
    pub scope_type: String,
    pub org_id: Option<Uuid>,
    pub resource: String,
    pub actions: Vec<String>,
}

#[tracing::instrument(skip(state, claims, req))]
pub async fn grant_user_permission(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<GrantPermissionRequest>,
) -> Result<Json<Vec<nomi_auth::grants::PermissionGrant>>, (StatusCode, String)> {
    require_user_permission(&claims, "manage").map_err(|(status, msg)| (status, msg.to_string()))?;

    if req.scope_type != "admin" && req.scope_type != "org" {
        return Err((StatusCode::BAD_REQUEST, "scope_type must be 'admin' or 'org'".to_string()));
    }
    let scope = if req.scope_type == "admin" {
        "admin".to_string()
    } else {
        req.org_id.ok_or((StatusCode::BAD_REQUEST, "org_id is required when scope_type is org".to_string()))?.to_string()
    };

    require_grant_within_ceiling(&state.pool, claims.sub, &scope, &req.resource, &req.actions).await?;

    let grants = grant_permission(
        &state.pool,
        NewGrant {
            user_id,
            scope_type: &req.scope_type,
            org_id: req.org_id,
            resource: &req.resource,
            actions: &req.actions,
            granted_by: claims.sub,
        },
    )
    .await
    .map_err(grant_error_to_response)?;

    Ok(Json(grants))
}

#[tracing::instrument(skip(state, claims))]
pub async fn revoke_user_permission(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((user_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<nomi_auth::grants::PermissionGrant>>, (StatusCode, &'static str)> {
    require_user_permission(&claims, "manage")?;

    // Taking access away is held to the same ceiling as giving it.
    let existing = list_grants_for_user(&state.pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to load permissions");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load permissions")
    })?;
    if let Some(grant) = existing.iter().find(|g| g.id == permission_id) {
        let scope = match grant.org_id {
            Some(org_id) => org_id.to_string(),
            None => "admin".to_string(),
        };
        require_grant_within_ceiling(&state.pool, claims.sub, &scope, &grant.resource, &grant.actions)
            .await
            .map_err(|(status, _)| (status, "cannot revoke a permission you do not already hold yourself"))?;
    }

    let grants = revoke_permission(&state.pool, user_id, permission_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to revoke permission");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to revoke permission")
    })?;

    Ok(Json(grants))
}

#[derive(Deserialize)]
pub struct AdminAccessEntry {
    pub resource: String,
    /// view, write or manage.
    pub level: String,
}

#[derive(Deserialize)]
pub struct SetAdminAccessRequest {
    pub access: Vec<AdminAccessEntry>,
}

/// `PUT /api/admin/users/:id/admin-access`: their admin role as a whole, each area at one
/// level. Every area whose level changes must be within what the person saving holds.
#[tracing::instrument(skip(state, claims, req))]
pub async fn put_admin_access(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<SetAdminAccessRequest>,
) -> Result<Json<Vec<nomi_auth::grants::PermissionGrant>>, (StatusCode, String)> {
    require_user_permission(&claims, "manage").map_err(|(status, msg)| (status, msg.to_string()))?;

    let existing = list_grants_for_user(&state.pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to load permissions");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load permissions".to_string())
    })?;
    let current = |resource: &str| {
        existing
            .iter()
            .filter(|g| g.scope_type == "admin" && g.resource == resource)
            .find_map(|g| catalog::highest(g.actions.iter().map(String::as_str)))
    };

    let mut wanted: Vec<(String, String)> = Vec::new();
    for entry in &req.access {
        if wanted.iter().any(|(r, _)| *r == entry.resource) {
            return Err((StatusCode::BAD_REQUEST, format!("{} is listed twice", entry.resource)));
        }
        wanted.push((entry.resource.clone(), entry.level.clone()));
    }

    // Each area that changes, at the higher of its old and new level.
    let mut touched: Vec<(String, &str)> = Vec::new();
    for resource in catalog::ADMIN_RESOURCES {
        let before = current(resource);
        let after = wanted.iter().find(|(r, _)| r == resource).map(|(_, l)| l.as_str());
        if before == after {
            continue;
        }
        let top = match (before.and_then(catalog::rank), after.and_then(catalog::rank)) {
            (Some(a), Some(b)) => catalog::LEVELS[a.max(b)],
            (Some(a), None) | (None, Some(a)) => catalog::LEVELS[a],
            (None, None) => continue,
        };
        touched.push((resource.to_string(), top));
    }
    for (resource, level) in &touched {
        require_grant_within_ceiling(&state.pool, claims.sub, "admin", resource, &[level.to_string()]).await?;
    }

    let grants = set_admin_access(&state.pool, user_id, &wanted, claims.sub).await.map_err(grant_error_to_response)?;
    Ok(Json(grants))
}

#[derive(Deserialize)]
pub struct AssignOrgRequest {
    pub org_id: Uuid,
    pub role: String,
}

const ALLOWED_ROLES: [&str; 3] = ["owner", "admin", "member"];

#[tracing::instrument(skip(state, claims, req))]
pub async fn assign_user_to_org(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<AssignOrgRequest>,
) -> Result<Json<Vec<MembershipRow>>, (StatusCode, &'static str)> {
    require_user_or_people_permission(&claims, "write")?;

    if !ALLOWED_ROLES.contains(&req.role.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "role must be owner, admin, or member"));
    }

    sqlx::query(
        "INSERT INTO memberships (org_id, user_id, role, status) VALUES ($1, $2, $3, 'active') \
         ON CONFLICT (org_id, user_id) DO UPDATE SET role = EXCLUDED.role, status = 'active'",
    )
    .bind(req.org_id)
    .bind(user_id)
    .bind(&req.role)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to assign user to org");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to assign user to org")
    })?;

    let memberships = load_memberships(&state.pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to reload memberships");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to reload memberships")
    })?;
    Ok(Json(memberships))
}

#[tracing::instrument(skip(state, claims))]
pub async fn remove_user_from_org(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((user_id, org_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<MembershipRow>>, (StatusCode, &'static str)> {
    require_user_or_people_permission(&claims, "write")?;

    sqlx::query("UPDATE memberships SET status = 'removed' WHERE org_id = $1 AND user_id = $2")
        .bind(org_id)
        .bind(user_id)
        .execute(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to remove membership");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to remove membership")
        })?;

    let memberships = load_memberships(&state.pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "failed to reload memberships");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to reload memberships")
    })?;
    Ok(Json(memberships))
}

#[derive(Serialize)]
pub struct OrgOption {
    pub id: Uuid,
    pub name: String,
}

#[tracing::instrument(skip(state, claims))]
pub async fn list_orgs(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<Vec<OrgOption>>, (StatusCode, &'static str)> {
    if !(claims.has_permission("admin", "user", "view")
        || claims.has_permission("admin", "people", "view")
        || claims.has_permission("admin", "organizations", "view")
        || claims.has_permission("admin", "projects", "view"))
    {
        return Err((StatusCode::FORBIDDEN, "not authorized to list organizations"));
    }

    let orgs = sqlx::query_as("SELECT id, name FROM organizations WHERE is_personal = false AND deleted_at IS NULL ORDER BY name ASC")
        .fetch_all(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to list orgs");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to list orgs")
        })?
        .into_iter()
        .map(|(id, name)| OrgOption { id, name })
        .collect();

    Ok(Json(orgs))
}
