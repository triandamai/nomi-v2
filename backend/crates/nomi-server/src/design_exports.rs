//! Exports of what Sora made: a deck's PDF or PowerPoint, a video's MP4. Asking for one queues it
//! (`design_exports`); the worker sends the version's files to Nomi's render service (`render/`,
//! the admin's `render` settings), which makes the file in a job of its own; the file goes to the
//! attachment store and the people who can open the chat download it for 30 days.
//!
//! What the render service says when a file can't be made (the deck has no slides, the video's
//! code didn't compile) is kept with the export and not tried again; a service that can't be
//! reached is tried again, a few times.

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use base64::Engine as _;
use chrono::{DateTime, Utc};
use nomi_agent_core::crew::DESIGN_AGENT_TYPE;
use nomi_agent_core::deck_runtime;
use nomi_agent_core::design_artifact::{self, ArtifactFile, Kind};
use nomi_auth::extractor::AuthClaims;
use nomi_storage::blob::BlobStore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::sessions::authorize_session_access;

/// How long a made export can be downloaded.
const KEEP_DAYS: i32 = 30;
/// How many times an export is tried when the render service can't be reached.
const MAX_ATTEMPTS: i32 = 3;
/// A render that started this long ago and never finished is started again.
const STUCK_MINUTES: i32 = 30;
/// The longest the worker waits for the render service: a video compiles, then renders.
const RENDER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(25 * 60);

/// A format an export can be in, and what it's made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Pptx,
    Mp4,
}

impl Format {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "pdf" => Some(Self::Pdf),
            "pptx" => Some(Self::Pptx),
            "mp4" => Some(Self::Mp4),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Pptx => "pptx",
            Self::Mp4 => "mp4",
        }
    }

    fn job_kind(self) -> &'static str {
        match self {
            Self::Pdf => "deck-pdf",
            Self::Pptx => "deck-pptx",
            Self::Mp4 => "video-mp4",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Self::Mp4 => "video/mp4",
        }
    }
}

/// Whether a version of `kind` with these files can be exported as `format`: a deck as a PDF or a
/// PowerPoint, a video Sora wrote with fframes (its crate's `src/lib.rs`) as an MP4.
pub fn exportable(kind: Kind, files: &[ArtifactFile], format: Format) -> Result<(), &'static str> {
    match (kind, format) {
        (Kind::Deck, Format::Pdf | Format::Pptx) => Ok(()),
        (Kind::Video, Format::Mp4) if files.iter().any(|f| f.path == VIDEO_ENTRY) => Ok(()),
        (Kind::Video, Format::Mp4) => Err("this video can't be made into an MP4"),
        (Kind::Deck, _) => Err("a deck exports as pdf or pptx"),
        (Kind::Video, _) => Err("a video exports as mp4"),
        _ => Err("only a deck or a video can be exported"),
    }
}

/// A video's crate root.
const VIDEO_ENTRY: &str = "src/lib.rs";

/// The files the render service gets: a deck with its runtime; a video's own modules and media.
fn job_files(format: Format, files: Vec<ArtifactFile>) -> Vec<ArtifactFile> {
    match format {
        Format::Pdf | Format::Pptx => deck_runtime::publishable_files(Kind::Deck, &files),
        Format::Mp4 => files
            .into_iter()
            .filter(|f| (f.path.starts_with("src/") && f.path.ends_with(".rs") && f.path != "src/main.rs") || f.path.starts_with("media/"))
            .collect(),
    }
}

/// A file name for the download: the title in lowercase words joined by dashes, then the version.
pub fn file_name(title: &str, version: i32, format: Format) -> String {
    let words: Vec<String> = title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let stem = if words.is_empty() { "export".to_string() } else { words.join("-").chars().take(60).collect() };
    format!("{stem}-v{version}.{}", format.name())
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("storage: {0}")]
    Storage(String),
}

/// Where the render service is and its token, when an admin (or the environment) set it up.
pub async fn render_service() -> Option<(String, String)> {
    let render = nomi_settings::config::current(&nomi_settings::config::RENDER).await;
    let get = |field: &str| render.get(field).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    Some((get("url")?.trim_end_matches('/').to_string(), get("token")?))
}

/// What came of one render.
enum Rendered {
    Made(Vec<u8>),
    /// The service couldn't make it, and won't on another try: why, and the program's own output.
    Refused(String, String),
    /// The service couldn't be reached or failed; worth another try.
    Unreachable(String),
}

async fn render(http: &reqwest::Client, format: Format, title: &str, files: Vec<ArtifactFile>) -> Rendered {
    let Some((url, token)) = render_service().await else { return Rendered::Unreachable("the render service isn't set up".to_string()) };
    let files: Vec<Value> = job_files(format, files)
        .into_iter()
        .map(|f| match f.content.strip_prefix(BASE64_PREFIX) {
            // A binary file Sora's tools kept as base64 travels as its bytes.
            Some(encoded) if base64::engine::general_purpose::STANDARD.decode(encoded).is_ok() => json!({ "path": f.path, "content": encoded, "encoding": "base64" }),
            _ => json!({ "path": f.path, "content": f.content }),
        })
        .collect();
    let body = json!({ "kind": format.job_kind(), "title": title, "files": files });
    let sent = http.post(format!("{url}/render")).bearer_auth(token).timeout(RENDER_TIMEOUT).json(&body).send().await;
    let response = match sent {
        Ok(response) => response,
        Err(e) => return Rendered::Unreachable(format!("the render service couldn't be reached: {e}")),
    };
    let status = response.status();
    if status.is_success() {
        return match response.bytes().await {
            Ok(bytes) => Rendered::Made(bytes.to_vec()),
            Err(e) => Rendered::Unreachable(format!("the render service's answer was cut short: {e}")),
        };
    }
    let said: Value = response.json().await.unwrap_or(Value::Null);
    let why = said["error"].as_str().unwrap_or("the render service failed").to_string();
    let log = said["log"].as_str().unwrap_or_default().to_string();
    if status == reqwest::StatusCode::UNPROCESSABLE_ENTITY || status == reqwest::StatusCode::BAD_REQUEST || status == reqwest::StatusCode::PAYLOAD_TOO_LARGE {
        Rendered::Refused(why, log)
    } else {
        Rendered::Unreachable(format!("{why} ({status})"))
    }
}

/// How a binary file is kept among a version's (text) files.
pub const BASE64_PREFIX: &str = "base64:";

/// Makes the oldest waiting export (or one whose render died). The export's id, or None when
/// nothing waits, or when there's no render service: then exports wait, keeping their tries.
pub async fn process_next(pool: &PgPool, blobs: &BlobStore, http: &reqwest::Client) -> Result<Option<Uuid>, ExportError> {
    if render_service().await.is_none() {
        return Ok(None);
    }
    let claimed: Option<(Uuid, Uuid, i32, String)> = sqlx::query_as(
        "UPDATE design_exports SET status = 'rendering', started_at = now(), attempts = attempts + 1 \
         WHERE id = (SELECT id FROM design_exports \
                     WHERE (status = 'pending' OR (status = 'rendering' AND started_at < now() - make_interval(mins => $1))) AND attempts < $2 \
                     ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1) \
         RETURNING id, session_id, version, format",
    )
    .bind(STUCK_MINUTES)
    .bind(MAX_ATTEMPTS)
    .fetch_optional(pool)
    .await?;
    let Some((id, session_id, version, format)) = claimed else { return Ok(None) };
    let format = Format::parse(&format).unwrap_or(Format::Pdf);
    let mut conn = pool.acquire().await?;
    let manifest = design_artifact::version(&mut conn, session_id, version).await?;
    let files = design_artifact::files(&mut conn, session_id, version).await?;
    drop(conn);
    let Some(manifest) = manifest else {
        fail(pool, id, "the version is gone", "").await?;
        return Ok(Some(id));
    };
    match render(http, format, &manifest.title, files).await {
        Rendered::Made(bytes) => {
            let key = format!("design-exports/{session_id}/{id}.{}", format.name());
            let size = bytes.len() as i64;
            blobs.put_bytes(&key, bytes, format.content_type()).await.map_err(|e| ExportError::Storage(e.to_string()))?;
            sqlx::query("UPDATE design_exports SET status = 'ready', blob_key = $2, size_bytes = $3, ready_at = now(), expires_at = now() + make_interval(days => $4), error = NULL, log = NULL WHERE id = $1")
                .bind(id)
                .bind(&key)
                .bind(size)
                .bind(KEEP_DAYS)
                .execute(pool)
                .await?;
        }
        Rendered::Refused(why, log) => fail(pool, id, &why, &log).await?,
        Rendered::Unreachable(why) => {
            tracing::warn!(export = %id, error = %why, "design export: render failed, will try again");
            sqlx::query("UPDATE design_exports SET status = CASE WHEN attempts >= $3 THEN 'failed' ELSE 'pending' END, error = $2 WHERE id = $1")
                .bind(id)
                .bind(&why)
                .bind(MAX_ATTEMPTS)
                .execute(pool)
                .await?;
        }
    }
    Ok(Some(id))
}

async fn fail(pool: &PgPool, id: Uuid, why: &str, log: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE design_exports SET status = 'failed', error = $2, log = NULLIF($3, '') WHERE id = $1")
        .bind(id)
        .bind(why)
        .bind(log)
        .execute(pool)
        .await
        .map(|_| ())
}

/// Removes exports that ran out (and failed ones a day old), with their files.
pub async fn expire(pool: &PgPool, blobs: &BlobStore) -> Result<usize, ExportError> {
    let gone: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, blob_key FROM design_exports WHERE (status = 'ready' AND expires_at < now()) OR (status = 'failed' AND created_at < now() - interval '1 day')",
    )
    .fetch_all(pool)
    .await?;
    for (id, key) in &gone {
        if let Some(key) = key {
            if let Err(e) = blobs.delete(key).await {
                tracing::warn!(error = %e, export = %id, "design export: its file couldn't be removed");
                continue;
            }
        }
        sqlx::query("DELETE FROM design_exports WHERE id = $1").bind(id).execute(pool).await?;
    }
    Ok(gone.len())
}

/// How often the worker looks for exports when none waited last time, and clears out old ones.
const IDLE: std::time::Duration = std::time::Duration::from_secs(5);
const EXPIRE_EVERY: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// The worker: makes waiting exports one after another, rests when none wait, and every hour
/// removes the ones that ran out. Several orchestrators can run it; each export is claimed once.
pub async fn run(pool: PgPool, http: reqwest::Client) {
    let mut expired_at: Option<tokio::time::Instant> = None;
    loop {
        // The store is read each time: an admin can change it while the server runs.
        let blobs = nomi_storage::blob::attachment_store();
        if expired_at.map_or(true, |at| at.elapsed() >= EXPIRE_EVERY) {
            expired_at = Some(tokio::time::Instant::now());
            match expire(&pool, &blobs).await {
                Ok(0) => {}
                Ok(gone) => tracing::info!(gone, "design exports: removed the ones that ran out"),
                Err(e) => tracing::warn!(error = %e, "design exports: couldn't remove the ones that ran out"),
            }
        }
        match process_next(&pool, &blobs, &http).await {
            Ok(Some(_)) => continue,
            Ok(None) => {}
            Err(e) => tracing::warn!(error = %e, "design exports: the worker failed, trying again shortly"),
        }
        tokio::time::sleep(IDLE).await;
    }
}

// --- Routes ------------------------------------------------------------------------------------

type Refused = (StatusCode, String);

fn refused(status: StatusCode, why: &str) -> Refused {
    (status, why.to_string())
}

fn unavailable(e: impl std::fmt::Display) -> Refused {
    tracing::error!(error = %e, "design exports: failed");
    refused(StatusCode::INTERNAL_SERVER_ERROR, "that didn't work, try again")
}

async fn access(state: &AppState, user_id: Uuid, session_id: Uuid) -> Result<(), Refused> {
    if !nomi_settings::config::agent_on(DESIGN_AGENT_TYPE).await {
        return Err(refused(StatusCode::NOT_FOUND, "not found"));
    }
    authorize_session_access(&state.pool, user_id, session_id).await.map_err(|(status, why)| refused(status, why))
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Export {
    pub id: Uuid,
    pub version: i32,
    pub format: String,
    pub status: String,
    pub size_bytes: Option<i64>,
    pub error: Option<String>,
    pub log: Option<String>,
    pub created_at: DateTime<Utc>,
    pub ready_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

const EXPORT_COLUMNS: &str = "id, version, format, status, size_bytes, error, log, created_at, ready_at, expires_at";

#[derive(Deserialize)]
pub struct ExportRequest {
    pub version: i32,
    pub format: String,
}

/// `POST /api/sessions/:id/design/exports` `{ version, format }`: queues the export (or gives back the
/// one already asked for; one that failed starts over).
pub async fn request(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(input): Json<ExportRequest>,
) -> Result<(StatusCode, Json<Export>), Refused> {
    access(&state, claims.sub, session_id).await?;
    let format = Format::parse(&input.format).ok_or_else(|| refused(StatusCode::UNPROCESSABLE_ENTITY, "format is pdf, pptx or mp4"))?;
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let manifest = design_artifact::version(&mut conn, session_id, input.version).await.map_err(unavailable)?.ok_or_else(|| refused(StatusCode::NOT_FOUND, "no such version"))?;
    let files = design_artifact::files(&mut conn, session_id, input.version).await.map_err(unavailable)?;
    exportable(manifest.kind, &files, format).map_err(|why| refused(StatusCode::UNPROCESSABLE_ENTITY, why))?;
    if render_service().await.is_none() {
        return Err(refused(StatusCode::SERVICE_UNAVAILABLE, "exports aren't available yet"));
    }
    let export: Export = sqlx::query_as(&format!(
        "INSERT INTO design_exports (session_id, version, format, requested_by) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (session_id, version, format) DO UPDATE SET \
           status = CASE WHEN design_exports.status = 'failed' THEN 'pending' ELSE design_exports.status END, \
           error = CASE WHEN design_exports.status = 'failed' THEN NULL ELSE design_exports.error END, \
           log = CASE WHEN design_exports.status = 'failed' THEN NULL ELSE design_exports.log END, \
           attempts = CASE WHEN design_exports.status = 'failed' THEN 0 ELSE design_exports.attempts END, \
           requested_by = EXCLUDED.requested_by \
         RETURNING {EXPORT_COLUMNS}"
    ))
    .bind(session_id)
    .bind(input.version)
    .bind(format.name())
    .bind(claims.sub)
    .fetch_one(&mut *conn)
    .await
    .map_err(unavailable)?;
    Ok((StatusCode::ACCEPTED, Json(export)))
}

#[derive(Serialize)]
pub struct ExportList {
    pub exports: Vec<Export>,
}

/// `GET /api/sessions/:id/design/exports`: the chat's exports, newest first.
pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(session_id): Path<Uuid>) -> Result<Json<ExportList>, Refused> {
    access(&state, claims.sub, session_id).await?;
    let exports = sqlx::query_as(&format!("SELECT {EXPORT_COLUMNS} FROM design_exports WHERE session_id = $1 ORDER BY created_at DESC"))
        .bind(session_id)
        .fetch_all(&state.pool)
        .await
        .map_err(unavailable)?;
    Ok(Json(ExportList { exports }))
}

/// `GET /api/sessions/:id/design/exports/:export_id/file`: the made file, as a download.
pub async fn download(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path((session_id, export_id)): Path<(Uuid, Uuid)>) -> Result<Response, Refused> {
    access(&state, claims.sub, session_id).await?;
    let ready: Option<(String, i32, String)> = sqlx::query_as(
        "SELECT blob_key, version, format FROM design_exports WHERE id = $1 AND session_id = $2 AND status = 'ready' AND expires_at > now() AND blob_key IS NOT NULL",
    )
    .bind(export_id)
    .bind(session_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(unavailable)?;
    let Some((key, version, format)) = ready else { return Err(refused(StatusCode::NOT_FOUND, "the export isn't ready")) };
    let format = Format::parse(&format).unwrap_or(Format::Pdf);
    let mut conn = state.pool.acquire().await.map_err(unavailable)?;
    let title = design_artifact::version(&mut conn, session_id, version).await.map_err(unavailable)?.map(|m| m.title).unwrap_or_default();
    drop(conn);
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&key)
        .await
        .map_err(unavailable)?
        .ok_or_else(|| refused(StatusCode::NOT_FOUND, "the export's file is gone"))?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, format.content_type())
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", file_name(&title, version, format)))
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from(bytes))
        .map_err(unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(paths: &[&str]) -> Vec<ArtifactFile> {
        paths.iter().map(|p| ArtifactFile { path: p.to_string(), content: String::new() }).collect()
    }

    #[test]
    fn a_download_is_named_after_its_title_and_version() {
        assert_eq!(file_name("Pitch for the bank!", 4, Format::Pdf), "pitch-for-the-bank-v4.pdf");
        assert_eq!(file_name("Promo · Bu Sri", 2, Format::Mp4), "promo-bu-sri-v2.mp4");
        assert_eq!(file_name("", 1, Format::Pptx), "export-v1.pptx");
    }

    #[test]
    fn a_video_sends_its_crate_and_media_and_never_its_own_command_line() {
        let sent = job_files(Format::Mp4, files(&["src/lib.rs", "src/main.rs", "src/a.rs", "media/f.ttf", "Cargo.toml", "build.rs", "index.html"]));
        assert_eq!(sent.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["src/lib.rs", "src/a.rs", "media/f.ttf"]);
    }

    #[test]
    fn only_a_deck_or_an_fframes_video_exports() {
        assert!(exportable(Kind::Deck, &[], Format::Pptx).is_ok());
        assert!(exportable(Kind::Video, &files(&["src/lib.rs"]), Format::Mp4).is_ok());
        assert!(exportable(Kind::Video, &files(&["index.html"]), Format::Mp4).is_err());
        assert!(exportable(Kind::Design, &[], Format::Pdf).is_err());
        assert!(exportable(Kind::Deck, &[], Format::Mp4).is_err());
    }
}
