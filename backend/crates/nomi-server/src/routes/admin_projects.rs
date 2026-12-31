//! Admin → Projects and Sandboxes. Every project with its live sandbox's phase, how many sandboxes
//! it has had and its issues; every sandbox record (`sandbox_instances`) in whatever state; and a
//! project's issues, read only, for an admin who isn't one of its people.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::{require_admin, require_admin_owned};
use crate::sandbox_store::{State as SandboxState, PHASE_IDLE};

/// The admin area these pages belong to.
pub const AREA: &str = "projects";
/// The most rows one page of either list holds.
const LIST_LIMIT: i64 = 500;

type Refused = (StatusCode, &'static str);

fn failed(what: &'static str) -> impl Fn(sqlx::Error) -> Refused {
    move |e| {
        tracing::error!(error = %e, "admin projects: {what}");
        (StatusCode::INTERNAL_SERVER_ERROR, what)
    }
}

/// A sandbox's provider state as the project page names it: idle, waking, running, stopping,
/// stopped or error.
pub fn phase_of(state: &str) -> &'static str {
    SandboxState::parse(state).map(SandboxState::phase).unwrap_or(PHASE_IDLE)
}

const OWNER_EMAIL: &str = "COALESCE(w.email, g.email)";

#[derive(Deserialize)]
pub struct ProjectQuery {
    /// Part of a project's name, its workspace's name, or its owner's email.
    pub q: Option<String>,
    pub org: Option<Uuid>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminProject {
    pub id: Uuid,
    pub org_id: Uuid,
    pub name: String,
    pub owner_email: Option<String>,
    pub workspace: Option<String>,
    pub runtime: String,
    pub created_at: DateTime<Utc>,
    /// The live sandbox's state, when the project has one.
    #[serde(skip)]
    pub sandbox_state: Option<String>,
    #[sqlx(skip)]
    pub sandbox_phase: Option<&'static str>,
    pub sandbox_records: i64,
    pub open_issues: i64,
    pub issues: i64,
}

#[derive(Serialize)]
pub struct ProjectsResponse {
    pub projects: Vec<AdminProject>,
}

/// Every project with its owner, workspace, live sandbox and issue counts; the caller adds the
/// `WHERE`.
fn project_rows() -> String {
    format!(
        "SELECT p.id, p.org_id, p.name, {OWNER_EMAIL} AS owner_email, o.name AS workspace, p.runtime, p.created_at, \
                s.state AS sandbox_state, \
                (SELECT count(*) FROM sandbox_instances i WHERE i.project_id = p.id) AS sandbox_records, \
                (SELECT count(*) FROM project_issues pi WHERE pi.project_id = p.id AND pi.status = 'open') AS open_issues, \
                (SELECT count(*) FROM project_issues pi WHERE pi.project_id = p.id) AS issues \
         FROM projects p \
         LEFT JOIN organizations o ON o.id = p.org_id \
         LEFT JOIN project_sandboxes s ON s.project_id = p.id \
         LEFT JOIN web_credentials w ON w.user_id = p.user_id \
         LEFT JOIN google_identities g ON g.user_id = p.user_id"
    )
}

/// `GET /api/admin/projects?q=&org=`: newest first.
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<ProjectQuery>) -> Result<Json<ProjectsResponse>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let search = query.q.map(|q| q.trim().to_string()).filter(|q| !q.is_empty());
    let mut projects: Vec<AdminProject> = sqlx::query_as(&format!(
        "{} \
         WHERE ($1::text IS NULL OR p.name ILIKE '%' || $1 || '%' OR {OWNER_EMAIL} ILIKE '%' || $1 || '%' OR o.name ILIKE '%' || $1 || '%') \
           AND ($2::uuid IS NULL OR p.org_id = $2) \
         ORDER BY p.created_at DESC LIMIT $3",
        project_rows()
    ))
    .bind(search)
    .bind(query.org)
    .bind(LIST_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(failed("failed to list projects"))?;
    for project in &mut projects {
        project.sandbox_phase = project.sandbox_state.as_deref().map(phase_of);
    }
    Ok(Json(ProjectsResponse { projects }))
}

#[derive(Deserialize)]
pub struct SandboxQuery {
    pub project: Option<Uuid>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminSandbox {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub provider: String,
    pub sandbox_id: String,
    pub state: String,
    #[sqlx(skip)]
    pub phase: &'static str,
    /// The project's live sandbox; the others ended.
    pub current: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct SandboxesResponse {
    pub sandboxes: Vec<AdminSandbox>,
    /// Made ahead for new projects, so in no project yet (`warm_sandboxes`); none in one project's list.
    pub spares: Vec<SpareSandbox>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct SpareSandbox {
    pub id: Uuid,
    pub provider: String,
    /// None until the provider has made it.
    pub sandbox_id: Option<String>,
    /// `making` or `ready`.
    pub state: String,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/sandboxes?project=`: every sandbox record, newest first, one project's when asked.
pub async fn sandboxes(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<SandboxQuery>) -> Result<Json<SandboxesResponse>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut sandboxes: Vec<AdminSandbox> = sqlx::query_as(
        "SELECT i.id, i.project_id, p.name AS project_name, i.provider, i.sandbox_id, i.state, i.ended_at IS NULL AS current, \
                i.created_at, i.updated_at, i.ended_at \
         FROM sandbox_instances i JOIN projects p ON p.id = i.project_id \
         WHERE $1::uuid IS NULL OR i.project_id = $1 \
         ORDER BY i.created_at DESC, i.id DESC LIMIT $2",
    )
    .bind(query.project)
    .bind(LIST_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(failed("failed to list sandboxes"))?;
    let spares = sqlx::query_as("SELECT id, provider, sandbox_id, state, created_at FROM warm_sandboxes WHERE $1::uuid IS NULL ORDER BY created_at DESC, id LIMIT $2")
        .bind(query.project)
        .bind(LIST_LIMIT)
        .fetch_all(&state.pool)
        .await
        .map_err(failed("failed to list spare sandboxes"))?;
    for sandbox in &mut sandboxes {
        sandbox.phase = phase_of(&sandbox.state);
    }
    Ok(Json(SandboxesResponse { sandboxes, spares }))
}

/// `GET /api/admin/projects/:id`: one project, as the list shows it.
pub async fn show(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<AdminProject>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut project: AdminProject = sqlx::query_as(&format!("{} WHERE p.id = $1", project_rows()))
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(failed("failed to read the project"))?
        .ok_or((StatusCode::NOT_FOUND, "no such project"))?;
    project.sandbox_phase = project.sandbox_state.as_deref().map(phase_of);
    Ok(Json(project))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct IssueProject {
    pub id: Uuid,
    pub name: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminIssue {
    pub number: i32,
    pub title: String,
    pub kind: String,
    pub severity: String,
    pub status: String,
    pub column_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct IssuesResponse {
    pub project: IssueProject,
    pub issues: Vec<AdminIssue>,
}

/// `GET /api/admin/projects/:id/issues`: open and closed, newest first.
pub async fn issues(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<IssuesResponse>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let project: IssueProject = sqlx::query_as("SELECT id, name FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(failed("failed to read the project"))?
        .ok_or((StatusCode::NOT_FOUND, "no such project"))?;
    let issues: Vec<AdminIssue> = sqlx::query_as(
        "SELECT i.number, i.title, i.kind, i.severity, i.status, c.name AS column_name, i.created_at, i.updated_at, i.closed_at \
         FROM project_issues i LEFT JOIN project_issue_columns c ON c.id = i.column_id \
         WHERE i.project_id = $1 ORDER BY i.created_at DESC, i.number DESC LIMIT $2",
    )
    .bind(project_id)
    .bind(LIST_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(failed("failed to list issues"))?;
    Ok(Json(IssuesResponse { project, issues }))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AdminUserProject {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub runtime: String,
    pub workspace: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip)]
    pub sandbox_state: Option<String>,
    #[sqlx(skip)]
    pub sandbox_phase: Option<&'static str>,
    pub sandbox_records: i64,
    pub open_issues: i64,
    pub issues: i64,
    pub file_count: i64,
    pub storage_bytes: i64,
}

#[derive(Serialize)]
pub struct UserProjectsResponse {
    pub projects: Vec<AdminUserProject>,
}

pub async fn list_for_user(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
) -> Result<Json<UserProjectsResponse>, Refused> {
    require_admin(&claims, AREA, "view")
        .or_else(|_| require_admin(&claims, "user", "view"))
        .or_else(|_| require_admin(&claims, "people", "view"))?;
    let mut projects: Vec<AdminUserProject> = sqlx::query_as(
        "SELECT p.id, p.name, p.description, p.status, p.runtime, o.name AS workspace, p.created_at, p.updated_at, \
                s.state AS sandbox_state, \
                (SELECT count(*) FROM sandbox_instances i WHERE i.project_id = p.id) AS sandbox_records, \
                (SELECT count(*) FROM project_issues pi WHERE pi.project_id = p.id AND pi.status = 'open') AS open_issues, \
                (SELECT count(*) FROM project_issues pi WHERE pi.project_id = p.id) AS issues, \
                (SELECT count(*) FROM project_files pf WHERE pf.project_id = p.id) AS file_count, \
                (SELECT COALESCE(SUM(pf.size_bytes), 0)::bigint FROM project_files pf WHERE pf.project_id = p.id) AS storage_bytes \
         FROM projects p \
         LEFT JOIN organizations o ON o.id = p.org_id \
         LEFT JOIN project_sandboxes s ON s.project_id = p.id \
         WHERE p.user_id = $1 \
         ORDER BY p.updated_at DESC, p.created_at DESC LIMIT $2",
    )
    .bind(user_id)
    .bind(LIST_LIMIT)
    .fetch_all(&state.pool)
    .await
    .map_err(failed("failed to list user projects"))?;
    for project in &mut projects {
        project.sandbox_phase = project.sandbox_state.as_deref().map(phase_of);
    }
    Ok(Json(UserProjectsResponse { projects }))
}

#[derive(Deserialize)]
pub struct UpdateAdminProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

pub async fn update(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UpdateAdminProjectRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    require_admin(&claims, AREA, "write")
        .or_else(|_| require_admin(&claims, "user", "manage"))
        .or_else(|_| require_admin(&claims, "people", "manage"))
        .map_err(|(s, m)| (s, m.to_string()))?;

    let name = req.name.map(|n| n.trim().to_string());
    if let Some(ref n) = name {
        if n.is_empty() || n.len() > 120 {
            return Err((StatusCode::BAD_REQUEST, "project name must be 1 to 120 characters".to_string()));
        }
    }
    let description = req.description.map(|d| d.trim().to_string());

    let updated = sqlx::query(
        "UPDATE projects \
         SET name = COALESCE($2, name), \
             description = CASE WHEN $3::boolean THEN $4 ELSE description END, \
             updated_at = now() \
         WHERE id = $1",
    )
    .bind(project_id)
    .bind(name)
    .bind(description.is_some())
    .bind(description.filter(|d| !d.is_empty()))
    .execute(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, %project_id, "admin projects: failed to update project");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to update project".to_string())
    })?;

    if updated.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "no such project".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<StatusCode, Refused> {
    require_admin(&claims, AREA, "manage")
        .or_else(|_| require_admin(&claims, "user", "manage"))
        .or_else(|_| require_admin(&claims, "people", "manage"))?;
    // What it has outside the database is queued with it, for the workers to remove: its Shipyard
    // app and stored files here, its app on any other host by the table's own trigger.
    let mut tx = state.pool.begin().await.map_err(failed("failed to delete project"))?;
    sqlx::query(
        "INSERT INTO erasure_cleanups (kind, target, org_key) \
         SELECT 'shipyard_app', shipyard_app, org_id::text FROM projects WHERE id = $1 AND shipyard_app IS NOT NULL",
    )
    .bind(project_id)
    .execute(&mut *tx)
    .await
    .map_err(failed("failed to delete project"))?;
    sqlx::query(
        "INSERT INTO erasure_cleanups (kind, target) SELECT 'project_prefix', v.prefix FROM projects p, \
         LATERAL (VALUES (p.id::text), ('publishes/' || p.id::text), ('artifacts/' || p.id::text), ($2 || '/' || p.id::text)) v(prefix) WHERE p.id = $1",
    )
    .bind(project_id)
    .bind(nomi_agent_coding::files::VERSION_BLOBS_PREFIX)
    .execute(&mut *tx)
    .await
    .map_err(failed("failed to delete project"))?;
    let deleted = sqlx::query("DELETE FROM projects WHERE id = $1").bind(project_id).execute(&mut *tx).await.map_err(failed("failed to delete project"))?;
    if deleted.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "no such project"));
    }
    tx.commit().await.map_err(failed("failed to delete project"))?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct TransferAdminProjectRequest {
    pub target_org_id: Uuid,
}

#[derive(Serialize)]
pub struct TransferAdminProjectResponse {
    pub project_id: Uuid,
    pub org_id: Uuid,
    pub owner_id: Uuid,
}

pub async fn transfer(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<TransferAdminProjectRequest>,
) -> Result<Json<TransferAdminProjectResponse>, (StatusCode, String)> {
    require_admin_owned(&claims, AREA, "write")?;

    let project_row: Option<(Uuid, Uuid, String)> = sqlx::query_as("SELECT org_id, session_id, name FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "admin projects: failed to load project for transfer");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load project".to_string())
        })?;
    let (current_org_id, session_id, project_name) = project_row.ok_or((StatusCode::NOT_FOUND, "no such project".to_string()))?;

    if req.target_org_id == current_org_id {
        return Err((StatusCode::BAD_REQUEST, "project is already in this organization".to_string()));
    }

    let target_org_exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM organizations WHERE id = $1 AND deleted_at IS NULL)")
        .bind(req.target_org_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, target_org_id = %req.target_org_id, "admin projects: failed to verify target organization");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to verify target organization".to_string())
        })?;
    if !target_org_exists {
        return Err((StatusCode::NOT_FOUND, "target organization not found".to_string()));
    }

    let target_owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT m.user_id FROM memberships m \
         WHERE m.org_id = $1 AND m.status = 'active' \
         ORDER BY (m.role = 'owner') DESC, (m.role = 'admin') DESC, m.created_at ASC \
         LIMIT 1",
    )
    .bind(req.target_org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, target_org_id = %req.target_org_id, "admin projects: failed to find target organization owner");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to find target organization owner".to_string())
    })?;
    let target_owner_id = target_owner.ok_or((StatusCode::BAD_REQUEST, "target organization has no active members or owner".to_string()))?;

    crate::routes::projects::move_project(
        &state,
        project_id,
        session_id,
        &project_name,
        current_org_id,
        req.target_org_id,
        target_owner_id,
        claims.sub,
    )
    .await?;

    Ok(Json(TransferAdminProjectResponse {
        project_id,
        org_id: req.target_org_id,
        owner_id: target_owner_id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sandbox_state_reads_as_the_project_pages_phase() {
        assert_eq!(phase_of("running"), "running");
        assert_eq!(phase_of("creating"), "waking");
        assert_eq!(phase_of("starting"), "waking");
        assert_eq!(phase_of("stopping"), "stopping");
        assert_eq!(phase_of("stopped"), "stopped");
        assert_eq!(phase_of("gone"), "idle");
        assert_eq!(phase_of("none"), "idle");
        assert_eq!(phase_of("error"), "error");
        assert_eq!(phase_of("something new"), "idle");
    }
}
