//! Workspace brand kit routes: CRUD scoped to an organization, optional reference URL palette
//! extraction on create, and bounded logo image uploads stored in the attachment blob store.

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use nomi_agent_core::brand_kit::{
    self, BrandKit, BrandKitInput, BrandKitPalette, BrandKitTypography,
};
use nomi_agent_design::reference_browser::{browse_public_reference_with_capture, ReferenceDigest};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::orgs::{require_manager, require_member};

pub const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;

type ApiError = (StatusCode, Json<serde_json::Value>);

fn json_err(status: StatusCode, message: impl Into<String>) -> ApiError {
    (status, Json(serde_json::json!({ "error": message.into() })))
}

fn org_err((status, message): (StatusCode, &'static str)) -> ApiError {
    json_err(status, message)
}

fn db_err(context: &'static str) -> impl Fn(sqlx::Error) -> ApiError {
    move |e| {
        tracing::error!(error = %e, "{context}");
        json_err(StatusCode::INTERNAL_SERVER_ERROR, context)
    }
}

/// Mounts all workspace brand kit endpoints under `/api/orgs/:org_id/brand-kits`.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/orgs/:org_id/brand-kits", get(list).post(create))
        .route("/api/orgs/:org_id/brand-kits/read-site", post(read_site))
        .route(
            "/api/orgs/:org_id/brand-kits/:kit_id",
            put(update).delete(delete_kit),
        )
        .route(
            "/api/orgs/:org_id/brand-kits/:kit_id/logo",
            post(upload_logo).layer(axum::extract::DefaultBodyLimit::max(MAX_LOGO_BYTES + 4096)),
        )
        .route(
            "/api/orgs/:org_id/brand-kits/:kit_id/logo/:file",
            get(get_logo),
        )
}

fn logo_key(org_id: Uuid, kit_id: Uuid, file: &str) -> String {
    format!("brand-kits/{org_id}/{kit_id}/{file}")
}

fn logo_content_type(file: &str) -> Option<&'static str> {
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

fn parse_rgb(hex: &str) -> Option<(f32, f32, f32)> {
    let digits = hex.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&digits[0..2], 16).ok()? as f32 / 255.0;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()? as f32 / 255.0;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()? as f32 / 255.0;
    Some((r, g, b))
}

fn luminance(hex: &str) -> f32 {
    let Some((r, g, b)) = parse_rgb(hex) else {
        return 0.5;
    };
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn saturation(hex: &str) -> f32 {
    let Some((r, g, b)) = parse_rgb(hex) else {
        return 0.0;
    };
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max <= 0.001 {
        0.0
    } else {
        (max - min) / max
    }
}

fn palette_from_digest(digest: &ReferenceDigest) -> Option<BrandKitPalette> {
    let mut hexes: Vec<String> = digest
        .palette_hexes
        .iter()
        .filter_map(|raw| brand_kit::validate_hex(raw).ok())
        .collect();
    hexes.dedup();
    if hexes.is_empty() {
        return None;
    }
    let mut by_lum = hexes.clone();
    by_lum.sort_by(|a, b| luminance(a).total_cmp(&luminance(b)));
    let darkest = by_lum.first().cloned()?;
    let lightest = by_lum.last().cloned()?;
    let is_dark = luminance(&hexes[0]) < 0.35;
    let (bg, ink, surface, border, muted) = if is_dark {
        (
            darkest,
            lightest,
            by_lum.get(1).cloned().unwrap_or_else(|| "#1A1D24".into()),
            "#2A2E38".into(),
            "#A1A1AA".into(),
        )
    } else {
        (
            lightest,
            darkest,
            by_lum.iter().rev().nth(1).cloned().unwrap_or_else(|| "#F4F4F5".into()),
            "#E4E4E7".into(),
            "#52525B".into(),
        )
    };
    let accent = hexes
        .iter()
        .max_by(|a, b| saturation(a).total_cmp(&saturation(b)))
        .cloned()
        .unwrap_or_else(|| "#2563EB".into());
    Some(BrandKitPalette {
        bg,
        surface,
        ink,
        muted,
        accent,
        border,
        dark: None,
    })
}

fn typography_from_digest(digest: &ReferenceDigest) -> Option<BrandKitTypography> {
    let mut fonts: Vec<String> = digest
        .google_fonts
        .iter()
        .chain(digest.font_families.iter())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    fonts.dedup();
    let heading = fonts.first()?.clone();
    let body = fonts.get(1).cloned().unwrap_or_else(|| heading.clone());
    Some(BrandKitTypography {
        heading,
        body,
        mono: None,
    })
}

#[derive(Debug, Serialize)]
pub struct SiteBrand {
    pub name: Option<String>,
    pub palette: Option<BrandKitPalette>,
    pub typography: Option<BrandKitTypography>,
}

fn name_from_title(title: &str) -> String {
    [" | ", " · ", " • ", " — ", " – ", " - ", ": "]
        .iter()
        .fold(title.trim(), |name, mark| name.split(mark).next().unwrap_or(name).trim())
        .chars()
        .take(120)
        .collect()
}

fn site_brand_from_digest(digest: &ReferenceDigest) -> Option<SiteBrand> {
    let palette = palette_from_digest(digest);
    let typography = typography_from_digest(digest);
    if palette.is_none() && typography.is_none() {
        return None;
    }
    let name = digest.title.as_deref().map(name_from_title).filter(|name| !name.is_empty());
    Some(SiteBrand { name, palette, typography })
}

async fn read_reference(url: &str) -> Result<ReferenceDigest, ApiError> {
    browse_public_reference_with_capture(url)
        .await
        .map(|capture| capture.digest)
        .map_err(|msg| json_err(StatusCode::UNPROCESSABLE_ENTITY, msg))
}

#[derive(Deserialize)]
pub struct ReadSiteInput {
    pub url: String,
}

/// `POST /api/orgs/:org_id/brand-kits/read-site`: reads a public website's name, colors and fonts without saving anything.
pub async fn read_site(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(org_id): Path<Uuid>,
    Json(input): Json<ReadSiteInput>,
) -> Result<Json<SiteBrand>, ApiError> {
    require_manager(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    let digest = read_reference(input.url.trim()).await?;
    site_brand_from_digest(&digest)
        .map(Json)
        .ok_or_else(|| json_err(StatusCode::UNPROCESSABLE_ENTITY, "no colors or fonts found on that website"))
}

#[derive(Serialize)]
pub struct BrandKitListResponse {
    pub brand_kits: Vec<BrandKit>,
}

/// `GET /api/orgs/:org_id/brand-kits`: lists brand kits visible to workspace members.
pub async fn list(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(org_id): Path<Uuid>,
) -> Result<Json<BrandKitListResponse>, ApiError> {
    require_member(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    let brand_kits = brand_kit::list_for_org(&state.pool, org_id)
        .await
        .map_err(db_err("couldn't load workspace brand kits"))?;
    Ok(Json(BrandKitListResponse { brand_kits }))
}

/// `POST /api/orgs/:org_id/brand-kits`: creates a brand kit, optionally extracting palette/fonts from `source_url`.
pub async fn create(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(org_id): Path<Uuid>,
    Json(mut input): Json<BrandKitInput>,
) -> Result<(StatusCode, Json<BrandKit>), ApiError> {
    require_manager(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    brand_kit::validate_input(&input, true).map_err(|msg| json_err(StatusCode::BAD_REQUEST, msg))?;
    if let Some(palette) = input.palette.take() {
        input.palette = Some(
            brand_kit::validate_palette_hexes(&palette)
                .map_err(|msg| json_err(StatusCode::BAD_REQUEST, msg))?,
        );
    } else if let Some(url) = input.source_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let digest = read_reference(url).await?;
        if let Some(extracted_palette) = palette_from_digest(&digest) {
            input.palette = Some(extracted_palette);
        }
        if input.typography.is_none() {
            input.typography = typography_from_digest(&digest);
        }
    }
    let kit = brand_kit::create(&state.pool, org_id, claims.sub, &input)
        .await
        .map_err(db_err("couldn't save the brand kit"))?;
    Ok((StatusCode::CREATED, Json(kit)))
}

/// `PUT /api/orgs/:org_id/brand-kits/:kit_id`: updates an existing workspace brand kit.
pub async fn update(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, kit_id)): Path<(Uuid, Uuid)>,
    Json(mut input): Json<BrandKitInput>,
) -> Result<Json<BrandKit>, ApiError> {
    require_manager(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    brand_kit::validate_input(&input, false).map_err(|msg| json_err(StatusCode::BAD_REQUEST, msg))?;
    if let Some(palette) = input.palette.take() {
        input.palette = Some(
            brand_kit::validate_palette_hexes(&palette)
                .map_err(|msg| json_err(StatusCode::BAD_REQUEST, msg))?,
        );
    }
    let kit = brand_kit::update(&state.pool, org_id, kit_id, &input)
        .await
        .map_err(db_err("couldn't update the brand kit"))?
        .ok_or_else(|| json_err(StatusCode::NOT_FOUND, "brand kit not found"))?;
    Ok(Json(kit))
}

/// `DELETE /api/orgs/:org_id/brand-kits/:kit_id`: deletes a brand kit from the workspace.
pub async fn delete_kit(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, kit_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_manager(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    let removed = brand_kit::delete(&state.pool, org_id, kit_id)
        .await
        .map_err(db_err("couldn't delete the brand kit"))?;
    if !removed {
        return Err(json_err(StatusCode::NOT_FOUND, "brand kit not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct LogoUploadResponse {
    pub logo_url: String,
    pub key: String,
    pub kit: BrandKit,
}

/// `POST /api/orgs/:org_id/brand-kits/:kit_id/logo`: uploads a bounded PNG/JPEG/WebP/GIF brand logo.
pub async fn upload_logo(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, kit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<LogoUploadResponse>, ApiError> {
    require_manager(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    if brand_kit::get_by_id(&state.pool, org_id, kit_id)
        .await
        .map_err(db_err("couldn't load the brand kit"))?
        .is_none()
    {
        return Err(json_err(StatusCode::NOT_FOUND, "brand kit not found"));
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
        _ => return Err(json_err(StatusCode::BAD_REQUEST, "logo must be a PNG, JPEG, WebP or GIF")),
    };
    if body.is_empty() {
        return Err(json_err(StatusCode::BAD_REQUEST, "logo image is empty"));
    }
    if body.len() > MAX_LOGO_BYTES {
        return Err(json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("logo can be at most {} MB", MAX_LOGO_BYTES / 1024 / 1024),
        ));
    }
    if !looks_like_image(&content_type, &body) {
        return Err(json_err(
            StatusCode::BAD_REQUEST,
            "that file isn't the image format it claims to be",
        ));
    }
    let file = format!("{}.{extension}", Uuid::new_v4());
    let key = logo_key(org_id, kit_id, &file);
    nomi_storage::blob::attachment_store()
        .put_bytes(&key, body.to_vec(), &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %org_id, %kit_id, "failed to store brand kit logo");
            json_err(StatusCode::BAD_GATEWAY, "couldn't store the logo image")
        })?;
    let logo_url = format!("/api/orgs/{org_id}/brand-kits/{kit_id}/logo/{file}");
    let kit = brand_kit::set_logo_url(&state.pool, org_id, kit_id, &logo_url)
        .await
        .map_err(db_err("couldn't save the logo URL"))?
        .ok_or_else(|| json_err(StatusCode::NOT_FOUND, "brand kit not found"))?;
    Ok(Json(LogoUploadResponse { logo_url, key, kit }))
}

/// `GET /api/orgs/:org_id/brand-kits/:kit_id/logo/:file`: serves an uploaded workspace brand kit logo.
pub async fn get_logo(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, kit_id, file)): Path<(Uuid, Uuid, String)>,
) -> Result<Response, ApiError> {
    require_member(&state.pool, claims.sub, org_id).await.map_err(org_err)?;
    let content_type =
        logo_content_type(&file).ok_or_else(|| json_err(StatusCode::NOT_FOUND, "logo not found"))?;
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&logo_key(org_id, kit_id, &file))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %org_id, %kit_id, "failed to read brand kit logo");
            json_err(StatusCode::BAD_GATEWAY, "couldn't read the logo image")
        })?
        .ok_or_else(|| json_err(StatusCode::NOT_FOUND, "logo not found"))?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "private, max-age=86400"),
        ],
        bytes,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_digest(palette_hexes: Vec<&str>, google_fonts: Vec<&str>) -> ReferenceDigest {
        ReferenceDigest {
            url: "https://example.com".into(),
            title: None,
            description: None,
            google_fonts: google_fonts.into_iter().map(String::from).collect(),
            font_families: Vec::new(),
            palette_hexes: palette_hexes.into_iter().map(String::from).collect(),
            css_variables: Vec::new(),
            landmarks: Vec::new(),
            headings: Vec::new(),
            interactive_widgets: Vec::new(),
            motion_cues: Vec::new(),
        }
    }

    #[test]
    fn extracts_valid_palette_and_fonts_from_reference_digest() {
        let digest = empty_digest(
            vec!["#fafafa", "#111827", "#2563eb", "#e5e7eb"],
            vec!["Space Grotesk", "Inter"],
        );
        let palette = palette_from_digest(&digest).unwrap();
        assert!(brand_kit::validate_palette_hexes(&palette).is_ok());
        assert_eq!(palette.bg, "#FAFAFA");
        assert_eq!(palette.ink, "#111827");
        assert_eq!(palette.accent, "#2563EB");

        let typo = typography_from_digest(&digest).unwrap();
        assert_eq!(typo.heading, "Space Grotesk");
        assert_eq!(typo.body, "Inter");
    }

    #[test]
    fn reads_a_brand_name_colors_and_fonts_from_a_website() {
        let mut digest = empty_digest(vec!["#fffaf3", "#2a1a10", "#c2410c"], vec!["Fraunces"]);
        digest.title = Some("Kedai Senja | Kopi dan roti di Bandung".into());
        let found = site_brand_from_digest(&digest).unwrap();
        assert_eq!(found.name.as_deref(), Some("Kedai Senja"));
        assert_eq!(found.palette.unwrap().accent, "#C2410C");
        assert_eq!(found.typography.unwrap().heading, "Fraunces");

        digest.title = Some("Kedai Senja • Kopi dan roti".into());
        assert_eq!(site_brand_from_digest(&digest).unwrap().name.as_deref(), Some("Kedai Senja"));
        digest.title = Some("Roti-roti".into());
        assert_eq!(site_brand_from_digest(&digest).unwrap().name.as_deref(), Some("Roti-roti"));
        assert!(site_brand_from_digest(&empty_digest(vec![], vec![])).is_none());
    }

    #[test]
    fn ignores_invalid_logo_magic_and_filenames() {
        assert!(looks_like_image("image/png", b"\x89PNG\r\n\x1a\nrest"));
        assert!(!looks_like_image("image/png", b"not a png"));
        assert!(logo_content_type(&format!("{}.png", Uuid::new_v4())).is_some());
        assert!(logo_content_type("../secret.png").is_none());
        assert!(logo_content_type(&format!("{}.svg", Uuid::new_v4())).is_none());
    }
}
