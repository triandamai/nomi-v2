//! Project General & Notification Settings (`GET/PUT /api/projects/:id/settings`): app name,
//! URL slug, read-only App ID, Published app badge & analytics privacy mode (`on` / `gdpr` /
//! `off`), and per-project notification preferences.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};
use crate::routes::project_seo::user_plan_info;
use crate::routes::projects::NAME_MAX_CHARS;

const SLUG_MAX_CHARS: usize = 64;
const ALLOWED_ANALYTICS_MODES: [&str; 3] = ["on", "gdpr", "off"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectNotificationPrefs {
    #[serde(default = "default_true")]
    pub deploy_alerts: bool,
    #[serde(default = "default_true")]
    pub crew_questions: bool,
    #[serde(default)]
    pub seo_audit_alerts: bool,
}

fn default_true() -> bool {
    true
}

impl Default for ProjectNotificationPrefs {
    fn default() -> Self {
        Self {
            deploy_alerts: true,
            crew_questions: true,
            seo_audit_alerts: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectSettingsResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub show_nomi_badge: bool,
    pub can_hide_badge: bool,
    pub analytics_mode: String,
    pub notification_prefs: ProjectNotificationPrefs,
    pub plan_slug: String,
    pub plan_name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateProjectSettingsRequest {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub show_nomi_badge: Option<bool>,
    pub analytics_mode: Option<String>,
    pub notification_prefs: Option<ProjectNotificationPrefs>,
}

pub fn normalize_project_slug(raw: &str) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if matches!(ch, '-' | '_' | ' ') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        } else if !matches!(ch, '-' | '_' | ' ') {
            return Err((
                StatusCode::BAD_REQUEST,
                "slug may only contain lowercase letters, numbers, and hyphens".to_string(),
            ));
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "slug cannot be empty".to_string()));
    }
    if out.chars().count() > SLUG_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("slug can be at most {SLUG_MAX_CHARS} characters"),
        ));
    }
    Ok(out)
}

pub fn normalize_analytics_mode(raw: &str) -> Result<String, ApiError> {
    let value = raw.trim().to_ascii_lowercase();
    if ALLOWED_ANALYTICS_MODES.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err((
            StatusCode::BAD_REQUEST,
            "analytics_mode must be on, gdpr, or off".to_string(),
        ))
    }
}

fn default_slug_from_name(name: &str) -> String {
    normalize_project_slug(name).unwrap_or_else(|_| "my-app".to_string())
}

/// `GET /api/projects/:id/settings`
pub async fn get_settings(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectSettingsResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_hide_badge, plan_slug, plan_name) =
        user_plan_info(&state.pool, claims.sub, is_admin).await;

    let row: Option<(String, Option<String>, bool, String, Value)> = sqlx::query_as(
        "SELECT name, slug, show_nomi_badge, analytics_mode, notification_prefs \
         FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load project settings"))?;

    let Some((name, slug_opt, show_nomi_badge, analytics_mode, prefs_val)) = row else {
        return Err((StatusCode::NOT_FOUND, "project not found".to_string()));
    };

    let slug = slug_opt
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| default_slug_from_name(&name));
    let notification_prefs: ProjectNotificationPrefs =
        serde_json::from_value(prefs_val).unwrap_or_default();

    Ok(Json(ProjectSettingsResponse {
        id: project_id,
        name,
        slug,
        show_nomi_badge,
        can_hide_badge,
        analytics_mode,
        notification_prefs,
        plan_slug,
        plan_name,
    }))
}

/// `PUT /api/projects/:id/settings`
pub async fn update_settings(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UpdateProjectSettingsRequest>,
) -> Result<Json<ProjectSettingsResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_hide_badge, plan_slug, plan_name) =
        user_plan_info(&state.pool, claims.sub, is_admin).await;

    if req.show_nomi_badge == Some(false) && !can_hide_badge {
        return Err((
            StatusCode::FORBIDDEN,
            "Upgrade your plan to hide the Built with Nomi badge.".to_string(),
        ));
    }

    let current: Option<(String, Option<String>, bool, String, Value)> = sqlx::query_as(
        "SELECT name, slug, show_nomi_badge, analytics_mode, notification_prefs \
         FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load project settings"))?;

    let Some((cur_name, cur_slug, cur_badge, cur_analytics, cur_prefs_val)) = current else {
        return Err((StatusCode::NOT_FOUND, "project not found".to_string()));
    };

    let next_name = match req.name.as_deref() {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err((StatusCode::BAD_REQUEST, "a project needs a name".to_string()));
            }
            if trimmed.chars().count() > NAME_MAX_CHARS {
                return Err((
                    StatusCode::BAD_REQUEST,
                    format!("a name can be at most {NAME_MAX_CHARS} characters"),
                ));
            }
            trimmed.to_string()
        }
        None => cur_name,
    };

    let next_slug = match req.slug.as_deref() {
        Some(raw) => normalize_project_slug(raw)?,
        None => cur_slug
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_slug_from_name(&next_name)),
    };

    let next_analytics = match req.analytics_mode.as_deref() {
        Some(raw) => normalize_analytics_mode(raw)?,
        None => cur_analytics,
    };

    let next_badge = req.show_nomi_badge.unwrap_or(cur_badge);
    let next_prefs = req
        .notification_prefs
        .unwrap_or_else(|| serde_json::from_value(cur_prefs_val).unwrap_or_default());
    let next_prefs_json =
        serde_json::to_value(&next_prefs).map_err(internal("failed to encode notification prefs"))?;

    let updated = sqlx::query(
        "UPDATE projects \
         SET name = $2, slug = $3, show_nomi_badge = $4, analytics_mode = $5, notification_prefs = $6, updated_at = now() \
         WHERE id = $1",
    )
    .bind(project_id)
    .bind(&next_name)
    .bind(&next_slug)
    .bind(next_badge)
    .bind(&next_analytics)
    .bind(&next_prefs_json)
    .execute(&state.pool)
    .await;

    if let Err(sqlx::Error::Database(db)) = updated {
        if db.is_unique_violation() {
            return Err((
                StatusCode::CONFLICT,
                "another app in this workspace already uses that slug".to_string(),
            ));
        }
        return Err(internal("failed to update project settings")(sqlx::Error::Database(db)));
    } else if let Err(e) = updated {
        return Err(internal("failed to update project settings")(e));
    }

    crate::project_events::changed(project_id, "project.settings_updated");

    Ok(Json(ProjectSettingsResponse {
        id: project_id,
        name: next_name,
        slug: next_slug,
        show_nomi_badge: next_badge,
        can_hide_badge,
        analytics_mode: next_analytics,
        notification_prefs: next_prefs,
        plan_slug,
        plan_name,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_slug_and_analytics_mode() {
        assert_eq!(normalize_project_slug("Restaurant Cashier").unwrap(), "restaurant-cashier");
        assert_eq!(normalize_project_slug("kopi_kita-01").unwrap(), "kopi-kita-01");
        assert!(normalize_project_slug("bad/slug!").is_err());
        assert!(normalize_project_slug("   ").is_err());

        assert_eq!(normalize_analytics_mode("on").unwrap(), "on");
        assert_eq!(normalize_analytics_mode("GDPR").unwrap(), "gdpr");
        assert_eq!(normalize_analytics_mode("off").unwrap(), "off");
        assert!(normalize_analytics_mode("full").is_err());
    }
}
