//! Project-scoped Skills: lets users attach reusable Markdown skills directly to any or all Nomi
//! Crew agents working on their app (`all`, `koda`, `sora`, `dana`, `kala`). Enabled skills are
//! injected automatically on every agent turn via `nomi_agent_core::project_crew_context`.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};

const NAME_MAX_CHARS: usize = 80;
const DESC_MAX_CHARS: usize = 240;
const INSTRUCTIONS_MAX_CHARS: usize = 12_000;
const ALLOWED_TARGETS: [&str; 5] = ["all", "koda", "sora", "dana", "kala"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectSkillRecord {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub target_agent: String,
    pub instructions: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectSkillsResponse {
    pub skills: Vec<ProjectSkillRecord>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProjectSkillRequest {
    pub name: String,
    pub description: Option<String>,
    pub target_agent: Option<String>,
    pub instructions: String,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateProjectSkillRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub target_agent: Option<String>,
    pub instructions: Option<String>,
    pub enabled: Option<bool>,
}

pub fn slugify_skill_name(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "skill".to_string()
    } else {
        out.chars().take(48).collect()
    }
}

pub fn normalize_target_agent(raw: Option<&str>) -> Result<String, ApiError> {
    let value = raw.unwrap_or("all").trim().to_ascii_lowercase();
    let normalized = match value.as_str() {
        "" | "all" => "all",
        "koda" | "coding" => "koda",
        "sora" | "design" => "sora",
        "dana" | "analyst" => "dana",
        "kala" | "creative" => "kala",
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("target_agent must be one of: {}", ALLOWED_TARGETS.join(", ")),
            ));
        }
    };
    Ok(normalized.to_string())
}

fn clean_name(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "skill name is required".to_string()));
    }
    if trimmed.chars().count() > NAME_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("skill name can be at most {NAME_MAX_CHARS} characters"),
        ));
    }
    Ok(trimmed.to_string())
}

fn clean_description(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > DESC_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("skill description can be at most {DESC_MAX_CHARS} characters"),
        ));
    }
    Ok(trimmed.to_string())
}

fn clean_instructions(raw: &str) -> Result<String, ApiError> {
    if raw.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "skill instructions are required".to_string()));
    }
    if raw.chars().count() > INSTRUCTIONS_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("skill instructions can be at most {INSTRUCTIONS_MAX_CHARS} characters"),
        ));
    }
    Ok(raw.to_string())
}

/// `GET /api/projects/:id/skills`
pub async fn list_skills(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectSkillsResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let rows: Vec<(Uuid, String, String, String, String, String, bool, DateTime<Utc>, DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT id, slug, name, description, target_agent, instructions, enabled, created_at, updated_at \
             FROM project_skills \
             WHERE project_id = $1 \
             ORDER BY created_at DESC",
        )
        .bind(project_id)
        .fetch_all(&state.pool)
        .await
        .map_err(internal("failed to load project skills"))?;

    let skills = rows
        .into_iter()
        .map(|(id, slug, name, description, target_agent, instructions, enabled, created_at, updated_at)| {
            ProjectSkillRecord {
                id,
                slug,
                name,
                description,
                target_agent,
                instructions,
                enabled,
                created_at,
                updated_at,
            }
        })
        .collect();

    Ok(Json(ProjectSkillsResponse { skills }))
}

/// `POST /api/projects/:id/skills`
pub async fn create_skill(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateProjectSkillRequest>,
) -> Result<(StatusCode, Json<ProjectSkillRecord>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let name = clean_name(&req.name)?;
    let description = clean_description(req.description.as_deref().unwrap_or(""))?;
    let target_agent = normalize_target_agent(req.target_agent.as_deref())?;
    let instructions = clean_instructions(&req.instructions)?;
    let enabled = req.enabled.unwrap_or(true);

    let base_slug = slugify_skill_name(&name);
    let existing_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM project_skills WHERE project_id = $1 AND (slug = $2 OR slug LIKE $3)",
    )
    .bind(project_id)
    .bind(&base_slug)
    .bind(format!("{base_slug}-%"))
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to check skill slug"))?;

    let slug = if existing_count == 0 {
        base_slug
    } else {
        format!("{base_slug}-{}", existing_count + 1)
    };

    let (id, created_at, updated_at): (Uuid, DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_skills \
         (project_id, slug, name, description, target_agent, instructions, enabled, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING id, created_at, updated_at",
    )
    .bind(project_id)
    .bind(&slug)
    .bind(&name)
    .bind(&description)
    .bind(&target_agent)
    .bind(&instructions)
    .bind(enabled)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to create project skill"))?;

    crate::project_events::changed(project_id, "skills.updated");

    Ok((
        StatusCode::CREATED,
        Json(ProjectSkillRecord {
            id,
            slug,
            name,
            description,
            target_agent,
            instructions,
            enabled,
            created_at,
            updated_at,
        }),
    ))
}

/// `PATCH /api/projects/:id/skills/:skill_id`
pub async fn update_skill(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, skill_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateProjectSkillRequest>,
) -> Result<Json<ProjectSkillRecord>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;

    let existing: Option<(String, String, String, String, String, bool, DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT slug, name, description, target_agent, instructions, enabled, created_at \
             FROM project_skills WHERE id = $1 AND project_id = $2",
        )
        .bind(skill_id)
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(internal("failed to load project skill"))?;

    let Some((slug, cur_name, cur_desc, cur_target, cur_instr, cur_enabled, created_at)) = existing else {
        return Err((StatusCode::NOT_FOUND, "skill not found".to_string()));
    };

    let name = match req.name.as_deref() {
        Some(raw) => clean_name(raw)?,
        None => cur_name,
    };
    let description = match req.description.as_deref() {
        Some(raw) => clean_description(raw)?,
        None => cur_desc,
    };
    let target_agent = match req.target_agent.as_deref() {
        Some(raw) => normalize_target_agent(Some(raw))?,
        None => cur_target,
    };
    let instructions = match req.instructions.as_deref() {
        Some(raw) => clean_instructions(raw)?,
        None => cur_instr,
    };
    let enabled = req.enabled.unwrap_or(cur_enabled);

    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE project_skills \
         SET name = $3, description = $4, target_agent = $5, instructions = $6, enabled = $7, updated_at = now() \
         WHERE id = $1 AND project_id = $2 \
         RETURNING updated_at",
    )
    .bind(skill_id)
    .bind(project_id)
    .bind(&name)
    .bind(&description)
    .bind(&target_agent)
    .bind(&instructions)
    .bind(enabled)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to update project skill"))?;

    crate::project_events::changed(project_id, "skills.updated");

    Ok(Json(ProjectSkillRecord {
        id: skill_id,
        slug,
        name,
        description,
        target_agent,
        instructions,
        enabled,
        created_at,
        updated_at,
    }))
}

/// `DELETE /api/projects/:id/skills/:skill_id`
pub async fn delete_skill(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, skill_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let affected = sqlx::query("DELETE FROM project_skills WHERE id = $1 AND project_id = $2")
        .bind(skill_id)
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to delete project skill"))?
        .rows_affected();

    if affected == 0 {
        return Err((StatusCode::NOT_FOUND, "skill not found".to_string()));
    }
    crate::project_events::changed(project_id, "skills.updated");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_skill_names() {
        assert_eq!(slugify_skill_name("QRIS Checkout Guard"), "qris-checkout-guard");
        assert_eq!(slugify_skill_name("  SEO & Meta  "), "seo-meta");
        assert_eq!(slugify_skill_name("!!!"), "skill");
    }

    #[test]
    fn normalizes_target_agents() {
        assert_eq!(normalize_target_agent(None).unwrap(), "all");
        assert_eq!(normalize_target_agent(Some("coding")).unwrap(), "koda");
        assert_eq!(normalize_target_agent(Some("Sora")).unwrap(), "sora");
        assert_eq!(normalize_target_agent(Some("analyst")).unwrap(), "dana");
        assert_eq!(normalize_target_agent(Some("creative")).unwrap(), "kala");
        assert!(normalize_target_agent(Some("unknown")).is_err());
    }
}
