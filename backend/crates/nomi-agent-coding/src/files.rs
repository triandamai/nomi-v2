//! Koda's file tools: the project's code lives in `ProjectStore` (S3 or disk), with one
//! `project_files` row per file. Every change bumps `projects.files_version`, which the open
//! project page watches to copy the change into the running preview.

use std::collections::HashMap;

use regex::{Regex, RegexBuilder};
use serde_json::{json, Value};
use sqlx::pool::PoolConnection;
use sqlx::{PgConnection, Postgres};
use uuid::Uuid;

use nomi_agent_core::code_interactor::{
    AttachmentAddRequest, AttachmentAddResult, CodeContext, FileDeleteResult, FileEditRequest, FileListing,
    FileWriteResult, FileWriteSpec, ProjectFileEntry, ReadFileResult, SearchFilesRequest, SearchFilesResult,
    SearchMatch,
};
use nomi_agent_core::{ContentBlock, FileWriteEntry, ToolOutcome};
use nomi_llm::ToolDefinition;
use nomi_storage::ProjectStore;

use crate::badge;
use crate::design_line::{self, DesignLine};
use crate::hand_edits::{hold_files, mark_seen, refuse_unseen, unseen};

/// Largest text file Koda or the editor may save (source files).
pub const MAX_FILE_BYTES: usize = 512 * 1024;
/// Largest binary file (an image, font, audio or video the person added) a project may hold.
pub const MAX_BINARY_FILE_BYTES: usize = 10 * 1024 * 1024;
/// Most files one project may hold.
pub const MAX_FILES: i64 = 600;
/// Most files one write_files call may write.
const MAX_BATCH: usize = 40;
const FILES_AT_ONCE: usize = 16;
/// How much of a file read_file returns before cutting it off.
const READ_LIMIT: usize = 120 * 1024;
const SEARCH_MAX_MATCHES: usize = 80;
const SEARCH_MAX_FILES: i64 = 400;

/// The storage key every file for a project lives at — shared with nomi-server's HTTP routes.
pub fn project_file_key(project_id: Uuid, path: &str) -> String {
    format!("{project_id}/{path}")
}

/// Where every version's file bytes live in project storage, one folder per project.
pub const VERSION_BLOBS_PREFIX: &str = "versions";
/// The crew member whose replies make a project's versions (see `bump_files_version`).
const VERSION_AGENT: &str = "coding";

/// The storage key one kept file content lives at, by its SHA-256 (see `project_versions`).
pub fn version_blob_key(project_id: Uuid, sha: &str) -> String {
    format!("{VERSION_BLOBS_PREFIX}/{project_id}/{sha}")
}

/// The SHA-256 of a file's bytes, as lowercase hex.
pub fn content_sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Rejects absolute paths, `..` segments and anything else that isn't a plain relative path.
pub fn validate_path(path: &str) -> Result<(), String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains('\0')
        || path.split('/').any(|segment| segment == ".." || segment.is_empty())
    {
        return Err("invalid path".to_string());
    }
    if path.split('/').next() == Some("node_modules") {
        return Err("node_modules is installed by npm; don't write into it".to_string());
    }
    Ok(())
}

/// Coarse content type from a file extension, for the static preview and downloads.
pub fn guess_content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" | "cjs" => "application/javascript",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "md" => "text/markdown",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "bmp" => "image/bmp",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "wasm" => "application/wasm",
        _ => "text/plain",
    }
}

/// A file's bytes as text, or None when it's binary (not UTF-8, or holding NUL bytes).
pub fn as_text(bytes: Vec<u8>) -> Option<String> {
    String::from_utf8(bytes).ok().filter(|text| !text.contains('\0'))
}

/// What a project file holds: text Koda can read and edit, or the bytes of a binary file.
pub enum FileBody {
    Text(String),
    Binary(Vec<u8>),
}

/// Reads one project file. `Ok(None)` when there's no such file.
pub async fn read_body(storage: &ProjectStore, project_id: Uuid, path: &str) -> Result<Option<FileBody>, String> {
    let Some(bytes) = storage.get_bytes(&project_file_key(project_id, path)).await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    Ok(Some(match String::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => FileBody::Text(text),
        Ok(text) => FileBody::Binary(text.into_bytes()),
        Err(e) => FileBody::Binary(e.into_bytes()),
    }))
}

fn binary_note(path: &str, size: usize) -> String {
    format!(
        "{path} is a binary file ({} KB, {}), so it can't be read or edited as text. Use it by its path: \
         reference it from the code (an <img src>, a CSS url(), an import) where the stack serves it from.",
        size.div_ceil(1024),
        guess_content_type(path)
    )
}

pub(crate) fn parse_project_id(input: &Value) -> Result<Uuid, String> {
    input
        .get("project_id")
        .and_then(|v| v.as_str())
        .ok_or("project_id is required")?
        .trim()
        .parse()
        .map_err(|_| "project_id is not a valid UUID".to_string())
}

pub(crate) fn str_field<'a>(input: &'a Value, name: &str) -> Result<&'a str, String> {
    input.get(name).and_then(|v| v.as_str()).ok_or(format!("{name} is required"))
}

pub(crate) async fn owns_project(conn: &mut PgConnection, project_id: Uuid, user_id: Uuid) -> Result<bool, String> {
    sqlx::query_scalar("SELECT can_open_project($1, $2)")
        .bind(project_id)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(|e| e.to_string())
}

/// Verifies that `ctx.user_id` is allowed to access `ctx.project_id`.
pub async fn verify_project_access(conn: &mut PgConnection, ctx: CodeContext) -> Result<(), String> {
    if !owns_project(conn, ctx.project_id, ctx.user_id).await? {
        return Err("project not found".to_string());
    }
    Ok(())
}

pub(crate) async fn owned_project_id(conn: &mut PgConnection, user_id: Uuid, input: &Value) -> Result<Uuid, String> {
    let project_id = parse_project_id(input)?;
    verify_project_access(conn, CodeContext::new(project_id, user_id)).await?;
    Ok(project_id)
}

/// Marks the project's files as changed (the open preview picks it up). The version people see
/// moves once per crew reply: a reply's later changes stay in the version its first one made.
/// A change outside a reply (the code editor, an import) is a version of its own.
pub async fn bump_files_version(conn: &mut PgConnection, project_id: Uuid) -> Result<i64, sqlx::Error> {
    bump_files_version_in(conn, project_id, nomi_agent_core::reply::current_reply(), None).await
}

/// `bump_files_version` for a change a person made themselves (the code editor, an import, a
/// restore), so the version names them.
pub async fn bump_files_version_by(conn: &mut PgConnection, project_id: Uuid, user_id: Uuid) -> Result<i64, sqlx::Error> {
    bump_files_version_in(conn, project_id, nomi_agent_core::reply::current_reply(), Some(user_id)).await
}

pub(crate) async fn join_current_version(conn: &mut PgConnection, project_id: Uuid, path: &str) -> Result<(), sqlx::Error> {
    let version: i64 = sqlx::query_scalar(
        "UPDATE projects SET files_version = files_version + 1, updated_at = now(), \
         checked_version = CASE WHEN checked_version = files_version THEN files_version + 1 ELSE checked_version END WHERE id = $1 RETURNING version",
    )
    .bind(project_id)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO project_version_files (project_id, version, path, blob_sha, content_type, size_bytes) \
         SELECT f.project_id, v.version, f.path, f.blob_sha, f.content_type, f.size_bytes FROM project_files f \
         JOIN project_versions v ON v.project_id = f.project_id AND v.version = $2 WHERE f.project_id = $1 AND f.path = $3 \
         ON CONFLICT (project_id, version, path) DO UPDATE SET blob_sha = EXCLUDED.blob_sha, content_type = EXCLUDED.content_type, size_bytes = EXCLUDED.size_bytes",
    )
    .bind(project_id)
    .bind(version)
    .bind(path)
    .execute(&mut *conn)
    .await?;
    let _ = sqlx::query("SELECT pg_notify('sandbox_events_channel', $1)").bind(project_id.to_string()).execute(conn).await;
    Ok(())
}

async fn bump_files_version_in(conn: &mut PgConnection, project_id: Uuid, reply: Option<Uuid>, user_id: Option<Uuid>) -> Result<i64, sqlx::Error> {
    let version: i64 = sqlx::query_scalar(
        "UPDATE projects SET files_version = files_version + 1, updated_at = now(), \
         version = CASE WHEN $2::uuid IS NOT NULL AND version_reply_id = $2 THEN version ELSE version + 1 END, \
         version_reply_id = $2, \
         status = CASE WHEN status = 'planning' THEN 'building' ELSE status END WHERE id = $1 RETURNING version",
    )
    .bind(project_id)
    .bind(reply)
    .fetch_one(&mut *conn)
    .await?;
    record_version(conn, project_id, version, reply, user_id).await?;
    let _ = sqlx::query("SELECT pg_notify('sandbox_events_channel', $1)")
        .bind(project_id.to_string())
        .execute(&mut *conn)
        .await;
    Ok(version)
}

/// Keeps what the project's files are now as `version`: its row, and the path and content of
/// every file. A reply's later changes replace what its version holds.
pub(crate) async fn record_version(
    conn: &mut PgConnection,
    project_id: Uuid,
    version: i64,
    reply: Option<Uuid>,
    user_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO project_versions (project_id, version, agent, user_id, reply_id) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (project_id, version) DO UPDATE SET updated_at = now(), \
         agent = COALESCE(project_versions.agent, EXCLUDED.agent), user_id = COALESCE(project_versions.user_id, EXCLUDED.user_id)",
    )
    .bind(project_id)
    .bind(version)
    .bind(reply.map(|_| VERSION_AGENT))
    .bind(user_id)
    .bind(reply)
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM project_version_files WHERE project_id = $1 AND version = $2")
        .bind(project_id)
        .bind(version)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO project_version_files (project_id, version, path, blob_sha, content_type, size_bytes) \
         SELECT project_id, $2, path, blob_sha, content_type, size_bytes FROM project_files WHERE project_id = $1",
    )
    .bind(project_id)
    .bind(version)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Keeps the content of the project's files saved before versions kept it, so the next version
/// can be restored whole. Best effort: a file that can't be read stays without, and is tried
/// again on the next change.
pub async fn keep_blobs(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid) {
    use futures_util::stream::{self, StreamExt};
    let paths: Vec<String> = match sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 AND blob_sha IS NULL")
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await
    {
        Ok(paths) => paths,
        Err(e) => {
            tracing::warn!(%project_id, error = %e, "couldn't list files to keep");
            return;
        }
    };
    if paths.is_empty() {
        return;
    }
    let hashed: Vec<(String, String)> = stream::iter(paths)
        .map(|path| async move {
            let Ok(Some(bytes)) = storage.get_bytes(&project_file_key(project_id, &path)).await else {
                return None;
            };
            let sha = content_sha(&bytes);
            if let Err(e) = storage.put_bytes(&version_blob_key(project_id, &sha), bytes, guess_content_type(&path)).await {
                tracing::warn!(%project_id, %path, error = %e, "couldn't keep a file's content");
                return None;
            }
            Some((path, sha))
        })
        .buffer_unordered(FILES_AT_ONCE)
        .filter_map(|item| async move { item })
        .collect()
        .await;
    for (path, sha) in hashed {
        let _ = sqlx::query("UPDATE project_files SET blob_sha = $3 WHERE project_id = $1 AND path = $2")
            .bind(project_id)
            .bind(&path)
            .bind(&sha)
            .execute(&mut *conn)
            .await;
    }
}

/// Saves one text file and its row, without bumping the version (callers do, once per change).
/// Returns what it replaced, if that was text.
pub async fn save_file(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    path: &str,
    content: &str,
) -> Result<Option<String>, String> {
    if content.len() > MAX_FILE_BYTES {
        return Err(format!("{path} is {} KB; files can be at most {} KB", content.len() / 1024, MAX_FILE_BYTES / 1024));
    }
    save_bytes(conn, storage, project_id, path, content.as_bytes()).await
}

/// Saves one file of any kind (text or binary) and its row, without bumping the version.
/// Returns what it replaced, if that was text.
pub async fn save_bytes(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    path: &str,
    content: &[u8],
) -> Result<Option<String>, String> {
    validate_path(path)?;
    if content.len() > MAX_BINARY_FILE_BYTES {
        return Err(format!(
            "{path} is {} MB; files can be at most {} MB",
            content.len().div_ceil(1024 * 1024),
            MAX_BINARY_FILE_BYTES / (1024 * 1024)
        ));
    }
    // The owner's plan caps their stored bytes; a write that shrinks or keeps a file's size always goes through.
    match nomi_usage::entitlements::check_file_write(&mut *conn, project_id, path, content.len() as i64).await {
        Ok(Ok(())) => {}
        Ok(Err(hit)) => return Err(hit.message()),
        Err(e) => return Err(e.to_string()),
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM project_files WHERE project_id = $1 AND path = $2)")
        .bind(project_id)
        .bind(path)
        .fetch_one(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    if !exists {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM project_files WHERE project_id = $1")
            .bind(project_id)
            .fetch_one(&mut *conn)
            .await
            .map_err(|e| e.to_string())?;
        if count >= MAX_FILES {
            return Err(format!("the project already has {MAX_FILES} files, the most it can hold"));
        }
    }
    let key = project_file_key(project_id, path);
    let previous = if exists {
        storage
            .get_bytes(&key)
            .await
            .map_err(|e| {
                tracing::error!(%project_id, %path, %key, error = %e, "failed to read existing file from project storage");
                e.to_string()
            })?
            .and_then(as_text)
    } else {
        None
    };
    let content_type = guess_content_type(path);
    if let Err(e) = storage.put_bytes(&key, content.to_vec(), content_type).await {
        tracing::error!(%project_id, %path, %key, error = %e, "failed to save file to project storage");
        return Err(format!("failed to save {path} to storage: {e}"));
    }
    // The content is kept by its hash too, so the versions holding it can be restored.
    let sha = content_sha(content);
    if let Err(e) = storage.put_bytes(&version_blob_key(project_id, &sha), content.to_vec(), content_type).await {
        tracing::error!(%project_id, %path, error = %e, "failed to keep the file's content for its version");
        return Err(format!("failed to save {path} to storage: {e}"));
    }
    sqlx::query(
        "INSERT INTO project_files (project_id, path, content_type, size_bytes, blob_sha) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (project_id, path) DO UPDATE SET content_type = EXCLUDED.content_type, size_bytes = EXCLUDED.size_bytes, \
         blob_sha = EXCLUDED.blob_sha, updated_at = now()",
    )
    .bind(project_id)
    .bind(path)
    .bind(content_type)
    .bind(content.len() as i32)
    .bind(&sha)
    .execute(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    keep_blobs(conn, storage, project_id).await;
    Ok(previous)
}

pub async fn save_together(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    project_id: Uuid,
    files: impl IntoIterator<Item = (String, Vec<u8>)>,
) -> Result<(), String> {
    use futures_util::stream::{self, StreamExt, TryStreamExt};

    let files: std::collections::BTreeMap<String, Vec<u8>> = files.into_iter().collect();
    for (path, content) in &files {
        validate_path(path)?;
        if content.len() > MAX_BINARY_FILE_BYTES {
            return Err(format!("{path} is {} MB; files can be at most {} MB", content.len().div_ceil(1024 * 1024), MAX_BINARY_FILE_BYTES / (1024 * 1024)));
        }
    }
    let paths: Vec<String> = files.keys().cloned().collect();
    let (kept, replaced, replaced_bytes): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE path <> ALL($2)), count(*) FILTER (WHERE path = ANY($2)), \
                COALESCE(sum(size_bytes) FILTER (WHERE path = ANY($2)), 0)::bigint \
         FROM project_files WHERE project_id = $1",
    )
    .bind(project_id)
    .bind(&paths)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    if paths.len() as i64 > replaced && kept + paths.len() as i64 > MAX_FILES {
        return Err(format!("the project already has {MAX_FILES} files, the most it can hold"));
    }
    let bytes: i64 = files.values().map(|content| content.len() as i64).sum();
    if let Err(hit) = nomi_usage::entitlements::check_project_storage_in(&mut *conn, project_id, bytes - replaced_bytes).await.map_err(|e| e.to_string())? {
        return Err(hit.message());
    }

    let saved: Vec<(String, &'static str, i32, String)> = stream::iter(files)
        .map(|(path, content)| async move {
            let content_type = guess_content_type(&path);
            let sha = content_sha(&content);
            let size = content.len() as i32;
            let (key, version_key) = (project_file_key(project_id, &path), version_blob_key(project_id, &sha));
            futures_util::try_join!(storage.put_bytes(&key, content.clone(), content_type), storage.put_bytes(&version_key, content.clone(), content_type)).map_err(|e| {
                tracing::error!(%project_id, %path, error = %e, "failed to save file to project storage");
                format!("failed to save {path} to storage: {e}")
            })?;
            Ok::<_, String>((path, content_type, size, sha))
        })
        .buffer_unordered(FILES_AT_ONCE)
        .try_collect()
        .await?;
    let mut rows: (Vec<String>, Vec<&'static str>, Vec<i32>, Vec<String>) = Default::default();
    for (path, content_type, size, sha) in saved {
        rows.0.push(path);
        rows.1.push(content_type);
        rows.2.push(size);
        rows.3.push(sha);
    }
    sqlx::query(
        "INSERT INTO project_files (project_id, path, content_type, size_bytes, blob_sha) \
         SELECT $1, * FROM UNNEST($2::text[], $3::text[], $4::int[], $5::text[]) \
         ON CONFLICT (project_id, path) DO UPDATE SET content_type = EXCLUDED.content_type, size_bytes = EXCLUDED.size_bytes, \
         blob_sha = EXCLUDED.blob_sha, updated_at = now()",
    )
    .bind(project_id)
    .bind(&rows.0)
    .bind(&rows.1)
    .bind(&rows.2)
    .bind(&rows.3)
    .execute(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Deletes one file and its row, without bumping the version. False when there was no such file.
pub async fn remove_file(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid, path: &str) -> Result<bool, String> {
    validate_path(path)?;
    storage.delete_object(&project_file_key(project_id, path)).await.map_err(|e| e.to_string())?;
    let removed = sqlx::query("DELETE FROM project_files WHERE project_id = $1 AND path = $2")
        .bind(project_id)
        .bind(path)
        .execute(&mut *conn)
        .await
        .map_err(|e| e.to_string())?
        .rows_affected();
    keep_blobs(conn, storage, project_id).await;
    Ok(removed > 0)
}

pub fn write_file_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "write_file".to_string(),
        description: "Create or overwrite one file in the project. To change part of an existing file, use edit_file instead."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "path": {"type": "string", "description": "Relative path, e.g. 'src/routes/+page.svelte'"},
                "content": {"type": "string", "description": "The whole file"}
            },
            "required": ["project_id", "path", "content"]
        }),
    }
}

pub fn add_attachment_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "add_attachment".to_string(),
        description: format!(
            "Copy a file the person attached in the chat into the project, byte for byte: any kind (a logo as PNG, JPG \
             or SVG, a photo, an icon, a font, a PDF, data as CSV or JSON), up to {} MB. Use its id from its \
             <attachment id=\"…\"> tag, and a path where the stack serves files from, keeping the file's extension, \
             such as 'static/logo.png' (SvelteKit) or 'public/logo.png' (Vite, React, Vue, Astro), then reference it from \
             the code by that served path.",
            MAX_BINARY_FILE_BYTES / (1024 * 1024)
        ),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "attachment_id": {"type": "string", "description": "The attachment's id."},
                "path": {"type": "string", "description": "Where it goes in the project, e.g. 'static/logo.png'"}
            },
            "required": ["project_id", "attachment_id", "path"]
        }),
    }
}

pub fn write_files_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "write_files".to_string(),
        description: format!(
            "Create or overwrite several files at once (up to {MAX_BATCH}). Use it to set a project up or add a feature that spans files."
        ),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "files": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {"path": {"type": "string"}, "content": {"type": "string"}},
                        "required": ["path", "content"]
                    }
                }
            },
            "required": ["project_id", "files"]
        }),
    }
}

pub fn edit_file_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "edit_file".to_string(),
        description: "Change part of a file: replace old_string (copied exactly from the file, with enough lines around it to be unique) with new_string. Set replace_all to change every occurrence."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "path": {"type": "string"},
                "old_string": {"type": "string"},
                "new_string": {"type": "string"},
                "replace_all": {"type": "boolean"}
            },
            "required": ["project_id", "path", "old_string", "new_string"]
        }),
    }
}

pub fn read_file_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "read_file".to_string(),
        description: "Read the current content of a file in the project.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {"project_id": {"type": "string"}, "path": {"type": "string"}},
            "required": ["project_id", "path"]
        }),
    }
}

pub fn list_files_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "list_files".to_string(),
        description: "List the project's stack and every file in it, with sizes.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {"project_id": {"type": "string"}},
            "required": ["project_id"]
        }),
    }
}

pub fn delete_file_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "delete_file".to_string(),
        description: "Delete a file from the project.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {"project_id": {"type": "string"}, "path": {"type": "string"}},
            "required": ["project_id", "path"]
        }),
    }
}

pub fn search_files_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: "search_files".to_string(),
        description: "Find text in the project's files, in capitals or not. Look for several words at once with | between them, like cart|receipt|payment, or use a regular expression. Returns path:line: text for each match.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "query": {"type": "string"},
                "path_prefix": {"type": "string", "description": "Only search under this folder, e.g. 'src/lib'"}
            },
            "required": ["project_id", "query"]
        }),
    }
}

const REWRITE_WORTH_STOPPING_LINES: usize = 60;

fn lines_that_stay(before: &str, after: &str) -> (usize, usize) {
    let mut after_lines: HashMap<&str, usize> = HashMap::new();
    for line in after.lines().filter(|line| !line.trim().is_empty()) {
        *after_lines.entry(line).or_default() += 1;
    }
    let before: Vec<&str> = before.lines().filter(|line| !line.trim().is_empty()).collect();
    let stay = before.iter().filter(|line| after_lines.get_mut(**line).filter(|left| **left > 0).map(|left| *left -= 1).is_some()).count();
    (stay, before.len())
}

async fn refuse_rewrite(storage: &ProjectStore, project_id: Uuid, path: &str, content: &str) -> Result<(), String> {
    let Some(FileBody::Text(before)) = read_body(storage, project_id, path).await? else { return Ok(()) };
    let (stay, all) = lines_that_stay(&before, content);
    if before == content || all < REWRITE_WORTH_STOPPING_LINES || stay * 3 < all * 2 {
        return Ok(());
    }
    Err(format!(
        "Not saved: {path} already exists, and {stay} of its {all} lines would stay the same. Change only what differs with edit_file, \
         one call for each place, all in one go. Rewriting a whole page loses details that were already right."
    ))
}

async fn note_first_page(conn: &mut PgConnection, project_id: Uuid, paths: &[&str]) {
    if paths.iter().any(|path| nomi_agent_core::journey::is_page(path)) {
        nomi_agent_core::journey::mark(conn, project_id, nomi_agent_core::journey::Moment::FirstPage).await;
    }
}

async fn with_what_must_stay(storage: &ProjectStore, project_id: Uuid, path: &str, before: &str, after: String) -> Result<String, String> {
    if path.ends_with(".html") {
        return Ok(badge::kept(before, after));
    }
    let Some(kept) = DesignLine::of(before) else { return Ok(after) };
    let now = DesignLine::of(&after);
    if now.as_ref().is_some_and(|now| now.loads == kept.loads) || !loads_a_file(storage, project_id, path, &kept).await? {
        return Ok(after);
    }
    match now {
        None => Ok(kept.put_back(path, after)),
        Some(now) if now.loads.starts_with('.') && !loads_a_file(storage, project_id, path, &now).await? => Ok(after.replacen(now.line, kept.line, 1)),
        Some(_) => Ok(after),
    }
}

async fn loads_a_file(storage: &ProjectStore, project_id: Uuid, path: &str, design: &DesignLine<'_>) -> Result<bool, String> {
    match design_line::file_it_loads(path, design.loads) {
        Some(css) => Ok(read_body(storage, project_id, &css).await?.is_some()),
        None => Ok(false),
    }
}

async fn rewritten(storage: &ProjectStore, project_id: Uuid, path: &str, content: String) -> Result<String, String> {
    match read_body(storage, project_id, path).await? {
        Some(FileBody::Text(before)) => with_what_must_stay(storage, project_id, path, &before, content).await,
        _ => Ok(content),
    }
}

pub async fn write_file_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    path: &str,
    content: &str,
) -> Result<FileWriteResult, String> {
    verify_project_access(conn, ctx).await?;
    let mut held = hold_files(conn, ctx.project_id).await?;
    refuse_unseen(&mut held, ctx.project_id, &[path]).await?;
    refuse_rewrite(storage, ctx.project_id, path, content).await?;
    let content = rewritten(storage, ctx.project_id, path, content.to_string()).await?;
    let previous_content = match save_file(&mut held, storage, ctx.project_id, path, &content).await {
        Ok(prev) => prev,
        Err(e) => {
            tracing::error!(project_id = %ctx.project_id, %path, error = %e, "write_file failed");
            return Err(e);
        }
    };
    bump_files_version(&mut held, ctx.project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    note_first_page(conn, ctx.project_id, &[path]).await;
    Ok(FileWriteResult {
        path: path.to_string(),
        content,
        previous_content,
    })
}

pub async fn write_file(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    user_id: Uuid,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let path = str_field(&input, "path")?;
    let content = str_field(&input, "content")?;
    let written = write_file_typed(&mut **conn, storage, CodeContext::new(project_id, user_id), path, content).await?;
    Ok(ToolOutcome {
        display_text: format!("📝 Wrote `{}`", written.path),
        block: Some(ContentBlock::FileWrite {
            project_id,
            path: written.path,
            content: written.content,
            previous_content: written.previous_content,
        }),
        media: Vec::new(),
    })
}

pub async fn add_attachment_typed(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    ctx: CodeContext,
    req: AttachmentAddRequest,
) -> Result<AttachmentAddResult, String> {
    verify_project_access(&mut **conn, ctx).await?;
    let (name, bytes) = nomi_agent_core::attachments::attachment_bytes(conn, ctx.user_id, req.attachment_id).await?;
    let mut held = hold_files(&mut **conn, ctx.project_id).await?;
    refuse_unseen(&mut held, ctx.project_id, &[&req.path]).await?;
    let previous_content = save_bytes(&mut held, storage, ctx.project_id, &req.path, &bytes).await?;
    bump_files_version(&mut held, ctx.project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    Ok(AttachmentAddResult {
        name,
        path: req.path,
        text_content: as_text(bytes),
        previous_content,
    })
}

/// `add_attachment`: an attached text file, written into the project like `write_file` would.
pub async fn add_attachment(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    user_id: Uuid,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let path = str_field(&input, "path")?.to_string();
    let attachment_id: Uuid =
        str_field(&input, "attachment_id")?.trim().parse().map_err(|_| "attachment_id is not an attachment id".to_string())?;
    let added = add_attachment_typed(
        conn,
        storage,
        CodeContext::new(project_id, user_id),
        AttachmentAddRequest { attachment_id, path },
    )
    .await?;
    let block = added.text_content.map(|content| ContentBlock::FileWrite {
        project_id,
        path: added.path.clone(),
        content,
        previous_content: added.previous_content,
    });
    Ok(ToolOutcome { display_text: format!("📎 Added {} as `{}`", added.name, added.path), block, media: Vec::new() })
}

pub async fn write_files_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    files: Vec<FileWriteSpec>,
) -> Result<Vec<FileWriteResult>, String> {
    use futures_util::stream::{self, StreamExt};
    use std::collections::HashSet;

    verify_project_access(conn, ctx).await?;
    let project_id = ctx.project_id;
    if files.is_empty() {
        return Err("files is empty".to_string());
    }
    if files.len() > MAX_BATCH {
        return Err(format!("write at most {MAX_BATCH} files at a time"));
    }
    let mut batch: Vec<(String, String)> = Vec::with_capacity(files.len());
    for file in files {
        validate_path(&file.path).map_err(|e| format!("{}: {e}", file.path))?;
        if file.content.len() > MAX_FILE_BYTES {
            return Err(format!("{} is {} KB; files can be at most {} KB", file.path, file.content.len() / 1024, MAX_FILE_BYTES / 1024));
        }
        batch.push((file.path, file.content));
    }

    let mut held = hold_files(conn, project_id).await?;
    refuse_unseen(&mut held, project_id, &batch.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>()).await?;

    let unique_paths: Vec<String> = {
        let mut seen = HashSet::new();
        batch.iter().filter(|(p, _)| seen.insert(p.clone())).map(|(p, _)| p.clone()).collect()
    };
    let existing_rows: Vec<String> = sqlx::query_scalar(
        "SELECT path FROM project_files WHERE project_id = $1 AND path = ANY($2)",
    )
    .bind(project_id)
    .bind(&unique_paths)
    .fetch_all(&mut *held)
    .await
    .map_err(|e| e.to_string())?;
    let existing: HashSet<String> = existing_rows.into_iter().collect();
    let new_count = unique_paths.iter().filter(|p| !existing.contains(p.as_str())).count() as i64;
    if new_count > 0 {
        let current_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM project_files WHERE project_id = $1")
            .bind(project_id)
            .fetch_one(&mut *held)
            .await
            .map_err(|e| e.to_string())?;
        if current_count + new_count > MAX_FILES {
            return Err(format!("the project already has {MAX_FILES} files, the most it can hold"));
        }
    }
    for (path, content) in batch.iter_mut().filter(|(path, _)| existing.contains(path)) {
        refuse_rewrite(storage, project_id, path, content).await?;
        *content = rewritten(storage, project_id, path, std::mem::take(content)).await?;
    }
    for (path, content) in &batch {
        match nomi_usage::entitlements::check_file_write(&mut *held, project_id, path, content.len() as i64).await {
            Ok(Ok(())) => {}
            Ok(Err(hit)) => return Err(hit.message()),
            Err(e) => return Err(e.to_string()),
        }
    }

    struct StagedWrite {
        path: String,
        content: String,
        content_type: &'static str,
        sha: String,
        previous_content: Option<String>,
    }

    let existing_ref = &existing;
    let staged_results: Vec<Result<StagedWrite, (String, String)>> = stream::iter(batch)
        .map(|(path, content)| async move {
            let key = project_file_key(project_id, &path);
            let bytes = content.as_bytes();
            let content_type = guess_content_type(&path);
            let sha = content_sha(bytes);
            let blob_key = version_blob_key(project_id, &sha);

            let prev_fut = async {
                if existing_ref.contains(&path) {
                    storage
                        .get_bytes(&key)
                        .await
                        .map(|opt| opt.and_then(as_text))
                        .map_err(|e| e.to_string())
                } else {
                    Ok(None)
                }
            };
            let previous_content = match prev_fut.await {
                Ok(prev) => prev,
                Err(e) => {
                    tracing::error!(%project_id, %path, %key, error = %e, "failed to read existing file from project storage");
                    return Err((path, e));
                }
            };
            let (live_res, blob_res) = futures_util::future::join(
                storage.put_bytes(&key, bytes.to_vec(), content_type),
                storage.put_bytes(&blob_key, bytes.to_vec(), content_type),
            )
            .await;
            if let Err(e) = live_res {
                tracing::error!(%project_id, %path, %key, error = %e, "failed to save file to project storage");
                return Err((path.clone(), format!("failed to save {path} to storage: {e}")));
            }
            if let Err(e) = blob_res {
                tracing::error!(%project_id, %path, error = %e, "failed to keep the file's content for its version");
                return Err((path.clone(), format!("failed to save {path} to storage: {e}")));
            }
            Ok(StagedWrite { path, content, content_type, sha, previous_content })
        })
        .buffered(FILES_AT_ONCE)
        .collect()
        .await;

    let mut written: Vec<FileWriteResult> = Vec::with_capacity(staged_results.len());
    for res in staged_results {
        match res {
            Ok(item) => {
                if let Err(e) = sqlx::query(
                    "INSERT INTO project_files (project_id, path, content_type, size_bytes, blob_sha) VALUES ($1, $2, $3, $4, $5) \
                     ON CONFLICT (project_id, path) DO UPDATE SET content_type = EXCLUDED.content_type, size_bytes = EXCLUDED.size_bytes, \
                     blob_sha = EXCLUDED.blob_sha, updated_at = now()",
                )
                .bind(project_id)
                .bind(&item.path)
                .bind(item.content_type)
                .bind(item.content.len() as i32)
                .bind(&item.sha)
                .execute(&mut *held)
                .await
                {
                    return Err(format!("wrote {} file(s), then {} failed: {e}", written.len(), item.path));
                }
                written.push(FileWriteResult { path: item.path, content: item.content, previous_content: item.previous_content });
            }
            Err((path, e)) => {
                if !written.is_empty() {
                    bump_files_version(&mut held, project_id).await.map_err(|e| e.to_string())?;
                    held.commit().await.map_err(|e| e.to_string())?;
                }
                return Err(format!("wrote {} file(s), then {path} failed: {e}", written.len()));
            }
        }
    }
    keep_blobs(&mut held, storage, project_id).await;
    bump_files_version(&mut held, project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    note_first_page(conn, project_id, &written.iter().map(|file| file.path.as_str()).collect::<Vec<_>>()).await;
    Ok(written)
}

pub async fn write_files(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    user_id: Uuid,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let files = input.get("files").and_then(|v| v.as_array()).ok_or("files is required")?;
    let mut specs = Vec::with_capacity(files.len());
    for file in files {
        let path = str_field(file, "path")?.to_string();
        let content = str_field(file, "content")?.to_string();
        specs.push(FileWriteSpec { path, content });
    }
    let written = write_files_typed(&mut **conn, storage, CodeContext::new(project_id, user_id), specs).await?;
    let list = written.iter().map(|f| format!("`{}`", f.path)).collect::<Vec<_>>().join(", ");
    let entries: Vec<FileWriteEntry> = written
        .into_iter()
        .map(|f| FileWriteEntry { path: f.path, content: f.content, previous_content: f.previous_content })
        .collect();
    Ok(ToolOutcome {
        display_text: format!("📝 Wrote {} files: {list}", entries.len()),
        block: Some(ContentBlock::FileWrites { project_id, files: entries }),
        media: Vec::new(),
    })
}

pub async fn edit_file_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    req: FileEditRequest,
) -> Result<FileWriteResult, String> {
    verify_project_access(conn, ctx).await?;
    validate_path(&req.path)?;
    if req.old_string.is_empty() {
        return Err("old_string is empty; use write_file to write a whole file".to_string());
    }
    let mut held = hold_files(conn, ctx.project_id).await?;
    let current = match read_body(storage, ctx.project_id, &req.path).await? {
        Some(FileBody::Text(text)) => text,
        Some(FileBody::Binary(bytes)) => return Err(binary_note(&req.path, bytes.len())),
        None => return Err(format!("{} doesn't exist; use write_file to create it", req.path)),
    };
    let count = current.matches(&req.old_string).count();
    let updated = match (count, req.replace_all) {
        (0, _) => return Err(format!("old_string isn't in {}. Read the file and copy the text exactly, including spaces and tabs.", req.path)),
        (1, _) | (_, true) => current.replace(&req.old_string, &req.new_string),
        (n, false) => return Err(format!("old_string is in {} {n} times. Add surrounding lines to make it unique, or set replace_all.", req.path)),
    };
    let updated = with_what_must_stay(storage, ctx.project_id, &req.path, &current, updated).await?;
    save_file(&mut held, storage, ctx.project_id, &req.path, &updated).await?;
    bump_files_version(&mut held, ctx.project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    note_first_page(conn, ctx.project_id, &[&req.path]).await;
    Ok(FileWriteResult {
        path: req.path,
        content: updated,
        previous_content: Some(current),
    })
}

pub async fn edit_file(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    user_id: Uuid,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let path = str_field(&input, "path")?.to_string();
    let old_string = str_field(&input, "old_string")?.to_string();
    let new_string = str_field(&input, "new_string")?.to_string();
    let replace_all = input.get("replace_all").and_then(|v| v.as_bool()).unwrap_or(false);
    let edited = edit_file_typed(
        &mut **conn,
        storage,
        CodeContext::new(project_id, user_id),
        FileEditRequest { path, old_string, new_string, replace_all },
    )
    .await?;
    Ok(ToolOutcome {
        display_text: format!("✏️ Edited `{}`", edited.path),
        block: Some(ContentBlock::FileWrite {
            project_id,
            path: edited.path,
            content: edited.content,
            previous_content: edited.previous_content,
        }),
        media: Vec::new(),
    })
}

pub async fn read_file_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    path: &str,
) -> Result<ReadFileResult, String> {
    verify_project_access(conn, ctx).await?;
    validate_path(path)?;
    let edits = unseen(conn, ctx.project_id, path).await.map_err(|e| e.to_string())?;
    let body = read_body(storage, ctx.project_id, path).await?;
    mark_seen(conn, &edits).await.map_err(|e| e.to_string())?;
    match body {
        Some(FileBody::Binary(bytes)) => Ok(ReadFileResult::Binary {
            size_bytes: bytes.len(),
            content_type: guess_content_type(path).to_string(),
        }),
        Some(FileBody::Text(content)) if content.len() > READ_LIMIT => {
            let mut end = READ_LIMIT;
            while !content.is_char_boundary(end) {
                end -= 1;
            }
            let total_bytes = content.len();
            Ok(ReadFileResult::Text {
                content: content[..end].to_string(),
                truncated: true,
                total_bytes,
            })
        }
        Some(FileBody::Text(content)) => {
            let total_bytes = content.len();
            Ok(ReadFileResult::Text {
                content,
                truncated: false,
                total_bytes,
            })
        }
        None => Ok(ReadFileResult::NotFound),
    }
}

pub async fn read_file(conn: &mut PoolConnection<Postgres>, storage: &ProjectStore, user_id: Uuid, input: Value) -> Result<String, String> {
    let project_id = parse_project_id(&input)?;
    let path = str_field(&input, "path")?;
    let res = read_file_typed(&mut **conn, storage, CodeContext::new(project_id, user_id), path).await?;
    Ok(res.format_for_agent(path))
}

pub async fn delete_file_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    path: &str,
) -> Result<FileDeleteResult, String> {
    verify_project_access(conn, ctx).await?;
    let mut held = hold_files(conn, ctx.project_id).await?;
    refuse_unseen(&mut held, ctx.project_id, &[path]).await?;
    let previous_content = storage.get_bytes(&project_file_key(ctx.project_id, path)).await.ok().flatten().and_then(as_text);
    let existed = remove_file(&mut held, storage, ctx.project_id, path).await?;
    bump_files_version(&mut held, ctx.project_id).await.map_err(|e| e.to_string())?;
    held.commit().await.map_err(|e| e.to_string())?;
    Ok(FileDeleteResult {
        path: path.to_string(),
        previous_content,
        existed,
    })
}

pub async fn delete_file(
    conn: &mut PoolConnection<Postgres>,
    storage: &ProjectStore,
    user_id: Uuid,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let path = str_field(&input, "path")?;
    let deleted = delete_file_typed(&mut **conn, storage, CodeContext::new(project_id, user_id), path).await?;
    Ok(ToolOutcome {
        display_text: format!("🗑️ Deleted `{}`", deleted.path),
        block: Some(ContentBlock::FileDelete {
            project_id,
            path: deleted.path,
            previous_content: deleted.previous_content,
        }),
        media: Vec::new(),
    })
}

pub async fn list_files_typed(conn: &mut PgConnection, ctx: CodeContext) -> Result<FileListing, String> {
    verify_project_access(conn, ctx).await?;
    let stack: String = sqlx::query_scalar("SELECT stack FROM projects WHERE id = $1")
        .bind(ctx.project_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, i32)> = sqlx::query_as("SELECT path, size_bytes FROM project_files WHERE project_id = $1 ORDER BY path")
        .bind(ctx.project_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    Ok(FileListing {
        stack,
        files: rows
            .into_iter()
            .map(|(path, size_bytes)| ProjectFileEntry { path, size_bytes })
            .collect(),
    })
}

pub async fn list_files(conn: &mut PoolConnection<Postgres>, user_id: Uuid, input: Value) -> Result<String, String> {
    let project_id = parse_project_id(&input)?;
    let listing = list_files_typed(&mut **conn, CodeContext::new(project_id, user_id)).await?;
    Ok(listing.format_for_agent())
}

struct Sought {
    text: String,
    pattern: Option<Regex>,
    words: Vec<String>,
}

impl Sought {
    fn new(query: &str) -> Result<Self, String> {
        let words: Vec<String> = query.split('|').map(|word| word.trim().to_lowercase()).filter(|word| !word.is_empty()).collect();
        if words.is_empty() {
            return Err("query is empty".to_string());
        }
        let tidy = query.split('|').map(str::trim).filter(|word| !word.is_empty()).collect::<Vec<_>>().join("|");
        let pattern = RegexBuilder::new(&tidy).case_insensitive(true).build().ok();
        Ok(Self { text: query.trim().to_lowercase(), pattern, words })
    }

    fn is_in(&self, line: &str) -> bool {
        let lower = line.to_lowercase();
        lower.contains(&self.text)
            || match &self.pattern {
                Some(pattern) => pattern.is_match(line),
                None => self.words.iter().any(|word| lower.contains(word)),
            }
    }
}

pub async fn search_files_typed(
    conn: &mut PgConnection,
    storage: &ProjectStore,
    ctx: CodeContext,
    req: SearchFilesRequest,
) -> Result<SearchFilesResult, String> {
    use futures_util::stream::{self, StreamExt};

    verify_project_access(conn, ctx).await?;
    let sought = Sought::new(&req.query)?;
    let prefix = req.path_prefix.unwrap_or_default();
    let prefix = prefix.trim_end_matches('/');
    let paths: Vec<String> = sqlx::query_scalar(
        "SELECT path FROM project_files WHERE project_id = $1 AND ($2 = '' OR path = $2 OR path LIKE $2 || '/%') \
         AND path NOT LIKE '%.lock' AND path <> 'package-lock.json' ORDER BY path LIMIT $3",
    )
    .bind(ctx.project_id)
    .bind(prefix)
    .bind(SEARCH_MAX_FILES)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| e.to_string())?;

    let mut matches = Vec::new();
    let mut bodies = stream::iter(paths)
        .map(|path| async move {
            let res = read_body(storage, ctx.project_id, &path).await;
            (path, res)
        })
        .buffered(16);

    'files: while let Some((path, res)) = bodies.next().await {
        let Some(FileBody::Text(content)) = res? else {
            continue;
        };
        for (n, line) in content.lines().enumerate() {
            if sought.is_in(line) {
                let line = line.trim();
                let shown: String = line.chars().take(200).collect();
                matches.push(SearchMatch { path: path.clone(), line: n + 1, text: shown });
                if matches.len() >= SEARCH_MAX_MATCHES {
                    break 'files;
                }
            }
        }
    }
    let truncated = matches.len() >= SEARCH_MAX_MATCHES;
    Ok(SearchFilesResult { matches, truncated })
}

pub async fn search_files(conn: &mut PoolConnection<Postgres>, storage: &ProjectStore, user_id: Uuid, input: Value) -> Result<String, String> {
    let project_id = parse_project_id(&input)?;
    let query = str_field(&input, "query")?.to_string();
    let path_prefix = input.get("path_prefix").and_then(|v| v.as_str()).map(str::to_string);
    let result = search_files_typed(
        &mut **conn,
        storage,
        CodeContext::new(project_id, user_id),
        SearchFilesRequest { query, path_prefix },
    )
    .await?;
    Ok(result.format_for_agent())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_must_be_plain_and_relative() {
        assert!(validate_path("/etc/passwd").is_err());
        assert!(validate_path("../secret").is_err());
        assert!(validate_path("a/../b").is_err());
        assert!(validate_path("a//b").is_err());
        assert!(validate_path("a\\b").is_err());
        assert!(validate_path("").is_err());
        assert!(validate_path("node_modules/x/index.js").is_err());
        assert!(validate_path("src/routes/+page.svelte").is_ok());
        assert!(validate_path(".gitignore").is_ok());
    }

    #[test]
    fn content_types_follow_the_extension() {
        for (path, expected) in [
            ("index.html", "text/html"),
            ("a.htm", "text/html"),
            ("app.css", "text/css"),
            ("main.mjs", "application/javascript"),
            ("data.json", "application/json"),
            ("logo.svg", "image/svg+xml"),
            ("README.md", "text/markdown"),
            ("logo.png", "image/png"),
            ("photo.jpeg", "image/jpeg"),
            ("photo.jpg", "image/jpeg"),
            ("a.gif", "image/gif"),
            ("a.webp", "image/webp"),
            ("a.avif", "image/avif"),
            ("favicon.ico", "image/x-icon"),
            ("a.bmp", "image/bmp"),
            ("f.woff", "font/woff"),
            ("f.woff2", "font/woff2"),
            ("f.ttf", "font/ttf"),
            ("f.otf", "font/otf"),
            ("s.mp3", "audio/mpeg"),
            ("s.wav", "audio/wav"),
            ("s.ogg", "audio/ogg"),
            ("v.mp4", "video/mp4"),
            ("v.webm", "video/webm"),
            ("doc.pdf", "application/pdf"),
            ("a.zip", "application/zip"),
            ("m.wasm", "application/wasm"),
            ("Makefile", "text/plain"),
        ] {
            assert_eq!(guess_content_type(path), expected, "{path}");
        }
    }

    #[test]
    fn only_utf8_without_nul_bytes_is_text() {
        assert_eq!(as_text(b"<svg/>".to_vec()).as_deref(), Some("<svg/>"));
        assert_eq!(as_text(vec![0x89, 0x50, 0x4e, 0x47]), None);
        assert_eq!(as_text(b"a\0b".to_vec()), None);
    }

    #[test]
    fn the_binary_note_says_what_the_file_is_and_how_to_use_it() {
        let note = binary_note("static/logo.png", 1500);
        assert!(note.starts_with("static/logo.png is a binary file (2 KB, image/png)"), "{note}");
        assert!(note.contains("Use it by its path"), "{note}");
    }
}
