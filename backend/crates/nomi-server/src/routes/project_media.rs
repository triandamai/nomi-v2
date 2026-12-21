//! Project Files & Media: upload, organize into folders, browse, preview, and delete project
//! media assets backed by Nomi's attachment blob store.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};

pub const MAX_MEDIA_BYTES: usize = 10 * 1024 * 1024;
const MAX_NAME_CHARS: usize = 160;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectMediaItem {
    pub id: Uuid,
    pub folder: String,
    pub name: String,
    pub is_folder: bool,
    pub content_type: String,
    pub category: String,
    pub size_bytes: i64,
    pub public_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectMediaListResponse {
    pub folder: String,
    pub items: Vec<ProjectMediaItem>,
    pub total_bytes: i64,
    pub count: usize,
}

#[derive(Debug, Default, Deserialize)]
pub struct ListMediaQuery {
    pub folder: Option<String>,
    pub category: Option<String>,
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateFolderRequest {
    pub folder: Option<String>,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct BulkDeleteMediaRequest {
    pub ids: Vec<Uuid>,
}

pub fn sanitize_folder_path(raw: Option<&str>) -> Result<String, ApiError> {
    let Some(raw) = raw else {
        return Ok(String::new());
    };
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let mut parts = Vec::new();
    for seg in trimmed.split('/') {
        let s = seg.trim();
        if s.is_empty() || s == "." || s == ".." || s.contains('\\') || s.len() > 80 {
            return Err((StatusCode::BAD_REQUEST, "invalid folder path".to_string()));
        }
        parts.push(s);
    }
    Ok(parts.join("/"))
}

pub fn sanitize_file_name(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err((StatusCode::BAD_REQUEST, "invalid file name".to_string()));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("file name can be at most {MAX_NAME_CHARS} characters"),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn classify_media_category(content_type: &str, file_name: &str) -> &'static str {
    let ct = content_type.to_ascii_lowercase();
    let lower_name = file_name.to_ascii_lowercase();
    if ct.starts_with("image/")
        || lower_name.ends_with(".png")
        || lower_name.ends_with(".jpg")
        || lower_name.ends_with(".jpeg")
        || lower_name.ends_with(".webp")
        || lower_name.ends_with(".gif")
        || lower_name.ends_with(".svg")
    {
        return "image";
    }
    if ct.starts_with("video/")
        || ct.starts_with("audio/")
        || lower_name.ends_with(".mp4")
        || lower_name.ends_with(".webm")
        || lower_name.ends_with(".mp3")
        || lower_name.ends_with(".wav")
    {
        return "media";
    }
    if ct == "application/pdf"
        || ct.starts_with("text/")
        || ct.contains("document")
        || ct.contains("spreadsheet")
        || ct.contains("json")
        || lower_name.ends_with(".pdf")
        || lower_name.ends_with(".csv")
        || lower_name.ends_with(".md")
        || lower_name.ends_with(".txt")
        || lower_name.ends_with(".docx")
    {
        return "document";
    }
    "other"
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn media_storage_key(project_id: Uuid, media_id: Uuid, name: &str) -> String {
    format!("project-media/{project_id}/{media_id}/{name}")
}

/// `GET /api/projects/:id/media`
pub async fn list_media(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ListMediaQuery>,
) -> Result<Json<ProjectMediaListResponse>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let folder = sanitize_folder_path(query.folder.as_deref())?;
    let category_filter = query
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_ascii_lowercase);
    let q_filter = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);

    let rows: Vec<(
        Uuid,
        String,
        String,
        bool,
        String,
        String,
        i64,
        Option<String>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT id, folder, name, is_folder, content_type, category, size_bytes, public_url, created_at \
         FROM project_media_files \
         WHERE project_id = $1 AND folder = $2 \
         ORDER BY is_folder DESC, created_at DESC",
    )
    .bind(project_id)
    .bind(&folder)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load project media"))?;

    let mut items: Vec<ProjectMediaItem> = rows
        .into_iter()
        .map(|r| ProjectMediaItem {
            id: r.0,
            folder: r.1,
            name: r.2,
            is_folder: r.3,
            content_type: r.4,
            category: r.5,
            size_bytes: r.6,
            public_url: r.7,
            created_at: r.8,
        })
        .collect();

    if let Some(cat) = category_filter {
        items.retain(|item| item.is_folder || item.category == cat);
    }
    if let Some(needle) = q_filter {
        items.retain(|item| item.name.to_ascii_lowercase().contains(&needle));
    }

    let total_bytes: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(size_bytes), 0)::bigint FROM project_media_files WHERE project_id = $1 AND NOT is_folder",
    )
    .bind(project_id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to calculate media storage usage"))?;

    let count = items.len();
    Ok(Json(ProjectMediaListResponse {
        folder,
        items,
        total_bytes,
        count,
    }))
}

/// `POST /api/projects/:id/media/folders`
pub async fn create_folder(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateFolderRequest>,
) -> Result<(StatusCode, Json<ProjectMediaItem>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let folder = sanitize_folder_path(req.folder.as_deref())?;
    let name = sanitize_file_name(&req.name)?;

    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM project_media_files WHERE project_id = $1 AND folder = $2 AND lower(name) = lower($3)",
    )
    .bind(project_id)
    .bind(&folder)
    .bind(&name)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to check existing folder"))?;
    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "a folder or file with that name already exists".to_string()));
    }

    let row: (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO project_media_files (project_id, folder, name, is_folder, content_type, category, size_bytes, uploaded_by) \
         VALUES ($1, $2, $3, true, 'inode/directory', 'folder', 0, $4) \
         RETURNING id, created_at",
    )
    .bind(project_id)
    .bind(&folder)
    .bind(&name)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to create folder"))?;

    Ok((
        StatusCode::CREATED,
        Json(ProjectMediaItem {
            id: row.0,
            folder,
            name,
            is_folder: true,
            content_type: "inode/directory".to_string(),
            category: "folder".to_string(),
            size_bytes: 0,
            public_url: None,
            created_at: row.1,
        }),
    ))
}

/// `POST /api/projects/:id/media/upload`
pub async fn upload_media(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<ProjectMediaItem>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "uploaded file is empty".to_string()));
    }
    if body.len() > MAX_MEDIA_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("files can be at most {} MB", MAX_MEDIA_BYTES / 1024 / 1024),
        ));
    }

    let raw_name = headers
        .get("x-file-name")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .unwrap_or_else(|| format!("upload-{}.bin", Uuid::new_v4()));
    let name = sanitize_file_name(&raw_name)?;
    let folder = sanitize_folder_path(
        headers
            .get("x-folder-path")
            .and_then(|v| v.to_str().ok()),
    )?;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .split(';')
        .next()
        .unwrap_or("application/octet-stream")
        .trim()
        .to_ascii_lowercase();
    let effective_ct = if content_type.is_empty() {
        "application/octet-stream".to_string()
    } else {
        content_type
    };
    let category = classify_media_category(&effective_ct, &name).to_string();

    let media_id = Uuid::new_v4();
    let storage_key = media_storage_key(project_id, media_id, &name);
    nomi_storage::blob::attachment_store()
        .put_bytes(&storage_key, body.to_vec(), &effective_ct)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to store project media");
            (StatusCode::BAD_GATEWAY, "couldn't store the uploaded file".to_string())
        })?;

    let encoded_name = percent_encode_segment(&name);
    let public_url = format!("/hooks/sites/{project_id}/media/{media_id}/{encoded_name}");
    let size_bytes = body.len() as i64;

    let created_at: DateTime<Utc> = sqlx::query_scalar(
        "INSERT INTO project_media_files ( \
            id, project_id, folder, name, is_folder, content_type, category, size_bytes, \
            storage_key, public_url, uploaded_by \
         ) VALUES ($1, $2, $3, $4, false, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (project_id, folder, name) DO UPDATE SET \
            id = EXCLUDED.id, \
            content_type = EXCLUDED.content_type, \
            category = EXCLUDED.category, \
            size_bytes = EXCLUDED.size_bytes, \
            storage_key = EXCLUDED.storage_key, \
            public_url = EXCLUDED.public_url, \
            created_at = now() \
         RETURNING created_at",
    )
    .bind(media_id)
    .bind(project_id)
    .bind(&folder)
    .bind(&name)
    .bind(&effective_ct)
    .bind(&category)
    .bind(size_bytes)
    .bind(&storage_key)
    .bind(&public_url)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to save uploaded file metadata"))?;

    Ok((
        StatusCode::CREATED,
        Json(ProjectMediaItem {
            id: media_id,
            folder,
            name,
            is_folder: false,
            content_type: effective_ct,
            category,
            size_bytes,
            public_url: Some(public_url),
            created_at,
        }),
    ))
}

async fn delete_one_media(state: &AppState, project_id: Uuid, media_id: Uuid) -> Result<(), ApiError> {
    let row: Option<(String, String, bool, Option<String>)> = sqlx::query_as(
        "DELETE FROM project_media_files WHERE project_id = $1 AND id = $2 \
         RETURNING folder, name, is_folder, storage_key",
    )
    .bind(project_id)
    .bind(media_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to delete media item"))?;

    let Some((folder, name, is_folder, storage_key)) = row else {
        return Ok(());
    };
    if let Some(key) = storage_key {
        let _ = nomi_storage::blob::attachment_store().delete(&key).await;
    }
    if is_folder {
        let nested_prefix = if folder.is_empty() {
            name
        } else {
            format!("{folder}/{name}")
        };
        let nested_like = format!("{nested_prefix}/%");
        let keys: Vec<Option<String>> = sqlx::query_scalar(
            "DELETE FROM project_media_files \
             WHERE project_id = $1 AND (folder = $2 OR folder LIKE $3) \
             RETURNING storage_key",
        )
        .bind(project_id)
        .bind(&nested_prefix)
        .bind(&nested_like)
        .fetch_all(&state.pool)
        .await
        .map_err(internal("failed to clean up folder contents"))?;
        for key in keys.into_iter().flatten() {
            let _ = nomi_storage::blob::attachment_store().delete(&key).await;
        }
    }
    Ok(())
}

/// `DELETE /api/projects/:id/media/:media_id`
pub async fn delete_media(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((project_id, media_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    delete_one_media(&state, project_id, media_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/projects/:id/media/bulk-delete`
pub async fn bulk_delete_media(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<BulkDeleteMediaRequest>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    for id in req.ids.into_iter().take(100) {
        delete_one_media(&state, project_id, id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/hooks/sites/:id/media/:media_id/:file`: unauthenticated public serving route.
pub async fn public_media(
    State(state): State<AppState>,
    Path((project_id, media_id, _file)): Path<(Uuid, Uuid, String)>,
) -> Result<Response, ApiError> {
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT content_type, storage_key FROM project_media_files \
         WHERE project_id = $1 AND id = $2 AND NOT is_folder",
    )
    .bind(project_id)
    .bind(media_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to look up media file"))?;

    let Some((content_type, Some(storage_key))) = row else {
        return Err((StatusCode::NOT_FOUND, "not found".to_string()));
    };
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&storage_key)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, %media_id, "failed to read project media");
            (StatusCode::BAD_GATEWAY, "couldn't read media file".to_string())
        })?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;

    let safe_ct = if content_type.eq_ignore_ascii_case("text/html")
        || content_type.eq_ignore_ascii_case("image/svg+xml")
    {
        "application/octet-stream".to_string()
    } else {
        content_type
    };
    Ok((
        [
            (header::CONTENT_TYPE, safe_ct),
            (
                header::CACHE_CONTROL,
                "public, max-age=31536000, immutable".to_string(),
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        bytes,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_folders_and_rejects_traversal() {
        assert_eq!(sanitize_folder_path(None).unwrap(), "");
        assert_eq!(sanitize_folder_path(Some(" /menu/photos/ ")).unwrap(), "menu/photos");
        assert!(sanitize_folder_path(Some("../secrets")).is_err());
        assert!(sanitize_folder_path(Some("a\\b")).is_err());
    }

    #[test]
    fn sanitizes_file_names() {
        assert_eq!(sanitize_file_name("hero-banner.webp").unwrap(), "hero-banner.webp");
        assert!(sanitize_file_name("").is_err());
        assert!(sanitize_file_name("..").is_err());
        assert!(sanitize_file_name("dir/file.png").is_err());
    }

    #[test]
    fn classifies_media_categories() {
        assert_eq!(classify_media_category("image/webp", "hero.webp"), "image");
        assert_eq!(classify_media_category("application/pdf", "menu.pdf"), "document");
        assert_eq!(classify_media_category("video/mp4", "promo.mp4"), "media");
        assert_eq!(classify_media_category("application/octet-stream", "archive.zip"), "other");
    }
}
