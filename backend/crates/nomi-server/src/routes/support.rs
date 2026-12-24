//! Nomi as a customer support agent for other products. A product calls
//! `POST /api/support/v1/ask` with a support key; Nomi answers from the knowledge base (and
//! nothing else). When the knowledge base doesn't cover the question, it says so politely and
//! drafts an issue for an admin: the question, how often it comes up, and a suggested article.
//!
//! Admins manage articles, drafts, keys and the question log under `/api/admin/support/*`.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;
use nomi_llm::{ContentBlock, LlmMessage, LlmRequest, LlmRole};

use crate::app::AppState;

type ApiError = (StatusCode, String);

const MAX_QUESTION_CHARS: usize = 2000;
const ARTICLES_PER_ANSWER: i64 = 5;
const ARTICLE_CHARS: usize = 4000;

fn internal<E: std::fmt::Display>(context: &'static str) -> impl Fn(E) -> ApiError {
    move |e| {
        tracing::error!(error = %e, "{context}");
        (StatusCode::INTERNAL_SERVER_ERROR, context.to_string())
    }
}

fn admin(claims: &nomi_auth::claims::Claims, level: &str) -> Result<(), ApiError> {
    crate::routes::admin_access::require_admin_owned(claims, "support", level)
}

fn hash_key(key: &str) -> Vec<u8> {
    Sha256::digest(key.as_bytes()).to_vec()
}

/// The words of `text` as an OR full-text query (`refund | invoice | ...`); None when nothing
/// searchable is left. Only letters and digits reach the query, so it can't be malformed.
pub fn or_query(text: &str) -> Option<String> {
    let mut words: Vec<String> = Vec::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        let word = word.to_lowercase();
        if word.chars().count() >= 3 && !words.contains(&word) {
            words.push(word);
        }
        if words.len() >= 24 {
            break;
        }
    }
    (!words.is_empty()).then(|| words.join(" | "))
}

#[derive(Debug, sqlx::FromRow)]
struct FoundArticle {
    id: Uuid,
    title: String,
    body: String,
}

async fn find_articles(pool: &sqlx::PgPool, question: &str) -> Result<Vec<FoundArticle>, sqlx::Error> {
    let Some(query) = or_query(question) else { return Ok(Vec::new()) };
    sqlx::query_as(
        "SELECT a.id, a.title, a.body FROM kb_articles a, to_tsquery('simple', $1) q \
         WHERE a.published AND a.search @@ q ORDER BY ts_rank(a.search, q) DESC LIMIT $2",
    )
    .bind(query)
    .bind(ARTICLES_PER_ANSWER)
    .fetch_all(pool)
    .await
}

#[derive(Deserialize)]
pub struct HistoryTurn {
    /// "customer" or "assistant".
    pub role: String,
    pub text: String,
}

#[derive(Deserialize)]
pub struct AskRequest {
    pub question: String,
    /// Who is asking, in the product's own terms (kept with the question for the admin).
    pub customer: Option<String>,
    /// The conversation so far, oldest first.
    #[serde(default)]
    pub history: Vec<HistoryTurn>,
    /// External conversation / visitor session identifier; creates or resumes a sub-session
    /// under the support key's parent chat session.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Optional extra per-request context (e.g. current page or visitor metadata).
    #[serde(default)]
    pub context: Option<String>,
    /// Optional per-request GenUI block catalog override (JSON array/object or text).
    #[serde(default)]
    pub ui_catalog: Option<serde_json::Value>,
    /// Optional opaque caller metadata echoed back in the webhook payload.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize, Clone)]
pub struct Source {
    pub id: Uuid,
    pub title: String,
}

#[derive(Serialize)]
pub struct AskResponse {
    pub answer: String,
    /// False when the knowledge base didn't cover it (an admin was handed the question).
    pub answered: bool,
    pub sources: Vec<Source>,
    pub question_id: Uuid,
    /// Structured GenUI blocks constructed from the key's or request's `ui_catalog`, when enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<serde_json::Value>,
    /// Suggested follow-up questions the visitor can click next (always included when available).
    #[serde(default)]
    pub follow_ups: Vec<String>,
    /// External reference session_id echoed back when provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Internal Nomi sub-session UUID under the support key's parent chat session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_session_id: Option<Uuid>,
    /// Async delivery status ("completed" for sync responses, "pending" when a webhook will fire).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<&'static str>,
    /// Async request identifier echoed in the webhook callback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
    pub gen_ui_enabled: bool,
}

/// What the model is asked to reply with.
#[derive(Deserialize, Default)]
struct ModelReply {
    #[serde(default)]
    answered: bool,
    #[serde(default)]
    answer: String,
    #[serde(default)]
    used: Vec<usize>,
    #[serde(default)]
    draft_title: String,
    #[serde(default)]
    draft_body: String,
    #[serde(default)]
    ui: Option<serde_json::Value>,
    #[serde(default)]
    follow_ups: Vec<String>,
}

fn normalize_follow_ups(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let clipped = clip(trimmed, 160);
        if seen.insert(clipped.to_lowercase()) {
            out.push(clipped);
            if out.len() == 4 {
                break;
            }
        }
    }
    out
}

/// The JSON object in the model's text (it may wrap it in a code fence or a sentence).
fn parse_reply(text: &str) -> Option<ModelReply> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    serde_json::from_str(text.get(start..=end)?).ok()
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}

/// Standard RFC 2104 HMAC-SHA256 hex digest for signing support webhook deliveries.
pub fn hmac_sha256_hex(secret: &str, payload: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    let key_bytes = secret.as_bytes();
    if key_bytes.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key_bytes);
        key_block[..hashed.len()].copy_from_slice(&hashed);
    } else {
        key_block[..key_bytes.len()].copy_from_slice(key_bytes);
    }
    let mut o_key_pad = [0x5cu8; BLOCK_SIZE];
    let mut i_key_pad = [0x36u8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        o_key_pad[i] ^= key_block[i];
        i_key_pad[i] ^= key_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(i_key_pad);
    inner.update(payload);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(o_key_pad);
    outer.update(inner_hash);
    hex::encode(outer.finalize())
}

fn validate_external_url(raw: &str) -> Result<reqwest::Url, String> {
    let trimmed = raw.trim();
    let url = reqwest::Url::parse(trimmed).map_err(|_| "invalid URL".to_string())?;
    match url.scheme() {
        "https" | "http" => {}
        _ => return Err("URL must start with http:// or https://".to_string()),
    }
    let allow_private = std::env::var("NOMI_WEB_ALLOW_PRIVATE").as_deref() == Ok("1");
    if !allow_private {
        let host = url.host_str().unwrap_or("").to_ascii_lowercase();
        if host.is_empty() || host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") {
            return Err("private or local URLs are not allowed".to_string());
        }
        if let Ok(ip) = host.parse::<std::net::IpAddr>() {
            let blocked = match ip {
                std::net::IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local() || v4.is_unspecified(),
                std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified() || (v6.segments()[0] & 0xfe00) == 0xfc00,
            };
            if blocked {
                return Err("private IP addresses are not allowed".to_string());
            }
        }
    }
    Ok(url)
}

fn strip_html_to_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len().min(32_000));
    let mut in_tag = false;
    let mut skip_tag: Option<&str> = None;
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(end_tag) = skip_tag {
            if lower[i..].starts_with(end_tag) {
                i += end_tag.len();
                skip_tag = None;
            } else {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'<' {
            if lower[i..].starts_with("<script") {
                skip_tag = Some("</script>");
                i += 7;
                continue;
            }
            if lower[i..].starts_with("<style") {
                skip_tag = Some("</style>");
                i += 6;
                continue;
            }
            in_tag = true;
            if !out.ends_with(' ') && !out.ends_with('\n') {
                out.push(' ');
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            i += 1;
            continue;
        }
        if !in_tag {
            if let Some(ch) = html[i..].chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        } else {
            i += 1;
        }
    }
    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

async fn fetch_kb_url(client: &reqwest::Client, raw_url: &str) -> Option<String> {
    let url = validate_external_url(raw_url).ok()?;
    let res = client
        .get(url)
        .timeout(std::time::Duration::from_secs(10))
        .header("user-agent", "NomiSupport/1.0")
        .send()
        .await
        .ok()?;
    if !res.status().is_success() {
        return None;
    }
    let content_type = res
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let body = res.text().await.ok()?;
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return None;
    }
    let text = if content_type.contains("text/html") || trimmed.starts_with("<!") || trimmed.starts_with("<html") {
        strip_html_to_text(trimmed)
    } else {
        trimmed.to_string()
    };
    Some(clip(&text, 16_000))
}

fn system_prompt(
    product: &str,
    articles: &[FoundArticle],
    external_kb: Option<&str>,
    extra_context: Option<&str>,
    ui_catalog: Option<&str>,
) -> String {
    let product = if product.trim().is_empty() { "this product" } else { product.trim() };
    let mut kb = String::new();
    for (i, a) in articles.iter().enumerate() {
        kb.push_str(&format!("\n[{}] {}\n{}\n", i + 1, a.title, clip(&a.body, ARTICLE_CHARS)));
    }
    if let Some(ext) = external_kb.filter(|s| !s.trim().is_empty()) {
        kb.push_str("\n### Product Knowledge Base\n");
        kb.push_str(ext.trim());
        kb.push('\n');
    }
    if let Some(ctx) = extra_context.filter(|s| !s.trim().is_empty()) {
        kb.push_str("\n### Request Context\n");
        kb.push_str(&clip(ctx.trim(), 4000));
        kb.push('\n');
    }
    if kb.is_empty() {
        kb.push_str("\n(no articles matched)\n");
    }
    let ui_instruction = match ui_catalog.filter(|s| !s.trim().is_empty()) {
        Some(catalog) => format!(
            "\n\n## GenUI Block Catalog\n\
             Construct a \"ui\" object (`{{\"blocks\": [{{\"type\": \"...\", \"props\": {{...}}}}]}}`) using ONLY \
             the component types and prop shapes below to visually answer the visitor alongside the short plain-text `answer`.\n\
             Every response MUST also end `ui.blocks` with a follow-up component block from the catalog below \
             (using the follow-up / suggested-questions component type defined in the catalog, populated with the \
             same prompts as `follow_ups`) so the visitor always has clickable next questions:\n\
             {}\n",
            clip(catalog.trim(), 8000)
        ),
        None => String::new(),
    };
    let json_shape = if ui_instruction.is_empty() {
        "{\"answered\": bool, \"answer\": string, \"follow_ups\": [string], \"used\": [article numbers], \"draft_title\": string, \"draft_body\": string}"
    } else {
        "{\"answered\": bool, \"answer\": string, \"follow_ups\": [string], \"ui\": {\"blocks\": [{\"type\": string, \"props\": object}]}, \"used\": [article numbers], \"draft_title\": string, \"draft_body\": string}"
    };
    nomi_soul::render(
        nomi_soul::ids::SUPPORT_WIDGET,
        &[
            ("product", product),
            ("json_shape", json_shape),
            ("ui_instruction", &ui_instruction),
            ("kb", &kb),
        ],
    )
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ResolvedSupportKey {
    pub id: Uuid,
    pub product_name: String,
    pub created_by: Uuid,
    pub org_id: Option<Uuid>,
    pub parent_session_id: Option<Uuid>,
    pub gen_ui_enabled: bool,
    pub gen_ui_source_type: String,
    pub gen_ui_catalog: String,
    pub gen_ui_url: String,
    pub kb_source_type: String,
    pub kb_markdown: String,
    pub kb_url: String,
    pub webhook_url: String,
    pub webhook_secret: String,
}

async fn resolve_key_from_headers(pool: &sqlx::PgPool, headers: &HeaderMap) -> Result<ResolvedSupportKey, ApiError> {
    let key = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or((StatusCode::UNAUTHORIZED, "missing support key".to_string()))?;
    let row: Option<ResolvedSupportKey> = sqlx::query_as(
        "SELECT id, product_name, created_by, org_id, parent_session_id, \
                gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
                kb_source_type, kb_markdown, kb_url, webhook_url, webhook_secret \
         FROM support_keys WHERE key_hash = $1 AND revoked_at IS NULL",
    )
    .bind(hash_key(key))
    .fetch_optional(pool)
    .await
    .map_err(internal("failed to check the support key"))?;
    let row = row.ok_or((StatusCode::UNAUTHORIZED, "invalid support key".to_string()))?;
    let _ = sqlx::query("UPDATE support_keys SET last_used_at = now() WHERE id = $1").bind(row.id).execute(pool).await;
    Ok(row)
}

pub(crate) async fn key_from_headers(pool: &sqlx::PgPool, headers: &HeaderMap) -> Result<(Uuid, String, Uuid), ApiError> {
    let row = resolve_key_from_headers(pool, headers).await?;
    Ok((row.id, row.product_name, row.created_by))
}

/// Finds or creates a sub-session under `parent_session_id` keyed by `external_ref_id`.
async fn ensure_sub_session(
    pool: &sqlx::PgPool,
    key: &ResolvedSupportKey,
    parent_session_id: Uuid,
    external_ref_id: &str,
    customer: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let org_id = match key.org_id {
        Some(id) => id,
        None => sqlx::query_scalar("SELECT org_id FROM sessions WHERE id = $1").bind(parent_session_id).fetch_one(pool).await?,
    };
    let ext = clip(external_ref_id.trim(), 200);
    let chat_id = format!("support:{}:{}", key.id, ext);
    let title = match customer.filter(|c| !c.trim().is_empty()) {
        Some(c) => clip(&format!("{} ({})", c.trim(), ext), 120),
        None => clip(&format!("Visitor {}", ext), 120),
    };
    let sub_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_type, chat_id, title, parent_session_id, external_ref_id) \
         VALUES ($1, $2, 'support', 'support_sub', $3, $4, $5, $6) \
         ON CONFLICT (channel, chat_id) DO UPDATE SET external_ref_id = EXCLUDED.external_ref_id \
         RETURNING id",
    )
    .bind(org_id)
    .bind(key.created_by)
    .bind(&chat_id)
    .bind(&title)
    .bind(parent_session_id)
    .bind(&ext)
    .fetch_one(pool)
    .await?;
    Ok(sub_id)
}

async fn load_sub_session_history(pool: &sqlx::PgPool, sub_session_id: Uuid) -> Vec<LlmMessage> {
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT content, agent_display_name FROM messages WHERE session_id = $1 ORDER BY created_at DESC LIMIT 10",
    )
    .bind(sub_session_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut messages: Vec<LlmMessage> = rows
        .into_iter()
        .rev()
        .filter(|(c, _)| !c.trim().is_empty())
        .map(|(content, agent)| LlmMessage {
            role: if agent.is_some() { LlmRole::Assistant } else { LlmRole::User },
            content: vec![ContentBlock::Text { text: clip(&content, MAX_QUESTION_CHARS) }],
        })
        .collect();
    while messages.first().is_some_and(|m| m.role == LlmRole::Assistant) {
        messages.remove(0);
    }
    messages
}

/// Adds the question to an open draft asking the same thing, or opens a new one.
async fn draft_gap(pool: &sqlx::PgPool, question: &str, title: &str, body: &str) -> Result<Uuid, sqlx::Error> {
    let normalized = question.trim().to_lowercase();
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM kb_drafts WHERE status = 'open' AND lower(trim(question)) = $1 ORDER BY last_asked_at DESC LIMIT 1",
    )
    .bind(&normalized)
    .fetch_optional(pool)
    .await?;
    if let Some(id) = existing {
        sqlx::query("UPDATE kb_drafts SET times_asked = times_asked + 1, last_asked_at = now() WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
        return Ok(id);
    }
    let title = if title.trim().is_empty() { clip(question.trim(), 120) } else { clip(title.trim(), 200) };
    sqlx::query_scalar("INSERT INTO kb_drafts (question, title, body) VALUES ($1, $2, $3) RETURNING id")
        .bind(question.trim())
        .bind(title)
        .bind(body.trim())
        .fetch_one(pool)
        .await
}

struct AskOutcome {
    answer: String,
    answered: bool,
    sources: Vec<Source>,
    question_id: Uuid,
    ui: Option<serde_json::Value>,
    gen_ui_enabled: bool,
    follow_ups: Vec<String>,
}

async fn execute_ask(
    state: &AppState,
    key: &ResolvedSupportKey,
    question: &str,
    customer: Option<&str>,
    history: &[HistoryTurn],
    extra_context: Option<&str>,
    ui_catalog_override: Option<&serde_json::Value>,
    ext_session_id: Option<&str>,
    sub_session_id: Option<Uuid>,
) -> Result<AskOutcome, ApiError> {
    let (articles, external_kb) = match key.kb_source_type.as_str() {
        "markdown" => (Vec::new(), Some(key.kb_markdown.clone()).filter(|s| !s.trim().is_empty())),
        "llms_txt" | "url" => (Vec::new(), fetch_kb_url(&state.http_client, &key.kb_url).await),
        _ => (find_articles(&state.pool, question).await.map_err(internal("failed to search the knowledge base"))?, None),
    };
    let has_kb = !articles.is_empty() || external_kb.is_some() || extra_context.is_some_and(|c| !c.trim().is_empty());

    let ui_catalog_str: Option<String> = if let Some(val) = ui_catalog_override {
        serde_json::to_string(val).ok()
    } else if key.gen_ui_enabled {
        if !key.gen_ui_catalog.trim().is_empty() {
            Some(key.gen_ui_catalog.clone())
        } else if matches!(key.gen_ui_source_type.as_str(), "llms_txt" | "url") && !key.gen_ui_url.trim().is_empty() {
            fetch_kb_url(&state.http_client, &key.gen_ui_url).await
        } else {
            nomi_agent_core::gen_ui_sources::load_selected(&state.pool, key.created_by)
                .await
                .map(|s| s.content)
        }
    } else if key.org_id.is_none() {
        nomi_agent_core::gen_ui_sources::load_selected(&state.pool, key.created_by)
            .await
            .map(|s| s.content)
    } else {
        None
    };
    let gen_ui_enabled = key.gen_ui_enabled || ui_catalog_str.is_some();

    let mut messages: Vec<LlmMessage> = if !history.is_empty() {
        let mut msgs: Vec<LlmMessage> = history
            .iter()
            .rev()
            .take(10)
            .rev()
            .filter(|t| !t.text.trim().is_empty())
            .map(|t| LlmMessage {
                role: if t.role == "assistant" { LlmRole::Assistant } else { LlmRole::User },
                content: vec![ContentBlock::Text { text: clip(&t.text, MAX_QUESTION_CHARS) }],
            })
            .collect();
        while msgs.first().is_some_and(|m| m.role == LlmRole::Assistant) {
            msgs.remove(0);
        }
        msgs
    } else if let Some(sub_id) = sub_session_id {
        load_sub_session_history(&state.pool, sub_id).await
    } else {
        Vec::new()
    };
    messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: question.to_string() }] });

    // Bill / meter the LLM turn to the key's creator (and tie usage to the sub-session when present).
    let provider = match sub_session_id.or(key.parent_session_id) {
        Some(sess_id) => {
            crate::bootstrap::build_llm_provider_in_session(
                &state.pool,
                key.created_by,
                sess_id,
                &state.settings_key,
                state.http_client.clone(),
                crate::bootstrap::ModelPurpose::Chat,
            )
            .await
        }
        None => {
            crate::bootstrap::build_llm_provider_for(
                &state.pool,
                key.created_by,
                &state.settings_key,
                state.http_client.clone(),
                crate::bootstrap::ModelPurpose::Chat,
            )
            .await
        }
    };
    let request = LlmRequest {
        system: Some(system_prompt(&key.product_name, &articles, external_kb.as_deref(), extra_context, ui_catalog_str.as_deref())),
        messages,
        tools: Vec::new(),
        max_tokens: if ui_catalog_str.is_some() { 2400 } else { 1200 },
        enable_reasoning: false,
        reasoning_effort: nomi_llm::ReasoningEffort::Low,
    };
    let response = nomi_llm::complete(provider.as_ref(), request).await.map_err(|e| {
        tracing::warn!(error = %e, "support answer failed");
        (StatusCode::BAD_GATEWAY, "the assistant couldn't answer right now; try again shortly".to_string())
    })?;
    let text: String = response
        .content
        .iter()
        .filter_map(|b| match b {
            ContentBlock::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();

    // Without the JSON the model was asked for, only a reply grounded in found knowledge counts.
    let reply = parse_reply(&text).unwrap_or_else(|| ModelReply {
        answered: has_kb,
        answer: text.trim().to_string(),
        used: (1..=articles.len()).collect(),
        ..ModelReply::default()
    });
    let answered = reply.answered && has_kb;
    let answer = if reply.answer.trim().is_empty() {
        "I don't have that documented yet, so I've passed your question to the team.".to_string()
    } else {
        reply.answer.trim().to_string()
    };
    let used: Vec<&FoundArticle> = reply.used.iter().filter_map(|n| n.checked_sub(1).and_then(|i| articles.get(i))).collect();
    let sources: Vec<Source> = if answered { used.iter().map(|a| Source { id: a.id, title: a.title.clone() }).collect() } else { Vec::new() };
    let ui = if ui_catalog_str.is_some() { reply.ui } else { None };
    let follow_ups = normalize_follow_ups(reply.follow_ups);

    if let Some(sub_id) = sub_session_id {
        let _ = sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, NULL)")
            .bind(sub_id)
            .bind(question)
            .execute(&state.pool)
            .await;
        let content_blocks: Option<serde_json::Value> = if gen_ui_enabled {
            let mut blocks = vec![serde_json::json!({
                "kind": "support_meta",
                "source": "support",
                "gen_ui_enabled": true
            })];
            if let Some(ui_val) = &ui {
                if let Ok(pretty) = serde_json::to_string_pretty(ui_val) {
                    blocks.push(serde_json::json!({
                        "kind": "view",
                        "view": "code",
                        "language": "json",
                        "file": "genui.json",
                        "code": pretty,
                        "source": "support",
                        "gen_ui": true
                    }));
                }
            }
            Some(serde_json::Value::Array(blocks))
        } else {
            None
        };
        let _ = sqlx::query("INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, agent_display_name) VALUES ($1, NULL, $2, $3, 'Nomi Support')")
            .bind(sub_id)
            .bind(&answer)
            .bind(&content_blocks)
            .execute(&state.pool)
            .await;
    }

    let question_id: Uuid = sqlx::query_scalar(
        "INSERT INTO support_questions (key_id, question, answer, answered, article_ids, customer, session_id, external_session_id, ui_payload, gen_ui_enabled) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(key.id)
    .bind(question)
    .bind(&answer)
    .bind(answered)
    .bind(sources.iter().map(|s| s.id).collect::<Vec<_>>())
    .bind(customer.map(|c| clip(c, 200)))
    .bind(sub_session_id)
    .bind(ext_session_id.map(|s| clip(s, 200)))
    .bind(&ui)
    .bind(gen_ui_enabled)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to record the question"))?;

    if !answered && key.kb_source_type == "kb_articles" {
        draft_gap(&state.pool, question, &reply.draft_title, &reply.draft_body)
            .await
            .map_err(internal("failed to draft the knowledge base issue"))?;
    }

    Ok(AskOutcome { answer, answered, sources, question_id, ui, gen_ui_enabled, follow_ups })
}

/// `POST /api/support/v1/ask` (support key in `Authorization: Bearer nsk_...`).
/// Synchronous `200 OK` when the key has no `webhook_url`; asynchronous `202 Accepted` with signed
/// HMAC-SHA256 webhook callback when `webhook_url` is configured.
pub async fn ask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AskRequest>,
) -> Result<(StatusCode, Json<AskResponse>), ApiError> {
    let key = resolve_key_from_headers(&state.pool, &headers).await?;
    let question = req.question.trim().to_string();
    if question.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "question is empty".to_string()));
    }
    if question.chars().count() > MAX_QUESTION_CHARS {
        return Err((StatusCode::BAD_REQUEST, format!("questions are at most {MAX_QUESTION_CHARS} characters")));
    }

    let ext_session_id = req.session_id.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let sub_session_id = match (key.parent_session_id, ext_session_id.as_deref()) {
        (Some(parent_id), Some(ext)) => Some(
            ensure_sub_session(&state.pool, &key, parent_id, ext, req.customer.as_deref())
                .await
                .map_err(internal("failed to create support sub-session"))?,
        ),
        (Some(parent_id), None) => {
            let generated = Uuid::new_v4().to_string();
            Some(
                ensure_sub_session(&state.pool, &key, parent_id, &generated, req.customer.as_deref())
                    .await
                    .map_err(internal("failed to create support sub-session"))?,
            )
        }
        (None, _) => None,
    };

    if !key.webhook_url.trim().is_empty() {
        let webhook_url = validate_external_url(&key.webhook_url).map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid webhook_url: {e}")))?;
        let request_id = Uuid::new_v4();
        let bg_state = state.clone();
        let bg_key = key.clone();
        let bg_question = question.clone();
        let bg_customer = req.customer.clone();
        let bg_history = req.history;
        let bg_context = req.context.clone();
        let bg_ui_catalog = req.ui_catalog.clone();
        let bg_ext_session = ext_session_id.clone();
        let bg_metadata = req.metadata.clone();

        tokio::spawn(async move {
            match execute_ask(
                &bg_state,
                &bg_key,
                &bg_question,
                bg_customer.as_deref(),
                &bg_history,
                bg_context.as_deref(),
                bg_ui_catalog.as_ref(),
                bg_ext_session.as_deref(),
                sub_session_id,
            )
            .await
            {
                Ok(outcome) => {
                    let payload = serde_json::json!({
                        "event": "support.answer",
                        "request_id": request_id,
                        "question_id": outcome.question_id,
                        "session_id": bg_ext_session,
                        "sub_session_id": sub_session_id,
                        "answered": outcome.answered,
                        "answer": outcome.answer,
                        "ui": outcome.ui,
                        "follow_ups": outcome.follow_ups,
                        "sources": outcome.sources,
                        "metadata": bg_metadata,
                    });
                    if let Ok(body) = serde_json::to_vec(&payload) {
                        let sig = format!("sha256={}", hmac_sha256_hex(&bg_key.webhook_secret, &body));
                        let res = bg_state
                            .http_client
                            .post(webhook_url)
                            .timeout(std::time::Duration::from_secs(15))
                            .header("content-type", "application/json")
                            .header("x-nomi-event", "support.answer")
                            .header("x-nomi-signature", sig)
                            .body(body)
                            .send()
                            .await;
                        if let Err(e) = res {
                            tracing::warn!(error = %e, request_id = %request_id, "support webhook delivery failed");
                        }
                    }
                }
                Err((_, msg)) => {
                    tracing::warn!(request_id = %request_id, error = %msg, "async support ask failed");
                }
            }
        });

        return Ok((
            StatusCode::ACCEPTED,
            Json(AskResponse {
                answer: String::new(),
                answered: false,
                sources: Vec::new(),
                question_id: request_id,
                ui: None,
                follow_ups: Vec::new(),
                session_id: ext_session_id,
                sub_session_id,
                status: Some("pending"),
                request_id: Some(request_id),
                gen_ui_enabled: key.gen_ui_enabled || req.ui_catalog.is_some(),
            }),
        ));
    }

    let outcome = execute_ask(
        &state,
        &key,
        &question,
        req.customer.as_deref(),
        &req.history,
        req.context.as_deref(),
        req.ui_catalog.as_ref(),
        ext_session_id.as_deref(),
        sub_session_id,
    )
    .await?;

    Ok((
        StatusCode::OK,
        Json(AskResponse {
            answer: outcome.answer,
            answered: outcome.answered,
            sources: outcome.sources,
            question_id: outcome.question_id,
            ui: outcome.ui,
            follow_ups: outcome.follow_ups,
            session_id: ext_session_id,
            sub_session_id,
            status: Some("completed"),
            request_id: None,
            gen_ui_enabled: outcome.gen_ui_enabled,
        }),
    ))
}

// ---- Admin: articles ----

#[derive(Serialize, sqlx::FromRow)]
pub struct Article {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub published: bool,
    pub in_docs: bool,
    pub slug: String,
    pub section: String,
    pub language: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
}

/// `GET /api/admin/support/articles?q=`
pub async fn list_articles(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<ListQuery>) -> Result<Json<Vec<Article>>, ApiError> {
    admin(&claims, "view")?;
    let articles = match query.q.as_deref().and_then(or_query) {
        Some(q) => sqlx::query_as(
            "SELECT a.id, a.title, a.body, a.tags, a.published, a.in_docs, a.slug, a.section, a.language, a.created_at, a.updated_at FROM kb_articles a, to_tsquery('simple', $1) q \
             WHERE a.search @@ q ORDER BY ts_rank(a.search, q) DESC LIMIT 200",
        )
        .bind(q)
        .fetch_all(&state.pool)
        .await,
        None => sqlx::query_as("SELECT id, title, body, tags, published, in_docs, slug, section, language, created_at, updated_at FROM kb_articles ORDER BY updated_at DESC LIMIT 200")
            .fetch_all(&state.pool)
            .await,
    }
    .map_err(internal("failed to list articles"))?;
    Ok(Json(articles))
}

#[derive(Deserialize)]
pub struct ArticleInput {
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_true")]
    pub published: bool,
    #[serde(default)]
    pub in_docs: bool,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub section: String,
    #[serde(default)]
    pub language: DocsLanguage,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocsLanguage {
    #[default]
    En,
    Id,
}

impl DocsLanguage {
    fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Id => "id",
        }
    }
}

const MAX_SLUG_CHARS: usize = 80;
const MAX_SECTION_CHARS: usize = 60;

fn slug_of(input: &ArticleInput) -> String {
    let source = if input.slug.trim().is_empty() { &input.title } else { &input.slug };
    let dashed: String = source.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let mut slug = String::new();
    for part in dashed.split('-').filter(|part| !part.is_empty()) {
        if slug.len() + part.len() + 1 > MAX_SLUG_CHARS {
            break;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(part);
    }
    if slug.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        slug
    }
}

fn save_error(e: sqlx::Error) -> ApiError {
    if e.as_database_error().is_some_and(|d| d.constraint() == Some("kb_articles_address")) {
        return (StatusCode::CONFLICT, "another article in this language already has that address".to_string());
    }
    internal("failed to save the article")(e)
}

fn default_true() -> bool {
    true
}

fn check_article(input: &ArticleInput) -> Result<(), ApiError> {
    let len = input.title.trim().chars().count();
    if len == 0 || len > 200 {
        return Err((StatusCode::BAD_REQUEST, "titles are 1–200 characters".to_string()));
    }
    if input.section.trim().chars().count() > MAX_SECTION_CHARS {
        return Err((StatusCode::BAD_REQUEST, "sections are up to 60 characters".to_string()));
    }
    Ok(())
}

/// `POST /api/admin/support/articles`
pub async fn create_article(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(input): Json<ArticleInput>) -> Result<(StatusCode, Json<Article>), ApiError> {
    admin(&claims, "write")?;
    check_article(&input)?;
    let article = sqlx::query_as(
        "INSERT INTO kb_articles (title, body, tags, published, created_by, in_docs, slug, section, language) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, title, body, tags, published, in_docs, slug, section, language, created_at, updated_at",
    )
    .bind(input.title.trim())
    .bind(&input.body)
    .bind(&input.tags)
    .bind(input.published)
    .bind(claims.sub)
    .bind(input.in_docs)
    .bind(slug_of(&input))
    .bind(input.section.trim())
    .bind(input.language.as_str())
    .fetch_one(&state.pool)
    .await
    .map_err(save_error)?;
    Ok((StatusCode::CREATED, Json(article)))
}

/// `PUT /api/admin/support/articles/:id`
pub async fn update_article(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
    Json(input): Json<ArticleInput>,
) -> Result<Json<Article>, ApiError> {
    admin(&claims, "write")?;
    check_article(&input)?;
    let article = sqlx::query_as(
        "UPDATE kb_articles SET title = $2, body = $3, tags = $4, published = $5, in_docs = $6, slug = $7, section = $8, language = $9, updated_at = now() WHERE id = $1 \
         RETURNING id, title, body, tags, published, in_docs, slug, section, language, created_at, updated_at",
    )
    .bind(id)
    .bind(input.title.trim())
    .bind(&input.body)
    .bind(&input.tags)
    .bind(input.published)
    .bind(input.in_docs)
    .bind(slug_of(&input))
    .bind(input.section.trim())
    .bind(input.language.as_str())
    .fetch_optional(&state.pool)
    .await
    .map_err(save_error)?
    .ok_or((StatusCode::NOT_FOUND, "article not found".to_string()))?;
    Ok(Json(article))
}

/// `DELETE /api/admin/support/articles/:id`
pub async fn delete_article(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    admin(&claims, "manage")?;
    sqlx::query("DELETE FROM kb_articles WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to delete the article"))?;
    Ok(StatusCode::NO_CONTENT)
}

// ---- Admin: drafts ----

#[derive(Serialize, sqlx::FromRow)]
pub struct Draft {
    pub id: Uuid,
    pub question: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub times_asked: i32,
    pub last_asked_at: DateTime<Utc>,
    pub article_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct DraftsQuery {
    pub status: Option<String>,
}

/// `GET /api/admin/support/drafts?status=open`
pub async fn list_drafts(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<DraftsQuery>) -> Result<Json<Vec<Draft>>, ApiError> {
    admin(&claims, "view")?;
    let status = query.status.unwrap_or_else(|| "open".to_string());
    let drafts = sqlx::query_as(
        "SELECT id, question, title, body, status, times_asked, last_asked_at, article_id, created_at FROM kb_drafts \
         WHERE status = $1 ORDER BY times_asked DESC, last_asked_at DESC LIMIT 200",
    )
    .bind(status)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list drafts"))?;
    Ok(Json(drafts))
}

/// `POST /api/admin/support/drafts/:id/publish`: turns the draft into an article (with the
/// admin's edits) and closes it.
pub async fn publish_draft(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(id): Path<Uuid>,
    Json(input): Json<ArticleInput>,
) -> Result<Json<Article>, ApiError> {
    admin(&claims, "write")?;
    check_article(&input)?;
    let mut tx = state.pool.begin().await.map_err(internal("failed to publish the draft"))?;
    let article: Article = sqlx::query_as(
        "INSERT INTO kb_articles (title, body, tags, published, created_by, in_docs, slug, section, language) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, title, body, tags, published, in_docs, slug, section, language, created_at, updated_at",
    )
    .bind(input.title.trim())
    .bind(&input.body)
    .bind(&input.tags)
    .bind(input.published)
    .bind(claims.sub)
    .bind(input.in_docs)
    .bind(slug_of(&input))
    .bind(input.section.trim())
    .bind(input.language.as_str())
    .fetch_one(&mut *tx)
    .await
    .map_err(internal("failed to publish the draft"))?;
    let updated = sqlx::query("UPDATE kb_drafts SET status = 'published', article_id = $2 WHERE id = $1 AND status = 'open'")
        .bind(id)
        .bind(article.id)
        .execute(&mut *tx)
        .await
        .map_err(internal("failed to publish the draft"))?;
    if updated.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "draft not found or already handled".to_string()));
    }
    tx.commit().await.map_err(internal("failed to publish the draft"))?;
    Ok(Json(article))
}

/// `POST /api/admin/support/drafts/:id/dismiss`
pub async fn dismiss_draft(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    admin(&claims, "write")?;
    sqlx::query("UPDATE kb_drafts SET status = 'dismissed' WHERE id = $1 AND status = 'open'")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to dismiss the draft"))?;
    Ok(StatusCode::NO_CONTENT)
}

// ---- Admin: keys and questions ----

#[derive(Serialize, sqlx::FromRow)]
pub struct SupportKey {
    pub id: Uuid,
    pub name: String,
    pub prefix: String,
    pub product_name: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

/// `GET /api/admin/support/keys`
pub async fn list_keys(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Vec<SupportKey>>, ApiError> {
    admin(&claims, "view")?;
    let keys = sqlx::query_as(
        "SELECT id, name, prefix, product_name, created_at, last_used_at, revoked_at FROM support_keys ORDER BY revoked_at NULLS FIRST, created_at DESC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list keys"))?;
    Ok(Json(keys))
}

#[derive(Deserialize)]
pub struct KeyInput {
    pub name: String,
    #[serde(default)]
    pub product_name: String,
}

#[derive(Serialize)]
pub struct CreatedKey {
    #[serde(flatten)]
    pub key: SupportKey,
    /// The key itself: shown this once.
    pub secret: String,
}

/// `POST /api/admin/support/keys`: a new key for a product (shown once).
pub async fn create_key(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(input): Json<KeyInput>) -> Result<(StatusCode, Json<CreatedKey>), ApiError> {
    admin(&claims, "manage")?;
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err((StatusCode::BAD_REQUEST, "names are 1–80 characters".to_string()));
    }
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    let secret = format!("nsk_{}", hex::encode(bytes));
    let prefix: String = secret.chars().take(10).collect();
    let key: SupportKey = sqlx::query_as(
        "INSERT INTO support_keys (name, key_hash, prefix, product_name, created_by) VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, name, prefix, product_name, created_at, last_used_at, revoked_at",
    )
    .bind(name)
    .bind(hash_key(&secret))
    .bind(prefix)
    .bind(input.product_name.trim())
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to create the key"))?;
    Ok((StatusCode::CREATED, Json(CreatedKey { key, secret })))
}

/// `DELETE /api/admin/support/keys/:id`: revokes it.
pub async fn revoke_key(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
    admin(&claims, "manage")?;
    sqlx::query("UPDATE support_keys SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to revoke the key"))?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AskedQuestion {
    pub id: Uuid,
    pub question: String,
    pub answer: String,
    pub answered: bool,
    pub customer: Option<String>,
    pub key_name: Option<String>,
    pub gen_ui_enabled: bool,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/support/questions`: the newest questions and how they were answered.
pub async fn list_questions(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Vec<AskedQuestion>>, ApiError> {
    admin(&claims, "view")?;
    let questions = sqlx::query_as(
        "SELECT q.id, q.question, q.answer, q.answered, q.customer, k.name AS key_name, q.gen_ui_enabled, q.created_at \
         FROM support_questions q LEFT JOIN support_keys k ON k.id = q.key_id ORDER BY q.created_at DESC LIMIT 200",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list questions"))?;
    Ok(Json(questions))
}

// ---- Org-scoped support keys (creator-billed, GenUI, KB sources, webhooks, parent session) ----

#[derive(Serialize, sqlx::FromRow)]
pub struct OrgSupportKey {
    pub id: Uuid,
    pub org_id: Uuid,
    pub name: String,
    pub prefix: String,
    pub product_name: String,
    pub parent_session_id: Option<Uuid>,
    pub gen_ui_enabled: bool,
    pub gen_ui_source_type: String,
    pub gen_ui_catalog: String,
    pub gen_ui_url: String,
    pub kb_source_type: String,
    pub kb_markdown: String,
    pub kb_url: String,
    pub webhook_url: String,
    pub webhook_secret: String,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct OrgSupportKeysResponse {
    pub enabled: bool,
    pub can_manage: bool,
    pub keys: Vec<OrgSupportKey>,
}

#[derive(Deserialize)]
pub struct CreateOrgKeyInput {
    pub name: String,
    #[serde(default)]
    pub product_name: String,
    #[serde(default)]
    pub gen_ui_enabled: bool,
    #[serde(default = "default_gen_ui_source_type")]
    pub gen_ui_source_type: String,
    #[serde(default)]
    pub gen_ui_catalog: String,
    #[serde(default)]
    pub gen_ui_url: String,
    #[serde(default = "default_kb_source_type")]
    pub kb_source_type: String,
    #[serde(default)]
    pub kb_markdown: String,
    #[serde(default)]
    pub kb_url: String,
    #[serde(default)]
    pub webhook_url: String,
}

fn default_gen_ui_source_type() -> String {
    "markdown".to_string()
}

fn default_kb_source_type() -> String {
    "markdown".to_string()
}

#[derive(Serialize)]
pub struct CreatedOrgKey {
    #[serde(flatten)]
    pub key: OrgSupportKey,
    /// The API key (`nsk_...`), shown once.
    pub secret: String,
}

#[derive(Deserialize)]
pub struct UpdateOrgKeyInput {
    pub name: Option<String>,
    pub product_name: Option<String>,
    pub gen_ui_enabled: Option<bool>,
    pub gen_ui_source_type: Option<String>,
    pub gen_ui_catalog: Option<String>,
    pub gen_ui_url: Option<String>,
    pub kb_source_type: Option<String>,
    pub kb_markdown: Option<String>,
    pub kb_url: Option<String>,
    pub webhook_url: Option<String>,
    #[serde(default)]
    pub rotate_webhook_secret: bool,
}

const VALID_KB_SOURCES: &[&str] = &["kb_articles", "markdown", "llms_txt", "url"];
const VALID_GEN_UI_SOURCES: &[&str] = &["markdown", "llms_txt", "url"];
const MAX_CATALOG_CHARS: usize = 64_000;
const MAX_KB_MARKDOWN_CHARS: usize = 60_000;

async fn org_member_role(pool: &sqlx::PgPool, org_id: Uuid, user_id: Uuid) -> Result<String, ApiError> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT m.role FROM memberships m \
         JOIN organizations o ON o.id = m.org_id AND o.deleted_at IS NULL \
         WHERE m.org_id = $1 AND m.user_id = $2 AND m.status = 'active'",
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(internal("failed to verify organization membership"))?;
    role.ok_or((StatusCode::FORBIDDEN, "not a member of this workspace".to_string()))
}

fn validate_kb_and_webhook(
    kb_source_type: &str,
    kb_markdown: &str,
    kb_url: &str,
    gen_ui_enabled: bool,
    gen_ui_source_type: &str,
    gen_ui_catalog: &str,
    gen_ui_url: &str,
    webhook_url: &str,
) -> Result<(), ApiError> {
    if !VALID_KB_SOURCES.contains(&kb_source_type) {
        return Err((StatusCode::BAD_REQUEST, "kb_source_type must be markdown, llms_txt, url, or kb_articles".to_string()));
    }
    if !VALID_GEN_UI_SOURCES.contains(&gen_ui_source_type) {
        return Err((StatusCode::BAD_REQUEST, "gen_ui_source_type must be markdown, llms_txt, or url".to_string()));
    }
    if kb_markdown.chars().count() > MAX_KB_MARKDOWN_CHARS {
        return Err((StatusCode::BAD_REQUEST, format!("kb_markdown is at most {MAX_KB_MARKDOWN_CHARS} characters")));
    }
    if gen_ui_catalog.chars().count() > MAX_CATALOG_CHARS {
        return Err((StatusCode::BAD_REQUEST, format!("gen_ui_catalog is at most {MAX_CATALOG_CHARS} characters")));
    }
    if gen_ui_enabled {
        if gen_ui_source_type == "markdown" {
            if gen_ui_catalog.trim().is_empty() {
                return Err((StatusCode::BAD_REQUEST, "gen_ui_catalog is required when GenUI markdown source is enabled".to_string()));
            }
        } else {
            let u = gen_ui_url.trim();
            if u.is_empty() {
                return Err((StatusCode::BAD_REQUEST, "gen_ui_url is required for llms_txt or url GenUI sources".to_string()));
            }
            validate_external_url(u).map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid gen_ui_url: {e}")))?;
        }
    }
    if matches!(kb_source_type, "llms_txt" | "url") {
        let u = kb_url.trim();
        if u.is_empty() {
            return Err((StatusCode::BAD_REQUEST, "kb_url is required for llms_txt or url knowledge bases".to_string()));
        }
        validate_external_url(u).map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid kb_url: {e}")))?;
    }
    let wh = webhook_url.trim();
    if !wh.is_empty() {
        validate_external_url(wh).map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid webhook_url: {e}")))?;
    }
    Ok(())
}

async fn resolve_gen_ui_catalog_on_save(
    gen_ui_enabled: bool,
    gen_ui_source_type: &str,
    raw_catalog: &str,
    raw_url: &str,
    should_fetch: bool,
) -> Result<(String, String), ApiError> {
    if !gen_ui_enabled || gen_ui_source_type == "markdown" {
        return Ok((raw_catalog.trim().to_string(), raw_url.trim().to_string()));
    }
    let kind = if gen_ui_source_type == "llms_txt" {
        nomi_agent_core::gen_ui_sources::GenUiSourceKind::LlmsTxt
    } else {
        nomi_agent_core::gen_ui_sources::GenUiSourceKind::Url
    };
    let normalized = nomi_agent_core::gen_ui_sources::normalize_source_url(kind, raw_url)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid gen_ui_url: {e}")))?
        .to_string();
    if !should_fetch && !raw_catalog.trim().is_empty() {
        return Ok((raw_catalog.trim().to_string(), normalized));
    }
    match nomi_agent_core::gen_ui_sources::fetch_source_url(kind, &normalized).await {
        Ok((resolved, cached)) => Ok((cached, resolved)),
        Err(nomi_agent_core::gen_ui_sources::FetchError::PrivateAddress) => {
            Err((StatusCode::BAD_REQUEST, "gen_ui_url cannot target private or local addresses".to_string()))
        }
        Err(err) => {
            tracing::warn!(url = %normalized, error = %err, "could not pre-fetch support key gen_ui_url on save");
            Ok((raw_catalog.trim().to_string(), normalized))
        }
    }
}

fn generate_webhook_secret() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("whsec_{}", hex::encode(bytes))
}

/// `GET /api/orgs/:org_id/support/keys`
pub async fn list_org_keys(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(org_id): Path<Uuid>,
) -> Result<Json<OrgSupportKeysResponse>, ApiError> {
    let role = org_member_role(&state.pool, org_id, claims.sub).await?;
    let can_manage = matches!(role.as_str(), "owner" | "admin");
    let enabled = crate::configuration::support_feature_enabled_for_pool(&state.pool, &state.settings_key, claims.sub).await;
    if !enabled {
        return Ok(Json(OrgSupportKeysResponse { enabled: false, can_manage, keys: Vec::new() }));
    }
    let keys: Vec<OrgSupportKey> = sqlx::query_as(
        "SELECT id, org_id, name, prefix, product_name, parent_session_id, \
                gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
                kb_source_type, kb_markdown, kb_url, \
                webhook_url, webhook_secret, created_by, created_at, last_used_at, revoked_at \
         FROM support_keys \
         WHERE org_id = $1 \
         ORDER BY revoked_at NULLS FIRST, created_at DESC",
    )
    .bind(org_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to list workspace support keys"))?;
    Ok(Json(OrgSupportKeysResponse { enabled: true, can_manage, keys }))
}

/// `POST /api/orgs/:org_id/support/keys`
/// Creates an org-scoped support key attached to the creator (`claims.sub`) and automatically
/// creates a parent chat session so each external `session_id` spawns a sub-session under it.
pub async fn create_org_key(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(org_id): Path<Uuid>,
    Json(input): Json<CreateOrgKeyInput>,
) -> Result<(StatusCode, Json<CreatedOrgKey>), ApiError> {
    let role = org_member_role(&state.pool, org_id, claims.sub).await?;
    if !matches!(role.as_str(), "owner" | "admin") {
        return Err((StatusCode::FORBIDDEN, "only workspace owners and admins can manage support keys".to_string()));
    }
    if !crate::configuration::support_feature_enabled_for_pool(&state.pool, &state.settings_key, claims.sub).await {
        return Err((StatusCode::FORBIDDEN, "the support feature is not enabled for your account".to_string()));
    }
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err((StatusCode::BAD_REQUEST, "names are 1–80 characters".to_string()));
    }
    let kb_source_type = input.kb_source_type.trim();
    let gen_ui_source_type = input.gen_ui_source_type.trim();
    validate_kb_and_webhook(
        kb_source_type,
        &input.kb_markdown,
        &input.kb_url,
        input.gen_ui_enabled,
        gen_ui_source_type,
        &input.gen_ui_catalog,
        &input.gen_ui_url,
        &input.webhook_url,
    )?;

    let (gen_ui_catalog, gen_ui_url) = resolve_gen_ui_catalog_on_save(
        input.gen_ui_enabled,
        gen_ui_source_type,
        &input.gen_ui_catalog,
        &input.gen_ui_url,
        true,
    )
    .await?;

    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    let secret = format!("nsk_{}", hex::encode(bytes));
    let prefix: String = secret.chars().take(10).collect();
    let webhook_secret = generate_webhook_secret();
    let key_id = Uuid::new_v4();

    let mut tx = state.pool.begin().await.map_err(internal("failed to create support key"))?;

    let parent_title = clip(&format!("Support: {name}"), 120);
    let parent_chat_id = format!("support:{key_id}");
    let parent_session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_type, chat_id, title) \
         VALUES ($1, $2, 'support', 'support_parent', $3, $4) \
         RETURNING id",
    )
    .bind(org_id)
    .bind(claims.sub)
    .bind(&parent_chat_id)
    .bind(&parent_title)
    .fetch_one(&mut *tx)
    .await
    .map_err(internal("failed to create parent support session"))?;

    let key: OrgSupportKey = sqlx::query_as(
        "INSERT INTO support_keys \
         (id, org_id, name, key_hash, prefix, product_name, created_by, parent_session_id, \
          gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
          kb_source_type, kb_markdown, kb_url, webhook_url, webhook_secret) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17) \
         RETURNING id, org_id, name, prefix, product_name, parent_session_id, \
                   gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
                   kb_source_type, kb_markdown, kb_url, \
                   webhook_url, webhook_secret, created_by, created_at, last_used_at, revoked_at",
    )
    .bind(key_id)
    .bind(org_id)
    .bind(name)
    .bind(hash_key(&secret))
    .bind(prefix)
    .bind(input.product_name.trim())
    .bind(claims.sub)
    .bind(parent_session_id)
    .bind(input.gen_ui_enabled)
    .bind(gen_ui_source_type)
    .bind(&gen_ui_catalog)
    .bind(&gen_ui_url)
    .bind(kb_source_type)
    .bind(&input.kb_markdown)
    .bind(input.kb_url.trim())
    .bind(input.webhook_url.trim())
    .bind(&webhook_secret)
    .fetch_one(&mut *tx)
    .await
    .map_err(internal("failed to save support key"))?;

    tx.commit().await.map_err(internal("failed to commit support key"))?;
    Ok((StatusCode::CREATED, Json(CreatedOrgKey { key, secret })))
}

/// `PATCH /api/orgs/:org_id/support/keys/:key_id`
pub async fn update_org_key(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, key_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateOrgKeyInput>,
) -> Result<Json<OrgSupportKey>, ApiError> {
    let role = org_member_role(&state.pool, org_id, claims.sub).await?;
    if !matches!(role.as_str(), "owner" | "admin") {
        return Err((StatusCode::FORBIDDEN, "only workspace owners and admins can manage support keys".to_string()));
    }
    if !crate::configuration::support_feature_enabled_for_pool(&state.pool, &state.settings_key, claims.sub).await {
        return Err((StatusCode::FORBIDDEN, "the support feature is not enabled for your account".to_string()));
    }

    let existing: OrgSupportKey = sqlx::query_as(
        "SELECT id, org_id, name, prefix, product_name, parent_session_id, \
                gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
                kb_source_type, kb_markdown, kb_url, \
                webhook_url, webhook_secret, created_by, created_at, last_used_at, revoked_at \
         FROM support_keys WHERE id = $1 AND org_id = $2",
    )
    .bind(key_id)
    .bind(org_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load support key"))?
    .ok_or((StatusCode::NOT_FOUND, "support key not found".to_string()))?;

    if existing.revoked_at.is_some() {
        return Err((StatusCode::BAD_REQUEST, "cannot edit a revoked support key".to_string()));
    }

    let name = input.name.as_deref().map(str::trim).unwrap_or(&existing.name);
    if name.is_empty() || name.chars().count() > 80 {
        return Err((StatusCode::BAD_REQUEST, "names are 1–80 characters".to_string()));
    }
    let product_name = input.product_name.as_deref().map(str::trim).unwrap_or(&existing.product_name);
    let gen_ui_enabled = input.gen_ui_enabled.unwrap_or(existing.gen_ui_enabled);
    let gen_ui_source_type = input.gen_ui_source_type.as_deref().map(str::trim).unwrap_or(&existing.gen_ui_source_type);
    let raw_gen_ui_catalog = input.gen_ui_catalog.as_deref().map(str::trim).unwrap_or(&existing.gen_ui_catalog);
    let raw_gen_ui_url = input.gen_ui_url.as_deref().map(str::trim).unwrap_or(&existing.gen_ui_url);
    let kb_source_type = input.kb_source_type.as_deref().map(str::trim).unwrap_or(&existing.kb_source_type);
    let kb_markdown = input.kb_markdown.as_deref().unwrap_or(&existing.kb_markdown);
    let kb_url = input.kb_url.as_deref().map(str::trim).unwrap_or(&existing.kb_url);
    let webhook_url = input.webhook_url.as_deref().map(str::trim).unwrap_or(&existing.webhook_url);

    validate_kb_and_webhook(
        kb_source_type,
        kb_markdown,
        kb_url,
        gen_ui_enabled,
        gen_ui_source_type,
        raw_gen_ui_catalog,
        raw_gen_ui_url,
        webhook_url,
    )?;

    let url_changed = raw_gen_ui_url != existing.gen_ui_url || gen_ui_source_type != existing.gen_ui_source_type;
    let (gen_ui_catalog, gen_ui_url) = resolve_gen_ui_catalog_on_save(
        gen_ui_enabled,
        gen_ui_source_type,
        raw_gen_ui_catalog,
        raw_gen_ui_url,
        url_changed,
    )
    .await?;

    let webhook_secret = if input.rotate_webhook_secret {
        generate_webhook_secret()
    } else {
        existing.webhook_secret
    };

    let updated: OrgSupportKey = sqlx::query_as(
        "UPDATE support_keys \
         SET name = $3, product_name = $4, gen_ui_enabled = $5, gen_ui_source_type = $6, \
             gen_ui_catalog = $7, gen_ui_url = $8, kb_source_type = $9, kb_markdown = $10, \
             kb_url = $11, webhook_url = $12, webhook_secret = $13 \
         WHERE id = $1 AND org_id = $2 \
         RETURNING id, org_id, name, prefix, product_name, parent_session_id, \
                   gen_ui_enabled, gen_ui_source_type, gen_ui_catalog, gen_ui_url, \
                   kb_source_type, kb_markdown, kb_url, \
                   webhook_url, webhook_secret, created_by, created_at, last_used_at, revoked_at",
    )
    .bind(key_id)
    .bind(org_id)
    .bind(name)
    .bind(product_name)
    .bind(gen_ui_enabled)
    .bind(gen_ui_source_type)
    .bind(&gen_ui_catalog)
    .bind(&gen_ui_url)
    .bind(kb_source_type)
    .bind(kb_markdown)
    .bind(kb_url)
    .bind(webhook_url)
    .bind(&webhook_secret)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to update support key"))?;

    Ok(Json(updated))
}

/// `DELETE /api/orgs/:org_id/support/keys/:key_id`
pub async fn revoke_org_key(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((org_id, key_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    let role = org_member_role(&state.pool, org_id, claims.sub).await?;
    if !matches!(role.as_str(), "owner" | "admin") {
        return Err((StatusCode::FORBIDDEN, "only workspace owners and admins can manage support keys".to_string()));
    }
    let res = sqlx::query("UPDATE support_keys SET revoked_at = now() WHERE id = $1 AND org_id = $2 AND revoked_at IS NULL")
        .bind(key_id)
        .bind(org_id)
        .execute(&state.pool)
        .await
        .map_err(internal("failed to revoke support key"))?;
    if res.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "support key not found or already revoked".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn or_queries_keep_only_words() {
        assert_eq!(or_query("How do I get a refund?! (refund)").as_deref(), Some("how | get | refund"));
        assert_eq!(or_query("a & b | !!"), None);
        assert_eq!(or_query("Bagaimana cara reset kata sandi").as_deref(), Some("bagaimana | cara | reset | kata | sandi"));
    }

    #[test]
    fn replies_are_read_from_wrapped_json() {
        let reply = parse_reply(
            "Sure:\n```json\n{\"answered\": true, \"answer\": \"Go to Settings.\", \"follow_ups\": [\"How do I invite teammates?\"], \"used\": [1], \"ui\": {\"blocks\": [{\"type\": \"FollowUpChips\"}]}}\n```",
        )
        .unwrap();
        assert!(reply.answered);
        assert_eq!(reply.answer, "Go to Settings.");
        assert_eq!(reply.follow_ups, vec!["How do I invite teammates?"]);
        assert_eq!(reply.used, vec![1]);
        assert!(reply.ui.is_some());
        assert!(parse_reply("no json here").is_none());
    }

    #[test]
    fn normalize_follow_ups_trims_dedups_and_caps_at_four() {
        let items = vec![
            "  Show your Rust projects ".to_string(),
            "".to_string(),
            "show your rust projects".to_string(),
            "How can I contact you?".to_string(),
            "What is your tech stack?".to_string(),
            "Are you open to freelance?".to_string(),
            "Fifth question should be dropped".to_string(),
        ];
        assert_eq!(
            normalize_follow_ups(items),
            vec![
                "Show your Rust projects",
                "How can I contact you?",
                "What is your tech stack?",
                "Are you open to freelance?",
            ]
        );
    }

    #[test]
    fn system_prompt_asks_for_follow_ups_and_catalog_block() {
        let prompt = system_prompt("Portfolio", &[], Some("# Bio"), None, Some("- FollowUpChips { items: string[] }"));
        assert!(prompt.contains("\"follow_ups\": [string]"));
        assert!(prompt.contains("end `ui.blocks` with a follow-up component block"));
        assert!(prompt.contains("FollowUpChips"));
    }

    #[test]
    fn hmac_sha256_matches_known_vector() {
        // RFC 4231 test case 2: key = "Jefe", data = "what do ya want for nothing?"
        let sig = hmac_sha256_hex("Jefe", b"what do ya want for nothing?");
        assert_eq!(sig, "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }

    #[test]
    fn strip_html_removes_scripts_and_tags() {
        let html = "<html><head><style>body{color:red}</style><script>alert(1)</script></head><body><h1>Hello</h1><p>World &amp; friends</p></body></html>";
        let text = strip_html_to_text(html);
        assert!(text.contains("Hello"));
        assert!(text.contains("World & friends"));
        assert!(!text.contains("alert"));
        assert!(!text.contains("color:red"));
    }
}
