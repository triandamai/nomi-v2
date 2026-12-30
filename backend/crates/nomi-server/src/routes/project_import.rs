//! Bringing existing code into a project: a zip archive the person uploads, or a GitHub
//! repository (private ones with the person's connected GitHub). The files land in the project
//! as if Koda had written them, its stack is read from package.json, and the open project page
//! picks them up.

use std::io::Read;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_agent_coding::files::MAX_BINARY_FILE_BYTES;
use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, ApiError};

/// The biggest archive accepted.
pub const MAX_ARCHIVE_BYTES: usize = 50 * 1024 * 1024;
const MAX_FILES: usize = 2000;
/// Larger text files are skipped (lock files rarely need editing in the project).
const MAX_FILE_BYTES: usize = 1024 * 1024;

#[derive(Serialize, Debug, PartialEq)]
pub struct ImportResult {
    pub imported: usize,
    /// Paths left out: folders that are never sent (node_modules, .git, build output), binary
    /// files and files over 1 MB.
    pub skipped: usize,
    pub stack: String,
}

/// The files of a zip, text and binary (images, fonts), with a top folder every path shares
/// removed (GitHub's `repo-main/`).
pub fn read_archive(bytes: &[u8]) -> Result<(Vec<(String, Vec<u8>)>, usize), String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "that isn't a zip file".to_string())?;
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut skipped = 0;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| format!("the archive is damaged: {e}"))?;
        if file.is_dir() {
            continue;
        }
        let Some(path) = file.enclosed_name().map(|p| p.to_string_lossy().replace('\\', "/")) else {
            skipped += 1;
            continue;
        };
        if file.size() as usize > MAX_BINARY_FILE_BYTES {
            skipped += 1;
            continue;
        }
        let mut content = Vec::with_capacity(file.size() as usize);
        if (&mut file).take(MAX_BINARY_FILE_BYTES as u64 + 1).read_to_end(&mut content).is_err() || content.len() > MAX_BINARY_FILE_BYTES {
            skipped += 1;
            continue;
        }
        entries.push((path, content));
        if entries.len() > MAX_FILES * 4 {
            return Err(format!("the archive has too many files (at most {MAX_FILES})"));
        }
    }
    // One folder holding everything: strip it.
    let prefix = entries.first().and_then(|(p, _)| p.split_once('/').map(|(top, _)| format!("{top}/")));
    let strip = prefix.filter(|prefix| entries.iter().all(|(p, _)| p.starts_with(prefix.as_str())));

    let mut files = Vec::new();
    for (path, content) in entries {
        let path = match &strip {
            Some(prefix) => path[prefix.len()..].to_string(),
            None => path,
        };
        if path.is_empty() || nomi_shipyard::bundle::excluded(&path) || path.split('/').any(|part| part == ".DS_Store" || part == "__MACOSX") {
            skipped += 1;
            continue;
        }
        // Text is held to the source-file limit; binaries (images, fonts) to the larger one.
        if content.len() > MAX_FILE_BYTES && std::str::from_utf8(&content).is_ok_and(|text| !text.contains('\0')) {
            skipped += 1;
            continue;
        }
        files.push((path, content));
    }
    if files.len() > MAX_FILES {
        return Err(format!("the archive has too many files (at most {MAX_FILES})"));
    }
    if files.is_empty() {
        return Err("there's no code in that archive".to_string());
    }
    Ok((files, skipped))
}

/// [`detect_stack`] over files as they came out of an archive.
pub fn detect_stack_of(files: &[(String, Vec<u8>)]) -> &'static str {
    let package = files.iter().find(|(p, _)| p == "package.json").and_then(|(_, c)| std::str::from_utf8(c).ok()).unwrap_or_default();
    detect_stack(&[("package.json".to_string(), package.to_string())])
}

/// The stack a project is built with, read from its files.
pub fn detect_stack(files: &[(String, String)]) -> &'static str {
    let package = files.iter().find(|(p, _)| p == "package.json").map(|(_, c)| c.as_str()).unwrap_or_default();
    if package.contains("@sveltejs/kit") {
        "sveltekit"
    } else if package.contains("\"astro\"") {
        "astro"
    } else if package.contains("\"vue\"") {
        "vue"
    } else if package.contains("\"react\"") {
        "react"
    } else if package.contains("\"svelte\"") {
        "svelte"
    } else {
        "static"
    }
}

/// 402 when writing `len` bytes at `path` would take the project owner over their plan's storage.
async fn refuse_over_storage(conn: &mut sqlx::PgConnection, project_id: Uuid, path: &str, len: usize) -> Result<(), ApiError> {
    nomi_usage::entitlements::check_file_write(conn, project_id, path, len as i64)
        .await
        .map_err(internal("failed to import the code"))?
        .map_err(|hit| (StatusCode::PAYMENT_REQUIRED, hit.message()))
}

async fn clear_untouched_scaffold(
    conn: &mut sqlx::PgConnection,
    storage: &nomi_storage::ProjectStore,
    project_id: Uuid,
) -> Result<(), sqlx::Error> {
    crate::routes::projects::wait_for_pending_seed(project_id).await;
    let is_untouched: bool = sqlx::query_scalar(
        "SELECT version = 0 AND template IS NOT NULL FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or(false);
    if !is_untouched {
        return Ok(());
    }
    let paths: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1")
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?;
    for path in paths {
        let _ = nomi_agent_coding::files::remove_file(&mut *conn, storage, project_id, &path).await;
    }
    sqlx::query("UPDATE projects SET template = NULL WHERE id = $1")
        .bind(project_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

async fn import_files(state: &AppState, project_id: Uuid, files: Vec<(String, Vec<u8>)>, skipped: usize) -> Result<ImportResult, ApiError> {
    let stack = detect_stack_of(&files);
    let mut conn = state.pool.acquire().await.map_err(internal("failed to import the code"))?;
    clear_untouched_scaffold(&mut conn, &state.project_storage, project_id)
        .await
        .map_err(internal("failed to import the code"))?;
    let mut imported = 0;
    let mut skipped = skipped;
    for (path, content) in &files {
        refuse_over_storage(&mut conn, project_id, path, content.len()).await?;
        match nomi_agent_coding::files::save_bytes(&mut conn, &state.project_storage, project_id, path, content).await {
            Ok(_) => imported += 1,
            Err(e) => {
                tracing::debug!(%path, error = %e, "skipped an imported file");
                skipped += 1;
            }
        }
    }
    sqlx::query("UPDATE projects SET stack = $2 WHERE id = $1")
        .bind(project_id)
        .bind(stack)
        .execute(&mut *conn)
        .await
        .map_err(internal("failed to import the code"))?;
    nomi_agent_coding::files::bump_files_version(&mut conn, project_id).await.map_err(internal("failed to import the code"))?;
    Ok(ImportResult { imported, skipped, stack: stack.to_string() })
}

/// `POST /api/projects/:id/import` with the zip as the body (`application/zip`, up to 50 MB).
pub async fn import_archive(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<ImportResult>, ApiError> {
    crate::routes::deploy::require_builder(&state.pool, project_id, claims.sub).await?;
    let content_type = headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if !content_type.is_empty() && !content_type.contains("zip") && !content_type.contains("octet-stream") {
        return Err((StatusCode::UNSUPPORTED_MEDIA_TYPE, "send a .zip archive".to_string()));
    }
    let (files, skipped) = read_archive(&body).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    Ok(Json(import_files(&state, project_id, files, skipped).await?))
}

/// How [`ImportedFile::content`] is written when the file isn't text.
const BASE64_ENCODING: &str = "base64";

#[derive(Deserialize)]
pub struct ImportedFile {
    pub path: String,
    /// The text, or for a binary file (an image, a font) its bytes in base64.
    pub content: String,
    /// `"base64"` for a binary file; left out for text.
    #[serde(default)]
    pub encoding: Option<String>,
}

#[derive(Deserialize)]
pub struct FilesBatch {
    pub files: Vec<ImportedFile>,
    /// The last batch: the stack is read and the project picks the files up.
    #[serde(default)]
    pub finish: bool,
}

/// `POST /api/projects/:id/import/files`: files the browser unpacked from an archive, a batch
/// at a time (the web app's request size limit is small).
pub async fn import_batch(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(batch): Json<FilesBatch>,
) -> Result<Json<ImportResult>, ApiError> {
    crate::routes::deploy::require_builder(&state.pool, project_id, claims.sub).await?;
    if batch.files.len() > 500 {
        return Err((StatusCode::BAD_REQUEST, "send at most 500 files at a time".to_string()));
    }
    let mut conn = state.pool.acquire().await.map_err(internal("failed to import the code"))?;
    clear_untouched_scaffold(&mut conn, &state.project_storage, project_id)
        .await
        .map_err(internal("failed to import the code"))?;
    let mut imported = 0;
    let mut skipped = 0;
    for file in &batch.files {
        let path = file.path.trim_start_matches('/');
        if nomi_shipyard::bundle::excluded(path) {
            skipped += 1;
            continue;
        }
        let saved = match file.encoding.as_deref() {
            None if file.content.len() > MAX_FILE_BYTES => {
                skipped += 1;
                continue;
            }
            None => {
                refuse_over_storage(&mut conn, project_id, path, file.content.len()).await?;
                nomi_agent_coding::files::save_file(&mut conn, &state.project_storage, project_id, path, &file.content).await
            }
            Some(BASE64_ENCODING) => {
                use base64::Engine as _;
                match base64::engine::general_purpose::STANDARD.decode(file.content.as_bytes()) {
                    Ok(bytes) => {
                        refuse_over_storage(&mut conn, project_id, path, bytes.len()).await?;
                        nomi_agent_coding::files::save_bytes(&mut conn, &state.project_storage, project_id, path, &bytes).await
                    }
                    Err(_) => Err("content isn't valid base64".to_string()),
                }
            }
            Some(_) => Err("unknown encoding".to_string()),
        };
        match saved {
            Ok(_) => imported += 1,
            Err(_) => skipped += 1,
        }
    }
    let mut stack = String::new();
    if batch.finish {
        let package = state
            .project_storage
            .get_object(&nomi_agent_coding::project_file_key(project_id, "package.json"))
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        let has_index: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project_files WHERE project_id = $1 AND path = 'index.html')")
            .bind(project_id)
            .fetch_one(&mut *conn)
            .await
            .map_err(internal("failed to import the code"))?;
        let mut probe = vec![("package.json".to_string(), package)];
        if has_index {
            probe.push(("index.html".to_string(), String::new()));
        }
        stack = detect_stack(&probe).to_string();
        sqlx::query("UPDATE projects SET stack = $2 WHERE id = $1")
            .bind(project_id)
            .bind(&stack)
            .execute(&mut *conn)
            .await
            .map_err(internal("failed to import the code"))?;
    }
    nomi_agent_coding::files::bump_files_version(&mut conn, project_id).await.map_err(internal("failed to import the code"))?;
    Ok(Json(ImportResult { imported, skipped, stack }))
}

#[derive(Deserialize)]
pub struct RepoRequest {
    /// `owner/repo` or a github.com URL.
    pub repo: String,
    /// A branch or tag; the default branch when left out.
    #[serde(rename = "ref")]
    pub git_ref: Option<String>,
}

/// `owner/repo` from what the person pasted; only public github.com repositories.
pub fn parse_repo(input: &str) -> Option<(String, String)> {
    let trimmed = input.trim().trim_end_matches('/').trim_end_matches(".git");
    let path = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
        .or_else(|| trimmed.strip_prefix("github.com/"))
        .unwrap_or(trimmed);
    let mut parts = path.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    let valid = |s: &str| !s.is_empty() && s.len() <= 100 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    (valid(owner) && valid(repo) && !owner.starts_with('.') && !repo.starts_with('.')).then(|| (owner.to_string(), repo.to_string()))
}

/// How long GitHub gets to start sending a repository.
const DOWNLOAD_TIMEOUT_SECS: u64 = 120;

async fn download(http: &reqwest::Client, url: &str, token: Option<&str>) -> Result<reqwest::Response, ApiError> {
    let mut request = http
        .get(url)
        .header("user-agent", "nomi")
        .header("accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(DOWNLOAD_TIMEOUT_SECS));
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    request.send().await.map_err(|_| (StatusCode::BAD_GATEWAY, "GitHub couldn't be reached".to_string()))
}

/// `GET /api/projects/:id/import/review`: what Koda found in the project's files after an import
/// (stack, build, tests, data, the secrets its `.env.example` names that the project lacks, and
/// the steps Nomi will take). Worked out from the files; anyone who can open the project reads it.
pub async fn review(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(project_id): Path<Uuid>) -> Result<Json<crate::import_review::ImportReview>, ApiError> {
    crate::routes::deploy::project_role(&state.pool, project_id, claims.sub).await?;
    let paths: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 ORDER BY path")
        .bind(project_id)
        .fetch_all(&state.pool)
        .await
        .map_err(internal("failed to read the project's files"))?;
    let mut contents = Vec::new();
    for name in crate::import_review::KEY_FILES {
        if paths.iter().any(|p| p == name) {
            if let Some(bytes) = state.project_storage.get_bytes(&nomi_agent_coding::project_file_key(project_id, name)).await.map_err(internal("failed to read the project's files"))? {
                contents.push((name.to_string(), bytes));
            }
        }
    }
    let secrets = crate::routes::project_secrets::names(&state.pool, project_id).await?;
    Ok(Json(crate::import_review::review(&paths, &contents, &secrets)))
}

/// `POST /api/projects/:id/import/github` `{ repo, ref? }`: downloads a repository: with the
/// person's connected GitHub when they have one (private repositories too), else a public one.
pub async fn import_github(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<RepoRequest>,
) -> Result<Json<ImportResult>, ApiError> {
    crate::routes::deploy::require_builder(&state.pool, project_id, claims.sub).await?;
    let (owner, repo) = parse_repo(&req.repo).ok_or((StatusCode::BAD_REQUEST, "use owner/repo or a github.com link".to_string()))?;
    let git_ref = req.git_ref.as_deref().map(str::trim).filter(|r| !r.is_empty());
    if git_ref.is_some_and(|r| !r.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))) {
        return Err((StatusCode::BAD_REQUEST, "that branch name isn't valid".to_string()));
    }
    let url = match git_ref {
        Some(r) => format!("{}/repos/{owner}/{repo}/zipball/{r}", crate::github::api_base()),
        None => format!("{}/repos/{owner}/{repo}/zipball", crate::github::api_base()),
    };
    // The person's GitHub opens private repositories; a public one comes in without it, so a
    // token GitHub has stopped accepting is set aside rather than failing the import.
    let token = crate::routes::github::usable_token(&state, claims.sub).await?;
    let mut response = download(&state.http_client, &url, token.as_deref()).await?;
    if token.is_some() && response.status().as_u16() == 401 {
        crate::routes::github::mark_expired(&state.pool, claims.sub).await?;
        response = download(&state.http_client, &url, None).await?;
    }
    match response.status().as_u16() {
        200 => {}
        404 if token.is_some() => return Err((StatusCode::NOT_FOUND, "that repository wasn't found, or the connected GitHub can't see it".to_string())),
        404 => return Err((StatusCode::NOT_FOUND, "that repository wasn't found, or it's private; connect GitHub to import a private one".to_string())),
        403 | 429 => return Err((StatusCode::TOO_MANY_REQUESTS, "GitHub is limiting requests; try again in a few minutes".to_string())),
        _ => return Err((StatusCode::BAD_GATEWAY, "GitHub couldn't send the repository".to_string())),
    }
    if response.content_length().is_some_and(|n| n as usize > MAX_ARCHIVE_BYTES) {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "that repository is over 50 MB".to_string()));
    }
    let bytes = response.bytes().await.map_err(|_| (StatusCode::BAD_GATEWAY, "the download was cut off".to_string()))?;
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "that repository is over 50 MB".to_string()));
    }
    let (files, skipped) = read_archive(&bytes).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    Ok(Json(import_files(&state, project_id, files, skipped).await?))
}

#[derive(Deserialize)]
pub struct UrlImportRequest {
    pub url: String,
    #[serde(default)]
    pub path: Option<String>,
}

fn is_disallowed_host(host: &str) -> bool {
    let lower = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if lower.is_empty() || lower == "localhost" || lower.ends_with(".localhost") || lower.ends_with(".local") || lower.ends_with(".internal") {
        return true;
    }
    if let Ok(ip) = lower.trim_matches(|c| c == '[' || c == ']').parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_private() || v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() || v4.is_broadcast() || v4.is_multicast()
            }
            std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || v6.is_unique_local() || v6.is_unicast_link_local(),
        };
    }
    false
}

/// Validates an external http(s) URL and rewrites GitHub blob URLs to raw.githubusercontent.com.
pub fn normalize_import_url(raw: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(raw.trim()).map_err(|_| "enter a valid http or https link".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("only http and https links are supported".to_string());
    }
    let host = parsed.host_str().ok_or_else(|| "link is missing a host".to_string())?;
    if is_disallowed_host(host) {
        return Err("that link host isn't allowed".to_string());
    }
    if host.eq_ignore_ascii_case("github.com") {
        let segs: Vec<&str> = parsed.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
        if segs.len() >= 5 && segs[2] == "blob" {
            let rewritten = format!("https://raw.githubusercontent.com/{}/{}/{}/{}", segs[0], segs[1], segs[3], segs[4..].join("/"));
            return reqwest::Url::parse(&rewritten).map_err(|_| "couldn't read that GitHub link".to_string());
        }
    }
    Ok(parsed)
}

pub fn default_path_from_url(url: &reqwest::Url) -> String {
    url.path_segments()
        .and_then(|s| s.filter(|p| !p.is_empty()).next_back())
        .map(|seg| seg.trim().to_string())
        .filter(|seg| !seg.is_empty() && !seg.contains(".."))
        .unwrap_or_else(|| "imported.txt".to_string())
}

fn is_bare_github_repo_url(raw: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(raw.trim()) else {
        return false;
    };
    if !parsed.host_str().is_some_and(|h| h.eq_ignore_ascii_case("github.com")) {
        return false;
    }
    let segs: Vec<&str> = parsed.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    segs.len() == 2
}

/// `POST /api/projects/:id/import/url` `{ url, path? }`: imports a file, zip archive, or GitHub repo from a link.
pub async fn import_url(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UrlImportRequest>,
) -> Result<Json<ImportResult>, ApiError> {
    if is_bare_github_repo_url(&req.url) {
        return import_github(
            State(state),
            AuthClaims(claims),
            Path(project_id),
            Json(RepoRequest { repo: req.url, git_ref: None }),
        )
        .await;
    }
    crate::routes::deploy::require_builder(&state.pool, project_id, claims.sub).await?;
    let url = normalize_import_url(&req.url).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let response = state
        .http_client
        .get(url.as_str())
        .header("user-agent", "nomi")
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .await
        .map_err(|_| (StatusCode::BAD_GATEWAY, "couldn't reach that link".to_string()))?;
    match response.status().as_u16() {
        200..=299 => {}
        404 => return Err((StatusCode::NOT_FOUND, "that link wasn't found".to_string())),
        status => return Err((StatusCode::BAD_GATEWAY, format!("that link answered with HTTP {status}"))),
    }
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let is_zip = content_type.contains("zip") || url.path().to_ascii_lowercase().ends_with(".zip");
    let max_bytes = if is_zip { MAX_ARCHIVE_BYTES } else { MAX_BINARY_FILE_BYTES };
    if response.content_length().is_some_and(|n| n as usize > max_bytes) {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "that file is too large to import".to_string()));
    }
    let bytes = response.bytes().await.map_err(|_| (StatusCode::BAD_GATEWAY, "the download was cut off".to_string()))?;
    if bytes.len() > max_bytes {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "that file is too large to import".to_string()));
    }
    if is_zip {
        let (files, skipped) = read_archive(&bytes).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
        return Ok(Json(import_files(&state, project_id, files, skipped).await?));
    }
    let target_path = req
        .path
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_path_from_url(&url));
    nomi_agent_coding::validate_path(&target_path).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let mut conn = state.pool.acquire().await.map_err(internal("failed to import the code"))?;
    refuse_over_storage(&mut conn, project_id, &target_path, bytes.len()).await?;
    nomi_agent_coding::files::save_bytes(&mut conn, &state.project_storage, project_id, &target_path, &bytes)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    nomi_agent_coding::files::bump_files_version_by(&mut conn, project_id, claims.sub)
        .await
        .map_err(internal("failed to import the code"))?;
    let stack: String = sqlx::query_scalar("SELECT stack FROM projects WHERE id = $1")
        .bind(project_id)
        .fetch_one(&mut *conn)
        .await
        .unwrap_or_else(|_| "static".to_string());
    Ok(Json(ImportResult { imported: 1, skipped: 0, stack }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, content) in files {
            writer.start_file(*path, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn strips_the_shared_top_folder_and_skips_what_never_belongs() {
        let bytes = zip_of(&[
            ("app-main/package.json", br#"{"devDependencies":{"@sveltejs/kit":"^2"}}"#),
            ("app-main/src/routes/+page.svelte", b"<h1>hi</h1>"),
            ("app-main/node_modules/x/index.js", b"x"),
            ("app-main/.env", b"SECRET=1"),
            ("app-main/static/logo.png", b"\x89PNG\0\0"),
        ]);
        let (files, skipped) = read_archive(&bytes).unwrap();
        let paths: Vec<_> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["package.json", "src/routes/+page.svelte", "static/logo.png"]);
        assert_eq!(files[2].1, b"\x89PNG\0\0");
        assert_eq!(skipped, 2);
        assert_eq!(detect_stack_of(&files), "sveltekit");
    }

    #[test]
    fn keeps_paths_when_there_is_no_single_top_folder() {
        let bytes = zip_of(&[("index.html", b"<p>a</p>"), ("css/site.css", b"p{}")]);
        let (files, _) = read_archive(&bytes).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(detect_stack_of(&files), "static");
        assert!(read_archive(b"not a zip").is_err());
    }

    #[test]
    fn repos_are_owner_and_name_on_github_only() {
        assert_eq!(parse_repo("triandamai/nomi-v2"), Some(("triandamai".into(), "nomi-v2".into())));
        assert_eq!(parse_repo("https://github.com/sveltejs/kit.git"), Some(("sveltejs".into(), "kit".into())));
        assert_eq!(parse_repo("https://github.com/a/b/tree/main"), Some(("a".into(), "b".into())));
        assert_eq!(parse_repo("https://gitlab.com/a/b"), None);
        assert_eq!(parse_repo("../etc"), None);
        assert_eq!(parse_repo("a"), None);
    }

    #[test]
    fn normalizes_import_urls_and_blocks_private_hosts() {
        let blob = normalize_import_url("https://github.com/acme/demo/blob/main/src/app.ts").unwrap();
        assert_eq!(blob.as_str(), "https://raw.githubusercontent.com/acme/demo/main/src/app.ts");
        assert_eq!(default_path_from_url(&blob), "app.ts");

        assert!(normalize_import_url("http://127.0.0.1/secret.txt").is_err());
        assert!(normalize_import_url("http://localhost:8080/a.js").is_err());
        assert!(normalize_import_url("http://10.0.0.1/internal").is_err());
        assert!(normalize_import_url("file:///etc/passwd").is_err());
        assert!(is_bare_github_repo_url("https://github.com/acme/demo"));
        assert!(!is_bare_github_repo_url("https://github.com/acme/demo/blob/main/a.ts"));
    }
}
