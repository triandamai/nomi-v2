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
    require_admin(claims, "user", "view").or_else(|_| require_admin(claims, "projects", "view"))
}

fn require_storage_manage(claims: &nomi_auth::claims::Claims) -> Result<(), Refused> {
    require_admin(claims, "user", "manage").or_else(|_| require_admin(claims, "projects", "manage"))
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
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "webm" => "audio/webm",
        "mp4" => "video/mp4",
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
    fn guesses_common_content_types() {
        assert_eq!(guess_content_type("index.html"), "text/html; charset=utf-8");
        assert_eq!(guess_content_type("photo.PNG"), "image/png");
        assert_eq!(guess_content_type("bundle.zip"), "application/zip");
        assert_eq!(guess_content_type("unknown.bin"), "application/octet-stream");
    }
}
