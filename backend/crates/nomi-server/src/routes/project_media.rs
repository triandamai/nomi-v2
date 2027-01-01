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

pub const MAX_MEDIA_BYTES: usize = 50 * 1024 * 1024;
pub const MEDIA_PART_SIZE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_MEDIA_PART_BYTES: usize = 10 * 1024 * 1024;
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
    /// The most one file may be (Admin → Configuration → Attachments); larger files are refused.
    pub max_file_bytes: u64,
}

/// The most one project file may be now. Files of any size are sent in parts.
async fn max_file_bytes() -> u64 {
    crate::routes::attachments::current_limits().await.max_project_file_bytes
}

fn too_large(max: u64) -> ApiError {
    (StatusCode::PAYLOAD_TOO_LARGE, format!("files can be at most {} MB", max / 1024 / 1024))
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
pub struct StartPartsRequest {
    pub name: String,
    pub folder: Option<String>,
    pub content_type: Option<String>,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct StartPartsResponse {
    pub upload_id: String,
    pub media_id: Uuid,
    pub part_size: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SentPart {
    pub part_number: i32,
    pub etag: String,
}

#[derive(Debug, Deserialize)]
pub struct FinishPartsRequest {
    pub upload_id: String,
    pub media_id: Uuid,
    pub name: String,
    pub folder: Option<String>,
    pub content_type: Option<String>,
    pub parts: Vec<SentPart>,
}

#[derive(Debug, Deserialize)]
pub struct AbortPartsRequest {
    pub upload_id: String,
    pub media_id: Uuid,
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

    let app_url = crate::public_url::app_url();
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
            public_url: r.7.map(|u| resolve_public_url(u, app_url.as_deref())),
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
        max_file_bytes: max_file_bytes().await,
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
    let max = max_file_bytes().await.min(MAX_MEDIA_BYTES as u64);
    if body.len() as u64 > max {
        return Err(too_large(max));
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
    let effective_ct = effective_content_type(
        headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        &name,
    );
    let category = classify_media_category(&effective_ct, &name).to_string();

    let media_id = Uuid::new_v4();
    let storage_key = nomi_storage::project_media_key(project_id, media_id, &name);
    nomi_storage::blob::attachment_store()
        .put_bytes(&storage_key, body.to_vec(), &effective_ct)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to store project media");
            (StatusCode::BAD_GATEWAY, "couldn't store the uploaded file".to_string())
        })?;

    save_media(&state, project_id, claims.sub, media_id, folder, name, effective_ct, category, storage_key, body.len() as i64).await
}

#[allow(clippy::too_many_arguments)]
async fn save_media(
    state: &AppState,
    project_id: Uuid,
    uploaded_by: Uuid,
    media_id: Uuid,
    folder: String,
    name: String,
    effective_ct: String,
    category: String,
    storage_key: String,
    size_bytes: i64,
) -> Result<(StatusCode, Json<ProjectMediaItem>), ApiError> {
    let encoded_name = percent_encode_segment(&name);
    let public_url = format!("/hooks/sites/{project_id}/media/{media_id}/{encoded_name}");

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
    .bind(uploaded_by)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to save uploaded file metadata"))?;

    let resolved_url = resolve_public_url(public_url, crate::public_url::app_url().as_deref());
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
            public_url: Some(resolved_url),
            created_at,
        }),
    ))
}

fn header_text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers.get(name).and_then(|v| v.to_str().ok()).map(percent_decode).filter(|v| !v.trim().is_empty())
}

fn parts_key(project_id: Uuid, media_id: Uuid, raw_name: &str) -> Result<String, ApiError> {
    Ok(nomi_storage::project_media_key(project_id, media_id, &sanitize_file_name(raw_name)?))
}

/// `POST /api/projects/:id/media/upload/init`: starts a file that is sent in parts.
pub async fn start_media_parts(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<StartPartsRequest>,
) -> Result<Json<StartPartsResponse>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    if req.size_bytes == 0 {
        return Err((StatusCode::BAD_REQUEST, "uploaded file is empty".to_string()));
    }
    let max = max_file_bytes().await;
    if req.size_bytes > max {
        return Err(too_large(max));
    }
    let name = sanitize_file_name(&req.name)?;
    sanitize_folder_path(req.folder.as_deref())?;
    let content_type = effective_content_type(req.content_type.as_deref(), &name);
    let media_id = Uuid::new_v4();
    let storage_key = nomi_storage::project_media_key(project_id, media_id, &name);
    let upload_id = nomi_storage::blob::attachment_store()
        .create_multipart_upload(&storage_key, &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, "failed to start project media upload");
            (StatusCode::BAD_GATEWAY, "couldn't start the upload".to_string())
        })?;
    Ok(Json(StartPartsResponse { upload_id, media_id, part_size: MEDIA_PART_SIZE_BYTES }))
}

/// `POST /api/projects/:id/media/upload/part`: one part of a file started with `init`.
pub async fn send_media_part(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<SentPart>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "upload part is empty".to_string()));
    }
    if body.len() > MAX_MEDIA_PART_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "upload part is too large".to_string()));
    }
    let bad = |what: &str| (StatusCode::BAD_REQUEST, format!("missing or invalid {what}"));
    let upload_id = header_text(&headers, "x-upload-id").ok_or_else(|| bad("upload id"))?;
    let part_number = header_text(&headers, "x-part-number")
        .and_then(|n| n.trim().parse::<i32>().ok())
        .filter(|n| (1..=10_000).contains(n))
        .ok_or_else(|| bad("part number"))?;
    let media_id = header_text(&headers, "x-media-id")
        .and_then(|id| Uuid::parse_str(id.trim()).ok())
        .ok_or_else(|| bad("media id"))?;
    let name = header_text(&headers, "x-file-name").ok_or_else(|| bad("file name"))?;
    let storage_key = parts_key(project_id, media_id, &name)?;
    let part = nomi_storage::blob::attachment_store()
        .upload_multipart_part(&storage_key, &upload_id, part_number, body.to_vec())
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, part_number, "failed to store project media part");
            (StatusCode::BAD_GATEWAY, "couldn't store the upload part".to_string())
        })?;
    Ok(Json(SentPart { part_number: part.part_number, etag: part.etag }))
}

/// `POST /api/projects/:id/media/upload/complete`: joins the parts and adds the file to the project.
pub async fn finish_media_parts(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<FinishPartsRequest>,
) -> Result<(StatusCode, Json<ProjectMediaItem>), ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    if req.upload_id.trim().is_empty() || req.parts.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "missing upload parts".to_string()));
    }
    let name = sanitize_file_name(&req.name)?;
    let folder = sanitize_folder_path(req.folder.as_deref())?;
    let storage_key = nomi_storage::project_media_key(project_id, req.media_id, &name);
    let store = nomi_storage::blob::attachment_store();
    let parts = req
        .parts
        .into_iter()
        .map(|p| nomi_storage::UploadedPart { part_number: p.part_number, etag: p.etag })
        .collect();
    store.complete_new_multipart_upload(&storage_key, &req.upload_id, parts).await.map_err(|e| {
        tracing::error!(error = %e, %project_id, "failed to join project media parts");
        (StatusCode::BAD_GATEWAY, "couldn't finish the upload".to_string())
    })?;
    let size_bytes = store.head_size(&storage_key).await.ok().flatten().unwrap_or(0);
    let max = max_file_bytes().await;
    if size_bytes == 0 || size_bytes > max {
        let _ = store.delete(&storage_key).await;
        return Err(if size_bytes == 0 { (StatusCode::BAD_REQUEST, "uploaded file is empty".to_string()) } else { too_large(max) });
    }
    let effective_ct = effective_content_type(req.content_type.as_deref(), &name);
    let category = classify_media_category(&effective_ct, &name).to_string();
    save_media(&state, project_id, claims.sub, req.media_id, folder, name, effective_ct, category, storage_key, size_bytes as i64).await
}

/// `POST /api/projects/:id/media/upload/abort`: drops the parts of an upload that won't finish.
pub async fn abort_media_parts(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<AbortPartsRequest>,
) -> Result<StatusCode, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let storage_key = parts_key(project_id, req.media_id, &req.name)?;
    let _ = nomi_storage::blob::attachment_store().abort_multipart_upload(&storage_key, &req.upload_id).await;
    Ok(StatusCode::NO_CONTENT)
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

/// `GET|HEAD /api/hooks/sites/:id/media/:media_id/:file`: unauthenticated public serving route.
pub async fn public_media(
    State(state): State<AppState>,
    method: axum::http::Method,
    Path((project_id, media_id, _file)): Path<(Uuid, Uuid, String)>,
    req_headers: HeaderMap,
) -> Result<Response, ApiError> {
    let row: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT name, content_type, storage_key FROM project_media_files \
         WHERE project_id = $1 AND id = $2 AND NOT is_folder",
    )
    .bind(project_id)
    .bind(media_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to look up media file"))?;

    let Some((name, content_type, Some(storage_key))) = row else {
        return Err((StatusCode::NOT_FOUND, "not found".to_string()));
    };
    let store = nomi_storage::blob::attachment_store();
    let total_len = store
        .head_size(&storage_key)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, %media_id, "failed to stat project media");
            (StatusCode::BAD_GATEWAY, "couldn't read media file".to_string())
        })?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;

    let safe_ct = safe_serving_content_type(&content_type, &name);
    let corp_header = axum::http::header::HeaderName::from_static("cross-origin-resource-policy");

    let mut response = if method == axum::http::Method::HEAD {
        let mut res = StatusCode::OK.into_response();
        if let Ok(v) = axum::http::HeaderValue::from_str(&total_len.to_string()) {
            res.headers_mut().insert(header::CONTENT_LENGTH, v);
        }
        res
    } else if let Some(range_val) = req_headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        let Some((start, requested_end)) = crate::routes::admin_storage::parse_byte_range(range_val, total_len) else {
            let mut res = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
            if let Ok(v) = axum::http::HeaderValue::from_str(&format!("bytes */{total_len}")) {
                res.headers_mut().insert(header::CONTENT_RANGE, v);
            }
            res.headers_mut().insert(header::ACCEPT_RANGES, axum::http::HeaderValue::from_static("bytes"));
            res.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, axum::http::HeaderValue::from_static("*"));
            res.headers_mut().insert(corp_header, axum::http::HeaderValue::from_static("cross-origin"));
            return Ok(res);
        };
        let max_end = start
            .saturating_add(crate::routes::admin_storage::MAX_STREAM_RANGE_BYTES - 1)
            .min(total_len - 1);
        let end = requested_end.min(max_end);
        let slice = store
            .get_bytes_range(&storage_key, start, end)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, %project_id, %media_id, start, end, "failed to read media range");
                (StatusCode::BAD_GATEWAY, "couldn't read media file".to_string())
            })?
            .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
        let actual_end = start + slice.len().saturating_sub(1) as u64;
        let mut res = (StatusCode::PARTIAL_CONTENT, slice).into_response();
        if let Ok(v) = axum::http::HeaderValue::from_str(&format!("bytes {start}-{actual_end}/{total_len}")) {
            res.headers_mut().insert(header::CONTENT_RANGE, v);
        }
        res
    } else {
        let bytes = store
            .get_bytes(&storage_key)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, %project_id, %media_id, "failed to read project media");
                (StatusCode::BAD_GATEWAY, "couldn't read media file".to_string())
            })?
            .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
        bytes.into_response()
    };

    let headers = response.headers_mut();
    if let Ok(val) = axum::http::HeaderValue::from_str(&safe_ct) {
        headers.insert(header::CONTENT_TYPE, val);
    }
    headers.insert(header::ACCEPT_RANGES, axum::http::HeaderValue::from_static("bytes"));
    headers.insert(
        header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        axum::http::HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        axum::http::HeaderValue::from_static("*"),
    );
    headers.insert(
        corp_header,
        axum::http::HeaderValue::from_static("cross-origin"),
    );
    Ok(response)
}

pub fn resolve_public_url(path: String, app_url: Option<&str>) -> String {
    let trimmed = path.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    let Some(base) = app_url.map(|u| u.trim().trim_end_matches('/')).filter(|u| !u.is_empty()) else {
        return trimmed.to_string();
    };
    if trimmed.starts_with('/') {
        format!("{base}{trimmed}")
    } else {
        format!("{base}/{trimmed}")
    }
}

pub fn effective_content_type(raw_header: Option<&str>, file_name: &str) -> String {
    let cleaned = raw_header
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !cleaned.is_empty() && cleaned != "application/octet-stream" {
        return cleaned;
    }
    crate::routes::admin_storage::guess_content_type(file_name)
        .split(';')
        .next()
        .unwrap_or("application/octet-stream")
        .trim()
        .to_ascii_lowercase()
}

pub fn safe_serving_content_type(stored_ct: &str, file_name: &str) -> String {
    let ct = stored_ct
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let lower_name = file_name.to_ascii_lowercase();
    if ct == "text/html"
        || ct == "image/svg+xml"
        || lower_name.ends_with(".html")
        || lower_name.ends_with(".htm")
        || lower_name.ends_with(".svg")
    {
        return "application/octet-stream".to_string();
    }
    if ct.is_empty() || ct == "application/octet-stream" {
        let guessed = crate::routes::admin_storage::guess_content_type(file_name)
            .split(';')
            .next()
            .unwrap_or("application/octet-stream")
            .trim()
            .to_ascii_lowercase();
        if guessed == "text/html" || guessed == "image/svg+xml" {
            return "application/octet-stream".to_string();
        }
        return guessed;
    }
    ct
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

    #[test]
    fn resolves_public_url_against_app_url() {
        assert_eq!(
            resolve_public_url("/hooks/sites/p/media/m/a.mp4".into(), Some("https://app.nomi.build/")),
            "https://app.nomi.build/hooks/sites/p/media/m/a.mp4"
        );
        assert_eq!(
            resolve_public_url("/hooks/sites/p/media/m/a.mp4".into(), None),
            "/hooks/sites/p/media/m/a.mp4"
        );
        assert_eq!(
            resolve_public_url("https://cdn.example.com/a.mp4".into(), Some("https://app.nomi.build")),
            "https://cdn.example.com/a.mp4"
        );
    }

    #[test]
    fn guesses_and_sanitizes_media_content_types() {
        assert_eq!(effective_content_type(Some("application/octet-stream"), "banner.mp4"), "video/mp4");
        assert_eq!(effective_content_type(None, "hero.webp"), "image/webp");
        assert_eq!(effective_content_type(Some("image/png; charset=binary"), "hero.png"), "image/png");

        assert_eq!(safe_serving_content_type("text/html", "page.html"), "application/octet-stream");
        assert_eq!(safe_serving_content_type("image/svg+xml", "logo.svg"), "application/octet-stream");
        assert_eq!(safe_serving_content_type("application/octet-stream", "page.html"), "application/octet-stream");
        assert_eq!(safe_serving_content_type("application/octet-stream", "logo.svg"), "application/octet-stream");
        assert_eq!(safe_serving_content_type("application/octet-stream", "banner.mp4"), "video/mp4");
    }
}
