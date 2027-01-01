//! "Download my data" (UU PDP Art. 13): a copy of what Nomi keeps about a person, as one
//! zip. Asking (`POST /api/account/export`) queues it; the worker builds it into the attachment
//! store (`process_next`), tells the person it's ready, and it can be downloaded signed in for
//! seven days, after which `expire` removes the file and the row.

use std::io::Write;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::Json;
use chrono::{DateTime, Utc};
use nomi_storage::blob::BlobStore;
use nomi_storage::ProjectStore;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;
use zip::write::SimpleFileOptions;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::notifications::{self, Kind, Notice};

/// How long a ready export can be downloaded.
pub const KEEP_DAYS: i64 = 7;
/// A build that started this long ago without finishing is taken for dead and started again.
const STUCK_MINUTES: i64 = 60;
/// After this many tries a build is given up.
const MAX_ATTEMPTS: i32 = 3;

pub struct Section {
    pub file: &'static str,
    pub table: &'static str,
    pub key: &'static str,
    pub owned_ids: Option<&'static str>,
    pub hidden: &'static [&'static str],
}

const fn section(file: &'static str, table: &'static str, key: &'static str, hidden: &'static [&'static str]) -> Section {
    Section { file, table, key, owned_ids: None, hidden }
}

const fn section_through(
    file: &'static str,
    table: &'static str,
    key: &'static str,
    owned_ids: &'static str,
    hidden: &'static [&'static str],
) -> Section {
    Section { file, table, key, owned_ids: Some(owned_ids), hidden }
}

const MY_CHATS: &str = "SELECT id FROM sessions WHERE user_id = $1";
const MY_DESIGNS: &str = "SELECT id FROM design_artifacts WHERE user_id = $1";

pub const SECTIONS: &[Section] = &[
    section("account/sign-in.json", "web_credentials", "user_id", &["password_hash"]),
    section("account/google.json", "google_identities", "user_id", &[]),
    section("account/profile.json", "user_profiles", "user_id", &[]),
    section("account/onboarding.json", "user_onboarding", "user_id", &[]),
    section("account/preferences.json", "user_preferences", "user_id", &[]),
    section("account/consent.json", "legal_acceptances", "user_id", &["ip_hash"]),
    section("account/devices.json", "devices", "user_id", &["push_token", "live_activity_start_token"]),
    section("account/access.json", "user_permissions", "user_id", &["granted_by"]),
    section("account/activity.json", "product_events", "user_id", &[]),
    section("account/channels.json", "channel_identities", "user_id", &[]),
    section("account/plan-interest.json", "plan_waitlist", "user_id", &[]),
    section_through(
        "account/waiting-list.json",
        "waitlist_entries",
        "id",
        "SELECT id FROM waitlist_entries WHERE user_id = $1 OR joined_user_id = $1",
        &["ip_hash", "unsubscribe_token", "verify_token", "referred_by_id", "referral_disqualified_reason"],
    ),
    section("workspaces/memberships.json", "memberships", "user_id", &[]),
    section("workspaces/invites-sent.json", "org_invites", "invited_by", &["code"]),
    section("workspaces/project-memberships.json", "project_members", "user_id", &[]),
    section("workspaces/preview-comments.json", "project_preview_comments", "author_id", &[]),
    section("memory/settings.json", "memory_settings", "user_id", &[]),
    section("memory/design-taste.json", "design_memory_lessons", "user_id", &["embedding"]),
    section_through("memory/chat-summaries.json", "chat_episodes", "session_id", MY_CHATS, &[]),
    section_through("memory/crew-notes.json", "crew_notes", "session_id", MY_CHATS, &[]),
    section_through("memory/file-notes.json", "chat_file_notes", "attachment_id", "SELECT id FROM attachments WHERE user_id = $1", &["attempts"]),
    section("memory/memories.json", "memory_items", "user_id", &["embedding"]),
    section("memory/profile.json", "memory_profiles", "user_id", &[]),
    section("reminders/reminders.json", "reminders", "user_id", &[]),
    section("reminders/automations.json", "scheduled_jobs", "user_id", &[]),
    section_through("reminders/routine-results.json", "routine_runs", "job_id", "SELECT id FROM scheduled_jobs WHERE user_id = $1", &[]),
    section("money/transactions.json", "money_transactions", "user_id", &[]),
    section("money/items.json", "money_transaction_items", "user_id", &[]),
    section("money/budgets.json", "money_budgets", "user_id", &[]),
    section("crew/personality.json", "user_personality", "user_id", &[]),
    section("crew/personality-versions.json", "user_personality_versions", "user_id", &[]),
    section("crew/souls.json", "user_agent_souls", "user_id", &[]),
    section("crew/soul-versions.json", "user_agent_soul_versions", "user_id", &[]),
    section("crew/settings.json", "user_agent_settings", "user_id", &[]),
    section("crew/skills.json", "user_agent_skills", "user_id", &[]),
    section_through("crew/skill-files.json", "user_agent_skill_references", "skill_id", "SELECT id FROM user_agent_skills WHERE user_id = $1", &[]),
    section("crew/permissions.json", "user_agent_permissions", "user_id", &[]),
    section("crew/permission-rules.json", "tool_permission_rules", "user_id", &[]),
    section("crew/permission-answers.json", "session_tool_decisions", "user_id", &[]),
    section("crew/model-choice.json", "user_llm_selections", "user_id", &["custom_api_key_encrypted"]),
    section("crew/model-visibility.json", "user_model_visibility", "user_id", &[]),
    section("crew/plans.json", "agent_plans", "user_id", &["content_s3_key"]),
    section("crew/handoffs.json", "agent_delegations", "user_id", &[]),
    section("crew/background-work.json", "background_tasks", "user_id", &[]),
    section("design/briefs.json", "design_briefs", "user_id", &[]),
    section("design/directions.json", "design_direction_sets", "user_id", &[]),
    section("design/designs.json", "design_artifacts", "user_id", &["preview_token"]),
    section_through("design/files.json", "design_artifact_files", "artifact_id", MY_DESIGNS, &[]),
    section_through("design/published.json", "design_artifact_publications", "artifact_id", MY_DESIGNS, &[]),
    section("design/feedback.json", "design_feedback", "user_id", &[]),
    section("design/approvals.json", "design_approvals", "user_id", &[]),
    section("design/handoffs.json", "design_handoffs", "user_id", &[]),
    section("design/reviews.json", "design_reviews", "user_id", &[]),
    section("design/generated-ui-sources.json", "gen_ui_sources", "user_id", &[]),
    section("crew/members.json", "dynamic_agents", "owner_user_id", &[]),
    section("crew/records.json", "agent_records", "user_id", &[]),
    section("connections/google.json", "workspace_connections", "user_id", &["access_token_encrypted", "refresh_token_encrypted"]),
    section("connections/github.json", "github_connections", "user_id", &["token_encrypted"]),
    section("connections/health.json", "health_connections", "user_id", &["api_key_encrypted"]),
    section(
        "connections/mcp-servers.json",
        "mcp_servers",
        "user_id",
        &["oauth_client_secret_encrypted", "access_token_encrypted", "refresh_token_encrypted"],
    ),
    section("connections/apps.json", "app_connections", "user_id", &["connection_id"]),
    section("crew/switched-off.json", "user_agent_off", "user_id", &[]),
    section("connections/activity.json", "workspace_activity", "user_id", &[]),
    section("connections/model-keys.json", "llm_provider_connections", "user_id", &["api_key_encrypted", "headers_encrypted"]),
    section("help/threads.json", "help_threads", "user_id", &[]),
    section("help/messages.json", "help_messages", "user_id", &["sent_by"]),
    section("notifications.json", "notifications", "user_id", &[]),
    section("account/notification-settings.json", "notification_settings", "user_id", &[]),
    section("feedback.json", "message_feedback", "user_id", &[]),
    section_through(
        "chat-edits.json",
        "message_versions",
        "message_id",
        "SELECT m.id FROM messages m JOIN sessions s ON s.id = m.session_id WHERE s.user_id = $1",
        &[],
    ),
    section("shared-links.json", "chat_shares", "created_by", &[]),
    section("shared-app-links.json", "preview_shares", "created_by", &["token_hash"]),
    section("files/index.json", "attachments", "user_id", &["storage_key", "preview_key", "attempts"]),
    section("billing/payments.json", "payments", "user_id", &[]),
    section("billing/subscription.json", "user_subscriptions", "user_id", &["note", "updated_by"]),
];

pub const ADDED_WHOLE: &[&str] = &["sessions", "messages", "attachments", "projects"];

pub struct LeftOut {
    pub table: &'static str,
    pub why: &'static str,
}

const fn left_out(table: &'static str, why: &'static str) -> LeftOut {
    LeftOut { table, why }
}

const SIGN_IN_SECRET: &str = "a one-time or sign-in secret; the devices and sign-in methods are exported";
const HOUSEKEEPING: &str = "how Nomi keeps track of its own work; says nothing the exported tables don't";
const IN_THE_CHATS: &str = "a working copy of what the exported chats already hold";

pub const LEFT_OUT: &[LeftOut] = &[
    left_out("refresh_tokens", SIGN_IN_SECRET),
    left_out("sign_in_challenges", SIGN_IN_SECRET),
    left_out("password_resets", SIGN_IN_SECRET),
    left_out("google_sign_in_states", SIGN_IN_SECRET),
    left_out("github_oauth_states", SIGN_IN_SECRET),
    left_out("workspace_oauth_states", SIGN_IN_SECRET),
    left_out("mcp_oauth_states", SIGN_IN_SECRET),
    left_out("web_push_subscriptions", SIGN_IN_SECRET),
    left_out("email_unsubscribe_tokens", SIGN_IN_SECRET),
    left_out("data_exports", HOUSEKEEPING),
    left_out("device_connections", HOUSEKEEPING),
    left_out("waitlist_outbox", HOUSEKEEPING),
    left_out("attachment_uploads", HOUSEKEEPING),
    left_out("quota_alerts", HOUSEKEEPING),
    left_out("operator_alerts", HOUSEKEEPING),
    left_out("provider_refusals", HOUSEKEEPING),
    left_out("user_home_visits", HOUSEKEEPING),
    left_out("project_presence", HOUSEKEEPING),
    left_out("chat_leases", HOUSEKEEPING),
    left_out("memory_upkeep", HOUSEKEEPING),
    left_out("agent_stop_requests", HOUSEKEEPING),
    left_out("agent_events", HOUSEKEEPING),
    left_out("agent_sessions", HOUSEKEEPING),
    left_out("approval_resumes", HOUSEKEEPING),
    left_out("turn_problems", HOUSEKEEPING),
    left_out("message_memory_usage", HOUSEKEEPING),
    left_out("design_artifact_publish_failures", HOUSEKEEPING),
    left_out("memory_jobs", IN_THE_CHATS),
    left_out("turn_jobs", IN_THE_CHATS),
    left_out("agent_steps", IN_THE_CHATS),
    left_out("agent_work_notes", IN_THE_CHATS),
    left_out("app_checks", IN_THE_CHATS),
    left_out("session_taste_analyses", IN_THE_CHATS),
    left_out("session_design_systems", IN_THE_CHATS),
    left_out("design_critic_reviews", IN_THE_CHATS),
    left_out("session_design_feedback", IN_THE_CHATS),
    left_out("design_preview_drafts", "an unfinished copy of a design; the finished ones are exported"),
    left_out("playground_visitors", "a hashed address, which leads to no one"),
    left_out("mock_transactions", "made-up demo spending"),
    left_out("shared_page_reports", "written by other people about a shared page"),
    left_out("preview_share_reports", "written by other people about a shared app"),
    left_out("support_questions", "asked by a workspace's customers, not by the person"),
];

const README: &str = "Your data from Nomi\n\n\
This archive holds what Nomi keeps about you: your account and settings (account/), memory (memory/),\n\
chats with every message (chats/), the files you attached (files/), the projects you own with their\n\
files (projects/), reminders, routines and their results, money records, your crew's settings, your\n\
designs and what Sora learned about your taste, your workspaces, the apps you connected (without their\n\
keys or tokens), notifications, billing records and what you agreed to.\n\n\
Each .json file is a list of records with their fields as Nomi stores them. Passwords, keys and\n\
tokens are never included. Questions: legal@nomi.build.\n";

/// An export as the person sees it.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ExportStatus {
    pub id: Uuid,
    pub status: String,
    pub size_bytes: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub ready_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

const STATUS_COLUMNS: &str = "id, status, size_bytes, created_at, ready_at, expires_at";

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').chars().take(60).collect::<String>();
    if out.is_empty() {
        "untitled".to_string()
    } else {
        out
    }
}

/// A name safe as one path part of the archive.
fn file_name(text: &str) -> String {
    let cleaned: String = text.chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    if cleaned.is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}

async fn table_exists(pool: &PgPool, table: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL").bind(format!("public.{table}")).fetch_one(pool).await
}

/// One section's rows as pretty JSON, or None when its table isn't in this database.
async fn section_json(pool: &PgPool, section: &Section, user_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    if !table_exists(pool, section.table).await? {
        return Ok(None);
    }
    let hidden: Vec<String> = section.hidden.iter().map(|c| c.to_string()).collect();
    let sql = format!(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) - $2::text[] ORDER BY t.ctid), '[]'::jsonb) FROM {} t WHERE t.{} IN ({})",
        section.table,
        section.key,
        section.owned_ids.unwrap_or("$1")
    );
    let rows: serde_json::Value = sqlx::query_scalar(&sql).bind(user_id).bind(&hidden).fetch_one(pool).await?;
    Ok(Some(serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".to_string())))
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("database: {0}")]
    Db(#[from] sqlx::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage: {0}")]
    Storage(String),
}

/// Writes everything about `user_id` into a zip at `path`.
pub async fn build(pool: &PgPool, blobs: &BlobStore, projects: &ProjectStore, user_id: Uuid, path: &std::path::Path) -> Result<(), ExportError> {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path)?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let add = |zip: &mut zip::ZipWriter<std::fs::File>, name: &str, bytes: &[u8]| -> Result<(), ExportError> {
        zip.start_file(name, options)?;
        zip.write_all(bytes)?;
        Ok(())
    };
    add(&mut zip, "README.txt", README.as_bytes())?;

    for section in SECTIONS {
        if let Some(json) = section_json(pool, section, user_id).await? {
            add(&mut zip, section.file, json.as_bytes())?;
        }
    }

    // Chats: one file each, with every message in order.
    let sessions: Vec<(Uuid, Option<String>, DateTime<Utc>)> = sqlx::query_as("SELECT id, title, created_at FROM sessions WHERE user_id = $1 ORDER BY created_at").bind(user_id).fetch_all(pool).await?;
    for (id, title, created_at) in sessions {
        let messages: serde_json::Value = sqlx::query_scalar(
            "SELECT COALESCE(jsonb_agg(jsonb_build_object('at', created_at, 'from', COALESCE(agent_display_name, 'you'), 'text', content) ORDER BY created_at), '[]'::jsonb) \
             FROM messages WHERE session_id = $1",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;
        let chat = serde_json::json!({ "id": id, "title": title, "created_at": created_at, "messages": messages });
        let name = format!("chats/{}-{}-{}.json", created_at.format("%Y-%m-%d"), slug(title.as_deref().unwrap_or("chat")), &id.simple().to_string()[..8]);
        add(&mut zip, &name, serde_json::to_string_pretty(&chat).unwrap_or_default().as_bytes())?;
    }

    // Files they attached, as they uploaded them.
    let files: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, name, storage_key FROM attachments WHERE user_id = $1 ORDER BY created_at").bind(user_id).fetch_all(pool).await?;
    for (id, name, key) in files {
        if let Some(bytes) = blobs.get_bytes(&key).await.map_err(|e| ExportError::Storage(e.to_string()))? {
            add(&mut zip, &format!("files/{}-{}", &id.simple().to_string()[..8], file_name(&name)), &bytes)?;
        }
    }

    // The projects they own, file by file.
    let owned: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM projects WHERE user_id = $1 ORDER BY created_at").bind(user_id).fetch_all(pool).await?;
    let mut used = std::collections::HashSet::new();
    for (project_id, name) in owned {
        let mut folder = slug(&name);
        if !used.insert(folder.clone()) {
            folder = format!("{folder}-{}", &project_id.simple().to_string()[..8]);
        }
        let paths: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 ORDER BY path").bind(project_id).fetch_all(pool).await?;
        for path in paths {
            let key = nomi_agent_coding::project_file_key(project_id, &path);
            if let Some(bytes) = projects.get_bytes(&key).await.map_err(|e| ExportError::Storage(e.to_string()))? {
                let clean: Vec<&str> = path.split('/').filter(|part| !part.is_empty() && *part != "." && *part != "..").collect();
                add(&mut zip, &format!("projects/{folder}/{}", clean.join("/")), &bytes)?;
            }
        }
    }
    zip.finish()?;
    Ok(())
}

/// Builds the oldest waiting export (or one whose build died), stores it and tells its person.
/// The export's id, or None when nothing waits.
pub async fn process_next(pool: &PgPool, blobs: &BlobStore, projects: &ProjectStore) -> Result<Option<Uuid>, ExportError> {
    let claimed: Option<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE data_exports SET status = 'building', started_at = now(), attempts = attempts + 1 \
         WHERE id = (SELECT id FROM data_exports \
                     WHERE (status = 'pending' OR (status = 'building' AND started_at < now() - make_interval(mins => $1))) AND attempts < $2 \
                     ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1) \
         RETURNING id, user_id",
    )
    .bind(STUCK_MINUTES as i32)
    .bind(MAX_ATTEMPTS)
    .fetch_optional(pool)
    .await?;
    let Some((id, user_id)) = claimed else { return Ok(None) };
    let path = std::env::temp_dir().join(format!("nomi-export-{id}.zip"));
    let outcome = async {
        build(pool, blobs, projects, user_id, &path).await?;
        let size = std::fs::metadata(&path)?.len() as i64;
        let key = format!("exports/{user_id}/{id}.zip");
        blobs.put_file(&key, &path, "application/zip").await.map_err(|e| ExportError::Storage(e.to_string()))?;
        Ok::<_, ExportError>((key, size))
    }
    .await;
    let _ = std::fs::remove_file(&path);
    match outcome {
        Ok((key, size)) => {
            sqlx::query("UPDATE data_exports SET status = 'ready', blob_key = $2, size_bytes = $3, ready_at = now(), expires_at = now() + make_interval(days => $4), error = NULL WHERE id = $1")
                .bind(id)
                .bind(&key)
                .bind(size)
                .bind(KEEP_DAYS as i32)
                .execute(pool)
                .await?;
            let locale = person_locale(pool, user_id).await;
            let notice = Notice { kind: Kind::Account, title: locale.t("export.ready_title"), body: locale.t("export.ready_body"), link: Some("/settings/legal".to_string()) };
            if let Err(e) = notifications::send(pool, user_id, notice).await {
                tracing::warn!(error = %e, export = %id, "data export: couldn't tell its person");
            }
        }
        Err(e) => {
            tracing::error!(error = %e, export = %id, "data export: build failed");
            sqlx::query("UPDATE data_exports SET status = CASE WHEN attempts >= $3 THEN 'failed' ELSE 'pending' END, error = $2 WHERE id = $1")
                .bind(id)
                .bind(e.to_string())
                .bind(MAX_ATTEMPTS)
                .execute(pool)
                .await?;
        }
    }
    Ok(Some(id))
}

async fn person_locale(pool: &PgPool, user_id: Uuid) -> nomi_i18n::Locale {
    let language: Option<String> = sqlx::query_scalar("SELECT language FROM user_preferences WHERE user_id = $1").bind(user_id).fetch_optional(pool).await.ok().flatten();
    nomi_i18n::Locale::from_code_or_default(language.as_deref())
}

/// Removes exports past their time (and failed ones a day old), file and row. How many went.
pub async fn expire(pool: &PgPool, blobs: &BlobStore) -> Result<usize, ExportError> {
    let gone: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, blob_key FROM data_exports WHERE (status = 'ready' AND expires_at < now()) OR (status = 'failed' AND created_at < now() - interval '1 day')",
    )
    .fetch_all(pool)
    .await?;
    let mut removed = 0;
    for (id, key) in gone {
        if let Some(key) = key {
            if let Err(e) = blobs.delete(&key).await {
                tracing::warn!(error = %e, export = %id, "data export: couldn't remove the file; will try again");
                continue;
            }
        }
        sqlx::query("DELETE FROM data_exports WHERE id = $1").bind(id).execute(pool).await?;
        removed += 1;
    }
    Ok(removed)
}

type ApiError = (StatusCode, String);

fn unavailable(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "data export: database error");
    (StatusCode::INTERNAL_SERVER_ERROR, "couldn't reach your export right now".to_string())
}

async fn latest(pool: &PgPool, user_id: Uuid) -> Result<Option<ExportStatus>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT {STATUS_COLUMNS} FROM data_exports WHERE user_id = $1 AND NOT (status = 'ready' AND expires_at < now()) ORDER BY created_at DESC LIMIT 1"
    ))
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// `GET /api/account/export`: the person's latest export (null when there's none).
pub async fn status_route(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Option<ExportStatus>>, ApiError> {
    latest(&state.pool, claims.sub).await.map(Json).map_err(unavailable)
}

/// `POST /api/account/export`: asks for one (202). While one is being made, that one is answered.
pub async fn request_route(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<(StatusCode, Json<ExportStatus>), ApiError> {
    if let Some(current) = latest(&state.pool, claims.sub).await.map_err(unavailable)? {
        if current.status == "pending" || current.status == "building" {
            return Ok((StatusCode::ACCEPTED, Json(current)));
        }
    }
    let created: ExportStatus = sqlx::query_as(&format!("INSERT INTO data_exports (user_id) VALUES ($1) RETURNING {STATUS_COLUMNS}"))
        .bind(claims.sub)
        .fetch_one(&state.pool)
        .await
        .map_err(unavailable)?;
    Ok((StatusCode::ACCEPTED, Json(created)))
}

/// `GET /api/account/export/download`: the person's ready export, while it lasts.
pub async fn download_route(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Response, ApiError> {
    let ready: Option<(String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT blob_key, ready_at FROM data_exports WHERE user_id = $1 AND status = 'ready' AND expires_at > now() AND blob_key IS NOT NULL ORDER BY ready_at DESC LIMIT 1",
    )
    .bind(claims.sub)
    .fetch_optional(&state.pool)
    .await
    .map_err(unavailable)?;
    let Some((key, ready_at)) = ready else { return Err((StatusCode::NOT_FOUND, "no export is ready".to_string())) };
    let bytes = nomi_storage::blob::attachment_store()
        .get_bytes(&key)
        .await
        .map_err(unavailable)?
        .ok_or((StatusCode::NOT_FOUND, "the export's file is gone".to_string()))?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/zip")
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"nomi-data-{}.zip\"", ready_at.format("%Y-%m-%d")))
        .body(Body::from(bytes))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_the_archive_are_plain_and_safe() {
        assert_eq!(slug("Warung Bu Sri!"), "warung-bu-sri");
        assert_eq!(slug("  "), "untitled");
        assert_eq!(file_name("../../etc/passwd"), "_.._etc_passwd");
        assert_eq!(file_name("..hidden"), "hidden");
        assert_eq!(file_name(""), "file");
    }

    #[test]
    fn every_section_hides_what_must_never_leave() {
        let hidden = |table: &str| SECTIONS.iter().find(|s| s.table == table).map(|s| s.hidden.to_vec()).unwrap_or_default();
        assert_eq!(hidden("web_credentials"), ["password_hash"]);
        assert!(hidden("workspace_connections").contains(&"refresh_token_encrypted"));
        assert!(hidden("llm_provider_connections").contains(&"api_key_encrypted"));
        assert_eq!(hidden("memory_items"), ["embedding"]);
        assert_eq!(hidden("legal_acceptances"), ["ip_hash"]);
        let files: std::collections::HashSet<&str> = SECTIONS.iter().map(|s| s.file).collect();
        assert_eq!(files.len(), SECTIONS.len(), "each section has its own file");
    }
}
