use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use nomi_auth::extractor::AuthClaims;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::require_admin;

const MAX_KEYS_PER_PREFIX: usize = 500;
const MAX_TOTAL_ITEMS: usize = 2000;

type Refused = (StatusCode, &'static str);

#[derive(Deserialize)]
pub struct StorageListQuery {
    pub category: Option<String>,
    pub project_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct StorageCategoryCounts {
    pub project: usize,
    pub asset: usize,
    pub design_artifact: usize,
}

#[derive(Serialize)]
pub struct StorageFileItem {
    pub category: String,
    pub name: String,
    pub path: String,
    pub storage_key: String,
    pub source: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct UserStorageResponse {
    pub backend: String,
    pub bucket: Option<String>,
    pub total_files: usize,
    pub total_bytes: u64,
    pub counts: StorageCategoryCounts,
    pub items: Vec<StorageFileItem>,
}

#[derive(Deserialize)]
pub struct StorageFileQuery {
    pub source: String,
    pub key: String,
    pub download: Option<bool>,
}

fn require_storage_view(claims: &nomi_auth::claims::Claims) -> Result<(), Refused> {
    require_admin(claims, "user", "view")
        .or_else(|_| require_admin(claims, "people", "view"))
        .or_else(|_| require_admin(claims, "projects", "view"))
}

fn require_storage_manage(claims: &nomi_auth::claims::Claims) -> Result<(), Refused> {
    require_admin(claims, "user", "manage")
        .or_else(|_| require_admin(claims, "people", "manage"))
        .or_else(|_| require_admin(claims, "projects", "manage"))
}

fn format_epoch(secs: Option<i64>) -> Option<String> {
    secs.and_then(|s| DateTime::<Utc>::from_timestamp(s, 0)).map(|dt| dt.to_rfc3339())
}

fn filename_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

pub fn guess_content_type(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" | "cjs" => "text/javascript; charset=utf-8",
        "ts" | "tsx" | "mts" => "text/typescript; charset=utf-8",
        "jsx" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "md" | "markdown" => "text/markdown; charset=utf-8",
        "txt" | "log" | "env" | "toml" | "yaml" | "yml" | "ini" | "sql" | "sh" | "rs" | "py" | "svelte" | "vue" => "text/plain; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "webm" => "video/webm",
        "mp4" | "m4v" => "video/mp4",
        "m4s" => "video/iso.segment",
        "m3u8" => "application/vnd.apple.mpegurl",
        "vtt" => "text/vtt; charset=utf-8",
        "mov" => "video/quicktime",
        "csv" => "text/csv; charset=utf-8",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => "application/octet-stream",
    }
}

pub fn is_safe_key(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with('/')
        && !key.contains('\0')
        && !key.contains('\\')
        && !key.split('/').any(|seg| seg == "..")
}

fn sanitize_download_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\r' | '\n' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    if cleaned.is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}

pub async fn list_user_storage(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Query(query): Query<StorageListQuery>,
) -> Result<Json<UserStorageResponse>, Refused> {
    require_storage_view(&claims)?;

    let user_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %user_id, "admin storage: failed to check user");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load user")
        })?;
    if !user_exists {
        return Err((StatusCode::NOT_FOUND, "user not found"));
    }

    let blob_store = nomi_storage::blob::attachment_store();
    let is_s3 = state.project_storage.is_s3() || blob_store.is_s3();
    let backend = if is_s3 { "s3" } else { "disk" }.to_string();
    let bucket = state
        .project_storage
        .bucket_name()
        .or_else(|| blob_store.bucket_name().map(str::to_string));

    let mut all_items: Vec<StorageFileItem> = Vec::new();

    let projects: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, name FROM projects WHERE user_id = $1 ORDER BY updated_at DESC",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, %user_id, "admin storage: failed to load user projects");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load user projects")
    })?;

    let project_file_types: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT pf.project_id, pf.path, pf.content_type \
         FROM project_files pf \
         JOIN projects p ON p.id = pf.project_id \
         WHERE p.user_id = $1",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let mut project_ct_map: HashMap<String, String> = HashMap::new();
    for (pid, path, ct) in project_file_types {
        project_ct_map.insert(format!("{pid}/{path}"), ct);
    }

    for (project_id, project_name) in &projects {
        if all_items.len() >= MAX_TOTAL_ITEMS {
            break;
        }
        let prefix = format!("{project_id}/");
        if let Ok(objs) = state.project_storage.list_prefix(&prefix, MAX_KEYS_PER_PREFIX).await {
            for obj in objs {
                let rel_path = obj.key.strip_prefix(&prefix).unwrap_or(&obj.key).to_string();
                let content_type = project_ct_map
                    .get(&obj.key)
                    .cloned()
                    .unwrap_or_else(|| guess_content_type(&rel_path).to_string());
                all_items.push(StorageFileItem {
                    category: "project".to_string(),
                    name: filename_of(&rel_path),
                    path: rel_path,
                    storage_key: obj.key,
                    source: "project_store".to_string(),
                    content_type,
                    size_bytes: obj.size_bytes,
                    project_id: Some(*project_id),
                    project_name: Some(project_name.clone()),
                    updated_at: format_epoch(obj.last_modified_secs),
                });
            }
        }
        let pub_prefix = format!("publishes/{project_id}/");
        if let Ok(objs) = state.project_storage.list_prefix(&pub_prefix, 100).await {
            for obj in objs {
                let rel_path = obj.key.strip_prefix(&pub_prefix).unwrap_or(&obj.key).to_string();
                all_items.push(StorageFileItem {
                    category: "project".to_string(),
                    name: filename_of(&rel_path),
                    path: format!("publishes/{rel_path}"),
                    storage_key: obj.key,
                    source: "project_store".to_string(),
                    content_type: guess_content_type(&rel_path).to_string(),
                    size_bytes: obj.size_bytes,
                    project_id: Some(*project_id),
                    project_name: Some(project_name.clone()),
                    updated_at: format_epoch(obj.last_modified_secs),
                });
            }
        }
    }

    let attachment_rows: Vec<(String, String, String, i64, DateTime<Utc>)> = sqlx::query_as(
        "SELECT storage_key, name, mime, size_bytes, created_at FROM attachments WHERE user_id = $1 ORDER BY created_at DESC LIMIT 500",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let mut attachment_meta: HashMap<String, (String, String, DateTime<Utc>)> = HashMap::new();
    for (key, name, mime, _, created_at) in attachment_rows {
        attachment_meta.insert(key, (name, mime, created_at));
    }

    for prefix in [
        format!("attachments/{user_id}/"),
        format!("avatars/{user_id}/"),
        format!("voice/{user_id}/"),
    ] {
        if all_items.len() >= MAX_TOTAL_ITEMS {
            break;
        }
        if let Ok(objs) = blob_store.list_prefix(&prefix, MAX_KEYS_PER_PREFIX).await {
            for obj in objs {
                let (name, content_type, updated_at) = match attachment_meta.get(&obj.key) {
                    Some((n, m, dt)) => (
                        n.clone(),
                        m.clone(),
                        format_epoch(obj.last_modified_secs).or_else(|| Some(dt.to_rfc3339())),
                    ),
                    None => (
                        filename_of(&obj.key),
                        guess_content_type(&obj.key).to_string(),
                        format_epoch(obj.last_modified_secs),
                    ),
                };
                all_items.push(StorageFileItem {
                    category: "asset".to_string(),
                    name,
                    path: obj.key.clone(),
                    storage_key: obj.key,
                    source: "blob_store".to_string(),
                    content_type,
                    size_bytes: obj.size_bytes,
                    project_id: None,
                    project_name: None,
                    updated_at,
                });
            }
        }
    }

    let design_sessions: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT session_id FROM design_artifacts WHERE user_id = $1 ORDER BY session_id LIMIT 100",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    for session_id in design_sessions {
        if all_items.len() >= MAX_TOTAL_ITEMS {
            break;
        }
        let prefix = format!("design-images/{session_id}/");
        if let Ok(objs) = blob_store.list_prefix(&prefix, 200).await {
            for obj in objs {
                let content_type = guess_content_type(&obj.key).to_string();
                all_items.push(StorageFileItem {
                    category: "design_artifact".to_string(),
                    name: filename_of(&obj.key),
                    path: obj.key.clone(),
                    storage_key: obj.key,
                    source: "blob_store".to_string(),
                    content_type,
                    size_bytes: obj.size_bytes,
                    project_id: None,
                    project_name: None,
                    updated_at: format_epoch(obj.last_modified_secs),
                });
            }
        }
    }

    let artifact_files: Vec<(Uuid, i32, String, String, i64, DateTime<Utc>)> = sqlx::query_as(
        "SELECT da.id, da.version, daf.path, daf.content_type, octet_length(daf.content)::bigint, da.created_at \
         FROM design_artifact_files daf \
         JOIN design_artifacts da ON da.id = daf.artifact_id \
         WHERE da.user_id = $1 \
         ORDER BY da.created_at DESC, daf.path ASC \
         LIMIT 500",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    for (artifact_id, version, file_path, content_type, size_bytes, created_at) in artifact_files {
        if all_items.len() >= MAX_TOTAL_ITEMS {
            break;
        }
        all_items.push(StorageFileItem {
            category: "design_artifact".to_string(),
            name: filename_of(&file_path),
            path: format!("v{version}/{file_path}"),
            storage_key: format!("design-artifact/{artifact_id}/{file_path}"),
            source: "design_artifact_db".to_string(),
            content_type,
            size_bytes: size_bytes.max(0) as u64,
            project_id: None,
            project_name: None,
            updated_at: Some(created_at.to_rfc3339()),
        });
    }

    let mut counts = StorageCategoryCounts {
        project: 0,
        asset: 0,
        design_artifact: 0,
    };
    let mut total_bytes: u64 = 0;
    for item in &all_items {
        total_bytes = total_bytes.saturating_add(item.size_bytes);
        match item.category.as_str() {
            "project" => counts.project += 1,
            "asset" => counts.asset += 1,
            "design_artifact" => counts.design_artifact += 1,
            _ => {}
        }
    }
    let total_files = all_items.len();

    let category_filter = query
        .category
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && *c != "all");

    let items: Vec<StorageFileItem> = all_items
        .into_iter()
        .filter(|item| {
            if let Some(cat) = category_filter {
                if item.category != cat {
                    return false;
                }
            }
            if let Some(pid) = query.project_id {
                if item.project_id != Some(pid) {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(Json(UserStorageResponse {
        backend,
        bucket,
        total_files,
        total_bytes,
        counts,
        items,
    }))
}

async fn verify_project_key_ownership(pool: &sqlx::PgPool, user_id: Uuid, key: &str) -> Result<Option<(Uuid, String)>, Refused> {
    let rest = key.strip_prefix("publishes/").unwrap_or(key);
    let Some((pid_str, rel_path)) = rest.split_once('/') else {
        return Ok(None);
    };
    let Ok(project_id) = Uuid::parse_str(pid_str) else {
        return Ok(None);
    };
    let owns: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM projects WHERE id = $1 AND user_id = $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, %project_id, %user_id, "admin storage: failed to verify project ownership");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to verify ownership")
        })?;
    if owns {
        Ok(Some((project_id, rel_path.to_string())))
    } else {
        Ok(None)
    }
}

async fn verify_blob_key_ownership(pool: &sqlx::PgPool, user_id: Uuid, key: &str) -> Result<Option<(String, Option<String>)>, Refused> {
    let user_prefixes = [
        format!("attachments/{user_id}/"),
        format!("avatars/{user_id}/"),
        format!("voice/{user_id}/"),
    ];
    if user_prefixes.iter().any(|p| key.starts_with(p)) {
        let row: Option<(String, String)> = sqlx::query_as("SELECT name, mime FROM attachments WHERE user_id = $1 AND storage_key = $2")
            .bind(user_id)
            .bind(key)
            .fetch_optional(pool)
            .await
            .unwrap_or(None);
        return Ok(Some(match row {
            Some((name, mime)) => (name, Some(mime)),
            None => (filename_of(key), None),
        }));
    }

    if let Some(rest) = key.strip_prefix("design-images/") {
        if let Some((sid_str, file)) = rest.split_once('/') {
            if let Ok(session_id) = Uuid::parse_str(sid_str) {
                let owns: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM sessions WHERE id = $1 AND user_id = $2) \
                     OR EXISTS(SELECT 1 FROM design_artifacts WHERE session_id = $1 AND user_id = $2)",
                )
                .bind(session_id)
                .bind(user_id)
                .fetch_one(pool)
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, %session_id, %user_id, "admin storage: failed to verify session ownership");
                    (StatusCode::INTERNAL_SERVER_ERROR, "failed to verify ownership")
                })?;
                if owns {
                    return Ok(Some((filename_of(file), None)));
                }
            }
        }
    }

    let row: Option<(String, String)> = sqlx::query_as("SELECT name, mime FROM attachments WHERE user_id = $1 AND storage_key = $2")
        .bind(user_id)
        .bind(key)
        .fetch_optional(pool)
        .await
        .unwrap_or(None);
    Ok(row.map(|(name, mime)| (name, Some(mime))))
}

pub async fn get_user_storage_file(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Query(query): Query<StorageFileQuery>,
) -> Result<Response, Refused> {
    require_storage_view(&claims)?;
    if !is_safe_key(&query.key) {
        return Err((StatusCode::BAD_REQUEST, "invalid storage key"));
    }

    let (bytes, content_type, download_name) = match query.source.as_str() {
        "project_store" => {
            let Some((project_id, rel_path)) = verify_project_key_ownership(&state.pool, user_id, &query.key).await? else {
                return Err((StatusCode::NOT_FOUND, "file not found"));
            };
            let bytes = state
                .project_storage
                .get_bytes(&query.key)
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, key = %query.key, "admin storage: failed to read project object");
                    (StatusCode::INTERNAL_SERVER_ERROR, "failed to read file")
                })?
                .ok_or((StatusCode::NOT_FOUND, "file not found"))?;
            let ct: Option<String> = sqlx::query_scalar("SELECT content_type FROM project_files WHERE project_id = $1 AND path = $2")
                .bind(project_id)
                .bind(&rel_path)
                .fetch_optional(&state.pool)
                .await
                .unwrap_or(None);
            let content_type = ct.unwrap_or_else(|| guess_content_type(&rel_path).to_string());
            (bytes, content_type, filename_of(&rel_path))
        }
        "blob_store" => {
            let Some((name, mime)) = verify_blob_key_ownership(&state.pool, user_id, &query.key).await? else {
                return Err((StatusCode::NOT_FOUND, "file not found"));
            };
            let bytes = nomi_storage::blob::attachment_store()
                .get_bytes(&query.key)
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, key = %query.key, "admin storage: failed to read blob object");
                    (StatusCode::INTERNAL_SERVER_ERROR, "failed to read file")
                })?
                .ok_or((StatusCode::NOT_FOUND, "file not found"))?;
            let content_type = mime.unwrap_or_else(|| guess_content_type(&name).to_string());
            (bytes, content_type, name)
        }
        "design_artifact_db" => {
            let Some(rest) = query.key.strip_prefix("design-artifact/") else {
                return Err((StatusCode::BAD_REQUEST, "invalid design artifact key"));
            };
            let Some((aid_str, file_path)) = rest.split_once('/') else {
                return Err((StatusCode::BAD_REQUEST, "invalid design artifact key"));
            };
            let Ok(artifact_id) = Uuid::parse_str(aid_str) else {
                return Err((StatusCode::BAD_REQUEST, "invalid artifact id"));
            };
            let row: Option<(String, String)> = sqlx::query_as(
                "SELECT daf.content, daf.content_type \
                 FROM design_artifact_files daf \
                 JOIN design_artifacts da ON da.id = daf.artifact_id \
                 WHERE daf.artifact_id = $1 AND daf.path = $2 AND da.user_id = $3",
            )
            .bind(artifact_id)
            .bind(file_path)
            .bind(user_id)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, %artifact_id, "admin storage: failed to read design artifact");
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to read file")
            })?;
            let (content, content_type) = row.ok_or((StatusCode::NOT_FOUND, "file not found"))?;
            (content.into_bytes(), content_type, filename_of(file_path))
        }
        _ => return Err((StatusCode::BAD_REQUEST, "unknown storage source")),
    };

    let safe_name = sanitize_download_name(&download_name);
    let disposition = if query.download.unwrap_or(false) {
        format!("attachment; filename=\"{safe_name}\"")
    } else {
        format!("inline; filename=\"{safe_name}\"")
    };

    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    if let Ok(val) = HeaderValue::from_str(&content_type) {
        headers.insert(header::CONTENT_TYPE, val);
    }
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if let Ok(val) = HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, val);
    }
    Ok(response)
}

pub async fn delete_user_storage_file(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(user_id): Path<Uuid>,
    Query(query): Query<StorageFileQuery>,
) -> Result<StatusCode, Refused> {
    require_storage_manage(&claims)?;
    if !is_safe_key(&query.key) {
        return Err((StatusCode::BAD_REQUEST, "invalid storage key"));
    }

    match query.source.as_str() {
        "project_store" => {
            let Some((project_id, rel_path)) = verify_project_key_ownership(&state.pool, user_id, &query.key).await? else {
                return Err((StatusCode::NOT_FOUND, "file not found"));
            };
            state.project_storage.delete_object(&query.key).await.map_err(|e| {
                tracing::error!(error = %e, key = %query.key, "admin storage: failed to delete project object");
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete file")
            })?;
            if !query.key.starts_with("publishes/") {
                let _ = sqlx::query("DELETE FROM project_files WHERE project_id = $1 AND path = $2")
                    .bind(project_id)
                    .bind(&rel_path)
                    .execute(&state.pool)
                    .await;
            }
            Ok(StatusCode::NO_CONTENT)
        }
        "blob_store" => {
            if verify_blob_key_ownership(&state.pool, user_id, &query.key).await?.is_none() {
                return Err((StatusCode::NOT_FOUND, "file not found"));
            }
            nomi_storage::blob::attachment_store().delete(&query.key).await.map_err(|e| {
                tracing::error!(error = %e, key = %query.key, "admin storage: failed to delete blob object");
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete file")
            })?;
            Ok(StatusCode::NO_CONTENT)
        }
        _ => Err((StatusCode::BAD_REQUEST, "cannot delete this storage source")),
    }
}

pub const PUBLIC_ASSETS_PREFIX: &str = "public/";
pub const DEFAULT_PUBLIC_ASSETS_ORIGIN: &str = "https://assets.nomi.build";
pub const MAX_PUBLIC_ASSET_BYTES: usize = 100 * 1024 * 1024;
pub const MAX_PUBLIC_ASSET_MULTIPART_BYTES: u64 = 500 * 1024 * 1024;
pub const PUBLIC_ASSET_PART_SIZE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_PUBLIC_ASSET_PART_BYTES: usize = 10 * 1024 * 1024;
pub(crate) const MAX_STREAM_RANGE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Deserialize)]
pub struct PublicStorageListQuery {
    pub prefix: Option<String>,
}

#[derive(Deserialize)]
pub struct PublicStorageFileQuery {
    pub path: String,
    pub download: Option<bool>,
}

#[derive(Deserialize)]
pub struct PublicStorageUploadQuery {
    pub path: Option<String>,
    pub folder: Option<String>,
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct PublicStorageMultipartInitRequest {
    pub name: String,
    pub folder: Option<String>,
    pub content_type: Option<String>,
    pub size_bytes: Option<u64>,
}

#[derive(Serialize)]
pub struct PublicStorageMultipartInitResponse {
    pub upload_id: String,
    pub path: String,
    pub storage_key: String,
    pub content_type: String,
    pub part_size: usize,
}

#[derive(Serialize, Deserialize)]
pub struct PublicStorageMultipartPartPayload {
    pub part_number: i32,
    pub etag: String,
}

#[derive(Deserialize)]
pub struct PublicStorageMultipartCompleteRequest {
    pub upload_id: String,
    pub path: String,
    pub content_type: Option<String>,
    pub size_bytes: Option<u64>,
    pub parts: Vec<PublicStorageMultipartPartPayload>,
}

#[derive(Deserialize)]
pub struct PublicStorageMultipartAbortRequest {
    pub upload_id: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct PublicStorageItem {
    pub name: String,
    pub path: String,
    pub folder: String,
    pub storage_key: String,
    pub public_url: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct PublicStorageResponse {
    pub backend: String,
    pub bucket: Option<String>,
    pub assets_origin: String,
    pub prefix: String,
    pub total_files: usize,
    pub total_bytes: u64,
    pub folders: Vec<String>,
    pub items: Vec<PublicStorageItem>,
}

fn require_public_storage_view(claims: &nomi_auth::claims::Claims) -> Result<(), Refused> {
    require_storage_view(claims)
        .or_else(|_| require_admin(claims, "configuration", "view"))
        .or_else(|_| require_admin(claims, "waitlist", "view"))
}

fn require_public_storage_manage(claims: &nomi_auth::claims::Claims) -> Result<(), Refused> {
    require_storage_manage(claims)
        .or_else(|_| require_admin(claims, "configuration", "manage"))
        .or_else(|_| require_admin(claims, "waitlist", "manage"))
}

pub fn public_assets_origin() -> String {
    std::env::var("PUBLIC_ASSETS_ORIGIN")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_PUBLIC_ASSETS_ORIGIN.to_string())
}

pub fn normalize_public_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() || trimmed.contains('\0') || trimmed.contains('\\') {
        return None;
    }
    let mut segments = Vec::new();
    for seg in trimmed.split('/') {
        let seg = seg.trim();
        if seg.is_empty() || seg == "." || seg == ".." || seg.chars().any(|c| c.is_control()) {
            return None;
        }
        segments.push(seg);
    }
    if segments.is_empty() {
        None
    } else {
        Some(segments.join("/"))
    }
}

pub fn normalize_public_folder(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Some(String::new());
    }
    normalize_public_path(trimmed)
}

pub fn public_asset_url(origin: &str, rel_path: &str) -> String {
    format!("{}/{}", origin.trim_end_matches('/'), rel_path.trim_start_matches('/'))
}

fn folder_of(rel_path: &str) -> String {
    match rel_path.rsplit_once('/') {
        Some((folder, _)) => folder.to_string(),
        None => String::new(),
    }
}

fn decode_header_component(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_nibble(bytes[i + 1]), hex_nibble(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| raw.to_string())
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn parse_byte_range(header_value: &str, total_len: u64) -> Option<(u64, u64)> {
    if total_len == 0 {
        return None;
    }
    let spec = header_value.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (start_str, end_str) = spec.split_once('-')?;
    if start_str.is_empty() {
        let suffix: u64 = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }
    let start: u64 = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let end = if end_str.is_empty() {
        total_len - 1
    } else {
        end_str.parse::<u64>().ok()?.min(total_len - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

pub async fn list_public_storage(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<PublicStorageListQuery>,
) -> Result<Json<PublicStorageResponse>, Refused> {
    require_public_storage_view(&claims)?;

    let prefix_folder = match query.prefix.as_deref() {
        Some(raw) => normalize_public_folder(raw).ok_or((StatusCode::BAD_REQUEST, "invalid prefix"))?,
        None => String::new(),
    };
    let full_prefix = if prefix_folder.is_empty() {
        PUBLIC_ASSETS_PREFIX.to_string()
    } else {
        format!("{PUBLIC_ASSETS_PREFIX}{prefix_folder}/")
    };

    let objects = state.project_storage.list_prefix(&full_prefix, MAX_TOTAL_ITEMS).await.map_err(|e| {
        tracing::error!(error = %e, prefix = %full_prefix, "admin public storage: failed to list objects");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to list public storage")
    })?;

    let origin = public_assets_origin();
    let mut folder_set = std::collections::BTreeSet::new();
    let mut items = Vec::with_capacity(objects.len());
    let mut total_bytes = 0u64;

    for obj in objects {
        let Some(rel_raw) = obj.key.strip_prefix(PUBLIC_ASSETS_PREFIX) else { continue };
        let Some(rel_path) = normalize_public_path(rel_raw) else { continue };
        let folder = folder_of(&rel_path);
        if !folder.is_empty() {
            folder_set.insert(folder.clone());
        }
        total_bytes = total_bytes.saturating_add(obj.size_bytes);
        items.push(PublicStorageItem {
            name: filename_of(&rel_path),
            public_url: public_asset_url(&origin, &rel_path),
            content_type: guess_content_type(&rel_path).to_string(),
            folder,
            path: rel_path,
            storage_key: obj.key,
            size_bytes: obj.size_bytes,
            updated_at: format_epoch(obj.last_modified_secs),
        });
    }

    items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.path.cmp(&b.path)));
    let backend = if state.project_storage.is_s3() { "s3" } else { "disk" }.to_string();
    let bucket = state.project_storage.bucket_name();
    let total_files = items.len();

    Ok(Json(PublicStorageResponse {
        backend,
        bucket,
        assets_origin: origin,
        prefix: prefix_folder,
        total_files,
        total_bytes,
        folders: folder_set.into_iter().collect(),
        items,
    }))
}

pub async fn upload_public_storage_file(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<PublicStorageUploadQuery>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Result<(StatusCode, Json<PublicStorageItem>), Refused> {
    require_public_storage_manage(&claims)?;
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "empty file"));
    }
    if body.len() > MAX_PUBLIC_ASSET_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "file too large"));
    }

    let header_name = headers
        .get("x-file-name")
        .and_then(|v| v.to_str().ok())
        .map(decode_header_component);
    let header_folder = headers
        .get("x-asset-folder")
        .and_then(|v| v.to_str().ok())
        .map(decode_header_component);

    let rel_path = if let Some(raw_path) = query.path.as_deref().filter(|s| !s.trim().is_empty()) {
        normalize_public_path(raw_path).ok_or((StatusCode::BAD_REQUEST, "invalid path"))?
    } else {
        let raw_name = query
            .name
            .as_deref()
            .or(header_name.as_deref())
            .ok_or((StatusCode::BAD_REQUEST, "missing file name"))?;
        let clean_name = normalize_public_path(raw_name).ok_or((StatusCode::BAD_REQUEST, "invalid file name"))?;
        let raw_folder = query.folder.as_deref().or(header_folder.as_deref()).unwrap_or("");
        let clean_folder = normalize_public_folder(raw_folder).ok_or((StatusCode::BAD_REQUEST, "invalid folder"))?;
        if clean_folder.is_empty() {
            clean_name
        } else {
            format!("{clean_folder}/{clean_name}")
        }
    };

    let guessed = guess_content_type(&rel_path);
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or("").trim())
        .filter(|ct| !ct.is_empty() && *ct != "application/octet-stream")
        .map(str::to_string)
        .unwrap_or_else(|| guessed.to_string());

    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let size_bytes = body.len() as u64;
    state
        .project_storage
        .put_bytes(&storage_key, body.to_vec(), &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, key = %storage_key, "admin public storage: failed to upload object");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to upload file")
        })?;

    let origin = public_assets_origin();
    let item = PublicStorageItem {
        name: filename_of(&rel_path),
        folder: folder_of(&rel_path),
        public_url: public_asset_url(&origin, &rel_path),
        path: rel_path,
        storage_key,
        content_type,
        size_bytes,
        updated_at: Some(Utc::now().to_rfc3339()),
    };

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn init_public_storage_multipart(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<PublicStorageMultipartInitRequest>,
) -> Result<Json<PublicStorageMultipartInitResponse>, Refused> {
    require_public_storage_manage(&claims)?;
    if let Some(size) = req.size_bytes {
        if size == 0 {
            return Err((StatusCode::BAD_REQUEST, "empty file"));
        }
        if size > MAX_PUBLIC_ASSET_MULTIPART_BYTES {
            return Err((StatusCode::PAYLOAD_TOO_LARGE, "file too large"));
        }
    }

    let clean_name = normalize_public_path(&req.name).ok_or((StatusCode::BAD_REQUEST, "invalid file name"))?;
    let clean_folder = normalize_public_folder(req.folder.as_deref().unwrap_or(""))
        .ok_or((StatusCode::BAD_REQUEST, "invalid folder"))?;
    let rel_path = if clean_folder.is_empty() {
        clean_name
    } else {
        format!("{clean_folder}/{clean_name}")
    };

    let guessed = guess_content_type(&rel_path);
    let content_type = req
        .content_type
        .as_deref()
        .map(|s| s.split(';').next().unwrap_or("").trim())
        .filter(|ct| !ct.is_empty() && *ct != "application/octet-stream")
        .map(str::to_string)
        .unwrap_or_else(|| guessed.to_string());

    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let upload_id = state
        .project_storage
        .create_multipart_upload(&storage_key, &content_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, key = %storage_key, "admin public storage: failed to start multipart upload");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to start upload")
        })?;

    Ok(Json(PublicStorageMultipartInitResponse {
        upload_id,
        path: rel_path,
        storage_key,
        content_type,
        part_size: PUBLIC_ASSET_PART_SIZE_BYTES,
    }))
}

pub async fn upload_public_storage_multipart_part(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<PublicStorageMultipartPartPayload>, Refused> {
    require_public_storage_manage(&claims)?;
    if body.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "empty part"));
    }
    if body.len() > MAX_PUBLIC_ASSET_PART_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "part too large"));
    }

    let upload_id = headers
        .get("x-upload-id")
        .and_then(|v| v.to_str().ok())
        .map(decode_header_component)
        .filter(|s| !s.trim().is_empty())
        .ok_or((StatusCode::BAD_REQUEST, "missing upload id"))?;

    let part_number = headers
        .get("x-part-number")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<i32>().ok())
        .filter(|n| (1..=10_000).contains(n))
        .ok_or((StatusCode::BAD_REQUEST, "invalid part number"))?;

    let raw_path = headers
        .get("x-asset-path")
        .and_then(|v| v.to_str().ok())
        .map(decode_header_component)
        .ok_or((StatusCode::BAD_REQUEST, "missing asset path"))?;
    let rel_path = normalize_public_path(&raw_path).ok_or((StatusCode::BAD_REQUEST, "invalid asset path"))?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");

    let uploaded = state
        .project_storage
        .upload_multipart_part(&storage_key, &upload_id, part_number, body.to_vec())
        .await
        .map_err(|e| {
            tracing::error!(error = %e, key = %storage_key, part_number, "admin public storage: failed to upload part");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to upload part")
        })?;

    Ok(Json(PublicStorageMultipartPartPayload {
        part_number: uploaded.part_number,
        etag: uploaded.etag,
    }))
}

pub async fn complete_public_storage_multipart(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<PublicStorageMultipartCompleteRequest>,
) -> Result<(StatusCode, Json<PublicStorageItem>), Refused> {
    require_public_storage_manage(&claims)?;
    if req.upload_id.trim().is_empty() || req.parts.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "missing upload parts"));
    }
    let rel_path = normalize_public_path(&req.path).ok_or((StatusCode::BAD_REQUEST, "invalid path"))?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let parts: Vec<nomi_storage::UploadedPart> = req
        .parts
        .into_iter()
        .map(|p| nomi_storage::UploadedPart {
            part_number: p.part_number,
            etag: p.etag,
        })
        .collect();

    state
        .project_storage
        .complete_multipart_upload(&storage_key, &req.upload_id, parts)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, key = %storage_key, "admin public storage: failed to complete multipart upload");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to finalize upload")
        })?;

    let size_bytes = state
        .project_storage
        .head_size(&storage_key)
        .await
        .ok()
        .flatten()
        .or(req.size_bytes)
        .unwrap_or(0);

    let guessed = guess_content_type(&rel_path);
    let content_type = req
        .content_type
        .as_deref()
        .map(|s| s.split(';').next().unwrap_or("").trim())
        .filter(|ct| !ct.is_empty() && *ct != "application/octet-stream")
        .map(str::to_string)
        .unwrap_or_else(|| guessed.to_string());

    let origin = public_assets_origin();
    let item = PublicStorageItem {
        name: filename_of(&rel_path),
        folder: folder_of(&rel_path),
        public_url: public_asset_url(&origin, &rel_path),
        path: rel_path,
        storage_key,
        content_type,
        size_bytes,
        updated_at: Some(Utc::now().to_rfc3339()),
    };

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn abort_public_storage_multipart(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<PublicStorageMultipartAbortRequest>,
) -> Result<StatusCode, Refused> {
    require_public_storage_manage(&claims)?;
    if req.upload_id.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "missing upload id"));
    }
    let rel_path = normalize_public_path(&req.path).ok_or((StatusCode::BAD_REQUEST, "invalid path"))?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let _ = state.project_storage.abort_multipart_upload(&storage_key, &req.upload_id).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_public_storage_file(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<PublicStorageFileQuery>,
) -> Result<Response, Refused> {
    require_public_storage_view(&claims)?;
    let rel_path = normalize_public_path(&query.path).ok_or((StatusCode::BAD_REQUEST, "invalid path"))?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let Some(bytes) = state.project_storage.get_bytes(&storage_key).await.map_err(|e| {
        tracing::error!(error = %e, key = %storage_key, "admin public storage: failed to read object");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to read file")
    })? else {
        return Err((StatusCode::NOT_FOUND, "file not found"));
    };

    let content_type = guess_content_type(&rel_path);
    let safe_name = sanitize_download_name(&filename_of(&rel_path));
    let disposition = if query.download.unwrap_or(false) {
        format!("attachment; filename=\"{safe_name}\"")
    } else {
        format!("inline; filename=\"{safe_name}\"")
    };

    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    if let Ok(val) = HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, val);
    }
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if let Ok(val) = HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, val);
    }
    Ok(response)
}

pub async fn delete_public_storage_file(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<PublicStorageFileQuery>,
) -> Result<StatusCode, Refused> {
    require_public_storage_manage(&claims)?;
    let rel_path = normalize_public_path(&query.path).ok_or((StatusCode::BAD_REQUEST, "invalid path"))?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    state.project_storage.delete_object(&storage_key).await.map_err(|e| {
        tracing::error!(error = %e, key = %storage_key, "admin public storage: failed to delete object");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete file")
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn serve_public_asset(
    State(state): State<AppState>,
    Path(raw_path): Path<String>,
    req_headers: axum::http::HeaderMap,
) -> Result<Response, StatusCode> {
    let rel_path = normalize_public_path(&raw_path).ok_or(StatusCode::NOT_FOUND)?;
    let storage_key = format!("{PUBLIC_ASSETS_PREFIX}{rel_path}");
    let total_len = state
        .project_storage
        .head_size(&storage_key)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, key = %storage_key, "public assets: failed to stat object");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    let content_type = guess_content_type(&rel_path);

    let mut response = if let Some(range_val) = req_headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        let Some((start, requested_end)) = parse_byte_range(range_val, total_len) else {
            let mut res = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
            if let Ok(v) = HeaderValue::from_str(&format!("bytes */{total_len}")) {
                res.headers_mut().insert(header::CONTENT_RANGE, v);
            }
            return Ok(res);
        };
        let max_end = start.saturating_add(MAX_STREAM_RANGE_BYTES - 1).min(total_len - 1);
        let end = requested_end.min(max_end);
        let slice = state
            .project_storage
            .get_bytes_range(&storage_key, start, end)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, key = %storage_key, start, end, "public assets: failed to read range");
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .ok_or(StatusCode::NOT_FOUND)?;
        let actual_end = start + slice.len().saturating_sub(1) as u64;
        let mut res = (StatusCode::PARTIAL_CONTENT, slice).into_response();
        if let Ok(v) = HeaderValue::from_str(&format!("bytes {start}-{actual_end}/{total_len}")) {
            res.headers_mut().insert(header::CONTENT_RANGE, v);
        }
        res
    } else if total_len > MAX_STREAM_RANGE_BYTES {
        let end = (MAX_STREAM_RANGE_BYTES - 1).min(total_len - 1);
        let slice = state
            .project_storage
            .get_bytes_range(&storage_key, 0, end)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, key = %storage_key, "public assets: failed to read initial chunk");
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .ok_or(StatusCode::NOT_FOUND)?;
        let actual_end = slice.len().saturating_sub(1) as u64;
        let mut res = (StatusCode::PARTIAL_CONTENT, slice).into_response();
        if let Ok(v) = HeaderValue::from_str(&format!("bytes 0-{actual_end}/{total_len}")) {
            res.headers_mut().insert(header::CONTENT_RANGE, v);
        }
        res
    } else {
        let bytes = state
            .project_storage
            .get_bytes(&storage_key)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, key = %storage_key, "public assets: failed to read object");
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .ok_or(StatusCode::NOT_FOUND)?;
        bytes.into_response()
    };

    let headers = response.headers_mut();
    if let Ok(val) = HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, val);
    }
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=3600"));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_storage_keys() {
        assert!(!is_safe_key(""));
        assert!(!is_safe_key("/etc/passwd"));
        assert!(!is_safe_key("a/../b"));
        assert!(!is_safe_key("..\\secret"));
        assert!(!is_safe_key("a\0b"));
        assert!(is_safe_key("attachments/u1/file.png"));
        assert!(is_safe_key("p1/src/index.ts"));
    }

    #[test]
    fn normalizes_public_asset_paths() {
        assert_eq!(normalize_public_path("waitlist/hero.mp4").as_deref(), Some("waitlist/hero.mp4"));
        assert_eq!(normalize_public_path("/waitlist/hero.mp4/").as_deref(), Some("waitlist/hero.mp4"));
        assert_eq!(normalize_public_path("logo.png").as_deref(), Some("logo.png"));
        assert_eq!(normalize_public_path(""), None);
        assert_eq!(normalize_public_path("../secret"), None);
        assert_eq!(normalize_public_path("waitlist/../secret"), None);
        assert_eq!(normalize_public_path("a\\b"), None);
        assert_eq!(public_asset_url("https://assets.nomi.build/", "waitlist/demo.mp4"), "https://assets.nomi.build/waitlist/demo.mp4");
    }

    #[test]
    fn parses_byte_ranges_for_video_streaming() {
        assert_eq!(parse_byte_range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_byte_range("bytes=500-", 1000), Some((500, 999)));
        assert_eq!(parse_byte_range("bytes=-100", 1000), Some((900, 999)));
        assert_eq!(parse_byte_range("bytes=1000-1005", 1000), None);
        assert_eq!(parse_byte_range("bytes=50-10", 1000), None);
    }

    #[test]
    fn guesses_common_content_types() {
        assert_eq!(guess_content_type("index.html"), "text/html; charset=utf-8");
        assert_eq!(guess_content_type("photo.PNG"), "image/png");
        assert_eq!(guess_content_type("demo.mp4"), "video/mp4");
        assert_eq!(guess_content_type("master.m3u8"), "application/vnd.apple.mpegurl");
        assert_eq!(guess_content_type("seg_000.m4s"), "video/iso.segment");
        assert_eq!(guess_content_type("captions.vtt"), "text/vtt; charset=utf-8");
        assert_eq!(guess_content_type("clip.mov"), "video/quicktime");
        assert_eq!(guess_content_type("bundle.zip"), "application/zip");
        assert_eq!(guess_content_type("unknown.bin"), "application/octet-stream");
    }
}
