//! Project Personalize (Personal / Organization / App instructions) and Shared Memory Markdown
//! documents (`MEMORY.md` + custom `.md` docs with revision history) consumed by every Nomi Crew
//! agent working on the user's app via `nomi_agent_core::project_crew_context`.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};
use crate::routes::project_seo::user_plan_info;

pub const MAX_INSTRUCTION_CHARS: usize = 10_000;
pub const MAX_MEMORY_LINES: usize = 75;
const MAX_FILENAME_CHARS: usize = 64;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PersonalizeScopeState {
    pub content: String,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectPersonalizeResponse {
    pub personal: PersonalizeScopeState,
    pub organization: PersonalizeScopeState,
    pub app: PersonalizeScopeState,
    pub max_chars: usize,
    pub can_edit_personalize: bool,
    pub plan_slug: String,
    pub plan_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SavePersonalizeRequest {
    pub scope: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoryDocRecord {
    pub id: Uuid,
    pub scope: String,
    pub filename: String,
    pub content: String,
    pub line_count: usize,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectMemoryDocsResponse {
    pub docs: Vec<MemoryDocRecord>,
    pub max_lines: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMemoryDocRequest {
    pub scope: String,
    pub filename: String,
    pub content: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateMemoryDocRequest {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MemoryDocRevision {
    pub id: Uuid,
    pub document_id: Uuid,
    pub content: String,
    pub line_count: usize,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MemoryDocHistoryResponse {
    pub revisions: Vec<MemoryDocRevision>,
}

pub fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}

pub fn normalize_memory_filename(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "filename is required".to_string()));
    }
    let with_ext = if trimmed.to_ascii_lowercase().ends_with(".md") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.md")
    };
    if with_ext.chars().count() > MAX_FILENAME_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("filename can be at most {MAX_FILENAME_CHARS} characters"),
        ));
    }
    let valid = with_ext
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid || with_ext.starts_with('.') || with_ext.contains("..") {
        return Err((
            StatusCode::BAD_REQUEST,
            "filename may only contain letters, numbers, dashes, underscores, and .md".to_string(),
        ));
    }
    Ok(with_ext)
}

pub fn validate_memory_content(content: &str) -> Result<usize, ApiError> {
    let lines = count_lines(content);
    if lines > MAX_MEMORY_LINES {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("memory file can have at most {MAX_MEMORY_LINES} lines"),
        ));
    }
    Ok(lines)
}

async fn project_org_id(pool: &PgPool, project_id: Uuid) -> Result<Uuid, ApiError> {
    sqlx::query_scalar("SELECT org_id FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await
        .map_err(internal("failed to load project organization"))?
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))
}

async fn load_scope_instruction(
    pool: &PgPool,
    scope: &str,
    scope_id: Uuid,
) -> Result<PersonalizeScopeState, sqlx::Error> {
    let row: Option<(String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT content, updated_at FROM crew_personalize_instructions WHERE scope = $1 AND scope_id = $2",
    )
    .bind(scope)
    .bind(scope_id)
    .fetch_optional(pool)
    .await?;

    Ok(match row {
        Some((content, updated_at)) => PersonalizeScopeState {
            content,
            updated_at: Some(updated_at),
        },
        None => PersonalizeScopeState {
            content: String::new(),
            updated_at: None,
        },
    })
}

async fn ensure_default_memory_docs(
    pool: &PgPool,
    project_id: Uuid,
    org_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    for (scope, scope_id) in [("app", project_id), ("organization", org_id)] {
        sqlx::query(
            "INSERT INTO crew_memory_documents (scope, scope_id, filename, content, updated_by) \
             VALUES ($1, $2, 'MEMORY.md', '', $3) \
             ON CONFLICT (scope, scope_id, filename) DO NOTHING",
        )
        .bind(scope)
        .bind(scope_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// `GET /api/projects/:id/personalize`
pub async fn get_personalize(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectPersonalizeResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (_can_paid, plan_slug, plan_name) = user_plan_info(&state.pool, claims.sub, is_admin).await;

    let personal = load_scope_instruction(&state.pool, "personal", claims.sub)
        .await
        .map_err(internal("failed to load personal instructions"))?;
    let organization = load_scope_instruction(&state.pool, "organization", org_id)
        .await
        .map_err(internal("failed to load organization instructions"))?;
    let app = load_scope_instruction(&state.pool, "app", project_id)
        .await
        .map_err(internal("failed to load app instructions"))?;

    Ok(Json(ProjectPersonalizeResponse {
        personal,
        organization,
        app,
        max_chars: MAX_INSTRUCTION_CHARS,
        can_edit_personalize: true,
        plan_slug,
        plan_name,
    }))
}

/// `PUT /api/projects/:id/personalize`
pub async fn save_personalize(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<SavePersonalizeRequest>,
) -> Result<Json<ProjectPersonalizeResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;

    let scope = req.scope.trim().to_ascii_lowercase();
    let scope_id = match scope.as_str() {
        "personal" => claims.sub,
        "organization" => org_id,
        "app" => project_id,
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "scope must be personal, organization, or app".to_string(),
            ));
        }
    };

    if req.content.chars().count() > MAX_INSTRUCTION_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("instructions can be at most {MAX_INSTRUCTION_CHARS} characters"),
        ));
    }

    sqlx::query(
        "INSERT INTO crew_personalize_instructions (scope, scope_id, content, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (scope, scope_id) DO UPDATE \
         SET content = EXCLUDED.content, updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(&scope)
    .bind(scope_id)
    .bind(&req.content)
    .bind(claims.sub)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to save personalize instructions"))?;

    crate::project_events::changed(project_id, "personalize.updated");

    get_personalize(State(state), AuthClaims(claims), Path(project_id)).await
}

/// `GET /api/projects/:id/memory/docs`
pub async fn list_memory_docs(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectMemoryDocsResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;
    ensure_default_memory_docs(&state.pool, project_id, org_id, claims.sub)
        .await
        .map_err(internal("failed to initialize memory files"))?;

    let rows: Vec<(Uuid, String, String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, scope, filename, content, updated_at \
         FROM crew_memory_documents \
         WHERE (scope = 'app' AND scope_id = $1) OR (scope = 'organization' AND scope_id = $2) \
         ORDER BY CASE WHEN scope = 'app' THEN 0 ELSE 1 END, \
                  CASE WHEN filename = 'MEMORY.md' THEN 0 ELSE 1 END, \
                  filename ASC",
    )
    .bind(project_id)
    .bind(org_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load memory files"))?;

    let docs = rows
        .into_iter()
        .map(|(id, scope, filename, content, updated_at)| {
            let line_count = count_lines(&content);
            MemoryDocRecord {
                id,
                scope,
                filename,
                content,
                line_count,
                updated_at,
            }
        })
        .collect();

    Ok(Json(ProjectMemoryDocsResponse {
        docs,
        max_lines: MAX_MEMORY_LINES,
    }))
}

/// `POST /api/projects/:id/memory/docs`
pub async fn create_memory_doc(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateMemoryDocRequest>,
) -> Result<(StatusCode, Json<MemoryDocRecord>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;
    let scope = req.scope.trim().to_ascii_lowercase();
    let scope_id = match scope.as_str() {
        "app" => project_id,
        "organization" => org_id,
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "scope must be app or organization".to_string(),
            ));
        }
    };
    let filename = normalize_memory_filename(&req.filename)?;
    let content = req.content.unwrap_or_default();
    let line_count = validate_memory_content(&content)?;

    let inserted: Result<(Uuid, DateTime<Utc>), sqlx::Error> = sqlx::query_as(
        "INSERT INTO crew_memory_documents (scope, scope_id, filename, content, updated_by) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, updated_at",
    )
    .bind(&scope)
    .bind(scope_id)
    .bind(&filename)
    .bind(&content)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await;

    let (id, updated_at) = match inserted {
        Ok(v) => v,
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => {
            return Err((
                StatusCode::CONFLICT,
                "a memory file with that name already exists".to_string(),
            ));
        }
        Err(e) => return Err(internal("failed to create memory file")(e)),
    };

    if !content.trim().is_empty() {
        let _ = sqlx::query(
            "INSERT INTO crew_memory_revisions (document_id, content, saved_by) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(&content)
        .bind(claims.sub)
        .execute(&state.pool)
        .await;
    }

    crate::project_events::changed(project_id, "memory.updated");

    Ok((
        StatusCode::CREATED,
        Json(MemoryDocRecord {
            id,
            scope,
            filename,
            content,
            line_count,
            updated_at,
        }),
    ))
}

/// `PUT /api/projects/:id/memory/docs/:doc_id`
pub async fn update_memory_doc(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, doc_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateMemoryDocRequest>,
) -> Result<Json<MemoryDocRecord>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;
    let line_count = validate_memory_content(&req.content)?;

    let existing: Option<(String, String, String)> = sqlx::query_as(
        "SELECT scope, filename, content FROM crew_memory_documents \
         WHERE id = $1 AND ((scope = 'app' AND scope_id = $2) OR (scope = 'organization' AND scope_id = $3))",
    )
    .bind(doc_id)
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load memory file"))?;

    let Some((scope, filename, previous_content)) = existing else {
        return Err((StatusCode::NOT_FOUND, "memory file not found".to_string()));
    };

    if previous_content != req.content {
        let _ = sqlx::query(
            "INSERT INTO crew_memory_revisions (document_id, content, saved_by) VALUES ($1, $2, $3)",
        )
        .bind(doc_id)
        .bind(&previous_content)
        .bind(claims.sub)
        .execute(&state.pool)
        .await;
    }

    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE crew_memory_documents SET content = $2, updated_by = $3, updated_at = now() \
         WHERE id = $1 RETURNING updated_at",
    )
    .bind(doc_id)
    .bind(&req.content)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to save memory file"))?;

    crate::project_events::changed(project_id, "memory.updated");

    Ok(Json(MemoryDocRecord {
        id: doc_id,
        scope,
        filename,
        content: req.content,
        line_count,
        updated_at,
    }))
}

/// `DELETE /api/projects/:id/memory/docs/:doc_id`
pub async fn delete_memory_doc(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;

    let existing: Option<String> = sqlx::query_scalar(
        "SELECT filename FROM crew_memory_documents \
         WHERE id = $1 AND ((scope = 'app' AND scope_id = $2) OR (scope = 'organization' AND scope_id = $3))",
    )
    .bind(doc_id)
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load memory file"))?;

    let Some(filename) = existing else {
        return Err((StatusCode::NOT_FOUND, "memory file not found".to_string()));
    };
    if filename.eq_ignore_ascii_case("MEMORY.md") {
        return Err((
            StatusCode::BAD_REQUEST,
            "MEMORY.md cannot be deleted; clear its text instead".to_string(),
        ));
    }

    sqlx::query("DELETE FROM crew_memory_documents WHERE id = $1")
        .bind(doc_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to delete memory file"))?;

    crate::project_events::changed(project_id, "memory.updated");
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/projects/:id/memory/docs/:doc_id/history`
pub async fn memory_doc_history(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<MemoryDocHistoryResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;

    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM crew_memory_documents \
         WHERE id = $1 AND ((scope = 'app' AND scope_id = $2) OR (scope = 'organization' AND scope_id = $3))",
    )
    .bind(doc_id)
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load memory file"))?;

    if exists.is_none() {
        return Err((StatusCode::NOT_FOUND, "memory file not found".to_string()));
    }

    let rows: Vec<(Uuid, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, content, created_at FROM crew_memory_revisions \
         WHERE document_id = $1 ORDER BY created_at DESC LIMIT 25",
    )
    .bind(doc_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load memory history"))?;

    let revisions = rows
        .into_iter()
        .map(|(id, content, created_at)| {
            let line_count = count_lines(&content);
            MemoryDocRevision {
                id,
                document_id: doc_id,
                content,
                line_count,
                created_at,
            }
        })
        .collect();

    Ok(Json(MemoryDocHistoryResponse { revisions }))
}

/// `POST /api/projects/:id/memory/docs/:doc_id/restore/:rev_id`
pub async fn restore_memory_doc(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, doc_id, rev_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<Json<MemoryDocRecord>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let org_id = project_org_id(&state.pool, project_id).await?;

    let existing: Option<(String, String, String)> = sqlx::query_as(
        "SELECT scope, filename, content FROM crew_memory_documents \
         WHERE id = $1 AND ((scope = 'app' AND scope_id = $2) OR (scope = 'organization' AND scope_id = $3))",
    )
    .bind(doc_id)
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load memory file"))?;

    let Some((scope, filename, current_content)) = existing else {
        return Err((StatusCode::NOT_FOUND, "memory file not found".to_string()));
    };

    let rev_content: Option<String> = sqlx::query_scalar(
        "SELECT content FROM crew_memory_revisions WHERE id = $1 AND document_id = $2",
    )
    .bind(rev_id)
    .bind(doc_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load revision"))?;

    let Some(content) = rev_content else {
        return Err((StatusCode::NOT_FOUND, "revision not found".to_string()));
    };

    let _ = sqlx::query(
        "INSERT INTO crew_memory_revisions (document_id, content, saved_by) VALUES ($1, $2, $3)",
    )
    .bind(doc_id)
    .bind(&current_content)
    .bind(claims.sub)
    .execute(&state.pool)
    .await;

    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE crew_memory_documents SET content = $2, updated_by = $3, updated_at = now() \
         WHERE id = $1 RETURNING updated_at",
    )
    .bind(doc_id)
    .bind(&content)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to restore memory file"))?;

    crate::project_events::changed(project_id, "memory.updated");

    let line_count = count_lines(&content);
    Ok(Json(MemoryDocRecord {
        id: doc_id,
        scope,
        filename,
        content,
        line_count,
        updated_at,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_validates_memory_filenames() {
        assert_eq!(normalize_memory_filename("NOTES").unwrap(), "NOTES.md");
        assert_eq!(normalize_memory_filename("brand-guide.md").unwrap(), "brand-guide.md");
        assert!(normalize_memory_filename("").is_err());
        assert!(normalize_memory_filename("../secret.md").is_err());
        assert!(normalize_memory_filename("bad space.md").is_err());
    }

    #[test]
    fn enforces_max_memory_lines() {
        assert_eq!(validate_memory_content("").unwrap(), 0);
        assert_eq!(validate_memory_content("line 1\nline 2").unwrap(), 2);
        let too_many = (0..=MAX_MEMORY_LINES).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        assert!(validate_memory_content(&too_many).is_err());
    }
}
