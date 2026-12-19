use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use nomi_agent_design::reference_browser::{public_request_guard, validate_public_url};
use nomi_auth::extractor::AuthClaims;
use nomi_render::{AppInspectTarget, RenderError, Renderer};

use crate::app::AppState;

/// Maximum length in Unicode characters for a preview comment body.
pub const MAX_BODY_CHARS: usize = 2000;
/// Maximum length in Unicode characters for a comment or screenshot route path.
pub const MAX_ROUTE_PATH_CHARS: usize = 512;
/// Maximum length in Unicode characters for an optional CSS selector anchor.
pub const MAX_SELECTOR_CHARS: usize = 512;
/// Maximum length in Unicode characters for an optional `data-design-id` anchor.
pub const MAX_DESIGN_ID_CHARS: usize = 256;
/// Desktop screenshot viewport dimensions `(width, height)`.
pub const DESKTOP_VIEWPORT: (u32, u32) = (1280, 800);
/// Mobile screenshot viewport dimensions `(width, height)`.
pub const MOBILE_VIEWPORT: (u32, u32) = (390, 844);
/// Event name emitted on the project's live event stream when comments change.
pub const COMMENTS_CHANGED: &str = "comments.changed";

const SCREENSHOT_UNAVAILABLE_MSG: &str = "Preview screenshot capture is unavailable on this server.";

const COMMENT_COLUMNS: &str = "c.id, c.project_id, c.parent_id, c.author_id, \
    COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) AS author_name, \
    c.route_path, c.selector, c.design_id, c.x_pct, c.y_pct, c.body, c.status, \
    c.resolved_by, c.resolved_at, c.created_at";

const COMMENT_JOINS: &str = "FROM project_preview_comments c \
    LEFT JOIN user_profiles up ON up.user_id = c.author_id \
    LEFT JOIN web_credentials w ON w.user_id = c.author_id \
    LEFT JOIN google_identities g ON g.user_id = c.author_id";

/// A threaded preview comment pinned to a route and normalized coordinates.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PreviewComment {
    pub id: Uuid,
    pub project_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub author_id: Uuid,
    pub author_name: String,
    pub route_path: String,
    pub selector: Option<String>,
    pub design_id: Option<String>,
    pub x_pct: f32,
    pub y_pct: f32,
    pub body: String,
    pub status: String,
    pub resolved_by: Option<Uuid>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Response wrapper for listing a project's preview comments.
#[derive(Debug, Serialize)]
pub struct ListCommentsResponse {
    pub comments: Vec<PreviewComment>,
}

/// Request payload for creating a preview comment or reply.
#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    pub parent_id: Option<Uuid>,
    pub route_path: Option<String>,
    pub selector: Option<String>,
    pub design_id: Option<String>,
    pub x_pct: Option<f64>,
    pub y_pct: Option<f64>,
    pub body: String,
}

/// Request payload for resolving or reopening a preview comment.
#[derive(Debug, Deserialize)]
pub struct UpdateCommentRequest {
    pub status: String,
}

/// Optional request payload for capturing a live preview screenshot.
#[derive(Debug, Deserialize, Default)]
pub struct PreviewScreenshotRequest {
    pub route_path: Option<String>,
    pub viewport: Option<String>,
}

fn json_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn db_error(context: &'static str) -> impl Fn(sqlx::Error) -> Response {
    move |e| {
        tracing::error!(error = %e, "{context}");
        json_error(StatusCode::INTERNAL_SERVER_ERROR, context)
    }
}

/// Validates and trims a comment body to `1..=2000` Unicode characters.
pub fn validate_comment_body(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 {
        return Err("Comment body cannot be empty.");
    }
    if len > MAX_BODY_CHARS {
        return Err("Comment body must be 2000 characters or fewer.");
    }
    Ok(trimmed.to_string())
}

fn clamp_coord(raw: Option<f64>) -> Result<f32, &'static str> {
    let value = raw.unwrap_or(0.5);
    if !value.is_finite() {
        return Err("Coordinates must be finite numbers.");
    }
    Ok(value.clamp(0.0, 1.0) as f32)
}

/// Validates finite coordinates, defaulting missing values to `0.5` and clamping to `0.0..=1.0`.
pub fn validate_coords(x: Option<f64>, y: Option<f64>) -> Result<(f32, f32), &'static str> {
    Ok((clamp_coord(x)?, clamp_coord(y)?))
}

/// Normalizes an optional route path to a single-leading-slash relative path within `1..=512` chars.
pub fn normalize_route_path(raw: Option<&str>) -> Result<String, &'static str> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok("/".to_string());
    };
    if !trimmed.starts_with('/') || trimmed.starts_with("//") {
        return Err("Route path must start with a single '/'.");
    }
    if trimmed.contains('\\') || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Route path contains invalid characters.");
    }
    if trimmed.chars().count() > MAX_ROUTE_PATH_CHARS {
        return Err("Route path must be 512 characters or fewer.");
    }
    Ok(trimmed.to_string())
}

/// Resolves an optional viewport name (`"desktop"` or `"mobile"`) to pixel dimensions.
pub fn resolve_viewport(raw: Option<&str>) -> Result<(u32, u32), &'static str> {
    let Some(name) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(DESKTOP_VIEWPORT);
    };
    if name.eq_ignore_ascii_case("desktop") {
        Ok(DESKTOP_VIEWPORT)
    } else if name.eq_ignore_ascii_case("mobile") {
        Ok(MOBILE_VIEWPORT)
    } else {
        Err("Viewport must be 'desktop' or 'mobile'.")
    }
}

/// Validates a comment status value (`"open"` or `"resolved"`).
pub fn validate_comment_status(raw: &str) -> Result<&'static str, &'static str> {
    match raw {
        "open" => Ok("open"),
        "resolved" => Ok("resolved"),
        _ => Err("Status must be 'open' or 'resolved'."),
    }
}

/// Trims an optional text anchor, returning `None` when empty or rejecting values past `max_chars`.
pub fn normalize_optional_field(
    raw: Option<&str>,
    max_chars: usize,
    too_long_msg: &'static str,
) -> Result<Option<String>, &'static str> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > max_chars {
        return Err(too_long_msg);
    }
    Ok(Some(trimmed.to_string()))
}

/// Builds a same-origin preview target URL from a base preview URL and normalized route path.
pub fn build_preview_target_url(base_url: &str, route_path: &str) -> Result<reqwest::Url, &'static str> {
    let base = reqwest::Url::parse(base_url.trim()).map_err(|_| "Preview URL is invalid.")?;
    if !matches!(base.scheme(), "http" | "https") || base.host_str().is_none() {
        return Err("Preview URL must use http or https.");
    }
    let normalized = normalize_route_path(Some(route_path))?;
    let joined = base.join(&normalized).map_err(|_| "Route path cannot be applied to preview URL.")?;
    if joined.origin() != base.origin() {
        return Err("Route path must stay on the preview origin.");
    }
    Ok(joined)
}

async fn require_project(pool: &sqlx::PgPool, user_id: Uuid, project_id: Uuid) -> Result<(), Response> {
    let can: bool = sqlx::query_scalar("SELECT can_open_project($1, $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(db_error("Failed to look up project."))?;
    if can {
        Ok(())
    } else {
        Err(json_error(StatusCode::NOT_FOUND, "Project not found."))
    }
}

async fn ensure_parent_in_project(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    parent_id: Uuid,
) -> Result<(), Response> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project_preview_comments WHERE id = $1 AND project_id = $2)",
    )
    .bind(parent_id)
    .bind(project_id)
    .fetch_one(pool)
    .await
    .map_err(db_error("Failed to verify parent comment."))?;
    if exists {
        Ok(())
    } else {
        Err(json_error(StatusCode::BAD_REQUEST, "Parent comment not found in this project."))
    }
}

async fn fetch_comment(
    pool: &sqlx::PgPool,
    project_id: Uuid,
    comment_id: Uuid,
) -> Result<Option<PreviewComment>, Response> {
    sqlx::query_as(&format!(
        "SELECT {COMMENT_COLUMNS} {COMMENT_JOINS} WHERE c.project_id = $1 AND c.id = $2"
    ))
    .bind(project_id)
    .bind(comment_id)
    .fetch_optional(pool)
    .await
    .map_err(db_error("Failed to load comment."))
}

async fn resolve_preview_url(pool: &sqlx::PgPool, project_id: Uuid) -> Result<Option<String>, Response> {
    let sandbox_url: Option<String> = sqlx::query_scalar(
        "SELECT preview_url FROM project_sandboxes \
         WHERE project_id = $1 AND state = 'running' AND preview_url IS NOT NULL AND btrim(preview_url) <> ''",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await
    .map_err(db_error("Failed to look up sandbox preview URL."))?;
    if sandbox_url.is_some() {
        return Ok(sandbox_url);
    }

    sqlx::query_scalar(
        "SELECT url FROM project_publishes \
         WHERE project_id = $1 AND status = 'succeeded' AND url IS NOT NULL AND btrim(url) <> '' \
         ORDER BY COALESCE(finished_at, created_at) DESC \
         LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await
    .map_err(db_error("Failed to look up published preview URL."))
}

fn screenshot_error_response(err: RenderError) -> Response {
    match err {
        RenderError::Unavailable(_) => json_error(StatusCode::SERVICE_UNAVAILABLE, SCREENSHOT_UNAVAILABLE_MSG),
        RenderError::Timeout(_) => json_error(StatusCode::GATEWAY_TIMEOUT, "Preview screenshot capture timed out."),
        other => {
            tracing::warn!(error = %other, "preview screenshot capture failed");
            json_error(StatusCode::BAD_GATEWAY, "Failed to capture preview screenshot.")
        }
    }
}

/// Lists all threaded preview comments for a project ordered oldest first (`GET /api/projects/:id/comments`).
pub async fn list_comments(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ListCommentsResponse>, Response> {
    require_project(&state.pool, claims.sub, project_id).await?;
    let comments: Vec<PreviewComment> = sqlx::query_as(&format!(
        "SELECT {COMMENT_COLUMNS} {COMMENT_JOINS} WHERE c.project_id = $1 ORDER BY c.created_at ASC"
    ))
    .bind(project_id)
    .fetch_all(&state.pool)
    .await
    .map_err(db_error("Failed to list comments."))?;
    Ok(Json(ListCommentsResponse { comments }))
}

/// Creates a preview comment or threaded reply (`POST /api/projects/:id/comments`).
pub async fn create_comment(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateCommentRequest>,
) -> Result<(StatusCode, Json<PreviewComment>), Response> {
    require_project(&state.pool, claims.sub, project_id).await?;
    let body = validate_comment_body(&req.body).map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;
    let (x_pct, y_pct) = validate_coords(req.x_pct, req.y_pct).map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;
    let route_path = normalize_route_path(req.route_path.as_deref())
        .map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;
    let selector = normalize_optional_field(
        req.selector.as_deref(),
        MAX_SELECTOR_CHARS,
        "Selector must be 512 characters or fewer.",
    )
    .map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;
    let design_id = normalize_optional_field(
        req.design_id.as_deref(),
        MAX_DESIGN_ID_CHARS,
        "Design ID must be 256 characters or fewer.",
    )
    .map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;

    if let Some(parent_id) = req.parent_id {
        ensure_parent_in_project(&state.pool, project_id, parent_id).await?;
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_preview_comments \
         (project_id, parent_id, author_id, route_path, selector, design_id, x_pct, y_pct, body) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id",
    )
    .bind(project_id)
    .bind(req.parent_id)
    .bind(claims.sub)
    .bind(route_path)
    .bind(selector)
    .bind(design_id)
    .bind(x_pct)
    .bind(y_pct)
    .bind(body)
    .fetch_one(&state.pool)
    .await
    .map_err(db_error("Failed to create comment."))?;

    crate::project_events::changed(project_id, COMMENTS_CHANGED);

    let comment = fetch_comment(&state.pool, project_id, id)
        .await?
        .ok_or_else(|| json_error(StatusCode::INTERNAL_SERVER_ERROR, "Failed to load created comment."))?;
    Ok((StatusCode::CREATED, Json(comment)))
}

/// Updates a comment's status between `"open"` and `"resolved"` (`PATCH /api/projects/:id/comments/:comment_id`).
pub async fn update_comment(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, comment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateCommentRequest>,
) -> Result<Json<PreviewComment>, Response> {
    require_project(&state.pool, claims.sub, project_id).await?;
    let status = validate_comment_status(&req.status).map_err(|msg| json_error(StatusCode::BAD_REQUEST, msg))?;

    let updated: Option<Uuid> = if status == "resolved" {
        sqlx::query_scalar(
            "UPDATE project_preview_comments \
             SET status = 'resolved', resolved_by = $3, resolved_at = now() \
             WHERE id = $1 AND project_id = $2 \
             RETURNING id",
        )
        .bind(comment_id)
        .bind(project_id)
        .bind(claims.sub)
        .fetch_optional(&state.pool)
        .await
        .map_err(db_error("Failed to update comment."))?
    } else {
        sqlx::query_scalar(
            "UPDATE project_preview_comments \
             SET status = 'open', resolved_by = NULL, resolved_at = NULL \
             WHERE id = $1 AND project_id = $2 \
             RETURNING id",
        )
        .bind(comment_id)
        .bind(project_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(db_error("Failed to update comment."))?
    };

    if updated.is_none() {
        return Err(json_error(StatusCode::NOT_FOUND, "Comment not found."));
    }

    crate::project_events::changed(project_id, COMMENTS_CHANGED);

    let comment = fetch_comment(&state.pool, project_id, comment_id)
        .await?
        .ok_or_else(|| json_error(StatusCode::NOT_FOUND, "Comment not found."))?;
    Ok(Json(comment))
}

/// Deletes a comment when called by its author or a project owner/manager (`DELETE /api/projects/:id/comments/:comment_id`).
pub async fn delete_comment(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, comment_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, Response> {
    let role = crate::routes::deploy::project_role(&state.pool, project_id, claims.sub)
        .await
        .map_err(|(status, msg)| json_error(status, &msg))?;

    let author_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT author_id FROM project_preview_comments WHERE id = $1 AND project_id = $2",
    )
    .bind(comment_id)
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(db_error("Failed to look up comment."))?;

    let Some(author_id) = author_id else {
        return Err(json_error(StatusCode::NOT_FOUND, "Comment not found."));
    };

    if author_id != claims.sub && role != "admin" {
        return Err(json_error(
            StatusCode::FORBIDDEN,
            "Only the comment author or a project manager can delete this comment.",
        ));
    }

    sqlx::query("DELETE FROM project_preview_comments WHERE id = $1 AND project_id = $2")
        .bind(comment_id)
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(db_error("Failed to delete comment."))?;

    crate::project_events::changed(project_id, COMMENTS_CHANGED);
    Ok(StatusCode::NO_CONTENT)
}

/// Captures a live PNG screenshot of the project's preview or latest published URL (`POST /api/projects/:id/preview-screenshot`).
pub async fn preview_screenshot(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    req: Option<Json<PreviewScreenshotRequest>>,
) -> Response {
    if let Err(resp) = require_project(&state.pool, claims.sub, project_id).await {
        return resp;
    }

    let req = req.map(|Json(body)| body).unwrap_or_default();
    let route_path = match normalize_route_path(req.route_path.as_deref()) {
        Ok(path) => path,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, msg),
    };
    let viewport = match resolve_viewport(req.viewport.as_deref()) {
        Ok(vp) => vp,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, msg),
    };

    let renderer = Renderer::shared();
    if !renderer.is_available() {
        return json_error(StatusCode::SERVICE_UNAVAILABLE, SCREENSHOT_UNAVAILABLE_MSG);
    }

    let base_url = match resolve_preview_url(&state.pool, project_id).await {
        Ok(Some(url)) => url,
        Ok(None) => return json_error(StatusCode::NOT_FOUND, "No live preview URL is available for this project yet."),
        Err(resp) => return resp,
    };

    let target_url = match build_preview_target_url(&base_url, &route_path) {
        Ok(url) => url,
        Err(msg) => return json_error(StatusCode::BAD_REQUEST, msg),
    };

    let safe_url = match validate_public_url(target_url.as_str()).await {
        Ok(url) => url,
        Err(_) => return json_error(StatusCode::BAD_REQUEST, "The preview URL cannot be captured safely."),
    };

    match renderer
        .inspect_app(AppInspectTarget::PublicUrl(safe_url.to_string()), &[viewport], public_request_guard())
        .await
    {
        Ok(output) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "no-store")],
            output.desktop_png,
        )
            .into_response(),
        Err(err) => screenshot_error_response(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_comment_body_trims_and_accepts_bounds() {
        assert_eq!(validate_comment_body("  Fix spacing here  "), Ok("Fix spacing here".to_string()));
        assert_eq!(validate_comment_body(&"a".repeat(MAX_BODY_CHARS)).unwrap().chars().count(), MAX_BODY_CHARS);
        let unicode = "é".repeat(MAX_BODY_CHARS);
        assert_eq!(validate_comment_body(&unicode).unwrap().chars().count(), MAX_BODY_CHARS);
    }

    #[test]
    fn validate_comment_body_rejects_empty_and_too_long() {
        assert!(validate_comment_body("").is_err());
        assert!(validate_comment_body("   \n\t  ").is_err());
        assert!(validate_comment_body(&"a".repeat(MAX_BODY_CHARS + 1)).is_err());
        assert!(validate_comment_body(&"é".repeat(MAX_BODY_CHARS + 1)).is_err());
    }

    #[test]
    fn validate_coords_defaults_clamps_and_rejects_non_finite() {
        assert_eq!(validate_coords(None, None), Ok((0.5, 0.5)));
        assert_eq!(validate_coords(Some(0.25), Some(0.75)), Ok((0.25, 0.75)));
        assert_eq!(validate_coords(Some(-0.4), Some(1.8)), Ok((0.0, 1.0)));
        assert!(validate_coords(Some(f64::NAN), Some(0.5)).is_err());
        assert!(validate_coords(Some(0.5), Some(f64::INFINITY)).is_err());
        assert!(validate_coords(Some(f64::NEG_INFINITY), Some(0.5)).is_err());
    }

    #[test]
    fn normalize_route_path_defaults_and_preserves_valid_routes() {
        assert_eq!(normalize_route_path(None), Ok("/".to_string()));
        assert_eq!(normalize_route_path(Some("")), Ok("/".to_string()));
        assert_eq!(normalize_route_path(Some("   ")), Ok("/".to_string()));
        assert_eq!(normalize_route_path(Some(" /pricing?plan=pro ")), Ok("/pricing?plan=pro".to_string()));
        assert!(normalize_route_path(Some(&format!("/{}", "a".repeat(MAX_ROUTE_PATH_CHARS - 1)))).is_ok());
    }

    #[test]
    fn normalize_route_path_rejects_unsafe_or_oversized_paths() {
        assert!(normalize_route_path(Some("pricing")).is_err());
        assert!(normalize_route_path(Some("https://evil.com")).is_err());
        assert!(normalize_route_path(Some("//evil.com/path")).is_err());
        assert!(normalize_route_path(Some("/\\evil.com")).is_err());
        assert!(normalize_route_path(Some("/has space")).is_err());
        assert!(normalize_route_path(Some("/has\nnewline")).is_err());
        assert!(normalize_route_path(Some(&format!("/{}", "a".repeat(MAX_ROUTE_PATH_CHARS)))).is_err());
    }

    #[test]
    fn resolve_viewport_maps_supported_names_and_rejects_unknown() {
        assert_eq!(resolve_viewport(None), Ok(DESKTOP_VIEWPORT));
        assert_eq!(resolve_viewport(Some("")), Ok(DESKTOP_VIEWPORT));
        assert_eq!(resolve_viewport(Some("desktop")), Ok(DESKTOP_VIEWPORT));
        assert_eq!(resolve_viewport(Some("DESKTOP")), Ok(DESKTOP_VIEWPORT));
        assert_eq!(resolve_viewport(Some("mobile")), Ok(MOBILE_VIEWPORT));
        assert_eq!(resolve_viewport(Some(" Mobile ")), Ok(MOBILE_VIEWPORT));
        assert!(resolve_viewport(Some("tablet")).is_err());
        assert!(resolve_viewport(Some("4k")).is_err());
    }

    #[test]
    fn validate_comment_status_allows_only_open_and_resolved() {
        assert_eq!(validate_comment_status("open"), Ok("open"));
        assert_eq!(validate_comment_status("resolved"), Ok("resolved"));
        assert!(validate_comment_status("closed").is_err());
        assert!(validate_comment_status("OPEN").is_err());
    }

    #[test]
    fn normalize_optional_field_handles_empty_trim_and_limit() {
        assert_eq!(normalize_optional_field(None, 10, "too long"), Ok(None));
        assert_eq!(normalize_optional_field(Some("   "), 10, "too long"), Ok(None));
        assert_eq!(normalize_optional_field(Some(" #hero "), 10, "too long"), Ok(Some("#hero".to_string())));
        assert_eq!(normalize_optional_field(Some("0123456789"), 10, "too long"), Ok(Some("0123456789".to_string())));
        assert_eq!(normalize_optional_field(Some("01234567890"), 10, "too long"), Err("too long"));
    }

    #[test]
    fn build_preview_target_url_keeps_origin_and_applies_route() {
        let url = build_preview_target_url("https://demo.example.com", "/pricing?tab=team").unwrap();
        assert_eq!(url.as_str(), "https://demo.example.com/pricing?tab=team");
        assert!(build_preview_target_url("ftp://demo.example.com", "/").is_err());
        assert!(build_preview_target_url("not-a-url", "/").is_err());
        assert!(build_preview_target_url("https://demo.example.com", "//evil.com").is_err());
        assert!(build_preview_target_url("https://demo.example.com", "https://evil.com").is_err());
    }
}
