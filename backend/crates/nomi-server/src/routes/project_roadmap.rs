//! Project Roadmap: initiatives and milestones tracked per app, also exposed to Nomi Crew
//! in every project turn so Koda and the crew stay aligned with the user's product plan.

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

const TITLE_MAX_CHARS: usize = 160;
const NOTES_MAX_CHARS: usize = 10_000;
const INITIATIVE_STATUSES: [&str; 4] = ["draft", "in_progress", "completed", "archived"];
const MILESTONE_STATUSES: [&str; 3] = ["not_started", "in_progress", "completed"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoadmapMilestone {
    pub id: Uuid,
    pub initiative_id: Uuid,
    pub title: String,
    pub status: String,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoadmapInitiative {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub product_notes: String,
    pub engineering_notes: String,
    pub position: i32,
    pub completed_count: usize,
    pub total_count: usize,
    pub milestones: Vec<RoadmapMilestone>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectRoadmapResponse {
    pub initiatives: Vec<RoadmapInitiative>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateInitiativeRequest {
    pub title: String,
    pub status: Option<String>,
    pub product_notes: Option<String>,
    pub engineering_notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateInitiativeRequest {
    pub title: Option<String>,
    pub status: Option<String>,
    pub product_notes: Option<String>,
    pub engineering_notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMilestoneRequest {
    pub title: String,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateMilestoneRequest {
    pub title: Option<String>,
    pub status: Option<String>,
}

pub fn normalize_initiative_status(raw: Option<&str>) -> Result<String, ApiError> {
    let value = raw.unwrap_or("draft").trim().to_ascii_lowercase();
    if INITIATIVE_STATUSES.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err((
            StatusCode::BAD_REQUEST,
            "status must be draft, in_progress, completed, or archived".to_string(),
        ))
    }
}

pub fn normalize_milestone_status(raw: Option<&str>) -> Result<String, ApiError> {
    let value = raw.unwrap_or("not_started").trim().to_ascii_lowercase();
    if MILESTONE_STATUSES.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err((
            StatusCode::BAD_REQUEST,
            "milestone status must be not_started, in_progress, or completed".to_string(),
        ))
    }
}

fn clean_title(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "title is required".to_string()));
    }
    if trimmed.chars().count() > TITLE_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("title can be at most {TITLE_MAX_CHARS} characters"),
        ));
    }
    Ok(trimmed.to_string())
}

fn clean_notes(raw: &str) -> Result<String, ApiError> {
    if raw.chars().count() > NOTES_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("notes can be at most {NOTES_MAX_CHARS} characters"),
        ));
    }
    Ok(raw.to_string())
}

pub fn compute_progress(milestones: &[RoadmapMilestone]) -> (usize, usize) {
    let total = milestones.len();
    let completed = milestones.iter().filter(|m| m.status == "completed").count();
    (completed, total)
}

async fn load_roadmap(pool: &PgPool, project_id: Uuid) -> Result<ProjectRoadmapResponse, sqlx::Error> {
    let init_rows: Vec<(Uuid, String, String, String, String, i32, DateTime<Utc>, DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT id, title, status, product_notes, engineering_notes, position, created_at, updated_at \
             FROM project_roadmap_initiatives \
             WHERE project_id = $1 \
             ORDER BY position ASC, created_at ASC",
        )
        .bind(project_id)
        .fetch_all(pool)
        .await?;

    let ms_rows: Vec<(Uuid, Uuid, String, String, i32, DateTime<Utc>, DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT id, initiative_id, title, status, position, created_at, updated_at \
             FROM project_roadmap_milestones \
             WHERE project_id = $1 \
             ORDER BY position ASC, created_at ASC",
        )
        .bind(project_id)
        .fetch_all(pool)
        .await?;

    let mut initiatives = Vec::with_capacity(init_rows.len());
    for (id, title, status, product_notes, engineering_notes, position, created_at, updated_at) in init_rows {
        let milestones: Vec<RoadmapMilestone> = ms_rows
            .iter()
            .filter(|(_, init_id, ..)| *init_id == id)
            .map(|(ms_id, init_id, ms_title, ms_status, ms_pos, ms_created, ms_updated)| RoadmapMilestone {
                id: *ms_id,
                initiative_id: *init_id,
                title: ms_title.clone(),
                status: ms_status.clone(),
                position: *ms_pos,
                created_at: *ms_created,
                updated_at: *ms_updated,
            })
            .collect();
        let (completed_count, total_count) = compute_progress(&milestones);
        initiatives.push(RoadmapInitiative {
            id,
            title,
            status,
            product_notes,
            engineering_notes,
            position,
            completed_count,
            total_count,
            milestones,
            created_at,
            updated_at,
        });
    }

    Ok(ProjectRoadmapResponse { initiatives })
}

/// `GET /api/projects/:id/roadmap`
pub async fn get_roadmap(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectRoadmapResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let overview = load_roadmap(&state.pool, project_id)
        .await
        .map_err(internal("failed to load project roadmap"))?;
    Ok(Json(overview))
}

/// `POST /api/projects/:id/roadmap/initiatives`
pub async fn create_initiative(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateInitiativeRequest>,
) -> Result<(StatusCode, Json<RoadmapInitiative>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let title = clean_title(&req.title)?;
    let status = normalize_initiative_status(req.status.as_deref())?;
    let product_notes = clean_notes(req.product_notes.as_deref().unwrap_or(""))?;
    let engineering_notes = clean_notes(req.engineering_notes.as_deref().unwrap_or(""))?;

    let next_pos: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(position), -1) + 1 FROM project_roadmap_initiatives WHERE project_id = $1",
    )
    .bind(project_id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to compute initiative order"))?;

    let (id, created_at, updated_at): (Uuid, DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_roadmap_initiatives \
         (project_id, title, status, product_notes, engineering_notes, position, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, created_at, updated_at",
    )
    .bind(project_id)
    .bind(&title)
    .bind(&status)
    .bind(&product_notes)
    .bind(&engineering_notes)
    .bind(next_pos)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to create initiative"))?;

    crate::project_events::changed(project_id, "roadmap.updated");

    Ok((
        StatusCode::CREATED,
        Json(RoadmapInitiative {
            id,
            title,
            status,
            product_notes,
            engineering_notes,
            position: next_pos,
            completed_count: 0,
            total_count: 0,
            milestones: Vec::new(),
            created_at,
            updated_at,
        }),
    ))
}

/// `PATCH /api/projects/:id/roadmap/initiatives/:init_id`
pub async fn update_initiative(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, init_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateInitiativeRequest>,
) -> Result<Json<RoadmapInitiative>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;

    let existing: Option<(String, String, String, String, i32, DateTime<Utc>)> = sqlx::query_as(
        "SELECT title, status, product_notes, engineering_notes, position, created_at \
         FROM project_roadmap_initiatives WHERE id = $1 AND project_id = $2",
    )
    .bind(init_id)
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load initiative"))?;

    let Some((cur_title, cur_status, cur_prod, cur_eng, position, created_at)) = existing else {
        return Err((StatusCode::NOT_FOUND, "initiative not found".to_string()));
    };

    let title = match req.title.as_deref() {
        Some(raw) => clean_title(raw)?,
        None => cur_title,
    };
    let status = match req.status.as_deref() {
        Some(raw) => normalize_initiative_status(Some(raw))?,
        None => cur_status,
    };
    let product_notes = match req.product_notes.as_deref() {
        Some(raw) => clean_notes(raw)?,
        None => cur_prod,
    };
    let engineering_notes = match req.engineering_notes.as_deref() {
        Some(raw) => clean_notes(raw)?,
        None => cur_eng,
    };

    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE project_roadmap_initiatives \
         SET title = $3, status = $4, product_notes = $5, engineering_notes = $6, updated_at = now() \
         WHERE id = $1 AND project_id = $2 \
         RETURNING updated_at",
    )
    .bind(init_id)
    .bind(project_id)
    .bind(&title)
    .bind(&status)
    .bind(&product_notes)
    .bind(&engineering_notes)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to update initiative"))?;

    let ms_rows: Vec<(Uuid, String, String, i32, DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, title, status, position, created_at, updated_at \
         FROM project_roadmap_milestones \
         WHERE initiative_id = $1 AND project_id = $2 \
         ORDER BY position ASC, created_at ASC",
    )
    .bind(init_id)
    .bind(project_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load initiative milestones"))?;

    let milestones: Vec<RoadmapMilestone> = ms_rows
        .into_iter()
        .map(|(id, ms_title, ms_status, ms_pos, ms_created, ms_updated)| RoadmapMilestone {
            id,
            initiative_id: init_id,
            title: ms_title,
            status: ms_status,
            position: ms_pos,
            created_at: ms_created,
            updated_at: ms_updated,
        })
        .collect();
    let (completed_count, total_count) = compute_progress(&milestones);

    crate::project_events::changed(project_id, "roadmap.updated");

    Ok(Json(RoadmapInitiative {
        id: init_id,
        title,
        status,
        product_notes,
        engineering_notes,
        position,
        completed_count,
        total_count,
        milestones,
        created_at,
        updated_at,
    }))
}

/// `DELETE /api/projects/:id/roadmap/initiatives/:init_id`
pub async fn delete_initiative(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, init_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let affected = sqlx::query(
        "DELETE FROM project_roadmap_initiatives WHERE id = $1 AND project_id = $2",
    )
    .bind(init_id)
    .bind(project_id)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to delete initiative"))?
    .rows_affected();

    if affected == 0 {
        return Err((StatusCode::NOT_FOUND, "initiative not found".to_string()));
    }
    crate::project_events::changed(project_id, "roadmap.updated");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/projects/:id/roadmap/initiatives/:init_id/milestones`
pub async fn create_milestone(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, init_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateMilestoneRequest>,
) -> Result<(StatusCode, Json<RoadmapMilestone>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM project_roadmap_initiatives WHERE id = $1 AND project_id = $2",
    )
    .bind(init_id)
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to verify initiative"))?;

    if exists.is_none() {
        return Err((StatusCode::NOT_FOUND, "initiative not found".to_string()));
    }

    let title = clean_title(&req.title)?;
    let status = normalize_milestone_status(req.status.as_deref())?;
    let next_pos: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(position), -1) + 1 FROM project_roadmap_milestones WHERE initiative_id = $1",
    )
    .bind(init_id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to compute milestone order"))?;

    let (id, created_at, updated_at): (Uuid, DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_roadmap_milestones (initiative_id, project_id, title, status, position) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, created_at, updated_at",
    )
    .bind(init_id)
    .bind(project_id)
    .bind(&title)
    .bind(&status)
    .bind(next_pos)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to create milestone"))?;

    crate::project_events::changed(project_id, "roadmap.updated");

    Ok((
        StatusCode::CREATED,
        Json(RoadmapMilestone {
            id,
            initiative_id: init_id,
            title,
            status,
            position: next_pos,
            created_at,
            updated_at,
        }),
    ))
}

/// `PATCH /api/projects/:id/roadmap/milestones/:ms_id`
pub async fn update_milestone(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, ms_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateMilestoneRequest>,
) -> Result<Json<RoadmapMilestone>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let existing: Option<(Uuid, String, String, i32, DateTime<Utc>)> = sqlx::query_as(
        "SELECT initiative_id, title, status, position, created_at \
         FROM project_roadmap_milestones WHERE id = $1 AND project_id = $2",
    )
    .bind(ms_id)
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load milestone"))?;

    let Some((initiative_id, cur_title, cur_status, position, created_at)) = existing else {
        return Err((StatusCode::NOT_FOUND, "milestone not found".to_string()));
    };

    let title = match req.title.as_deref() {
        Some(raw) => clean_title(raw)?,
        None => cur_title,
    };
    let status = match req.status.as_deref() {
        Some(raw) => normalize_milestone_status(Some(raw))?,
        None => cur_status,
    };

    let updated_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE project_roadmap_milestones SET title = $3, status = $4, updated_at = now() \
         WHERE id = $1 AND project_id = $2 RETURNING updated_at",
    )
    .bind(ms_id)
    .bind(project_id)
    .bind(&title)
    .bind(&status)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to update milestone"))?;

    crate::project_events::changed(project_id, "roadmap.updated");

    Ok(Json(RoadmapMilestone {
        id: ms_id,
        initiative_id,
        title,
        status,
        position,
        created_at,
        updated_at,
    }))
}

/// `DELETE /api/projects/:id/roadmap/milestones/:ms_id`
pub async fn delete_milestone(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, ms_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let affected = sqlx::query(
        "DELETE FROM project_roadmap_milestones WHERE id = $1 AND project_id = $2",
    )
    .bind(ms_id)
    .bind(project_id)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to delete milestone"))?
    .rows_affected();

    if affected == 0 {
        return Err((StatusCode::NOT_FOUND, "milestone not found".to_string()));
    }
    crate::project_events::changed(project_id, "roadmap.updated");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_initiative_and_milestone_statuses() {
        assert_eq!(normalize_initiative_status(None).unwrap(), "draft");
        assert_eq!(normalize_initiative_status(Some("IN_PROGRESS")).unwrap(), "in_progress");
        assert!(normalize_initiative_status(Some("unknown")).is_err());

        assert_eq!(normalize_milestone_status(None).unwrap(), "not_started");
        assert_eq!(normalize_milestone_status(Some("Completed")).unwrap(), "completed");
        assert!(normalize_milestone_status(Some("done")).is_err());
    }

    #[test]
    fn computes_milestone_progress_counts() {
        let now = Utc::now();
        let init_id = Uuid::new_v4();
        let list = vec![
            RoadmapMilestone {
                id: Uuid::new_v4(),
                initiative_id: init_id,
                title: "Menu".into(),
                status: "completed".into(),
                position: 0,
                created_at: now,
                updated_at: now,
            },
            RoadmapMilestone {
                id: Uuid::new_v4(),
                initiative_id: init_id,
                title: "Receipts".into(),
                status: "completed".into(),
                position: 1,
                created_at: now,
                updated_at: now,
            },
            RoadmapMilestone {
                id: Uuid::new_v4(),
                initiative_id: init_id,
                title: "Sales reports".into(),
                status: "not_started".into(),
                position: 2,
                created_at: now,
                updated_at: now,
            },
        ];
        assert_eq!(compute_progress(&list), (2, 3));
    }
}
