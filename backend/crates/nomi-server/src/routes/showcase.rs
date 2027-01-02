//! The showcase: apps built with Nomi that their owners chose to show. The page is public; a
//! project's admins turn it on or off (with one line about the app) from its settings. Only a
//! project that is live in production can be shown, and taking production offline takes it off.
//!
//! The address shown is the one Shipyard reports for the project's own production environment
//! when the showcase is turned on (kept in `showcase_url`), never a publish record's: a publish
//! records the address Shipyard named when it started, which isn't checked against the app.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{client, internal, project_role, require_admin, shipyard_error, ApiError};

/// The longest line about an app.
pub const BLURB_MAX: usize = 140;
pub const MAX_SCREENSHOTS: usize = 6;
pub const MAX_SCREENSHOT_BYTES: usize = 5 * 1024 * 1024;
const NAME_MAX: usize = 120;
const SUBTITLE_MAX: usize = 160;
const DESCRIPTION_MAX: usize = 4000;
const ALLOWED_CATEGORIES: [&str; 7] = [
    "Business",
    "Commerce",
    "Productivity",
    "Food & Beverage",
    "Community",
    "Portfolio",
    "Other",
];
/// How many apps the page shows.
const PAGE_SIZE: i64 = 60;

/// The address of the project's newest successful production publish, if it is still published.
/// Prefers non-relay URLs over backend relay URLs.
const LIVE_URL: &str = "(SELECT pp.url FROM project_publishes pp \
     WHERE pp.project_id = p.id AND pp.environment = 'production' AND pp.status = 'succeeded' AND pp.url IS NOT NULL \
     ORDER BY (pp.url NOT LIKE '%-relay.%' AND pp.url NOT LIKE '%.relay.%' AND pp.url NOT LIKE '%/rest%') DESC, pp.created_at DESC LIMIT 1)";

/// The project has an app somewhere: on Shipyard, or on a host Nomi publishes to itself.
pub(crate) const ON_A_HOST: &str =
    "(p.shipyard_app IS NOT NULL OR p.cloud_run_service IS NOT NULL OR p.fly_app_name IS NOT NULL OR p.cf_script_name IS NOT NULL)";

#[derive(Serialize, sqlx::FromRow)]
pub struct ShowcaseApp {
    pub id: Uuid,
    pub name: String,
    pub blurb: Option<String>,
    pub url: String,
    pub stack: String,
    /// The team that built it; left out for a personal workspace, which would name the person.
    pub team: Option<String>,
    pub category: String,
    /// The first picture its owners uploaded.
    pub thumbnail: Option<String>,
    /// Whether its owners offer it as a starting point for others.
    pub remixable: bool,
    pub showcased_at: DateTime<Utc>,
}

/// `GET /api/showcase`: the apps on show, newest first. No sign-in needed. An address is shown
/// once: for the project Shipyard confirmed it for, else the one that showed it first (entries
/// from before `showcase_url` fall back to their publish record, which could name another app).
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<ShowcaseApp>>, ApiError> {
    let apps: Vec<ShowcaseApp> = sqlx::query_as(&format!(
        "SELECT id, name, blurb, url, stack, team, category, thumbnail, remixable, showcased_at FROM ( \
             SELECT DISTINCT ON (url) * FROM ( \
                 SELECT p.id, COALESCE(NULLIF(btrim(p.showcase_name), ''), p.name) AS name, \
                        COALESCE(p.showcase_blurb, p.showcase_subtitle) AS blurb, p.showcase_category AS category, \
                        p.showcase_screenshots->0->>'url' AS thumbnail, p.showcase_remixable AS remixable, \
                        COALESCE(NULLIF(CASE WHEN p.showcase_url LIKE '%-relay.%' OR p.showcase_url LIKE '%.relay.%' OR p.showcase_url LIKE '%/rest%' OR p.showcase_url LIKE '%-backend.%' THEN NULL ELSE p.showcase_url END, ''), {LIVE_URL}) AS url, p.stack, \
                        CASE WHEN o.is_personal THEN NULL ELSE o.name END AS team, \
                        COALESCE(p.showcased_at, p.created_at) AS showcased_at, p.showcase_url IS NOT NULL AS checked \
                 FROM projects p JOIN organizations o ON o.id = p.org_id \
                 WHERE p.showcase AND {ON_A_HOST} \
             ) candidates WHERE url IS NOT NULL ORDER BY url, checked DESC, showcased_at \
         ) shown ORDER BY showcased_at DESC LIMIT {PAGE_SIZE}"
    ))
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load the showcase"))?;
    Ok(Json(apps))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShowcaseScreenshot {
    pub id: String,
    pub url: String,
    pub alt: Option<String>,
}

#[derive(Serialize)]
pub struct ProjectShowcase {
    pub showcase: bool,
    pub blurb: Option<String>,
    /// Where it's live; it can only be shown while it is.
    pub url: Option<String>,
    pub can_edit: bool,
    pub remixable: bool,
    pub name: String,
    pub subtitle: Option<String>,
    pub category: String,
    pub description: Option<String>,
    pub screenshots: Vec<ShowcaseScreenshot>,
    pub profile_url: Option<String>,
}

pub fn normalize_category(raw: Option<&str>) -> String {
    let Some(val) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return "Other".to_string();
    };
    ALLOWED_CATEGORIES
        .iter()
        .find(|c| c.eq_ignore_ascii_case(val))
        .map(|c| (*c).to_string())
        .unwrap_or_else(|| "Other".to_string())
}

fn screenshot_key(project_id: Uuid, file: &str) -> String {
    format!("project-showcase/{project_id}/{file}")
}

fn screenshot_content_type(file: &str) -> Option<&'static str> {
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

async fn read(state: &AppState, project_id: Uuid, user_id: Uuid, can_edit: bool) -> Result<ProjectShowcase, ApiError> {
    let row: (
        bool,
        Option<String>,
        Option<String>,
        bool,
        String,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        serde_json::Value,
    ) = sqlx::query_as(&format!(
        "SELECT p.showcase, p.showcase_blurb, \
                CASE WHEN NOT {ON_A_HOST} THEN NULL WHEN p.showcase THEN COALESCE(NULLIF(CASE WHEN p.showcase_url LIKE '%-relay.%' OR p.showcase_url LIKE '%.relay.%' OR p.showcase_url LIKE '%/rest%' OR p.showcase_url LIKE '%-backend.%' THEN NULL ELSE p.showcase_url END, ''), {LIVE_URL}) ELSE {LIVE_URL} END, \
                p.showcase_remixable, p.name, p.showcase_name, p.showcase_subtitle, \
                p.showcase_category, p.showcase_description, p.showcase_screenshots \
         FROM projects p WHERE p.id = $1"
    ))
    .bind(project_id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to read the showcase setting"))?;

    let username: Option<String> = sqlx::query_scalar("SELECT username FROM user_profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(internal("failed to read the profile name"))?
        .flatten();
    let profile_url = username
        .filter(|u| !u.trim().is_empty())
        .map(|u| format!("nomi.build/@{}", u.trim_start_matches('@')));

    let screenshots: Vec<ShowcaseScreenshot> = serde_json::from_value(row.9).unwrap_or_default();
    let display_name = row.5.filter(|s| !s.trim().is_empty()).unwrap_or(row.4);
    let subtitle = row.6.or_else(|| row.1.clone());

    Ok(ProjectShowcase {
        showcase: row.0 && row.2.is_some(),
        blurb: row.1,
        url: row.2,
        can_edit,
        remixable: row.3,
        name: display_name,
        subtitle,
        category: normalize_category(Some(&row.7)),
        description: row.8,
        screenshots,
        profile_url,
    })
}

/// `GET /api/projects/:id/showcase`
pub async fn get(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<ProjectShowcase>, ApiError> {
    let role = project_role(&state.pool, project_id, claims.sub).await?;
    Ok(Json(read(&state, project_id, claims.sub, role == "admin").await?))
}

#[derive(Deserialize)]
pub struct ShowcaseRequest {
    pub showcase: bool,
    pub blurb: Option<String>,
    #[serde(default)]
    pub remixable: Option<bool>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// `PUT /api/projects/:id/showcase`: the project's admins show it or take it off and update showcase metadata.
pub async fn put(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<ShowcaseRequest>,
) -> Result<Json<ProjectShowcase>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let current = read(&state, project_id, claims.sub, true).await?;

    let blurb = req
        .blurb
        .or_else(|| req.subtitle.clone())
        .map(|b| b.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|b| !b.is_empty());
    if blurb.as_ref().is_some_and(|b| b.chars().count() > BLURB_MAX) {
        return Err((StatusCode::BAD_REQUEST, format!("keep the subtitle to {BLURB_MAX} characters")));
    }

    let next_name = match req.name.as_deref().map(str::trim) {
        None => Some(current.name.clone()),
        Some("") => None,
        Some(n) if n.chars().count() > NAME_MAX => {
            return Err((StatusCode::BAD_REQUEST, format!("keep the name to {NAME_MAX} characters")));
        }
        Some(n) => Some(n.to_string()),
    };

    let next_subtitle = match req.subtitle.as_deref().map(str::trim) {
        None => current.subtitle.clone(),
        Some("") => None,
        Some(s) if s.chars().count() > SUBTITLE_MAX => {
            return Err((StatusCode::BAD_REQUEST, format!("keep the subtitle to {SUBTITLE_MAX} characters")));
        }
        Some(s) => Some(s.to_string()),
    };

    let next_category = req
        .category
        .as_deref()
        .map(|c| normalize_category(Some(c)))
        .unwrap_or_else(|| current.category.clone());

    let next_description = match req.description.as_deref().map(str::trim) {
        None => current.description.clone(),
        Some("") => None,
        Some(d) if d.chars().count() > DESCRIPTION_MAX => {
            return Err((StatusCode::BAD_REQUEST, format!("keep the description to {DESCRIPTION_MAX} characters")));
        }
        Some(d) => Some(d.to_string()),
    };

    let next_remixable = req.remixable.unwrap_or(current.remixable);

    // Turning it on checks where the project's own production answers, every time.
    let url = if req.showcase {
        if current.url.is_none() {
            return Err((StatusCode::CONFLICT, "publish the app first: only live apps can be shown".to_string()));
        }
        Some(verified_url(&state, project_id).await?)
    } else {
        None
    };

    sqlx::query(
        "UPDATE projects SET showcase = $2, showcase_blurb = $3, showcase_url = $4, \
         showcase_remixable = $5, showcase_name = $6, showcase_subtitle = $7, \
         showcase_category = $8, showcase_description = $9, \
         showcased_at = CASE WHEN $2 AND NOT showcase THEN now() WHEN $2 THEN showcased_at ELSE NULL END \
         WHERE id = $1",
    )
    .bind(project_id)
    .bind(req.showcase)
    .bind(&blurb)
    .bind(&url)
    .bind(next_remixable)
    .bind(&next_name)
    .bind(&next_subtitle)
    .bind(&next_category)
    .bind(&next_description)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to save the showcase setting"))?;

    Ok(Json(read(&state, project_id, claims.sub, true).await?))
}

/// `POST /api/projects/:id/showcase/screenshots`: upload a preview image (up to 6 per project).
pub async fn upload_screenshot(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<ProjectShowcase>), ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let current = read(&state, project_id, claims.sub, true).await?;
    if current.screenshots.len() >= MAX_SCREENSHOTS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("you can upload up to {MAX_SCREENSHOTS} preview screenshots"),
        ));
    }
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
                "screenshot must be a PNG, JPEG, WebP, or GIF".to_string(),
            ));
        }
    };
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "screenshot image is empty".to_string()));
    }
    if body.len() > MAX_SCREENSHOT_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("screenshots can be at most {} MB", MAX_SCREENSHOT_BYTES / 1024 / 1024),
        ));
    }
    if !looks_like_image(&content_type, &body) {
        return Err((
            StatusCode::BAD_REQUEST,
            "that file isn't the image format it claims to be".to_string(),
        ));
    }

    let shot_id = Uuid::new_v4();
    let file = format!("{shot_id}.{extension}");
    let key = screenshot_key(project_id, &file);
    nomi_storage::blob::attachment_store()
        .put_bytes(&key, body.to_vec(), &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to store showcase screenshot");
            (StatusCode::BAD_GATEWAY, "couldn't store the screenshot".to_string())
        })?;

    let mut next_shots = current.screenshots;
    next_shots.push(ShowcaseScreenshot {
        id: shot_id.to_string(),
        url: format!("/hooks/sites/{project_id}/showcase/{file}"),
        alt: None,
    });
    let shots_json = serde_json::to_value(&next_shots)
        .map_err(internal("failed to serialize showcase screenshots"))?;
    sqlx::query("UPDATE projects SET showcase_screenshots = $2, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&shots_json)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to save showcase screenshot"))?;

    Ok((StatusCode::CREATED, Json(read(&state, project_id, claims.sub, true).await?)))
}

/// `DELETE /api/projects/:id/showcase/screenshots/:shot_id`
pub async fn delete_screenshot(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, shot_id)): Path<(Uuid, String)>,
) -> Result<Json<ProjectShowcase>, ApiError> {
    require_admin(&state.pool, project_id, claims.sub).await?;
    let current = read(&state, project_id, claims.sub, true).await?;
    let mut removed_url: Option<String> = None;
    let remaining: Vec<ShowcaseScreenshot> = current
        .screenshots
        .into_iter()
        .filter(|s| {
            if s.id == shot_id {
                removed_url = Some(s.url.clone());
                false
            } else {
                true
            }
        })
        .collect();
    if let Some(url) = removed_url {
        if let Some(file) = url.rsplit('/').next() {
            let _ = nomi_storage::blob::attachment_store()
                .delete(&screenshot_key(project_id, file))
                .await;
        }
    }
    let shots_json = serde_json::to_value(&remaining)
        .map_err(internal("failed to serialize showcase screenshots"))?;
    sqlx::query("UPDATE projects SET showcase_screenshots = $2, updated_at = now() WHERE id = $1")
        .bind(project_id)
        .bind(&shots_json)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to delete showcase screenshot"))?;

    Ok(Json(read(&state, project_id, claims.sub, true).await?))
}

/// `GET /api/hooks/sites/:project_id/showcase/:file`: public endpoint serving showcase preview images.
pub async fn public_screenshot(
    Path((project_id, file)): Path<(Uuid, String)>,
) -> Result<Response, ApiError> {
    let content_type =
        screenshot_content_type(&file).ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&screenshot_key(project_id, &file))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to read showcase screenshot");
            (StatusCode::BAD_GATEWAY, "couldn't read the screenshot".to_string())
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

/// The address the project's own production environment answers on, and not already shown for
/// another project. Shipyard is asked for it; on a host Nomi publishes to itself, Nomi recorded
/// it once the app answered there.
async fn verified_url(state: &AppState, project_id: Uuid) -> Result<String, ApiError> {
    let target = crate::shipyard::load_target(&state.pool, project_id)
        .await
        .map_err(internal("failed to load project"))?
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;
    if crate::deploy_interactor::nomi_deploys(&target.deploy_provider) {
        let url: Option<String> = sqlx::query_scalar(&format!("SELECT {LIVE_URL} FROM projects p WHERE p.id = $1"))
            .bind(project_id)
            .fetch_one(&state.pool)
            .await
            .map_err(internal("failed to read the app's address"))?;
        let url = url
            .filter(|url| !is_relay_url(url))
            .ok_or((StatusCode::CONFLICT, "publish the app first: only live apps can be shown".to_string()))?;
        not_shown_elsewhere(state, project_id, &url).await?;
        return Ok(url);
    }
    let app = target.shipyard_app.as_deref().ok_or((StatusCode::CONFLICT, "publish the app first: only live apps can be shown".to_string()))?;
    let env = client(state)?.get_env(&target.org_key(), app, "production").await.map_err(shipyard_error)?;
    let url = live_web_url(&env).ok_or((StatusCode::CONFLICT, "Shipyard says the app isn't live in production right now".to_string()))?;
    not_shown_elsewhere(state, project_id, &url).await?;
    // Shipyard has been seen reporting another app's domain for an environment. When the address
    // isn't the one this project's own publish named, and another project's publish named it,
    // it belongs to that project.
    let owner: Option<String> = sqlx::query_scalar(&format!(
        "SELECT o.name FROM projects o WHERE o.id <> $1 AND o.shipyard_app IS NOT NULL \
           AND (SELECT pp.url FROM project_publishes pp WHERE pp.project_id = o.id AND pp.environment = 'production' \
                AND pp.status = 'succeeded' AND pp.url IS NOT NULL ORDER BY pp.created_at DESC LIMIT 1) = $2 \
           AND (SELECT {own} FROM projects p WHERE p.id = $1) IS DISTINCT FROM $2 \
         LIMIT 1",
        own = LIVE_URL
    ))
    .bind(project_id)
    .bind(&url)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to check the showcase"))?;
    if let Some(owner) = owner {
        return Err((
            StatusCode::CONFLICT,
            format!("Shipyard reports {url} for this app, but that's {owner}'s address. Check the app's domains in Shipyard, then try again."),
        ));
    }
    Ok(url)
}

async fn not_shown_elsewhere(state: &AppState, project_id: Uuid, url: &str) -> Result<(), ApiError> {
    let other: Option<String> = sqlx::query_scalar("SELECT name FROM projects WHERE showcase AND id <> $1 AND showcase_url = $2")
        .bind(project_id)
        .bind(url)
        .fetch_optional(&state.pool)
        .await
        .map_err(internal("failed to check the showcase"))?;
    if let Some(other) = other {
        return Err((StatusCode::CONFLICT, format!("{url} is already shown for {other}")));
    }
    Ok(())
}

/// Whether a URL points to a Relay backend service or API rather than the web frontend.
pub fn is_relay_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("-relay.")
        || lower.contains(".relay.")
        || lower.contains("://relay.")
        || lower.contains("-backend.")
        || lower.contains(".backend.")
        || lower.contains("://backend.")
        || lower.ends_with("/rest")
        || lower.contains("/rest/")
}

fn is_relay_service(s: &serde_json::Value) -> bool {
    let name = s.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_lowercase();
    let kind = s.get("kind").or_else(|| s.get("type")).and_then(|k| k.as_str()).unwrap_or_default().to_lowercase();
    let slug = s.get("slug").and_then(|s| s.as_str()).unwrap_or_default().to_lowercase();

    name == "relay"
        || name.starts_with("relay-")
        || name.ends_with("-relay")
        || name.contains("relay")
        || name == "backend"
        || name.starts_with("backend-")
        || name.ends_with("-backend")
        || name.contains("backend")
        || kind == "relay"
        || kind == "backend"
        || slug == "relay"
        || slug.contains("relay")
        || slug.contains("backend")
}

fn is_database_service(s: &serde_json::Value) -> bool {
    let name = s.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_lowercase();
    let kind = s.get("kind").or_else(|| s.get("type")).and_then(|k| k.as_str()).unwrap_or_default().to_lowercase();
    name == "db" || name == "database" || name == "postgres" || name == "redis" || kind == "database"
}

fn is_web_service(s: &serde_json::Value) -> bool {
    let name = s.get("name").and_then(|n| n.as_str()).unwrap_or_default().to_lowercase();
    let kind = s.get("kind").or_else(|| s.get("type")).and_then(|k| k.as_str()).unwrap_or_default().to_lowercase();
    (name == "web" || name == "frontend" || name == "app" || kind == "web") && !is_relay_service(s) && !is_database_service(s)
}

/// The web address of an environment from Shipyard's `GET .../envs/{env}`: the web service's
/// URL (not the relay backend, database or worker), preferring one that's live.
pub fn live_web_url(env: &serde_json::Value) -> Option<String> {
    let services = env.get("services")?.as_array()?;
    let url_of = |s: &serde_json::Value| {
        s.get("urls")
            .and_then(|u| u.as_array())
            .and_then(|urls| {
                urls.iter()
                    .filter_map(|u| u.as_str())
                    .find(|u| !is_relay_url(u))
                    .or_else(|| urls.first().and_then(|u| u.as_str()))
            })
            .map(str::to_string)
    };

    // 1. Live web service (e.g. named "web", "frontend", or kind "web")
    if let Some(s) = services.iter().find(|s| {
        is_web_service(s) && s.get("live").and_then(|l| l.as_bool()) == Some(true) && url_of(s).is_some()
    }) {
        return url_of(s);
    }

    // 2. Any other live service that is not relay, backend or database
    if let Some(s) = services.iter().find(|s| {
        !is_relay_service(s) && !is_database_service(s) && s.get("live").and_then(|l| l.as_bool()) == Some(true) && url_of(s).is_some()
    }) {
        return url_of(s);
    }

    // 3. Web service with a URL even if not reported as live
    if let Some(s) = services.iter().find(|s| is_web_service(s) && url_of(s).is_some()) {
        return url_of(s);
    }

    // 4. Any other service with a URL that is not relay, backend or database
    if let Some(s) = services.iter().find(|s| !is_relay_service(s) && !is_database_service(s) && url_of(s).is_some()) {
        return url_of(s);
    }

    // Never return a relay or database service URL for showcase web URL
    None
}

/// Production went offline: the app leaves the showcase (its owners can show it again once it's
/// published).
pub async fn hide_when_offline(pool: &sqlx::PgPool, project_id: Uuid, environment: &str) {
    if environment != "production" {
        return;
    }
    if let Err(e) = sqlx::query("UPDATE projects SET showcase = false, showcased_at = NULL, showcase_url = NULL WHERE id = $1").bind(project_id).execute(pool).await {
        tracing::warn!(error = %e, %project_id, "couldn't take an offline app off the showcase");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_web_address_comes_from_the_live_service() {
        let env = json!({ "services": [
            { "name": "db", "type": "database", "urls": [] },
            { "name": "old", "urls": ["https://old.example"], "live": false },
            { "name": "web", "urls": ["https://todo.apps.example", "https://todo.example.com"], "live": true },
        ] });
        assert_eq!(live_web_url(&env).as_deref(), Some("https://todo.apps.example"));
        assert_eq!(live_web_url(&json!({ "services": [{ "name": "web", "urls": ["https://a.example"] }] })).as_deref(), Some("https://a.example"));
        assert_eq!(live_web_url(&json!({ "services": [{ "name": "db", "urls": [] }] })), None);
        assert_eq!(live_web_url(&json!({})), None);
    }

    #[test]
    fn the_web_address_skips_relay_and_picks_web_domain() {
        let env = json!({ "services": [
            { "name": "db", "type": "database", "urls": [] },
            { "name": "relay", "type": "service", "urls": ["https://todo-relay.apps.example"], "live": true },
            { "name": "web", "urls": ["https://todo.apps.example"], "live": true },
        ] });
        assert_eq!(live_web_url(&env).as_deref(), Some("https://todo.apps.example"));
    }

    #[test]
    fn relay_only_returns_none() {
        let env = json!({ "services": [
            { "name": "db", "type": "database", "urls": [] },
            { "name": "relay", "type": "service", "urls": ["https://todo-relay.apps.example"], "live": true },
        ] });
        assert_eq!(live_web_url(&env), None);
    }

    #[test]
    fn normalizes_categories_and_validates_screenshot_magic_bytes() {
        assert_eq!(normalize_category(Some("commerce")), "Commerce");
        assert_eq!(normalize_category(Some("Food & Beverage")), "Food & Beverage");
        assert_eq!(normalize_category(Some("unknown")), "Other");
        assert_eq!(normalize_category(None), "Other");
        assert!(looks_like_image("image/png", b"\x89PNG\r\n\x1a\nrest"));
        assert!(!looks_like_image("image/png", b"not-a-png"));
    }
}
