//! Project SEO & OpenGraph metadata: editable when creating a project or in the workspace SEO
//! sheet, read by Koda when scaffolding, and synced into HTML files on publish so shared links
//! always render a rich preview card.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};

pub const MAX_BANNER_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;
const TITLE_MAX_CHARS: usize = 120;
const DESCRIPTION_MAX_CHARS: usize = 320;
const IMAGE_URL_MAX_CHARS: usize = 2048;
const ALLOWED_TWITTER_CARDS: [&str; 2] = ["summary_large_image", "summary"];
const ALLOWED_BRANDING_THEMES: [&str; 3] = ["system", "light", "dark"];
const SEO_START_MARKER: &str = "<!-- nomi:seo:start -->";
const SEO_END_MARKER: &str = "<!-- nomi:seo:end -->";
const BADGE_START_MARKER: &str = "<!-- nomi:badge:start -->";
const BADGE_END_MARKER: &str = "<!-- nomi:badge:end -->";

fn default_branding_theme() -> String {
    "system".to_string()
}

fn default_show_nomi_badge() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectSeo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image_url: Option<String>,
    pub twitter_card: String,
    #[serde(default)]
    pub favicon_url: Option<String>,
    #[serde(default = "default_branding_theme")]
    pub branding_theme: String,
    #[serde(default)]
    pub branding_accent: Option<String>,
    #[serde(default = "default_show_nomi_badge")]
    pub show_nomi_badge: bool,
}

impl Default for ProjectSeo {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            og_title: None,
            og_description: None,
            og_image_url: None,
            twitter_card: "summary_large_image".to_string(),
            favicon_url: None,
            branding_theme: default_branding_theme(),
            branding_accent: None,
            show_nomi_badge: true,
        }
    }
}

impl ProjectSeo {
    pub fn normalized_twitter_card(&self) -> &str {
        if ALLOWED_TWITTER_CARDS.contains(&self.twitter_card.as_str()) {
            &self.twitter_card
        } else {
            "summary_large_image"
        }
    }

    pub fn normalized_branding_theme(&self) -> &str {
        if ALLOWED_BRANDING_THEMES.contains(&self.branding_theme.as_str()) {
            &self.branding_theme
        } else {
            "system"
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateProjectSeoRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image_url: Option<String>,
    pub twitter_card: Option<String>,
    pub favicon_url: Option<String>,
    pub branding_theme: Option<String>,
    pub branding_accent: Option<String>,
    pub show_nomi_badge: Option<bool>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectBrandingResponse {
    #[serde(flatten)]
    pub branding: ProjectSeo,
    pub can_hide_badge: bool,
    pub plan_slug: String,
    pub plan_name: String,
}

pub fn can_hide_badge_for_plan(plan_slug: &str) -> bool {
    let slug = plan_slug.trim().to_ascii_lowercase();
    !slug.is_empty() && slug != "free" && slug != "hobby"
}

fn validate_accent_color(value: Option<&str>) -> Result<Option<Option<String>>, ApiError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Some(None));
    }
    let bytes = trimmed.as_bytes();
    let valid_hex = bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit());
    if !valid_hex {
        return Err((
            StatusCode::BAD_REQUEST,
            "accent color must be a 6-digit hex color like #16a34a".to_string(),
        ));
    }
    Ok(Some(Some(trimmed.to_ascii_lowercase())))
}

fn clean_opt(value: Option<&str>, max_chars: usize, label: &str) -> Result<Option<Option<String>>, ApiError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Some(None));
    }
    if trimmed.chars().count() > max_chars {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("{label} can be at most {max_chars} characters"),
        ));
    }
    Ok(Some(Some(trimmed.to_string())))
}

fn validate_image_url(value: Option<&str>) -> Result<Option<Option<String>>, ApiError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Some(None));
    }
    if trimmed.chars().count() > IMAGE_URL_MAX_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("banner URL can be at most {IMAGE_URL_MAX_CHARS} characters"),
        ));
    }
    let valid = trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("/hooks/sites/");
    if !valid {
        return Err((
            StatusCode::BAD_REQUEST,
            "banner URL must start with https://, http://, or be an uploaded banner".to_string(),
        ));
    }
    Ok(Some(Some(trimmed.to_string())))
}

pub async fn load_seo(pool: &PgPool, project_id: Uuid) -> Result<ProjectSeo, sqlx::Error> {
    let row: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        String,
        Option<String>,
        bool,
    ) = sqlx::query_as(
        "SELECT seo_title, seo_description, og_title, og_description, og_image_url, twitter_card, \
                favicon_url, branding_theme, branding_accent, show_nomi_badge \
         FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_one(pool)
    .await?;

    Ok(ProjectSeo {
        title: row.0,
        description: row.1,
        og_title: row.2,
        og_description: row.3,
        og_image_url: row.4,
        twitter_card: row.5,
        favicon_url: row.6,
        branding_theme: row.7,
        branding_accent: row.8,
        show_nomi_badge: row.9,
    })
}

pub async fn apply_seo_update(
    pool: &PgPool,
    project_id: Uuid,
    req: &UpdateProjectSeoRequest,
) -> Result<ProjectSeo, ApiError> {
    let title = clean_opt(req.title.as_deref(), TITLE_MAX_CHARS, "title")?;
    let description = clean_opt(req.description.as_deref(), DESCRIPTION_MAX_CHARS, "description")?;
    let og_title = clean_opt(req.og_title.as_deref(), TITLE_MAX_CHARS, "OG title")?;
    let og_description = clean_opt(
        req.og_description.as_deref(),
        DESCRIPTION_MAX_CHARS,
        "OG description",
    )?;
    let og_image_url = validate_image_url(req.og_image_url.as_deref())?;
    let favicon_url = validate_image_url(req.favicon_url.as_deref())?;
    let branding_accent = validate_accent_color(req.branding_accent.as_deref())?;
    let twitter_card = match req.twitter_card.as_deref().map(str::trim) {
        None => None,
        Some(card) if ALLOWED_TWITTER_CARDS.contains(&card) => Some(card.to_string()),
        Some(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                "twitter_card must be 'summary_large_image' or 'summary'".to_string(),
            ));
        }
    };
    let branding_theme = match req.branding_theme.as_deref().map(str::trim) {
        None => None,
        Some(theme) if ALLOWED_BRANDING_THEMES.contains(&theme) => Some(theme.to_string()),
        Some(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                "branding_theme must be 'system', 'light', or 'dark'".to_string(),
            ));
        }
    };

    let current = load_seo(pool, project_id)
        .await
        .map_err(internal("failed to load project SEO settings"))?;

    let next_title = match title {
        Some(v) => v,
        None => current.title,
    };
    let next_description = match description {
        Some(v) => v,
        None => current.description,
    };
    let next_og_title = match og_title {
        Some(v) => v,
        None => current.og_title,
    };
    let next_og_description = match og_description {
        Some(v) => v,
        None => current.og_description,
    };
    let next_og_image_url = match og_image_url {
        Some(v) => v,
        None => current.og_image_url,
    };
    let next_twitter_card = twitter_card.unwrap_or(current.twitter_card);
    let next_favicon_url = match favicon_url {
        Some(v) => v,
        None => current.favicon_url,
    };
    let next_branding_theme = branding_theme.unwrap_or(current.branding_theme);
    let next_branding_accent = match branding_accent {
        Some(v) => v,
        None => current.branding_accent,
    };
    let next_show_nomi_badge = req.show_nomi_badge.unwrap_or(current.show_nomi_badge);

    sqlx::query(
        "UPDATE projects \
         SET seo_title = $2, seo_description = $3, og_title = $4, og_description = $5, \
             og_image_url = $6, twitter_card = $7, favicon_url = $8, branding_theme = $9, \
             branding_accent = $10, show_nomi_badge = $11, updated_at = now() \
         WHERE id = $1",
    )
    .bind(project_id)
    .bind(&next_title)
    .bind(&next_description)
    .bind(&next_og_title)
    .bind(&next_og_description)
    .bind(&next_og_image_url)
    .bind(&next_twitter_card)
    .bind(&next_favicon_url)
    .bind(&next_branding_theme)
    .bind(&next_branding_accent)
    .bind(next_show_nomi_badge)
    .execute(pool)
    .await
    .map_err(internal("failed to save project SEO settings"))?;

    Ok(ProjectSeo {
        title: next_title,
        description: next_description,
        og_title: next_og_title,
        og_description: next_og_description,
        og_image_url: next_og_image_url,
        twitter_card: next_twitter_card,
        favicon_url: next_favicon_url,
        branding_theme: next_branding_theme,
        branding_accent: next_branding_accent,
        show_nomi_badge: next_show_nomi_badge,
    })
}

pub(crate) async fn user_plan_info(pool: &PgPool, user_id: Uuid, is_admin: bool) -> (bool, String, String) {
    match nomi_usage::plans::subscription_for(pool, user_id).await {
        Ok(sub) => {
            let can_hide = is_admin || can_hide_badge_for_plan(&sub.plan.slug);
            (can_hide, sub.plan.slug, sub.plan.name)
        }
        Err(_) => (is_admin, "free".to_string(), "Free".to_string()),
    }
}

/// `GET /api/projects/:id/branding`: returns the project's branding & SEO settings plus badge entitlement.
pub async fn get_branding(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectBrandingResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let branding = load_seo(&state.pool, project_id)
        .await
        .map_err(internal("failed to load project branding settings"))?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_hide_badge, plan_slug, plan_name) =
        user_plan_info(&state.pool, claims.sub, is_admin).await;
    Ok(Json(ProjectBrandingResponse {
        branding,
        can_hide_badge,
        plan_slug,
        plan_name,
    }))
}

/// `PUT /api/projects/:id/branding`: updates the project's branding settings (enforcing plan badge entitlement).
pub async fn put_branding(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UpdateProjectSeoRequest>,
) -> Result<Json<ProjectBrandingResponse>, ApiError> {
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
    let branding = apply_seo_update(&state.pool, project_id, &req).await?;
    crate::project_events::changed(project_id, "project.branding_updated");
    Ok(Json(ProjectBrandingResponse {
        branding,
        can_hide_badge,
        plan_slug,
        plan_name,
    }))
}

/// `GET /api/projects/:id/seo`: returns the project's SEO & OpenGraph metadata.
pub async fn get(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectSeo>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let seo = load_seo(&state.pool, project_id)
        .await
        .map_err(internal("failed to load project SEO settings"))?;
    Ok(Json(seo))
}

/// `PUT /api/projects/:id/seo`: updates the project's SEO & OpenGraph metadata.
pub async fn put(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UpdateProjectSeoRequest>,
) -> Result<Json<ProjectSeo>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let seo = apply_seo_update(&state.pool, project_id, &req).await?;
    crate::project_events::changed(project_id, "project.seo_updated");
    Ok(Json(seo))
}

fn banner_key(project_id: Uuid, file: &str) -> String {
    format!("project-seo/{project_id}/{file}")
}

fn banner_content_type(file: &str) -> Option<&'static str> {
    let (stem, extension) = file.rsplit_once('.')?;
    stem.parse::<Uuid>().ok()?;
    match extension {
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

fn looks_like_image(content_type: &str, bytes: &[u8]) -> bool {
    match content_type {
        "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => bytes.starts_with(b"\xff\xd8\xff"),
        "image/gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "image/webp" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        _ => false,
    }
}

#[derive(Serialize)]
pub struct BannerUploadResponse {
    pub og_image_url: String,
}

/// `POST /api/projects/:id/seo/banner`: uploads an OpenGraph banner image for a project.
pub async fn upload_banner(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<BannerUploadResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let extension = match content_type.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "banner must be a PNG, JPEG, WebP or GIF".to_string(),
            ));
        }
    };
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "banner image is empty".to_string()));
    }
    if body.len() > MAX_BANNER_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("banner can be at most {} MB", MAX_BANNER_BYTES / 1024 / 1024),
        ));
    }
    if !looks_like_image(&content_type, &body) {
        return Err((
            StatusCode::BAD_REQUEST,
            "that file isn't the image format it claims to be".to_string(),
        ));
    }

    let file = format!("{}.{extension}", Uuid::new_v4());
    let key = banner_key(project_id, &file);
    nomi_storage::blob::attachment_store()
        .put_bytes(&key, body.to_vec(), &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to store SEO banner");
            (StatusCode::BAD_GATEWAY, "couldn't store the banner image".to_string())
        })?;

    let og_image_url = format!("/hooks/sites/{project_id}/og-image/{file}");
    sqlx::query("UPDATE projects SET og_image_url = $2, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&og_image_url)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to save SEO banner URL"))?;

    crate::project_events::changed(project_id, "project.seo_updated");
    Ok(Json(BannerUploadResponse { og_image_url }))
}

/// `DELETE /api/projects/:id/seo/banner`: clears the project's OpenGraph banner image.
pub async fn delete_banner(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    sqlx::query("UPDATE projects SET og_image_url = NULL, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to clear SEO banner"))?;
    crate::project_events::changed(project_id, "project.seo_updated");
    Ok(StatusCode::NO_CONTENT)
}

fn icon_key(project_id: Uuid, file: &str) -> String {
    format!("project-branding/{project_id}/{file}")
}

fn icon_content_type(file: &str) -> Option<&'static str> {
    let (stem, extension) = file.rsplit_once('.')?;
    stem.parse::<Uuid>().ok()?;
    match extension {
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "ico" => Some("image/x-icon"),
        _ => None,
    }
}

fn looks_like_icon(content_type: &str, bytes: &[u8]) -> bool {
    match content_type {
        "image/x-icon" | "image/vnd.microsoft.icon" => {
            bytes.len() >= 4 && bytes[0..4] == [0x00, 0x00, 0x01, 0x00]
        }
        _ => looks_like_image(content_type, bytes),
    }
}

#[derive(Serialize)]
pub struct IconUploadResponse {
    pub favicon_url: String,
}

/// `POST /api/projects/:id/branding/icon`: uploads a browser tab icon (favicon) for a project.
pub async fn upload_icon(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<IconUploadResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let extension = match content_type.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/x-icon" | "image/vnd.microsoft.icon" => "ico",
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "tab icon must be a PNG, JPEG, WebP, GIF, or ICO image".to_string(),
            ));
        }
    };
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "tab icon image is empty".to_string()));
    }
    if body.len() > MAX_ICON_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("tab icon can be at most {} MB", MAX_ICON_BYTES / 1024 / 1024),
        ));
    }
    if !looks_like_icon(&content_type, &body) {
        return Err((
            StatusCode::BAD_REQUEST,
            "that file isn't the image format it claims to be".to_string(),
        ));
    }

    let file = format!("{}.{extension}", Uuid::new_v4());
    let key = icon_key(project_id, &file);
    let stored_ct = if extension == "ico" { "image/x-icon" } else { content_type.as_str() };
    nomi_storage::blob::attachment_store()
        .put_bytes(&key, body.to_vec(), stored_ct)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to store branding icon");
            (StatusCode::BAD_GATEWAY, "couldn't store the tab icon".to_string())
        })?;

    let favicon_url = format!("/hooks/sites/{project_id}/favicon/{file}");
    sqlx::query("UPDATE projects SET favicon_url = $2, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&favicon_url)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to save branding icon URL"))?;

    crate::project_events::changed(project_id, "project.branding_updated");
    Ok(Json(IconUploadResponse { favicon_url }))
}

/// `DELETE /api/projects/:id/branding/icon`: clears the project's browser tab icon.
pub async fn delete_icon(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    sqlx::query("UPDATE projects SET favicon_url = NULL, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to clear branding icon"))?;
    crate::project_events::changed(project_id, "project.branding_updated");
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/hooks/sites/:project_id/favicon/:file`: unauthenticated public endpoint serving a
/// project's uploaded browser tab icon.
pub async fn public_icon(
    Path((project_id, file)): Path<(Uuid, String)>,
) -> Result<Response, ApiError> {
    let content_type =
        icon_content_type(&file).ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&icon_key(project_id, &file))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to read branding icon");
            (StatusCode::BAD_GATEWAY, "couldn't read the tab icon".to_string())
        })?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

/// `GET /api/hooks/sites/:project_id/og-image/:file`: unauthenticated public endpoint serving a
/// project's uploaded OpenGraph banner so social crawlers (WhatsApp, X, Telegram, Slack) can render
/// rich link previews.
pub async fn public_banner(
    Path((project_id, file)): Path<(Uuid, String)>,
) -> Result<Response, ApiError> {
    let content_type =
        banner_content_type(&file).ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&banner_key(project_id, &file))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to read SEO banner");
            (StatusCode::BAD_GATEWAY, "couldn't read the banner image".to_string())
        })?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

fn escape_html_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn resolve_og_image(og_image_url: Option<&str>, app_base_url: Option<&str>) -> Option<String> {
    let url = og_image_url?.trim();
    if url.is_empty() {
        return None;
    }
    if url.starts_with("https://") || url.starts_with("http://") {
        return Some(url.to_string());
    }
    if url.starts_with('/') {
        if let Some(base) = app_base_url {
            return Some(format!("{}{}", base.trim_end_matches('/'), url));
        }
        return Some(url.to_string());
    }
    None
}

/// Builds the SEO & OpenGraph/Twitter meta tag block to inject into HTML `<head>`.
pub fn build_seo_meta_block(
    seo: &ProjectSeo,
    project_name: &str,
    project_description: Option<&str>,
    live_url: Option<&str>,
    app_base_url: Option<&str>,
    include_title: bool,
) -> String {
    let title = seo
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(project_name);
    let description = seo
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| project_description.map(str::trim).filter(|s| !s.is_empty()));
    let og_title = seo
        .og_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(title);
    let og_description = seo
        .og_description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(description);
    let og_image = resolve_og_image(seo.og_image_url.as_deref(), app_base_url);
    let favicon = resolve_og_image(seo.favicon_url.as_deref(), app_base_url);
    let card = seo.normalized_twitter_card();
    let theme = seo.normalized_branding_theme();

    let mut lines = Vec::new();
    lines.push(SEO_START_MARKER.to_string());
    if include_title && !title.is_empty() {
        lines.push(format!("<title>{}</title>", escape_html_attr(title)));
    }
    if let Some(ref icon) = favicon {
        lines.push(format!(
            "<link rel=\"icon\" href=\"{}\" />",
            escape_html_attr(icon)
        ));
    }
    if theme == "light" || theme == "dark" {
        lines.push(format!(
            "<meta name=\"color-scheme\" content=\"{}\" />",
            escape_html_attr(theme)
        ));
    }
    if let Some(accent) = seo.branding_accent.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        lines.push(format!(
            "<meta name=\"theme-color\" content=\"{}\" />",
            escape_html_attr(accent)
        ));
    }
    if let Some(desc) = description {
        lines.push(format!(
            "<meta name=\"description\" content=\"{}\" />",
            escape_html_attr(desc)
        ));
    }
    lines.push("<meta property=\"og:type\" content=\"website\" />".to_string());
    if !og_title.is_empty() {
        lines.push(format!(
            "<meta property=\"og:title\" content=\"{}\" />",
            escape_html_attr(og_title)
        ));
    }
    if let Some(og_desc) = og_description {
        lines.push(format!(
            "<meta property=\"og:description\" content=\"{}\" />",
            escape_html_attr(og_desc)
        ));
    }
    if let Some(url) = live_url.map(str::trim).filter(|s| !s.is_empty()) {
        lines.push(format!(
            "<meta property=\"og:url\" content=\"{}\" />",
            escape_html_attr(url)
        ));
    }
    if let Some(ref img) = og_image {
        lines.push(format!(
            "<meta property=\"og:image\" content=\"{}\" />",
            escape_html_attr(img)
        ));
    }
    lines.push(format!(
        "<meta name=\"twitter:card\" content=\"{}\" />",
        escape_html_attr(card)
    ));
    if !og_title.is_empty() {
        lines.push(format!(
            "<meta name=\"twitter:title\" content=\"{}\" />",
            escape_html_attr(og_title)
        ));
    }
    if let Some(og_desc) = og_description {
        lines.push(format!(
            "<meta name=\"twitter:description\" content=\"{}\" />",
            escape_html_attr(og_desc)
        ));
    }
    if let Some(ref img) = og_image {
        lines.push(format!(
            "<meta name=\"twitter:image\" content=\"{}\" />",
            escape_html_attr(img)
        ));
    }
    lines.push(SEO_END_MARKER.to_string());
    lines.join("\n")
}

fn build_nomi_badge_block() -> String {
    format!(
        "{BADGE_START_MARKER}\n<a href=\"https://nomi.build\" target=\"_blank\" rel=\"noopener noreferrer\" style=\"position:fixed;right:12px;bottom:12px;z-index:2147483640;display:inline-flex;align-items:center;gap:6px;padding:6px 10px;border-radius:999px;background:#141412;color:#f7f7f5;font:600 12px/1 system-ui,-apple-system,sans-serif;text-decoration:none;border:1px solid rgba(255,255,255,0.14);box-shadow:0 4px 12px rgba(0,0,0,0.18)\"><span style=\"width:8px;height:8px;border-radius:999px;background:#22c55e;display:inline-block\"></span>Built with Nomi</a>\n{BADGE_END_MARKER}"
    )
}

fn sync_nomi_badge(html: String, show_badge: bool) -> String {
    let cleaned = if let (Some(start), Some(end)) = (html.find(BADGE_START_MARKER), html.find(BADGE_END_MARKER)) {
        if end >= start {
            let end_after = end + BADGE_END_MARKER.len();
            let mut stripped = String::with_capacity(html.len());
            stripped.push_str(html[..start].trim_end_matches('\n'));
            stripped.push_str(&html[end_after..]);
            stripped
        } else {
            html
        }
    } else {
        html
    };
    if !show_badge {
        return cleaned;
    }
    let lower = cleaned.to_ascii_lowercase();
    let Some(body_close) = lower.rfind("</body>") else {
        return cleaned;
    };
    let badge = build_nomi_badge_block();
    let mut out = String::with_capacity(cleaned.len() + badge.len() + 2);
    out.push_str(&cleaned[..body_close]);
    out.push('\n');
    out.push_str(&badge);
    out.push('\n');
    out.push_str(&cleaned[body_close..]);
    out
}

fn replace_explicit_title(html: &str, explicit_title: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let Some(open) = lower.find("<title") else {
        return html.to_string();
    };
    let Some(open_end_rel) = lower[open..].find('>') else {
        return html.to_string();
    };
    let content_start = open + open_end_rel + 1;
    let Some(close_rel) = lower[content_start..].find("</title>") else {
        return html.to_string();
    };
    let content_end = content_start + close_rel;
    let mut out = String::with_capacity(html.len() + explicit_title.len());
    out.push_str(&html[..content_start]);
    out.push_str(&escape_html_attr(explicit_title));
    out.push_str(&html[content_end..]);
    out
}

/// Injects or updates the SEO & OpenGraph meta tags and branding in every HTML file (outside `node_modules`)
/// that has a `</head>` tag. Returns the number of HTML files updated.
pub fn with_seo_meta(
    files: &mut [(String, Vec<u8>)],
    seo: &ProjectSeo,
    project_name: &str,
    project_description: Option<&str>,
    live_url: Option<&str>,
    app_base_url: Option<&str>,
) -> usize {
    let explicit_title = seo
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mut updated = 0;
    for (path, bytes) in files.iter_mut() {
        if !path.ends_with(".html") || path.split('/').any(|part| part == "node_modules") {
            continue;
        }
        let Ok(raw_text) = std::str::from_utf8(bytes) else {
            continue;
        };
        let text_owned = match explicit_title {
            Some(t) => replace_explicit_title(raw_text, t),
            None => raw_text.to_string(),
        };
        let text = text_owned.as_str();
        let lower = text.to_ascii_lowercase();
        let Some(head_close) = lower.find("</head>") else {
            continue;
        };

        // If a previous nomi:seo block exists, replace it in place.
        let with_head = if let (Some(start), Some(end)) = (text.find(SEO_START_MARKER), text.find(SEO_END_MARKER)) {
            if end >= start {
                let end_after = end + SEO_END_MARKER.len();
                let before_and_after_has_title = text[..start].to_ascii_lowercase().contains("<title")
                    || text[end_after..].to_ascii_lowercase().contains("<title");
                let block = build_seo_meta_block(
                    seo,
                    project_name,
                    project_description,
                    live_url,
                    app_base_url,
                    !before_and_after_has_title,
                );
                let mut out = String::with_capacity(text.len() + block.len());
                out.push_str(&text[..start]);
                out.push_str(&block);
                out.push_str(&text[end_after..]);
                out
            } else {
                text_owned
            }
        } else {
            let has_title = lower[..head_close].contains("<title");
            let block = build_seo_meta_block(
                seo,
                project_name,
                project_description,
                live_url,
                app_base_url,
                !has_title,
            );
            let mut out = String::with_capacity(text.len() + block.len() + 2);
            out.push_str(&text[..head_close]);
            out.push('\n');
            out.push_str(&block);
            out.push('\n');
            out.push_str(&text[head_close..]);
            out
        };

        let final_html = sync_nomi_badge(with_head, seo.show_nomi_badge);
        *bytes = final_html.into_bytes();
        updated += 1;
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_seo_and_og_tags_and_resolves_relative_banner() {
        let mut files = vec![(
            "src/app.html".to_string(),
            b"<!doctype html><html><head><meta charset=\"utf-8\" /></head><body></body></html>"
                .to_vec(),
        )];
        let seo = ProjectSeo {
            title: Some("Kopi Nusantara".to_string()),
            description: Some("Freshly roasted beans".to_string()),
            og_title: Some("Kopi Nusantara — Order Online".to_string()),
            og_description: Some("Same-day delivery in Jakarta".to_string()),
            og_image_url: Some("/hooks/sites/11111111-1111-1111-1111-111111111111/og-image/22222222-2222-2222-2222-222222222222.png".to_string()),
            twitter_card: "summary_large_image".to_string(),
            ..Default::default()
        };

        let count = with_seo_meta(
            &mut files,
            &seo,
            "Fallback",
            None,
            Some("https://kopi.nomi.app"),
            Some("https://app.nomi.dev"),
        );
        assert_eq!(count, 1);
        let html = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(html.contains("<title>Kopi Nusantara</title>"));
        assert!(html.contains("<meta name=\"description\" content=\"Freshly roasted beans\" />"));
        assert!(html.contains("<meta property=\"og:title\" content=\"Kopi Nusantara — Order Online\" />"));
        assert!(html.contains("<meta property=\"og:description\" content=\"Same-day delivery in Jakarta\" />"));
        assert!(html.contains("<meta property=\"og:url\" content=\"https://kopi.nomi.app\" />"));
        assert!(html.contains("<meta property=\"og:image\" content=\"https://app.nomi.dev/hooks/sites/11111111-1111-1111-1111-111111111111/og-image/22222222-2222-2222-2222-222222222222.png\" />"));
        assert!(html.contains("<meta name=\"twitter:card\" content=\"summary_large_image\" />"));
    }

    #[test]
    fn replaces_existing_seo_block_idempotently() {
        let mut files = vec![(
            "index.html".to_string(),
            b"<html><head><title>App</title></head><body></body></html>".to_vec(),
        )];
        let seo1 = ProjectSeo {
            og_description: Some("First".to_string()),
            twitter_card: "summary_large_image".to_string(),
            ..Default::default()
        };
        let seo2 = ProjectSeo {
            og_description: Some("Updated \"quoted\" & <safe>".to_string()),
            twitter_card: "summary".to_string(),
            ..Default::default()
        };
        with_seo_meta(&mut files, &seo1, "My App", None, None, None);
        with_seo_meta(&mut files, &seo2, "My App", None, None, None);
        let html = String::from_utf8(files[0].1.clone()).unwrap();
        assert_eq!(html.matches(SEO_START_MARKER).count(), 1);
        assert!(!html.contains("First"));
        assert!(html.contains("Updated &quot;quoted&quot; &amp; &lt;safe&gt;"));
        assert!(html.contains("<meta name=\"twitter:card\" content=\"summary\" />"));
    }

    #[test]
    fn banner_filename_validation_blocks_traversal() {
        assert_eq!(
            banner_content_type("6f1c3f0e-6b8a-4d3c-9a77-2f1d3c4b5a69.webp"),
            Some("image/webp")
        );
        assert_eq!(banner_content_type("../evil.png"), None);
        assert_eq!(
            banner_content_type("6f1c3f0e-6b8a-4d3c-9a77-2f1d3c4b5a69.svg"),
            None
        );
    }

    #[test]
    fn injects_favicon_explicit_title_theme_accent_and_toggles_nomi_badge() {
        let mut files = vec![(
            "index.html".to_string(),
            b"<html><head><title>Default</title></head><body><main>Hello</main></body></html>".to_vec(),
        )];
        let branding = ProjectSeo {
            title: Some("Tablet Till".to_string()),
            favicon_url: Some(
                "/hooks/sites/11111111-1111-1111-1111-111111111111/favicon/33333333-3333-3333-3333-333333333333.ico"
                    .to_string(),
            ),
            branding_theme: "dark".to_string(),
            branding_accent: Some("#16a34a".to_string()),
            show_nomi_badge: true,
            ..Default::default()
        };

        with_seo_meta(&mut files, &branding, "Fallback", None, None, Some("https://app.nomi.build"));
        let html = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(html.contains("<title>Tablet Till</title>"));
        assert!(!html.contains("<title>Default</title>"));
        assert!(html.contains("<link rel=\"icon\" href=\"https://app.nomi.build/hooks/sites/11111111-1111-1111-1111-111111111111/favicon/33333333-3333-3333-3333-333333333333.ico\" />"));
        assert!(html.contains("<meta name=\"color-scheme\" content=\"dark\" />"));
        assert!(html.contains("<meta name=\"theme-color\" content=\"#16a34a\" />"));
        assert!(html.contains("Built with Nomi"));

        let hidden = ProjectSeo {
            show_nomi_badge: false,
            ..branding
        };
        with_seo_meta(&mut files, &hidden, "Fallback", None, None, Some("https://app.nomi.build"));
        let stripped = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(!stripped.contains("Built with Nomi"));
        assert_eq!(stripped.matches(BADGE_START_MARKER).count(), 0);
    }

    #[test]
    fn icon_filename_and_plan_entitlement_validation() {
        assert_eq!(
            icon_content_type("6f1c3f0e-6b8a-4d3c-9a77-2f1d3c4b5a69.ico"),
            Some("image/x-icon")
        );
        assert_eq!(icon_content_type("../evil.ico"), None);
        assert!(!can_hide_badge_for_plan("free"));
        assert!(!can_hide_badge_for_plan("Free"));
        assert!(can_hide_badge_for_plan("pro"));
        assert!(can_hide_badge_for_plan("starter"));
        assert!(validate_accent_color(Some("#16A34A")).unwrap() == Some(Some("#16a34a".to_string())));
        assert!(validate_accent_color(Some("javascript:alert(1)")).is_err());
    }
}
