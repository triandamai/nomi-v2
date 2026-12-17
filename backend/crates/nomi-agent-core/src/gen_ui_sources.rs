//! User-configured Generative UI sources (`gen_ui_sources`): a pasted markdown component catalog,
//! a documentation URL, or an `llms.txt` URL, fetched and cached on save.
//!
//! At most one source per user is selected at a time. When one is selected, its cached catalog is
//! folded into the system prompt of every agent participating in a turn.

use std::time::Duration;

use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use reqwest::{StatusCode, Url};
use serde::{Deserialize, Serialize};
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

pub const MAX_SOURCES_PER_USER: i64 = 20;
pub const MAX_NAME_LEN: usize = 80;
pub const MAX_CONTENT_BYTES: usize = 64 * 1024;
pub const MAX_DOWNLOAD_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PROMPT_CHARS: usize = 24_000;
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_REDIRECTS: usize = 5;
const USER_AGENT: &str = "NomiGenUISource/1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GenUiSourceKind {
    Markdown,
    Url,
    LlmsTxt,
}

impl GenUiSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Markdown => "markdown",
            Self::Url => "url",
            Self::LlmsTxt => "llms_txt",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "url" => Self::Url,
            "llms_txt" => Self::LlmsTxt,
            _ => Self::Markdown,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Markdown => "markdown catalog",
            Self::Url => "URL",
            Self::LlmsTxt => "llms.txt",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GenUiSource {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub kind: GenUiSourceKind,
    pub source_url: Option<String>,
    pub content: String,
    pub selected: bool,
    pub fetched_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

type SourceRow = (
    Uuid,
    Uuid,
    String,
    String,
    Option<String>,
    String,
    bool,
    Option<DateTime<Utc>>,
    DateTime<Utc>,
    DateTime<Utc>,
);

fn row_to_source(row: SourceRow) -> GenUiSource {
    GenUiSource {
        id: row.0,
        user_id: row.1,
        name: row.2,
        kind: GenUiSourceKind::from_db(&row.3),
        source_url: row.4,
        content: row.5,
        selected: row.6,
        fetched_at: row.7,
        created_at: row.8,
        updated_at: row.9,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("too many sources")]
    TooMany,
    #[error("source not found")]
    NotFound,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FetchError {
    #[error("invalid_url: {0}")]
    InvalidUrl(String),
    #[error("private_address")]
    PrivateAddress,
    #[error("fetch_failed: {0}")]
    FetchFailed(String),
    #[error("empty_content")]
    EmptyContent,
    #[error("unsupported_content: {0}")]
    UnsupportedContent(String),
}

/// Normalizes a URL for fetching. For `llms_txt`, bare origins or paths that do not already point
/// to a `.txt` or `.md` file automatically resolve to `<url>/llms.txt`.
pub fn normalize_source_url(kind: GenUiSourceKind, raw: &str) -> Result<Url, FetchError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(FetchError::InvalidUrl("URL is required".to_string()));
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut parsed = Url::parse(&with_scheme)
        .map_err(|_| FetchError::InvalidUrl("that isn't a valid web address".to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(FetchError::InvalidUrl("only http and https URLs are supported".to_string()));
    }
    if parsed.host_str().is_none() {
        return Err(FetchError::InvalidUrl("that web address has no host".to_string()));
    }
    if kind == GenUiSourceKind::LlmsTxt {
        let path = parsed.path().to_string();
        let lower = path.to_ascii_lowercase();
        let already_doc = lower.ends_with(".txt") || lower.ends_with(".md");
        if !already_doc {
            let base = path.trim_end_matches('/');
            let new_path = if base.is_empty() {
                "/llms.txt".to_string()
            } else {
                format!("{base}/llms.txt")
            };
            parsed.set_path(&new_path);
        }
    }
    Ok(parsed)
}

/// Truncates `text` to at most `max_bytes` UTF-8 bytes, breaking cleanly at a newline or word
/// boundary when possible.
pub fn truncate_bytes(text: &str, max_bytes: usize) -> (String, bool) {
    let trimmed = text.trim();
    if trimmed.len() <= max_bytes {
        return (trimmed.to_string(), false);
    }
    let mut end = max_bytes;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    let slice = &trimmed[..end];
    let cut = slice
        .rfind('\n')
        .or_else(|| slice.rfind(' '))
        .filter(|i| *i > max_bytes / 2)
        .unwrap_or(slice.len());
    (slice[..cut].trim_end().to_string(), true)
}

/// Extracts readable plain text from HTML by removing `<script>`, `<style>`, `<noscript>`, and
/// markup tags while preserving line breaks around block elements.
pub fn html_to_plain_text(html: &str) -> String {
    let mut cleaned = String::with_capacity(html.len() / 2);
    let bytes = html.as_bytes();
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let rest = &lower[i..];
            if let Some(skip_tag) = ["<script", "<style", "<noscript", "<svg"].iter().find(|t| rest.starts_with(*t)) {
                let close = format!("</{}", &skip_tag[1..]);
                if let Some(end_rel) = rest.find(&close) {
                    if let Some(gt) = rest[end_rel..].find('>') {
                        i += end_rel + gt + 1;
                        continue;
                    }
                }
            }
            if let Some(gt) = html[i..].find('>') {
                let tag = &lower[i + 1..i + gt];
                let tag_name = tag.trim_start_matches('/').split_whitespace().next().unwrap_or("");
                if matches!(
                    tag_name,
                    "p" | "div" | "br" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "section" | "article" | "pre"
                ) {
                    cleaned.push('\n');
                }
                i += gt + 1;
                continue;
            }
        }
        let ch = html[i..].chars().next().unwrap();
        cleaned.push(ch);
        i += ch.len_utf8();
    }

    let decoded = cleaned
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");

    let mut lines = Vec::new();
    let mut prev_blank = false;
    for raw_line in decoded.lines() {
        let line = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            if !prev_blank && !lines.is_empty() {
                lines.push(String::new());
                prev_blank = true;
            }
        } else {
            lines.push(line);
            prev_blank = false;
        }
    }
    lines.join("\n").trim().to_string()
}

fn redirect_allowed(from: &Url, to: &Url) -> bool {
    to.scheme() == "https" || (from.scheme() == "http" && to.scheme() == "http")
}

/// Fetches a URL or `llms.txt` source with SSRF protection, redirect validation, timeout, and
/// size capping. Returns `(resolved_url, cached_text)`.
pub async fn fetch_source_url(kind: GenUiSourceKind, raw_url: &str) -> Result<(String, String), FetchError> {
    let url = normalize_source_url(kind, raw_url)?;
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(FETCH_TIMEOUT)
        .build()
        .map_err(|e| FetchError::FetchFailed(e.to_string()))?;
    fetch_url_inner(&client, url, true).await
}

async fn fetch_url_inner(
    client: &reqwest::Client,
    mut url: Url,
    enforce_public_host: bool,
) -> Result<(String, String), FetchError> {
    for _ in 0..=MAX_REDIRECTS {
        if enforce_public_host {
            let host = url.host_str().unwrap_or_default().to_string();
            let port = url.port_or_known_default().unwrap_or(443);
            if let Err(reason) = nomi_tools_web::ensure_public_host(&host, port).await {
                if reason.to_ascii_lowercase().contains("private") || reason.to_ascii_lowercase().contains("local") {
                    return Err(FetchError::PrivateAddress);
                }
                return Err(FetchError::FetchFailed(reason));
            }
        }

        let response = client
            .get(url.clone())
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "text/markdown, text/plain, text/html, application/json;q=0.9, */*;q=0.5")
            .send()
            .await
            .map_err(|e| FetchError::FetchFailed(e.without_url().to_string()))?;

        let status = response.status();
        if status.is_redirection() {
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string();
            let next = url
                .join(&location)
                .map_err(|_| FetchError::FetchFailed("redirect without a valid destination".to_string()))?;
            if !redirect_allowed(&url, &next) {
                return Err(FetchError::FetchFailed("redirected away from https".to_string()));
            }
            url = next;
            continue;
        }

        if status == StatusCode::TOO_MANY_REQUESTS {
            return Err(FetchError::FetchFailed("rate limited by source host".to_string()));
        }
        if !status.is_success() {
            return Err(FetchError::FetchFailed(format!("source answered {status}")));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_html = content_type.contains("text/html") || content_type.contains("application/xhtml");
        let is_text = content_type.is_empty()
            || is_html
            || content_type.starts_with("text/")
            || content_type.contains("json")
            || content_type.contains("xml")
            || content_type.contains("yaml")
            || content_type.contains("javascript");
        if !is_text {
            return Err(FetchError::UnsupportedContent(content_type));
        }

        let mut bytes = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| FetchError::FetchFailed(e.without_url().to_string()))?;
            bytes.extend_from_slice(&chunk);
            if bytes.len() >= MAX_DOWNLOAD_BYTES {
                bytes.truncate(MAX_DOWNLOAD_BYTES);
                break;
            }
        }

        let raw_text = String::from_utf8_lossy(&bytes).into_owned();
        let extracted = if is_html {
            html_to_plain_text(&raw_text)
        } else {
            raw_text.trim().to_string()
        };
        if extracted.trim().is_empty() {
            return Err(FetchError::EmptyContent);
        }

        let (mut cached, truncated) = truncate_bytes(&extracted, MAX_CONTENT_BYTES);
        if truncated {
            cached.push_str("\n\n[Truncated to 64 KB cache limit]");
        }
        return Ok((url.to_string(), cached));
    }

    Err(FetchError::FetchFailed("too many redirects".to_string()))
}

/// Formats the user's active Gen UI source for injection into every agent's system prompt.
pub fn prompt_block(source: &GenUiSource) -> Option<String> {
    let trimmed = source.content.trim();
    if trimmed.is_empty() {
        return None;
    }
    let total_chars = trimmed.chars().count();
    let body = if total_chars > MAX_PROMPT_CHARS {
        let cut: String = trimmed.chars().take(MAX_PROMPT_CHARS).collect();
        let at = cut.rfind('\n').filter(|i| *i > MAX_PROMPT_CHARS / 2).unwrap_or(cut.len());
        format!("{}\n\n[Truncated for prompt budget]", cut[..at].trim_end())
    } else {
        trimmed.to_string()
    };
    let origin = source
        .source_url
        .as_deref()
        .map(|u| format!(" ({u})"))
        .unwrap_or_default();
    Some(format!(
        "Active Generative UI source — \"{}\" [{}{}]:\n\
         When designing, describing, or generating UI components, layouts, or frontend code, prefer the components, tokens, APIs, and patterns from this catalog:\n\n\
         <gen_ui_source name=\"{}\" kind=\"{}\">\n{}\n</gen_ui_source>",
        source.name,
        source.kind.label(),
        origin,
        source.name.replace('"', "'"),
        source.kind.as_str(),
        body,
    ))
}

/// Lists all Gen UI sources belonging to `user_id`, newest first.
pub async fn list<'c, E: PgExecutor<'c>>(executor: E, user_id: Uuid) -> Result<Vec<GenUiSource>, sqlx::Error> {
    let rows: Vec<SourceRow> = sqlx::query_as(
        "SELECT id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at \
         FROM gen_ui_sources WHERE user_id = $1 ORDER BY selected DESC, updated_at DESC",
    )
    .bind(user_id)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(row_to_source).collect())
}

/// Fetches a single Gen UI source by `id` for `user_id`.
pub async fn get<'c, E: PgExecutor<'c>>(executor: E, user_id: Uuid, id: Uuid) -> Result<Option<GenUiSource>, sqlx::Error> {
    let row: Option<SourceRow> = sqlx::query_as(
        "SELECT id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at \
         FROM gen_ui_sources WHERE user_id = $1 AND id = $2",
    )
    .bind(user_id)
    .bind(id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(row_to_source))
}

/// Loads the user's currently selected Gen UI source, if any.
pub async fn load_selected<'c, E: PgExecutor<'c>>(executor: E, user_id: Uuid) -> Option<GenUiSource> {
    let row: Option<SourceRow> = sqlx::query_as(
        "SELECT id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at \
         FROM gen_ui_sources WHERE user_id = $1 AND selected = true LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
    .ok()
    .flatten();
    row.map(row_to_source)
}

/// Creates a new Gen UI source, optionally selecting it as the active source in the same transaction.
pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    kind: GenUiSourceKind,
    source_url: Option<&str>,
    content: &str,
    fetched_at: Option<DateTime<Utc>>,
    select: bool,
) -> Result<GenUiSource, StoreError> {
    let mut tx = pool.begin().await?;
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM gen_ui_sources WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    if count.0 >= MAX_SOURCES_PER_USER {
        return Err(StoreError::TooMany);
    }
    if select {
        sqlx::query("UPDATE gen_ui_sources SET selected = false, updated_at = now() WHERE user_id = $1 AND selected = true")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    let row: SourceRow = sqlx::query_as(
        "INSERT INTO gen_ui_sources (user_id, name, kind, source_url, content, selected, fetched_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at",
    )
    .bind(user_id)
    .bind(name)
    .bind(kind.as_str())
    .bind(source_url)
    .bind(content)
    .bind(select)
    .bind(fetched_at)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row_to_source(row))
}

/// Updates an existing Gen UI source's name, URL, cached content, and fetched timestamp.
pub async fn update<'c, E: PgExecutor<'c>>(
    executor: E,
    user_id: Uuid,
    id: Uuid,
    name: &str,
    source_url: Option<&str>,
    content: &str,
    fetched_at: Option<DateTime<Utc>>,
) -> Result<Option<GenUiSource>, sqlx::Error> {
    let row: Option<SourceRow> = sqlx::query_as(
        "UPDATE gen_ui_sources \
         SET name = $3, source_url = $4, content = $5, fetched_at = $6, updated_at = now() \
         WHERE user_id = $1 AND id = $2 \
         RETURNING id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at",
    )
    .bind(user_id)
    .bind(id)
    .bind(name)
    .bind(source_url)
    .bind(content)
    .bind(fetched_at)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(row_to_source))
}

/// Sets the active Gen UI source for `user_id`, or clears the selection when `id` is `None`.
pub async fn select(pool: &PgPool, user_id: Uuid, id: Option<Uuid>) -> Result<Option<GenUiSource>, StoreError> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE gen_ui_sources SET selected = false, updated_at = now() WHERE user_id = $1 AND selected = true")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let selected = match id {
        Some(target) => {
            let row: Option<SourceRow> = sqlx::query_as(
                "UPDATE gen_ui_sources SET selected = true, updated_at = now() \
                 WHERE user_id = $1 AND id = $2 \
                 RETURNING id, user_id, name, kind, source_url, content, selected, fetched_at, created_at, updated_at",
            )
            .bind(user_id)
            .bind(target)
            .fetch_optional(&mut *tx)
            .await?;
            match row {
                Some(r) => Some(row_to_source(r)),
                None => return Err(StoreError::NotFound),
            }
        }
        None => None,
    };
    tx.commit().await?;
    Ok(selected)
}

/// Deletes a Gen UI source owned by `user_id`. Returns `true` if a row was removed.
pub async fn delete<'c, E: PgExecutor<'c>>(executor: E, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM gen_ui_sources WHERE user_id = $1 AND id = $2")
        .bind(user_id)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn normalize_llms_txt_appends_default_filename() {
        let bare = normalize_source_url(GenUiSourceKind::LlmsTxt, "https://ui.shadcn.com").unwrap();
        assert_eq!(bare.as_str(), "https://ui.shadcn.com/llms.txt");

        let with_slash = normalize_source_url(GenUiSourceKind::LlmsTxt, "https://ui.shadcn.com/docs/").unwrap();
        assert_eq!(with_slash.as_str(), "https://ui.shadcn.com/docs/llms.txt");

        let explicit = normalize_source_url(GenUiSourceKind::LlmsTxt, "https://ui.shadcn.com/llms-full.txt").unwrap();
        assert_eq!(explicit.as_str(), "https://ui.shadcn.com/llms-full.txt");

        let schemeless = normalize_source_url(GenUiSourceKind::LlmsTxt, "svelte.dev").unwrap();
        assert_eq!(schemeless.as_str(), "https://svelte.dev/llms.txt");
    }

    #[test]
    fn normalize_url_keeps_path_and_rejects_bad_scheme() {
        let u = normalize_source_url(GenUiSourceKind::Url, "https://example.com/design-system").unwrap();
        assert_eq!(u.as_str(), "https://example.com/design-system");

        assert!(matches!(
            normalize_source_url(GenUiSourceKind::Url, "ftp://example.com/file.md"),
            Err(FetchError::InvalidUrl(_))
        ));
    }

    #[test]
    fn html_to_plain_text_strips_scripts_and_tags() {
        let html = r#"
            <html><head><style>body { color: red; }</style><script>alert(1)</script></head>
            <body><h1>Button</h1><p>Primary &amp; secondary buttons.</p></body></html>
        "#;
        let text = html_to_plain_text(html);
        assert!(text.contains("Button"));
        assert!(text.contains("Primary & secondary buttons."));
        assert!(!text.contains("alert(1)"));
        assert!(!text.contains("color: red"));
    }

    #[test]
    fn truncate_bytes_respects_utf8_and_line_boundary() {
        let input = "line one\nline two\nline three";
        let (out, truncated) = truncate_bytes(input, 18);
        assert!(truncated);
        assert_eq!(out, "line one\nline two");
    }

    #[test]
    fn prompt_block_formats_and_truncates() {
        let now = Utc::now();
        let src = GenUiSource {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            name: "Shadcn Svelte".to_string(),
            kind: GenUiSourceKind::LlmsTxt,
            source_url: Some("https://shadcn-svelte.com/llms.txt".to_string()),
            content: "# Components\n- Button\n- Dialog".to_string(),
            selected: true,
            fetched_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        let block = prompt_block(&src).unwrap();
        assert!(block.contains("Active Generative UI source"));
        assert!(block.contains("Shadcn Svelte"));
        assert!(block.contains("<gen_ui_source name=\"Shadcn Svelte\" kind=\"llms_txt\">"));
        assert!(block.contains("- Button"));
    }

    #[tokio::test]
    async fn fetch_url_inner_reads_markdown_and_strips_html() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 1024];
            let _ = socket.read(&mut buf).await;
            let body = "# My UI\n- Card\n- Badge\n";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            socket.write_all(resp.as_bytes()).await.unwrap();
        });

        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let url = Url::parse(&format!("http://{addr}/llms.txt")).unwrap();
        let (resolved, content) = fetch_url_inner(&client, url, false).await.unwrap();
        server.await.unwrap();
        assert!(resolved.ends_with("/llms.txt"));
        assert_eq!(content, "# My UI\n- Card\n- Badge");
    }

    #[tokio::test]
    async fn fetch_source_url_blocks_private_addresses() {
        let err = fetch_source_url(GenUiSourceKind::Url, "http://127.0.0.1/llms.txt").await.unwrap_err();
        assert_eq!(err, FetchError::PrivateAddress);
    }
}
