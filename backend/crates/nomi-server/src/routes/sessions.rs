use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, Packet, QoS};
use serde::{Deserialize, Serialize};
use nomi_agent_core::build::{Delivery, Mode, Taken};
use nomi_turn::ingest::Sent;
use uuid::Uuid;

use crate::app::AppState;
use nomi_auth::extractor::AuthClaims;
use nomi_turn::bootstrap::bootstrap_identity_and_session;
use nomi_turn::bootstrap::ensure_web_channel_identity;

#[derive(Serialize)]
pub struct CreateSessionResponse {
    pub session_id: Uuid,
}

pub async fn create_session(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<(StatusCode, Json<CreateSessionResponse>), (StatusCode, &'static str)> {
    ensure_web_channel_identity(&state.pool, claims.sub)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to resolve web identity"))?;

    let chat_id = Uuid::new_v4().to_string();
    let bootstrap_result = bootstrap_identity_and_session(
        &state.pool,
        "web",
        "dm",
        &chat_id,
        &claims.sub.to_string(),
        Some(claims.active_org_id),
    )
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to create session"))?;

    Ok((StatusCode::CREATED, Json(CreateSessionResponse { session_id: bootstrap_result.session_id })))
}

#[derive(Serialize)]
pub struct LastMessagePreview {
    pub content: String,
    pub created_at: DateTime<Utc>,
    /// The agent whose reply this is; null for a message a person wrote.
    pub agent_type: Option<String>,
}

#[derive(Serialize)]
pub struct SessionListItem {
    pub id: Uuid,
    pub channel: String,
    pub chat_type: String,
    pub chat_id: String,
    pub title: Option<String>,
    pub last_message: Option<LastMessagePreview>,
    pub agent_active: bool,
    pub working_agent: Option<String>,
    pub working_since: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    /// Set when this session has a project attached — the history list uses this to badge it and
    /// route into the project workspace instead of the plain chat page.
    pub project_id: Option<Uuid>,
    /// Pinned to the top of the list, and since when.
    pub pinned: bool,
    pub pinned_at: Option<DateTime<Utc>>,
    /// The project this chat was moved into (not its own project: that's `project_id`).
    pub in_project_id: Option<Uuid>,
    /// The crew who have answered in this chat, in the order they first did.
    pub agents: Vec<String>,
    /// Parent session ID when this session is a sub-chat (e.g. a visitor thread under a support key).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<Uuid>,
    /// Parent session title when this session is a sub-chat (for breadcrumb/back navigation).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_title: Option<String>,
    /// External reference identifier (e.g. visitor session_id) for support sub-sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_ref_id: Option<String>,
    /// Number of child sub-sessions grouped under this parent session.
    pub sub_session_count: i64,
}

#[derive(Serialize)]
pub struct ListSessionsResponse {
    pub sessions: Vec<SessionListItem>,
}

#[derive(Serialize)]
pub struct ParentSessionInfo {
    pub id: Uuid,
    pub title: Option<String>,
    pub chat_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ListSubSessionsResponse {
    pub parent: ParentSessionInfo,
    pub sessions: Vec<SessionListItem>,
}

#[derive(sqlx::FromRow)]
struct SessionListRow {
    id: Uuid,
    channel: String,
    chat_type: String,
    chat_id: String,
    title: Option<String>,
    last_content: Option<String>,
    last_created_at: Option<DateTime<Utc>>,
    agent_active: bool,
    updated_at: DateTime<Utc>,
    project_id: Option<Uuid>,
    pinned_at: Option<DateTime<Utc>>,
    in_project_id: Option<Uuid>,
    from_agent_side: Option<bool>,
    last_agent_name: Option<String>,
    agent_names: Vec<String>,
    parent_session_id: Option<Uuid>,
    parent_title: Option<String>,
    external_ref_id: Option<String>,
    sub_session_count: i64,
}

/// The person's top-level chats, latest first. Sub-sessions (`parent_session_id IS NOT NULL`,
/// such as individual visitor support threads) are grouped under their parent session so the
/// chat list stays uncluttered.
pub async fn list_sessions(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<ListSessionsResponse>, (StatusCode, &'static str)> {
    let rows: Vec<SessionListRow> = sqlx::query_as(
        "SELECT \
            s.id, s.channel, s.chat_type, s.chat_id, s.title, \
            COALESCE(lm.content, sub.last_content) AS last_content, \
            COALESCE(lm.created_at, sub.last_created_at) AS last_created_at, \
            EXISTS (SELECT 1 FROM agent_sessions ag WHERE ag.session_id = s.id AND ag.status = 'active') AS agent_active, \
            COALESCE(lm.created_at, sub.last_created_at, s.created_at) AS updated_at, \
            p.id AS project_id, s.pinned_at, s.in_project_id, \
            COALESCE(lm.sender_channel_identity_id IS NULL, sub.from_agent_side) AS from_agent_side, \
            COALESCE(lm.agent_display_name, sub.last_agent_name) AS last_agent_name, \
            COALESCE((SELECT array_agg(a.name ORDER BY a.first_at) FROM ( \
                SELECT m.agent_display_name AS name, MIN(m.created_at) AS first_at FROM messages m \
                WHERE m.session_id = s.id AND m.sender_channel_identity_id IS NULL AND m.agent_display_name IS NOT NULL AND m.content NOT LIKE '🧠%' \
                GROUP BY m.agent_display_name) a), '{}') AS agent_names, \
            s.parent_session_id, \
            NULL::text AS parent_title, \
            s.external_ref_id, \
            COALESCE(sub.cnt, 0) AS sub_session_count \
         FROM sessions s \
         LEFT JOIN LATERAL ( \
             SELECT content, created_at, sender_channel_identity_id, agent_display_name FROM messages m WHERE m.session_id = s.id AND m.content NOT LIKE '🧠%' \
             ORDER BY m.created_at DESC LIMIT 1 \
         ) lm ON true \
         LEFT JOIN LATERAL ( \
             SELECT \
                 COUNT(*)::bigint AS cnt, \
                 MAX(cm.created_at) AS last_created_at, \
                 (ARRAY_AGG(cm.content ORDER BY cm.created_at DESC) FILTER (WHERE cm.content IS NOT NULL))[1] AS last_content, \
                 (ARRAY_AGG(cm.agent_display_name ORDER BY cm.created_at DESC) FILTER (WHERE cm.content IS NOT NULL))[1] AS last_agent_name, \
                 (ARRAY_AGG(cm.sender_channel_identity_id IS NULL ORDER BY cm.created_at DESC) FILTER (WHERE cm.content IS NOT NULL))[1] AS from_agent_side \
             FROM sessions c \
             LEFT JOIN LATERAL ( \
                 SELECT content, created_at, sender_channel_identity_id, agent_display_name \
                 FROM messages m WHERE m.session_id = c.id AND m.content NOT LIKE '🧠%' \
                 ORDER BY m.created_at DESC LIMIT 1 \
             ) cm ON true \
             WHERE c.parent_session_id = s.id \
         ) sub ON true \
         LEFT JOIN LATERAL ( \
             SELECT chat_project(s.id) AS id \
         ) p ON true \
         WHERE s.org_id = $1 AND s.user_id = $2 \
           AND s.parent_session_id IS NULL \
           AND (lm.created_at IS NOT NULL OR p.id IS NOT NULL OR COALESCE(sub.cnt, 0) > 0) \
         ORDER BY COALESCE(lm.created_at, sub.last_created_at, s.created_at) DESC",
    )
    .bind(claims.active_org_id)
    .bind(claims.sub)
    .fetch_all(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to list sessions"))?;

    let sessions = build_session_list_items(&state.pool, claims.sub, rows).await?;
    Ok(Json(ListSessionsResponse { sessions }))
}

async fn build_session_list_items(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    rows: Vec<SessionListRow>,
) -> Result<Vec<SessionListItem>, (StatusCode, &'static str)> {
    // A custom agent goes by its own name in a chat and by its id as an agent type.
    let dynamic: std::collections::HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT name, id::text FROM dynamic_agents WHERE owner_user_id IS NULL OR owner_user_id = $1 ORDER BY owner_user_id NULLS FIRST, created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to list sessions"))?
    .into_iter()
    .collect();
    let agent_type_of = |name: &str| resolve_agent_type(&dynamic, name);

    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let working: std::collections::HashMap<Uuid, (Option<String>, Option<DateTime<Utc>>)> = sqlx::query_as::<_, (Uuid, Option<String>, Option<DateTime<Utc>>)>(
        "SELECT s.id, COALESCE(w.agent_type, CASE WHEN tj.claimed_at IS NOT NULL THEN 'chitchat' END), tj.claimed_at \
         FROM unnest($1::uuid[]) AS s(id) \
         LEFT JOIN LATERAL ( \
             SELECT ag.agent_type FROM agent_sessions ag WHERE ag.session_id = s.id AND ag.status = 'active' \
               AND ag.current_phase <> 'waiting' AND COALESCE((ag.state->>'paused_for_approval')::boolean, false) = false \
             ORDER BY ag.last_activity_at DESC LIMIT 1 \
         ) w ON true \
         LEFT JOIN LATERAL ( \
             SELECT claimed_at FROM turn_jobs WHERE session_id = s.id AND status = 'processing' ORDER BY claimed_at DESC NULLS LAST LIMIT 1 \
         ) tj ON true \
         WHERE w.agent_type IS NOT NULL OR tj.claimed_at IS NOT NULL",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to list sessions"))?
    .into_iter()
    .map(|(id, agent, since)| (id, (agent, since)))
    .collect();

    Ok(rows
        .into_iter()
        .map(|row| {
            let last_message = match (row.last_content, row.last_created_at) {
                (Some(content), Some(created_at)) => {
                    let agent_type = if row.from_agent_side.unwrap_or(false) {
                        row.last_agent_name.as_deref().map(agent_type_of)
                    } else {
                        None
                    };
                    Some(LastMessagePreview { content, created_at, agent_type })
                }
                _ => None,
            };
            let agents = row.agent_names.iter().map(|n| agent_type_of(n)).fold(Vec::new(), |mut all, t| {
                if !all.contains(&t) {
                    all.push(t);
                }
                all
            });
            SessionListItem {
                id: row.id,
                channel: row.channel,
                chat_type: row.chat_type,
                chat_id: row.chat_id,
                title: row.title,
                last_message,
                agent_active: row.agent_active,
                working_agent: working.get(&row.id).and_then(|(agent, _)| agent.clone()),
                working_since: working.get(&row.id).and_then(|(_, since)| *since),
                updated_at: row.updated_at,
                project_id: row.project_id,
                pinned: row.pinned_at.is_some(),
                pinned_at: row.pinned_at,
                in_project_id: row.in_project_id,
                agents,
                parent_session_id: row.parent_session_id,
                parent_title: row.parent_title,
                external_ref_id: row.external_ref_id,
                sub_session_count: row.sub_session_count,
            }
        })
        .collect())
}

/// `GET /api/sessions/:id` — returns metadata for a single session (including sub-sessions
/// excluded from the top-level `/api/sessions` list).
pub async fn get_session(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
) -> Result<Json<SessionListItem>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    let row: Option<SessionListRow> = sqlx::query_as(
        "SELECT \
            s.id, s.channel, s.chat_type, s.chat_id, s.title, \
            lm.content AS last_content, lm.created_at AS last_created_at, \
            EXISTS (SELECT 1 FROM agent_sessions ag WHERE ag.session_id = s.id AND ag.status = 'active') AS agent_active, \
            COALESCE(lm.created_at, s.created_at) AS updated_at, \
            chat_project(s.id) AS project_id, s.pinned_at, s.in_project_id, \
            (lm.sender_channel_identity_id IS NULL) AS from_agent_side, \
            lm.agent_display_name AS last_agent_name, \
            COALESCE((SELECT array_agg(a.name ORDER BY a.first_at) FROM ( \
                SELECT m.agent_display_name AS name, MIN(m.created_at) AS first_at FROM messages m \
                WHERE m.session_id = s.id AND m.sender_channel_identity_id IS NULL AND m.agent_display_name IS NOT NULL AND m.content NOT LIKE '🧠%' \
                GROUP BY m.agent_display_name) a), '{}') AS agent_names, \
            s.parent_session_id, \
            ps.title AS parent_title, \
            s.external_ref_id, \
            (SELECT COUNT(*)::bigint FROM sessions c WHERE c.parent_session_id = s.id) AS sub_session_count \
         FROM sessions s \
         LEFT JOIN sessions ps ON ps.id = s.parent_session_id \
         LEFT JOIN LATERAL ( \
             SELECT content, created_at, sender_channel_identity_id, agent_display_name FROM messages m WHERE m.session_id = s.id AND m.content NOT LIKE '🧠%' \
             ORDER BY m.created_at DESC LIMIT 1 \
         ) lm ON true \
         WHERE s.id = $1",
    )
    .bind(session_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load session"))?;
    let row = row.ok_or((StatusCode::NOT_FOUND, "session not found"))?;
    let mut items = build_session_list_items(&state.pool, claims.sub, vec![row]).await?;
    Ok(Json(items.remove(0)))
}

/// `GET /api/sessions/:id/sub-sessions` — lists all child sub-sessions under a parent session
/// (such as visitor conversations under a support key's parent session), newest first.
pub async fn list_sub_sessions(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(parent_id): Path<Uuid>,
) -> Result<Json<ListSubSessionsResponse>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, parent_id).await?;
    let parent: Option<(Uuid, Option<String>, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, title, chat_type, created_at FROM sessions WHERE id = $1",
    )
    .bind(parent_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load parent session"))?;
    let (pid, ptitle, ptype, pcreated) = parent.ok_or((StatusCode::NOT_FOUND, "session not found"))?;

    let rows: Vec<SessionListRow> = sqlx::query_as(
        "SELECT \
            s.id, s.channel, s.chat_type, s.chat_id, s.title, \
            lm.content AS last_content, lm.created_at AS last_created_at, \
            EXISTS (SELECT 1 FROM agent_sessions ag WHERE ag.session_id = s.id AND ag.status = 'active') AS agent_active, \
            COALESCE(lm.created_at, s.created_at) AS updated_at, \
            NULL::uuid AS project_id, s.pinned_at, s.in_project_id, \
            (lm.sender_channel_identity_id IS NULL) AS from_agent_side, \
            lm.agent_display_name AS last_agent_name, \
            COALESCE((SELECT array_agg(a.name ORDER BY a.first_at) FROM ( \
                SELECT m.agent_display_name AS name, MIN(m.created_at) AS first_at FROM messages m \
                WHERE m.session_id = s.id AND m.sender_channel_identity_id IS NULL AND m.agent_display_name IS NOT NULL AND m.content NOT LIKE '🧠%' \
                GROUP BY m.agent_display_name) a), '{}') AS agent_names, \
            s.parent_session_id, \
            $2::text AS parent_title, \
            s.external_ref_id, \
            0::bigint AS sub_session_count \
         FROM sessions s \
         LEFT JOIN LATERAL ( \
             SELECT content, created_at, sender_channel_identity_id, agent_display_name FROM messages m WHERE m.session_id = s.id AND m.content NOT LIKE '🧠%' \
             ORDER BY m.created_at DESC LIMIT 1 \
         ) lm ON true \
         WHERE s.parent_session_id = $1 \
         ORDER BY COALESCE(lm.created_at, s.created_at) DESC",
    )
    .bind(parent_id)
    .bind(&ptitle)
    .fetch_all(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to list sub-sessions"))?;

    let sessions = build_session_list_items(&state.pool, claims.sub, rows).await?;
    Ok(Json(ListSubSessionsResponse {
        parent: ParentSessionInfo { id: pid, title: ptitle, chat_type: ptype, created_at: pcreated },
        sessions,
    }))
}

/// A chat is private to the person who started it: sharing an organization with them doesn't let
/// anyone else read it, post into it or see its memories. Someone else's chat answers exactly like
/// one that doesn't exist. The exception is a project's chat: everyone in the project's
/// organization works on the project together in it.
pub(crate) async fn authorize_session_access(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<(), (StatusCode, &'static str)> {
    let row: Option<(Uuid, bool)> = sqlx::query_as(
        "SELECT s.org_id, s.user_id = $2 FROM sessions s WHERE s.id = $1 \
           AND (s.user_id = $2 OR EXISTS (SELECT 1 FROM projects p WHERE p.id = chat_project(s.id) AND can_open_project(p.id, $2)))",
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to look up session"))?;

    let (org_id, own) = row.ok_or((StatusCode::NOT_FOUND, "session not found"))?;
    if !own {
        return Ok(());
    }

    nomi_auth::authorize::authorize_org_action(pool, user_id, org_id, &["owner", "admin", "member"])
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "session not found"))?;

    Ok(())
}

/// Only the person who started a chat can delete it, shared project chat or not.
async fn authorize_session_owner(pool: &sqlx::PgPool, user_id: Uuid, session_id: Uuid) -> Result<(), (StatusCode, &'static str)> {
    authorize_session_access(pool, user_id, session_id).await?;
    let own: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sessions WHERE id = $1 AND user_id = $2)")
        .bind(session_id)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to look up session"))?;
    if own {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "only the person who started this chat can delete it"))
    }
}

async fn exec_delete_step(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    sql: &str,
    session_id: Uuid,
) -> Result<(), (StatusCode, &'static str)> {
    sqlx::query(sql).bind(session_id).execute(&mut **tx).await.map_err(|e| {
        tracing::error!(error = %e, sql = %sql, "failed to delete chat data");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete chat")
    })?;
    Ok(())
}

/// Deletes a chat and everything hanging off it: any attached project's files on disk, then (in
/// dependency order — none of these tables cascade from `sessions` except `projects`, which does)
/// every DB row that references the session, then the session itself. `projects`/`project_files`
/// clean up automatically via their existing `ON DELETE CASCADE`.
#[tracing::instrument(skip(state, claims))]
pub async fn delete_session(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    authorize_session_owner(&state.pool, claims.sub, session_id).await?;

    let project_ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM projects WHERE session_id = $1")
        .bind(session_id)
        .fetch_all(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to look up projects for session");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete chat")
        })?;

    for project_id in &project_ids {
        if let Err(e) = state.project_storage.delete_prefix(&project_id.to_string()).await {
            tracing::warn!(error = %e, project_id = %project_id, "failed to delete project files from disk");
        }
    }

    let mut tx = state.pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "failed to start transaction");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete chat")
    })?;

    for sql in [
        "DELETE FROM message_memory_usage WHERE message_id IN (SELECT id FROM messages WHERE session_id = $1)",
        "DELETE FROM agent_events WHERE session_id = $1",
        "DELETE FROM agent_sessions WHERE session_id = $1",
        "DELETE FROM agent_delegations WHERE session_id = $1",
        "DELETE FROM turn_jobs WHERE session_id = $1",
        "DELETE FROM messages WHERE session_id = $1",
        "DELETE FROM sessions WHERE id = $1",
    ] {
        exec_delete_step(&mut tx, sql, session_id).await?;
    }

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "failed to commit chat deletion");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete chat")
    })?;
    crate::chat_events::chat_deleted(claims.sub, session_id);

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct MessagesQuery {
    pub before: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Serialize)]
pub struct MessageItem {
    pub id: Uuid,
    pub sender: String,
    pub content: String,
    pub content_blocks: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub my_feedback: Option<String>,
    pub agent_display_name: Option<String>,
    /// How many memories this reply drew on.
    pub memory_count: i64,
    /// What the crew did on the way to this reply, and the pages they read (see message_steps).
    pub steps: Vec<super::message_steps::Step>,
    pub sources: Vec<super::message_steps::Source>,
    /// Who wrote it, when it's someone else's message in a shared project chat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    #[serde(skip)]
    pub sender_identity: Option<Uuid>,
    /// When the person last changed their message (see message_rerun).
    pub edited_at: Option<DateTime<Utc>>,
    /// Earlier takes of the person's message and its replies, kept when it ran again.
    pub versions: i64,
    /// What the crew learned from this message of the person's and still remembers (the viewer's
    /// own memories only): shown where it happened, with edit and undo.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub saved_memories: Vec<SavedMemory>,
    /// What this reply drew on from memory (the viewer's own memories only), most relevant first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used_memories: Vec<SavedMemory>,
    /// Files the person sent this message without, and why (the bubble's "Sent without" note).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<LeftOut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_version: Option<i64>,
}

impl MessageItem {
    pub fn sent(id: Uuid, content: String, left_out: Vec<LeftOut>, created_at: DateTime<Utc>) -> Self {
        Self {
            id,
            sender: "user".to_string(),
            content,
            content_blocks: None,
            created_at,
            my_feedback: None,
            agent_display_name: None,
            memory_count: 0,
            steps: Vec::new(),
            sources: Vec::new(),
            author_name: None,
            sender_identity: None,
            edited_at: None,
            versions: 0,
            saved_memories: Vec::new(),
            used_memories: Vec::new(),
            left_out,
            project_version: None,
        }
    }
}

/// Why a file was left out of a message.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeftOutReason {
    /// The chosen model can't read that kind of file.
    ModelCannotSee,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub name: String,
    pub reason: LeftOutReason,
    pub model_label: String,
}

/// Most files a message may list as left out, and the longest name or model label kept.
const MAX_LEFT_OUT: usize = 20;
const MAX_LEFT_OUT_NAME_CHARS: usize = 200;
const MAX_LEFT_OUT_LABEL_CHARS: usize = 80;

/// The notes as stored: bounded, with control characters dropped (the crew reads them).
fn clean_left_out(items: Vec<LeftOut>) -> Vec<LeftOut> {
    let tidy = |s: String, max: usize| s.chars().filter(|c| !c.is_control()).take(max).collect::<String>();
    items
        .into_iter()
        .take(MAX_LEFT_OUT)
        .map(|i| LeftOut { name: tidy(i.name, MAX_LEFT_OUT_NAME_CHARS), reason: i.reason, model_label: tidy(i.model_label, MAX_LEFT_OUT_LABEL_CHARS) })
        .collect()
}

#[derive(Serialize, Clone, Debug, sqlx::FromRow)]
pub struct SavedMemory {
    pub id: Uuid,
    pub content: String,
    pub kind: String,
}

/// Fills in each message's `saved_memories`: memories learned from it that are still active,
/// and only `me`'s (a teammate's memories never show in a shared chat).
pub(crate) async fn attach_saved_memories(pool: &sqlx::PgPool, me: Uuid, messages: &mut [MessageItem]) -> Result<(), sqlx::Error> {
    let ids: Vec<Uuid> = messages.iter().filter(|m| m.sender == "user").map(|m| m.id).collect();
    if ids.is_empty() {
        return Ok(());
    }
    let rows: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT source_message_id, id, content, COALESCE(kind, 'fact') FROM memory_items \
         WHERE source_message_id = ANY($1) AND user_id = $2 AND archived_at IS NULL ORDER BY created_at",
    )
    .bind(&ids)
    .bind(me)
    .fetch_all(pool)
    .await?;
    for message in messages.iter_mut() {
        message.saved_memories = rows.iter().filter(|(source, ..)| *source == message.id).map(|(_, id, content, kind)| SavedMemory { id: *id, content: content.clone(), kind: kind.clone() }).collect();
    }
    Ok(())
}

/// Fills in each reply's `used_memories`: the memories it drew on that are `me`'s.
pub(crate) async fn attach_used_memories(pool: &sqlx::PgPool, me: Uuid, messages: &mut [MessageItem]) -> Result<(), sqlx::Error> {
    let ids: Vec<Uuid> = messages.iter().filter(|m| m.memory_count > 0).map(|m| m.id).collect();
    if ids.is_empty() {
        return Ok(());
    }
    let rows: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT u.message_id, mi.id, mi.content, COALESCE(mi.kind, 'fact') FROM message_memory_usage u \
         JOIN memory_items mi ON mi.id = u.memory_id \
         WHERE u.message_id = ANY($1) AND mi.user_id = $2 ORDER BY u.message_id, mi.weight DESC NULLS LAST, mi.created_at DESC",
    )
    .bind(&ids)
    .bind(me)
    .fetch_all(pool)
    .await?;
    for message in messages.iter_mut() {
        message.used_memories = rows.iter().filter(|(used_by, ..)| *used_by == message.id).map(|(_, id, content, kind)| SavedMemory { id: *id, content: content.clone(), kind: kind.clone() }).collect();
    }
    Ok(())
}

/// Names the people other than `me` who wrote messages in a shared project chat.
async fn attach_authors(pool: &sqlx::PgPool, me: Uuid, messages: &mut [MessageItem]) -> Result<(), sqlx::Error> {
    let mut identities: Vec<Uuid> = messages.iter().filter_map(|m| m.sender_identity).collect();
    identities.sort();
    identities.dedup();
    if identities.is_empty() {
        return Ok(());
    }
    let names: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT ci.id, COALESCE(NULLIF(up.display_name, ''), split_part(COALESCE(w.email, g.email, ''), '@', 1)) \
         FROM channel_identities ci \
         LEFT JOIN user_profiles up ON up.user_id = ci.user_id \
         LEFT JOIN web_credentials w ON w.user_id = ci.user_id \
         LEFT JOIN google_identities g ON g.user_id = ci.user_id \
         WHERE ci.id = ANY($1) AND ci.user_id <> $2",
    )
    .bind(&identities)
    .bind(me)
    .fetch_all(pool)
    .await?;
    for message in messages.iter_mut() {
        if let Some(identity) = message.sender_identity {
            message.author_name = names.iter().find(|(id, _)| *id == identity).map(|(_, name)| name.clone());
        }
    }
    Ok(())
}

#[derive(Serialize)]
pub struct ListMessagesResponse {
    pub messages: Vec<MessageItem>,
    /// Older messages exist: ask again with `before` set to the first message's id.
    pub has_more: bool,
}

/// Messages before `oldest` back to the person's message that started its turn, so a page never
/// begins halfway through the crew's replies to one request.
const MESSAGE_COLUMNS: &str = "m.id, m.sender_channel_identity_id, m.content, m.created_at, m.content_blocks, mf.rating, m.agent_display_name, \
     (SELECT count(*) FROM message_memory_usage u WHERE u.message_id = m.id) AS memory_count, m.edited_at, \
     (SELECT count(*) FROM message_versions v WHERE v.message_id = m.id) AS versions, m.left_out, \
     (SELECT min(made.version) FROM project_versions made WHERE made.message_id = m.id) AS project_version";

type MessageRow = (Uuid, Option<Uuid>, String, DateTime<Utc>, Option<serde_json::Value>, Option<String>, Option<String>, i64, Option<DateTime<Utc>>, i64, Option<serde_json::Value>, Option<i64>);

fn to_message_item(
    (id, sender, content, created_at, content_blocks, my_feedback, agent_display_name, memory_count, edited_at, versions, left_out, project_version): MessageRow,
) -> MessageItem {
    MessageItem {
        id,
        sender: if sender.is_some() { "user".to_string() } else { "assistant".to_string() },
        content,
        content_blocks,
        created_at,
        my_feedback,
        agent_display_name,
        memory_count,
        steps: Vec::new(),
        sources: Vec::new(),
        author_name: None,
        sender_identity: sender,
        edited_at,
        versions,
        saved_memories: Vec::new(),
        used_memories: Vec::new(),
        left_out: left_out.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default(),
        project_version,
    }
}

pub async fn list_messages(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Query(query): Query<MessagesQuery>,
) -> Result<Json<ListMessagesResponse>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    let rows: Vec<MessageRow> = match query.before {
        Some(before_id) => sqlx::query_as(&format!(
            "SELECT {MESSAGE_COLUMNS} FROM messages m \
             LEFT JOIN message_feedback mf ON mf.message_id = m.id AND mf.user_id = $4 \
             WHERE m.session_id = $1 AND m.created_at < (SELECT created_at FROM messages WHERE id = $2) \
             ORDER BY m.created_at DESC LIMIT $3"
        ))
        .bind(session_id)
        .bind(before_id)
        .bind(limit)
        .bind(claims.sub)
        .fetch_all(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch messages"))?,
        None => sqlx::query_as(&format!(
            "SELECT {MESSAGE_COLUMNS} FROM messages m \
             LEFT JOIN message_feedback mf ON mf.message_id = m.id AND mf.user_id = $3 \
             WHERE m.session_id = $1 \
             ORDER BY m.created_at DESC LIMIT $2"
        ))
        .bind(session_id)
        .bind(limit)
        .bind(claims.sub)
        .fetch_all(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch messages"))?,
    };

    let mut rows = rows;
    // A page that would begin inside a thread (the crew's replies, cut from the request that
    // started them) reaches back to that request instead.
    if let Some(oldest) = rows.last().filter(|row| row.1.is_none()).map(|row| row.3) {
        let rest: Vec<MessageRow> = sqlx::query_as(&format!(
            "SELECT {MESSAGE_COLUMNS} FROM messages m \
             LEFT JOIN message_feedback mf ON mf.message_id = m.id AND mf.user_id = $3 \
             WHERE m.session_id = $1 AND m.created_at < $2 \
               AND m.created_at >= COALESCE((SELECT max(created_at) FROM messages \
                   WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL AND created_at < $2), '-infinity') \
             ORDER BY m.created_at DESC LIMIT 200"
        ))
        .bind(session_id)
        .bind(oldest)
        .bind(claims.sub)
        .fetch_all(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch messages"))?;
        rows.extend(rest);
    }
    let has_more = match rows.last() {
        Some(oldest) => sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM messages WHERE session_id = $1 AND created_at < $2)")
            .bind(session_id)
            .bind(oldest.3)
            .fetch_one(&state.pool)
            .await
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch messages"))?,
        None => false,
    };

    let mut messages: Vec<MessageItem> = rows.into_iter().map(to_message_item).collect();
    messages.reverse();
    if let Err(e) = super::message_steps::attach_steps(&state.pool, session_id, &mut messages).await {
        tracing::warn!(error = %e, "failed to load reply steps");
    }
    if let Err(e) = attach_authors(&state.pool, claims.sub, &mut messages).await {
        tracing::warn!(error = %e, "failed to name message authors");
    }
    if let Err(e) = attach_reminder_states(&state.pool, &mut messages).await {
        tracing::warn!(error = %e, "failed to load reminder states");
    }
    if let Err(e) = attach_saved_memories(&state.pool, claims.sub, &mut messages).await {
        tracing::warn!(error = %e, "failed to load saved memories");
    }
    if let Err(e) = attach_used_memories(&state.pool, claims.sub, &mut messages).await {
        tracing::warn!(error = %e, "failed to load used memories");
    }

    Ok(Json(ListMessagesResponse { messages, has_more }))
}

pub async fn get_message(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<MessageItem>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    let row: MessageRow = sqlx::query_as(&format!(
        "SELECT {MESSAGE_COLUMNS} FROM messages m \
         LEFT JOIN message_feedback mf ON mf.message_id = m.id AND mf.user_id = $3 \
         WHERE m.id = $1 AND m.session_id = $2"
    ))
    .bind(message_id)
    .bind(session_id)
    .bind(claims.sub)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch message"))?
    .ok_or((StatusCode::NOT_FOUND, "message not found"))?;

    let mut items = [to_message_item(row)];
    if let Err(e) = super::message_steps::attach_steps(&state.pool, session_id, &mut items).await {
        tracing::warn!(error = %e, "failed to load reply steps");
    }
    if let Err(e) = attach_authors(&state.pool, claims.sub, &mut items).await {
        tracing::warn!(error = %e, "failed to name message authors");
    }
    if let Err(e) = attach_reminder_states(&state.pool, &mut items).await {
        tracing::warn!(error = %e, "failed to load reminder states");
    }
    if let Err(e) = attach_saved_memories(&state.pool, claims.sub, &mut items).await {
        tracing::warn!(error = %e, "failed to load saved memories");
    }
    if let Err(e) = attach_used_memories(&state.pool, claims.sub, &mut items).await {
        tracing::warn!(error = %e, "failed to load used memories");
    }
    let [item] = items;
    Ok(Json(item))
}

/// A reminder card shows where its reminder stands now, not when it went off: `state` is
/// "open", "done", "snoozed" (with `snoozed_until`), "cancelled" or "gone" (deleted). Without
/// it, a card answered before a reload offers Done and Snooze again, and both fail.
pub(crate) async fn attach_reminder_states(pool: &sqlx::PgPool, messages: &mut [MessageItem]) -> Result<(), sqlx::Error> {
    let reminder_id = |block: &serde_json::Value| -> Option<Uuid> {
        (block.get("kind")?.as_str()? == "reminder").then(|| block.get("reminder_id")?.as_str()?.parse().ok()).flatten()
    };
    let ids: Vec<Uuid> = messages
        .iter()
        .filter_map(|m| m.content_blocks.as_ref()?.as_array())
        .flatten()
        .filter_map(reminder_id)
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let rows: Vec<(Uuid, String, DateTime<Utc>, Option<String>)> =
        sqlx::query_as("SELECT id, status, due_at, recurrence FROM reminders WHERE id = ANY($1)").bind(&ids).fetch_all(pool).await?;
    for message in messages.iter_mut() {
        let Some(blocks) = message.content_blocks.as_mut().and_then(|b| b.as_array_mut()) else { continue };
        for block in blocks.iter_mut() {
            let Some(id) = reminder_id(block) else { continue };
            let shown_due = block.get("due_at").and_then(|d| d.as_str()).and_then(|d| d.parse::<DateTime<Utc>>().ok());
            let (state, until) = match rows.iter().find(|row| row.0 == id) {
                None => ("gone", None),
                Some((_, status, _, _)) if status == "done" => ("done", None),
                Some((_, status, _, _)) if status == "cancelled" => ("cancelled", None),
                // Pushed past the time this card went off: snoozed, unless it repeats (then a
                // later due time is simply its next occurrence).
                Some((_, status, due_at, None)) if status == "active" && shown_due.is_some_and(|shown| *due_at > shown) => {
                    ("snoozed", Some(*due_at))
                }
                Some(_) => ("open", None),
            };
            if let Some(object) = block.as_object_mut() {
                object.insert("state".into(), state.into());
                if let Some(until) = until {
                    object.insert("snoozed_until".into(), until.to_rfc3339().into());
                }
            }
        }
    }
    Ok(())
}

#[derive(Serialize)]
pub struct AgentPlanItem {
    pub id: Uuid,
    pub title: String,
    pub version: i32,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    /// Where this version stands, from what's been done with it: "updated" once a newer version
    /// follows it, else "proposed", "active", "completed" or "blocked" (see `plan_state`).
    pub state: &'static str,
    /// The checklist as steps: who does each, where it stands (see `nomi_agent_core::plans::steps_from_checklist`).
    pub steps: Vec<nomi_agent_core::plans::PlanStep>,
    /// Seconds the steps still open are expected to take; null when the plan has no steps.
    pub estimate_seconds: Option<u32>,
}

/// The build that followed the newest version (a coding delegation handed over after it, before
/// any other plan in the chat), as it stands.
#[derive(Serialize)]
pub struct PlanBuild {
    pub delegation_id: Uuid,
    pub status: String,
    /// What its checks showed on the final files (nomi_agent_coding::report::BuildReport);
    /// null while it runs and for builds from before reports.
    pub report: Option<serde_json::Value>,
    pub error: Option<String>,
    pub updated_at: DateTime<Utc>,
    /// When Koda started on it, and when it ended (null while it runs): the build's real time.
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct ListAgentPlansResponse {
    pub plans: Vec<AgentPlanItem>,
    pub build: Option<PlanBuild>,
    /// The newest version's estimate: how long the plan is expected to take from here.
    pub estimate_seconds: Option<u32>,
}

/// Where the newest version of a plan stands. With a build: running is active, failed, stopped or
/// failing its checks is blocked, and finished is completed (its report says whether the checks
/// passed). Without one, it's completed once the person has ticked off every step, else proposed.
pub fn plan_state(build: Option<(&str, Option<&str>)>, content: Option<&str>) -> &'static str {
    match build {
        Some(("completed", Some("failing"))) => "blocked",
        Some(("completed", _)) => "completed",
        Some(("failed" | "cancelled", _)) => "blocked",
        Some(_) => "active",
        None => {
            let (done, total) = content.map(nomi_agent_core::plans::checklist_progress).unwrap_or((0, 0));
            if total > 0 && done == total {
                "completed"
            } else {
                "proposed"
            }
        }
    }
}

pub async fn list_agent_plans(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, agent_session_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ListAgentPlansResponse>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    let rows: Vec<(Uuid, String, i32, Option<String>, Option<String>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, title, version, content, content_s3_key, created_at FROM agent_plans \
         WHERE session_id = $1 AND agent_session_id = $2 ORDER BY version ASC",
    )
    .bind(session_id)
    .bind(agent_session_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch plans"))?;

    // The build handed over after the newest version, unless another plan in the chat (not one
    // written under the chat's own id, as delegated runs do) came between them.
    let newest_at = rows.last().map(|row| row.5);
    let build = match newest_at {
        Some(newest_at) => sqlx::query_as::<_, (Uuid, String, Option<serde_json::Value>, Option<String>, DateTime<Utc>, DateTime<Utc>, Option<DateTime<Utc>>)>(
            "SELECT d.id, d.status, d.report, d.error, COALESCE(d.completed_at, d.claimed_at, d.created_at), COALESCE(d.claimed_at, d.created_at), d.completed_at FROM agent_delegations d \
             WHERE d.session_id = $1 AND d.target_agent_type = $2 AND d.created_at >= $3 \
               AND NOT EXISTS (SELECT 1 FROM agent_plans o WHERE o.session_id = $1 AND o.agent_session_id NOT IN ($1, $4) \
                               AND o.created_at > $3 AND o.created_at <= d.created_at) \
             ORDER BY d.created_at DESC LIMIT 1",
        )
        .bind(session_id)
        .bind(nomi_agent_coding::CODING_AGENT_TYPE)
        .bind(newest_at)
        .bind(agent_session_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch plans"))?
        .map(|(delegation_id, status, report, error, updated_at, started_at, finished_at)| PlanBuild { delegation_id, status, report, error, updated_at, started_at, finished_at }),
        None => None,
    };

    // Whose steps they are: the crew member that wrote the plan, when it has a session of its own.
    let owner: Option<String> = sqlx::query_scalar("SELECT agent_type FROM agent_sessions WHERE id = $1")
        .bind(agent_session_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();

    let newest = rows.len().saturating_sub(1);
    let mut plans = Vec::with_capacity(rows.len());
    for (index, (id, title, version, content, content_s3_key, created_at)) in rows.into_iter().enumerate() {
        let resolved_content = match (content, content_s3_key) {
            (Some(inline), _) => Some(inline),
            (None, Some(key)) => match &state.s3 {
                Some(s3) => s3.get_object(&key).await.ok().flatten(),
                None => None,
            },
            (None, None) => None,
        };
        let plan_state = if index < newest {
            "updated"
        } else {
            let report_status = build.as_ref().and_then(|b| b.report.as_ref()).and_then(|r| r.get("status")).and_then(|s| s.as_str());
            plan_state(build.as_ref().map(|b| (b.status.as_str(), report_status)), resolved_content.as_deref())
        };
        // Only the newest version has a build to speak of.
        let stand = build.as_ref().filter(|_| index == newest).map(|b| nomi_agent_core::plans::BuildStand {
            status: b.status.as_str(),
            failing: b.report.as_ref().and_then(|r| r.get("status")).and_then(|s| s.as_str()) == Some("failing"),
            error: b.error.as_deref(),
        });
        let steps = resolved_content.as_deref().map(|c| nomi_agent_core::plans::steps_from_checklist(c, owner.as_deref(), stand)).unwrap_or_default();
        let estimate_seconds = nomi_agent_core::plans::estimate_seconds(&steps);
        plans.push(AgentPlanItem { id, title, version, content: resolved_content, created_at, state: plan_state, steps, estimate_seconds });
    }
    let estimate_seconds = plans.last().and_then(|p| p.estimate_seconds);

    Ok(Json(ListAgentPlansResponse { plans, build, estimate_seconds }))
}


/// Ticks or unticks the `index`-th task-list item (`- [ ]` / `- [x]`) in a plan's markdown,
/// counting items the way the chat's checklist does. `None` when there's no such item.
pub fn set_plan_item_done(markdown: &str, index: usize, done: bool) -> Option<String> {
    let mut seen = 0;
    let mut changed = false;
    let lines: Vec<String> = markdown
        .split('\n')
        .map(|line| {
            let Some((box_at, _)) = nomi_agent_core::plans::task_item(line) else {
                return line.to_string();
            };
            let this = seen;
            seen += 1;
            if this != index {
                return line.to_string();
            }
            changed = true;
            let mark = if done { "[x]" } else { "[ ]" };
            format!("{}{}{}", &line[..box_at], mark, &line[box_at + 3..])
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

#[derive(Deserialize)]
pub struct PlanItemRequest {
    pub done: bool,
}

/// The person ticks a step off (or back on) in a plan's checklist. Saved into that version's
/// markdown in place, so the agent sees the progress the next time it reads the plan.
pub async fn set_agent_plan_item(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, agent_session_id, plan_id, index)): Path<(Uuid, Uuid, Uuid, usize)>,
    Json(req): Json<PlanItemRequest>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT content, content_s3_key FROM agent_plans WHERE id = $1 AND session_id = $2 AND agent_session_id = $3",
    )
    .bind(plan_id)
    .bind(session_id)
    .bind(agent_session_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to update plan"))?;
    let (content, s3_key) = row.ok_or((StatusCode::NOT_FOUND, "plan not found"))?;

    let current = match (&content, &s3_key, &state.s3) {
        (Some(inline), _, _) => inline.clone(),
        (None, Some(key), Some(s3)) => s3
            .get_object(key)
            .await
            .ok()
            .flatten()
            .ok_or((StatusCode::BAD_GATEWAY, "failed to load plan"))?,
        _ => return Err((StatusCode::BAD_GATEWAY, "failed to load plan")),
    };
    let updated = set_plan_item_done(&current, index, req.done).ok_or((StatusCode::NOT_FOUND, "no such checklist item"))?;

    match (content, s3_key, &state.s3) {
        (Some(_), _, _) => {
            sqlx::query("UPDATE agent_plans SET content = $1 WHERE id = $2")
                .bind(&updated)
                .bind(plan_id)
                .execute(&state.pool)
                .await
                .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to update plan"))?;
        }
        (None, Some(key), Some(s3)) => {
            s3.put_object(&key, &updated, "text/markdown")
                .await
                .map_err(|_| (StatusCode::BAD_GATEWAY, "failed to save plan"))?;
        }
        _ => unreachable!("loaded above"),
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct UpdateSessionRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub pinned: Option<bool>,
    /// A project id moves the chat into it; `null` takes it out; absent leaves it.
    #[serde(default, deserialize_with = "present")]
    pub in_project_id: Option<Option<Uuid>>,
}

/// Tells a field sent as `null` (`Some(None)`) from one left out (`None`).
fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Option<Uuid>>, D::Error> {
    Option::<Uuid>::deserialize(deserializer).map(Some)
}

#[derive(Serialize)]
pub struct UpdateSessionResponse {
    pub title: Option<String>,
    pub pinned: bool,
    pub in_project_id: Option<Uuid>,
}

const UPDATE_FAILED: &str = "failed to update chat";

fn update_failed<E>(_: E) -> (StatusCode, &'static str) {
    (StatusCode::INTERNAL_SERVER_ERROR, UPDATE_FAILED)
}

/// The person renames a chat, pins or unpins it, or moves it into one of their projects (or out).
/// Anyone who can open a project's chat may rename it; pinning and moving are the owner's, since
/// they change where the chat sits in the owner's own list.
pub async fn rename_session(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(req): Json<UpdateSessionRequest>,
) -> Result<Json<UpdateSessionResponse>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    if req.title.is_none() && req.pinned.is_none() && req.in_project_id.is_none() {
        return Err((StatusCode::BAD_REQUEST, "nothing to change"));
    }

    let mut tx = state.pool.begin().await.map_err(update_failed)?;
    if let Some(title) = &req.title {
        if nomi_agent_core::chat_title::rename(&mut *tx, session_id, title).await.map_err(update_failed)?.is_none() {
            return Err((StatusCode::BAD_REQUEST, "title must not be empty"));
        }
    }

    if req.pinned.is_some() || req.in_project_id.is_some() {
        let (owner, own_project): (Option<Uuid>, bool) =
            sqlx::query_as("SELECT s.user_id, EXISTS (SELECT 1 FROM projects p WHERE p.session_id = s.id) FROM sessions s WHERE s.id = $1")
        .bind(session_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(update_failed)?;
        if owner != Some(claims.sub) {
            return Err((StatusCode::NOT_FOUND, "session not found"));
        }

        if let Some(pinned) = req.pinned {
            sqlx::query("UPDATE sessions SET pinned_at = CASE WHEN $2 THEN COALESCE(pinned_at, now()) END WHERE id = $1")
                .bind(session_id)
                .bind(pinned)
                .execute(&mut *tx)
                .await
                .map_err(update_failed)?;
        }

        if let Some(target) = req.in_project_id {
            if own_project {
                return Err((StatusCode::BAD_REQUEST, "a project's own chat stays with its project"));
            }
            // Filing a chat under a project only changes where it sits in the person's own list:
            // the chat stays private, so any project they can open will do.
            if let Some(project_id) = target {
                let openable: bool = sqlx::query_scalar("SELECT can_open_project($1, $2)")
                    .bind(project_id)
                    .bind(claims.sub)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(update_failed)?;
                if !openable {
                    return Err((StatusCode::NOT_FOUND, "project not found"));
                }
            }
            sqlx::query("UPDATE sessions SET in_project_id = $2 WHERE id = $1")
                .bind(session_id)
                .bind(target)
                .execute(&mut *tx)
                .await
                .map_err(update_failed)?;
        }
    }

    let (title, pinned, in_project_id): (Option<String>, bool, Option<Uuid>) =
        sqlx::query_as("SELECT title, pinned_at IS NOT NULL, in_project_id FROM sessions WHERE id = $1")
            .bind(session_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(update_failed)?;
    tx.commit().await.map_err(update_failed)?;
    Ok(Json(UpdateSessionResponse { title, pinned, in_project_id }))
}

#[derive(Deserialize)]
pub struct SendMessageRequest {
    pub text: String,
    /// Files the person sent this without (the model they chose can't read them).
    #[serde(default)]
    pub left_out: Vec<LeftOut>,
    #[serde(default)]
    pub mode: Option<Mode>,
    #[serde(default)]
    pub when: Delivery,
}

/// The most a message's text may hold, in characters (attached files are counted by name only;
/// their own limits are in nomi_attachments::limits). Longer goes as a file.
pub const MAX_MESSAGE_CHARS: usize = 10_000;

/// Whether `text` is over MAX_MESSAGE_CHARS, as the person reads it.
pub(crate) fn too_long(text: &str) -> bool {
    nomi_attachments::reference::readable(text).chars().count() > MAX_MESSAGE_CHARS
}

#[derive(Serialize)]
pub struct IngestMessageResponse {
    pub user_message: MessageItem,
    /// Set when the message was a stop command the supervisor handled on the spot (see
    /// nomi_agent_supervisor::stop): its reply, already in the chat. Nothing was queued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervisor_reply: Option<MessageItem>,
    pub taken: Taken,
}

async fn taken(pool: &sqlx::PgPool, session_id: Uuid, turn_job_id: Uuid, when: Delivery, text: &str) -> Result<Taken, sqlx::Error> {
    let (busy, steerable): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM turn_jobs WHERE session_id = $1 AND id <> $2 AND status IN ('pending', 'processing')), \
                COALESCE((SELECT kind = 'web' AND build_order = 'build_first' FROM projects WHERE session_id = $1 ORDER BY created_at DESC LIMIT 1), false) \
                    AND (SELECT mode FROM turn_jobs WHERE id = $2) = 'build' \
                    AND (SELECT mode FROM turn_jobs WHERE session_id = $1 AND id <> $2 AND status IN ('pending', 'processing') \
                         ORDER BY (status = 'processing') DESC, priority DESC, created_at LIMIT 1) IS NOT DISTINCT FROM 'build'",
    )
    .bind(session_id)
    .bind(turn_job_id)
    .fetch_one(pool)
    .await?;
    let steerable = steerable && nomi_agent_core::steer::is_for_the_builder(text);
    Ok(match (busy, steerable, when) {
        (false, _, _) => Taken::Now,
        (true, true, Delivery::Next) => Taken::Next,
        _ => Taken::After,
    })
}

#[tracing::instrument(skip(state, claims, req), fields(session_id = %session_id, user_id = %claims.sub, text_len = req.text.len()))]
pub async fn send_message(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(mut req): Json<SendMessageRequest>,
) -> Result<(StatusCode, Json<IngestMessageResponse>), (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    refuse_project_viewer(&state.pool, claims.sub, session_id).await?;

    if req.text.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "text must not be empty"));
    }
    if too_long(&req.text) {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "message is too long"));
    }

    let (channel, chat_type, chat_id, title): (String, String, String, Option<String>) =
        sqlx::query_as("SELECT channel, chat_type, chat_id, title FROM sessions WHERE id = $1")
            .bind(session_id)
            .fetch_one(&state.pool)
            .await
            .map_err(|e| {
                tracing::warn!(error = %e, "session lookup failed");
                (StatusCode::NOT_FOUND, "session not found")
            })?;

    if let Some(response) = try_stop_command(&state, &claims, &channel, &chat_type, &chat_id, &req.text).await? {
        let said = [Some(response.user_message.id), response.supervisor_reply.as_ref().map(|r| r.id)];
        announce_sent(&state.pool, claims.sub, session_id, title.clone(), said.into_iter().flatten()).await;
        return Ok((StatusCode::OK, Json(response)));
    }

    // Files the message points at must be the sender's own; their tags are rewritten from our
    // records so what agents read about a file is what was really uploaded.
    let (text, attachment_ids) = crate::routes::attachments::check_message_references(&state.pool, claims.sub, &req.text).await?;
    let left_out = clean_left_out(std::mem::take(&mut req.left_out));
    let req = SendMessageRequest { text, left_out: Vec::new(), ..req };

    // Someone working in a teammate's project chat may never have opened a chat of their own:
    // without their web identity, ingesting would file the message under a brand-new person.
    nomi_turn::bootstrap::ensure_web_channel_identity(&state.pool, claims.sub).await.map_err(|e| {
        tracing::error!(error = %e, "failed to resolve web identity");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to ingest message")
    })?;

    tracing::debug!(channel = %channel, chat_type = %chat_type, "ingesting inbound message");
    let left_out_json = (!left_out.is_empty()).then(|| serde_json::to_value(&left_out).unwrap_or_default());
    let ingested = nomi_turn::ingest::ingest_inbound_message_with(
        &state.pool,
        &channel,
        &chat_type,
        &chat_id,
        &claims.sub.to_string(),
        &req.text,
        Some(claims.active_org_id),
        Sent { left_out: left_out_json.as_ref(), mode: req.mode, when: req.when },
    )
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "ingest failed");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to ingest message")
    })?;
    tracing::info!(turn_job_id = %ingested.turn_job_id, "message ingested and queued");
    crate::routes::attachments::link_to_message(&state.pool, claims.sub, &attachment_ids, session_id, ingested.user_message_id).await;

    // First message on this session — kick off title generation in the background so it never
    // adds latency to sending a message. Race-safe: the UPDATE only applies WHERE title IS NULL.
    if title.is_none() {
        let pool = state.pool.clone();
        let settings_key = state.settings_key;
        let http_client = state.http_client.clone();
        let user_id = claims.sub;
        let first_message = nomi_attachments::reference::readable(&req.text);
        tokio::spawn(async move {
            generate_session_title(pool, session_id, user_id, settings_key, http_client, first_message).await;
        });
    }

    let (created_at,): (DateTime<Utc>,) = sqlx::query_as("SELECT created_at FROM messages WHERE id = $1")
        .bind(ingested.user_message_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to fetch persisted user message");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch persisted user message")
        })?;

    announce_sent(&state.pool, claims.sub, session_id, title, [ingested.user_message_id]).await;
    let taken = taken(&state.pool, session_id, ingested.turn_job_id, req.when, &req.text).await.map_err(|e| {
        tracing::error!(error = %e, "failed to see when the message is taken");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to ingest message")
    })?;

    let user_message = MessageItem::sent(ingested.user_message_id, req.text, left_out, created_at);

    Ok((StatusCode::ACCEPTED, Json(IngestMessageResponse { user_message, supervisor_reply: None, taken })))
}

/// What was just said in a chat reaches the person's other devices: the messages go to the
/// chat's own topic, so a device with the chat open shows them (the device that sent them
/// already has them, and ignores the copy), and every device hears the chat moved on, so its
/// chat list does too. Best effort: a missed event is caught up the next time the chat loads.
pub(crate) async fn announce_sent(pool: &sqlx::PgPool, user_id: Uuid, session_id: Uuid, title: Option<String>, message_ids: impl IntoIterator<Item = Uuid>) {
    let Some(publisher) = crate::project_events::publisher() else { return };
    for message_id in message_ids {
        if let Err(e) = publisher.publish(session_id, &nomi_realtime::StreamEnvelope::MessageCreated { message_id }).await {
            tracing::debug!(error = %e, %session_id, "couldn't announce a sent message");
        }
    }
    let project_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM projects WHERE session_id = $1 ORDER BY created_at DESC LIMIT 1")
        .bind(session_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    let chat_updated = nomi_realtime::UserEnvelope::ChatUpdated { session_id, project_id, title };
    if let Err(e) = publisher.publish_to_user(user_id, &chat_updated).await {
        tracing::debug!(error = %e, %session_id, "couldn't tell the person's other devices about a chat");
    }
}

/// A project's chat takes messages only from people who may change the project, not its viewers,
/// and an issue chat takes none once its issue is finished (in Done or Closed).
pub(crate) async fn refuse_project_viewer(pool: &sqlx::PgPool, user_id: Uuid, session_id: Uuid) -> Result<(), (StatusCode, &'static str)> {
    // The project's own chat or one of its issue chats; an issue chat whose issue is Done or
    // Closed is read-only for everyone.
    let (project, finished_issue): (Option<Uuid>, bool) = sqlx::query_as(
        "SELECT chat_project($1), EXISTS (SELECT 1 FROM project_issues WHERE session_id = $1 AND status = 'closed')",
    )
    .bind(session_id)
    .fetch_one(pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to look up the project"))?;
    if finished_issue {
        return Err((StatusCode::CONFLICT, "this issue is finished; its chat is read-only"));
    }
    let Some(project_id) = project else { return Ok(()) };
    match crate::routes::deploy::project_role(pool, project_id, user_id).await {
        Ok("viewer") => Err((StatusCode::FORBIDDEN, "you can view this project but not change it")),
        _ => Ok(()),
    }
}

async fn fetch_message_created_at(pool: &sqlx::PgPool, message_id: Uuid) -> Result<DateTime<Utc>, (StatusCode, &'static str)> {
    sqlx::query_scalar("SELECT created_at FROM messages WHERE id = $1").bind(message_id).fetch_one(pool).await.map_err(|e| {
        tracing::error!(error = %e, "failed to fetch persisted message");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch persisted message")
    })
}

/// "stop" / "stop all agents" can't wait in the turn queue behind the agent it means to stop,
/// so the supervisor handles it here, before anything is queued.
async fn try_stop_command(
    state: &AppState,
    claims: &nomi_auth::claims::Claims,
    channel: &str,
    chat_type: &str,
    chat_id: &str,
    text: &str,
) -> Result<Option<IngestMessageResponse>, (StatusCode, &'static str)> {
    if !nomi_agent_supervisor::stop::looks_like_stop_command(text) {
        return Ok(None);
    }
    let bootstrap = nomi_turn::bootstrap::bootstrap_identity_and_session(
        &state.pool,
        channel,
        chat_type,
        chat_id,
        &claims.sub.to_string(),
        Some(claims.active_org_id),
    )
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "bootstrap failed");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to ingest message")
    })?;
    let registry = crate::build_agent_registry(&state.pool, state.project_storage.clone(), state.tool_catalog.clone());
    let outcome = nomi_agent_supervisor::stop::handle_stop_message(
        &state.pool,
        &registry,
        bootstrap.session_id,
        bootstrap.sender_channel_identity_id,
        bootstrap.user_id,
        text,
    )
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "stop command failed");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to stop agents")
    })?;
    let Some(outcome) = outcome else {
        return Ok(None);
    };
    tracing::info!(stopped = ?outcome.report.stopped, chats = outcome.report.chats, "supervisor stopped agents");

    let user_message = MessageItem::sent(outcome.user_message_id, text.to_string(), Vec::new(), fetch_message_created_at(&state.pool, outcome.user_message_id).await?);
    // Background task cards the stop ended: every device fetches them again.
    for (session_id, message_id) in &outcome.report.updated_message_ids {
        crate::chat_events::message_updated(bootstrap.user_id, *session_id, *message_id);
    }
    let supervisor_reply = MessageItem {
        id: outcome.reply_message_id,
        sender: "assistant".to_string(),
        content: outcome.reply,
        content_blocks: nomi_agent_supervisor::stop::stopped_blocks(&outcome.report),
        created_at: fetch_message_created_at(&state.pool, outcome.reply_message_id).await?,
        my_feedback: None,
        agent_display_name: Some("Supervisor".to_string()),
        memory_count: 0,
        steps: Vec::new(),
        sources: Vec::new(),
        author_name: None,
        sender_identity: None,
        edited_at: None,
        versions: 0,
        saved_memories: Vec::new(),
        used_memories: Vec::new(),
        left_out: Vec::new(),
        project_version: None,
    };
    Ok(Some(IngestMessageResponse { user_message, supervisor_reply: Some(supervisor_reply), taken: Taken::Now }))
}

const TITLE_FALLBACK_MAX_CHARS: usize = 60;
const TITLE_GENERATION_MAX_TOKENS: u32 = 32;

/// Fallback title source when the LLM's own title attempt is missing or degenerate — the raw
/// first message, trimmed to a sane length on a word boundary.
fn truncate_for_title(message: &str) -> String {
    let trimmed = message.trim();
    if trimmed.chars().count() <= TITLE_FALLBACK_MAX_CHARS {
        return trimmed.to_string();
    }
    let mut truncated: String = trimmed.chars().take(TITLE_FALLBACK_MAX_CHARS).collect();
    if let Some(last_space) = truncated.rfind(' ') {
        truncated.truncate(last_space);
    }
    format!("{}…", truncated.trim_end())
}

/// One-shot, tool-free completion that titles a new chat from its first message — fired in the
/// background from send_message so it never delays the reply the user is actually waiting for.
async fn generate_session_title(
    pool: sqlx::PgPool,
    session_id: Uuid,
    user_id: Uuid,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
    first_message: String,
) {
    let provider = crate::bootstrap::build_llm_provider_in_session(&pool, user_id, session_id, &settings_key, http_client, crate::bootstrap::ModelPurpose::Chat).await;
    let locale = match pool.acquire().await {
        Ok(mut conn) => nomi_agent_core::user_locale(&mut conn, user_id).await,
        Err(_) => nomi_agent_core::Locale::En,
    };
    let request = nomi_llm::LlmRequest {
        system: Some(format!(
            "{}\n\nWrite the title in {}, unless the message is in another language.",
            nomi_soul::body(nomi_soul::ids::SESSION_TITLE),
            locale.english_name()
        )),
        messages: vec![nomi_llm::LlmMessage {
            role: nomi_llm::LlmRole::User,
            content: vec![nomi_llm::ContentBlock::Text { text: first_message.clone() }],
        }],
        tools: vec![],
        max_tokens: TITLE_GENERATION_MAX_TOKENS,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };

    let generated = match nomi_llm::complete(provider.as_ref(), request).await {
        Ok(response) => response.content.into_iter().find_map(|block| match block {
            nomi_llm::ContentBlock::Text { text } => Some(text.trim().trim_matches('"').to_string()),
            _ => None,
        }),
        Err(e) => {
            tracing::warn!(error = %e, session_id = %session_id, "failed to generate session title");
            None
        }
    };

    // A degenerate reply (empty, or a single word the model produced despite the prompt) isn't
    // worth persisting as-is — fall back to the raw first message, trimmed to a sane length,
    // rather than titling the chat "Spicy".
    let title = match generated {
        Some(t) if t.split_whitespace().count() >= 2 => t,
        _ => truncate_for_title(&first_message),
    };
    if title.is_empty() {
        return;
    }

    let _ = sqlx::query("UPDATE sessions SET title = $1 WHERE id = $2 AND title IS NULL")
        .bind(&title)
        .bind(session_id)
        .execute(&pool)
        .await;
}

#[derive(Deserialize)]
pub struct FeedbackRequest {
    pub rating: String,
    /// Why a reply missed, the one reason older apps send (thumbs-down only).
    #[serde(default)]
    pub reason: Option<String>,
    /// Every reason it missed (thumbs-down only).
    #[serde(default)]
    pub reasons: Vec<String>,
    /// What went wrong in the person's own words (thumbs-down only).
    #[serde(default)]
    pub note: Option<String>,
    /// Whether the chat may be read to look into it (thumbs-down only).
    #[serde(default)]
    pub include_chat: bool,
}

/// Why a reply missed: the memory sheet's reasons (`wrong_memory` opens the memories it used) and
/// the dislike form's.
const ALLOWED_REASONS: [&str; 9] = ["wrong_memory", "not_relevant", "too_long", "other", "inaccurate", "ignored", "wrong_crew", "outdated", "unsafe"];
/// The reasons older apps send one of, which `message_feedback.reason` still holds.
const SINGLE_REASONS: [&str; 4] = ["wrong_memory", "not_relevant", "too_long", "other"];
const MAX_NOTE_CHARS: usize = 2000;

async fn previous_rating(pool: &sqlx::PgPool, message_id: Uuid, user_id: Uuid) -> Result<Option<String>, (StatusCode, &'static str)> {
    sqlx::query_scalar("SELECT rating FROM message_feedback WHERE message_id = $1 AND user_id = $2")
        .bind(message_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to save feedback"))
}

/// The memories a reply drew on get stronger with a thumbs-up and weaker with a thumbs-down;
/// changing or removing the rating takes its effect back. Best-effort: the rating itself is saved.
async fn reinforce_memories(pool: &sqlx::PgPool, message_id: Uuid, previous: Option<&str>, current: Option<&str>) {
    use nomi_agent_core::memory::{reinforce_change, ReinforcementSignal};
    let previous = previous.and_then(ReinforcementSignal::from_rating);
    let current = current.and_then(ReinforcementSignal::from_rating);
    if let Err(e) = reinforce_change(pool, message_id, previous, current).await {
        tracing::warn!(error = %e, %message_id, "failed to reinforce memories from feedback");
    }
}

const ALLOWED_RATINGS: [&str; 2] = ["up", "down"];

async fn authorize_message_in_session(
    pool: &sqlx::PgPool,
    session_id: Uuid,
    message_id: Uuid,
) -> Result<(), (StatusCode, &'static str)> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM messages WHERE id = $1 AND session_id = $2)")
        .bind(message_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to look up message"))?;
    if exists {
        Ok(())
    } else {
        Err((StatusCode::NOT_FOUND, "message not found"))
    }
}

pub async fn put_message_feedback(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<FeedbackRequest>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    authorize_message_in_session(&state.pool, session_id, message_id).await?;

    if !ALLOWED_RATINGS.contains(&req.rating.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "rating must be 'up' or 'down'"));
    }
    let down = req.rating == "down";
    let mut reasons: Vec<String> = Vec::new();
    for reason in req.reasons.iter().chain(req.reason.iter()).filter(|_| down) {
        if !reasons.contains(reason) {
            reasons.push(reason.clone());
        }
    }
    if reasons.iter().any(|r| !ALLOWED_REASONS.contains(&r.as_str())) {
        return Err((StatusCode::BAD_REQUEST, "unknown reason"));
    }
    let note = req.note.as_deref().map(str::trim).filter(|note| down && !note.is_empty());
    if note.is_some_and(|note| note.chars().count() > MAX_NOTE_CHARS) {
        return Err((StatusCode::BAD_REQUEST, "note is too long"));
    }
    let reason = reasons.iter().find(|r| SINGLE_REASONS.contains(&r.as_str()));
    let previous = previous_rating(&state.pool, message_id, claims.sub).await?;

    sqlx::query(
        "INSERT INTO message_feedback (message_id, user_id, rating, reason, reasons, note, include_chat) VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (message_id, user_id) DO UPDATE SET rating = EXCLUDED.rating, reason = EXCLUDED.reason, \
         reasons = EXCLUDED.reasons, note = EXCLUDED.note, include_chat = EXCLUDED.include_chat",
    )
    .bind(message_id)
    .bind(claims.sub)
    .bind(&req.rating)
    .bind(reason)
    .bind(&reasons)
    .bind(note)
    .bind(down && req.include_chat)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to save message feedback");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to save feedback")
    })?;
    reinforce_memories(&state.pool, message_id, previous.as_deref(), Some(&req.rating)).await;

    Ok(StatusCode::NO_CONTENT)
}

/// What "don't ask again" asks for: `true` keeps it for the whole tool (as before), or
/// `{ "scope": "recipient", "value": "bu.sri@example.com" }` keeps it for that recipient only.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum RememberRequest {
    Everything(bool),
    Scoped { scope: String, value: String },
}

impl Default for RememberRequest {
    fn default() -> Self {
        Self::Everything(false)
    }
}

#[derive(Deserialize)]
pub struct ApprovalRequest {
    pub decision: String,
    #[serde(default)]
    pub remember: RememberRequest,
    /// The person's edits to what the tool will be run with (approve only): the whole input.
    #[serde(default)]
    pub input: Option<serde_json::Value>,
}

/// The input the tool's schema says is wrong, or `None` when it fits (or the tool's schema
/// isn't known, which leaves the call to the tool itself).
async fn edited_input_problem(
    state: &AppState,
    session_id: Uuid,
    message_id: Uuid,
    edited: &serde_json::Value,
) -> Result<Option<String>, (StatusCode, &'static str)> {
    let internal = |_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to check the edited input");
    let row: Option<(String, serde_json::Value, Uuid)> = sqlx::query_as(
        "SELECT a.agent_type, a.state, ci.user_id FROM agent_sessions a JOIN channel_identities ci ON ci.id = a.sender_channel_identity_id \
         WHERE a.state->>'pending_approval_message_id' = $1",
    )
    .bind(message_id.to_string())
    .fetch_optional(&state.pool)
    .await
    .map_err(internal)?;
    let Some((agent_type, paused, user_id)) = row else { return Ok(None) };

    let pending_id = paused["pending_tool_use_id"].as_str().unwrap_or_default();
    let blocks: Vec<nomi_llm::ContentBlock> = serde_json::from_value(paused["tool_use_blocks"].clone()).unwrap_or_default();
    let Some(tool_name) = blocks.iter().find_map(|b| match b {
        nomi_llm::ContentBlock::ToolUse { id, name, .. } if id == pending_id => Some(name.clone()),
        _ => None,
    }) else {
        return Ok(None);
    };

    let registry = crate::build_agent_registry(&state.pool, state.project_storage.clone(), state.tool_catalog.clone());
    let mut conn = state.pool.acquire().await.map_err(internal)?;
    let Some(agent) = nomi_turn::resolve_agent(&mut conn, &registry, &state.tool_catalog, &agent_type).await else { return Ok(None) };
    let mut definitions = agent.tools();
    definitions.extend(agent.chat_tools(&mut conn, session_id, user_id, &[]).await);
    Ok(definitions
        .iter()
        .find(|t| t.name == tool_name)
        .and_then(|t| nomi_agent_core::input_check::check_input(&t.input_schema, edited).err()))
}

pub async fn resolve_approval(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ApprovalRequest>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    authorize_message_in_session(&state.pool, session_id, message_id).await?;

    if req.decision != "approve" && req.decision != "deny" {
        return Err((StatusCode::BAD_REQUEST, "decision must be 'approve' or 'deny'"));
    }
    if let RememberRequest::Scoped { scope, value } = &req.remember {
        if scope != nomi_agent_core::permissions::SCOPE_RECIPIENT || value.trim().is_empty() {
            return Err((StatusCode::BAD_REQUEST, "remember.scope must be 'recipient' with a value"));
        }
    }
    if req.input.is_some() && req.decision != "approve" {
        return Err((StatusCode::BAD_REQUEST, "only an approval can carry edited input"));
    }
    if req.input.as_ref().is_some_and(|edited| !edited.is_object()) {
        return Err((StatusCode::BAD_REQUEST, "input must be an object"));
    }

    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM agent_sessions WHERE state->>'pending_approval_message_id' = $1 AND (state->>'paused_for_approval')::boolean = true)",
    )
    .bind(message_id.to_string())
    .fetch_one(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to check approval status"))?;

    if !pending {
        return Err((StatusCode::CONFLICT, "this action is no longer pending"));
    }

    if let Some(edited) = &req.input {
        if let Some(problem) = edited_input_problem(&state, session_id, message_id, edited).await? {
            tracing::debug!(%problem, %message_id, "edited approval input refused");
            return Err((StatusCode::BAD_REQUEST, "the edited input doesn't fit what this tool takes"));
        }
    }

    let (remember, extras) = match &req.remember {
        RememberRequest::Everything(all) => (*all, nomi_turn::approval::Extras::default()),
        RememberRequest::Scoped { scope, value } => (
            false,
            nomi_turn::approval::Extras { remember_scope: Some(scope.clone()), remember_value: Some(value.trim().to_string()), ..Default::default() },
        ),
    };
    let extras = nomi_turn::approval::Extras { edited_input: req.input.clone(), ..extras };

    let mut tx = state.pool.begin().await.map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to start transaction"))?;
    nomi_turn::approval::enqueue_with(&mut tx, message_id, &req.decision, remember, &extras)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to queue approval decision"))?;
    // Reflect both approve and deny immediately on the approval card so native and web clients
    // update right away instead of waiting for the background resume worker to finish the tool.
    let status_value = if req.decision == "approve" { "\"approved\"" } else { "\"denied\"" };
    sqlx::query(
        "UPDATE messages SET content_blocks = jsonb_set(jsonb_set(content_blocks, '{0,status}', $2::jsonb), '{0,decided_at}', to_jsonb(now())) \
         WHERE id = $1 AND content_blocks->0->>'status' = 'pending'",
    )
    .bind(message_id)
    .bind(status_value)
    .execute(&mut *tx)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to record the decision"))?;
    tx.commit().await.map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to queue approval decision"))?;
    crate::chat_events::message_updated(claims.sub, session_id, message_id);

    Ok(StatusCode::ACCEPTED)
}

pub async fn delete_message_feedback(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    authorize_message_in_session(&state.pool, session_id, message_id).await?;

    let previous = previous_rating(&state.pool, message_id, claims.sub).await?;
    sqlx::query("DELETE FROM message_feedback WHERE message_id = $1 AND user_id = $2")
        .bind(message_id)
        .bind(claims.sub)
        .execute(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to delete message feedback");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to delete feedback")
        })?;
    reinforce_memories(&state.pool, message_id, previous.as_deref(), None).await;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn session_stream(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    headers: axum::http::HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    let broker_host = state.mqtt_broker_host.clone();
    let broker_port = state.mqtt_broker_port;
    let identity = crate::presence::RelayIdentity::relay(&headers, CHAT_RELAY);
    Ok(ws.on_upgrade(move |socket| relay_topic(socket, format!("chat/{session_id}/stream"), broker_host, broker_port, identity)))
}

/// What the chat relay's broker connections are called, after the device id.
const CHAT_RELAY: &str = "ws-bridge";
/// What a browser's activity feed connection is called when it has no device id.
const ACTIVITY_RELAY: &str = "ws-activity";

#[derive(Serialize)]
pub struct AgentActivityItem {
    pub id: Uuid,
    pub target_agent_type: String,
    pub task: String,
    pub status: String,
    pub result: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    /// What a build's checks showed on its final files (nomi_agent_coding::report::BuildReport);
    /// null for every other delegation.
    pub report: Option<serde_json::Value>,
}

pub async fn list_agent_activity(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
) -> Result<Json<Vec<AgentActivityItem>>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    #[allow(clippy::type_complexity)]
    let rows: Vec<(Uuid, String, String, String, Option<String>, Option<String>, DateTime<Utc>, Option<DateTime<Utc>>, Option<serde_json::Value>)> =
        sqlx::query_as(
            "SELECT id, target_agent_type, task, status, result, error, created_at, completed_at, report \
             FROM agent_delegations WHERE session_id = $1 ORDER BY created_at DESC LIMIT 20",
        )
        .bind(session_id)
        .fetch_all(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to list agent activity");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to list agent activity")
        })?;

    let items = rows
        .into_iter()
        .map(|(id, target_agent_type, task, status, result, error, created_at, completed_at, report)| AgentActivityItem {
            id, target_agent_type, task, status, result, error, created_at, completed_at, report,
        })
        .collect();

    Ok(Json(items))
}

#[derive(Serialize)]
pub struct AgentStatusResponse {
    pub agent_session_id: Uuid,
    pub agent_type: String,
    pub current_phase: String,
    pub current_phase_detail: Option<String>,
}

pub async fn get_agent_status(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
) -> Result<Json<Option<AgentStatusResponse>>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;

    let row: Option<(Uuid, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, agent_type, current_phase, current_phase_detail FROM agent_sessions \
         WHERE session_id = $1 AND status = 'active' ORDER BY started_at DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to load agent status");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load agent status")
    })?;

    Ok(Json(row.map(|(agent_session_id, agent_type, current_phase, current_phase_detail)| AgentStatusResponse {
        agent_session_id,
        agent_type,
        current_phase,
        current_phase_detail,
    })))
}

/// The person's own live feed: what concerns them whichever chat they have open (a chat they
/// left finishing, or waiting on them). The app keeps it open while it's open.
///
#[derive(Deserialize, Default)]
pub struct ActivityWsQuery {
    pub tab: Option<String>,
}

/// It is also the browser tab's presence connection: its broker client id is `<deviceId>-<tabId>`,
/// and the tab says when it is hidden (`{"op":"presence","state":"away"}`) or shown again.
pub async fn user_activity_stream(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    axum::extract::Query(query): axum::extract::Query<ActivityWsQuery>,
    headers: axum::http::HeaderMap,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    let (broker_host, broker_port) = (state.mqtt_broker_host.clone(), state.mqtt_broker_port);
    // Both of the person's topics (`activity` and `stream`) plus `system/maintenance` so open
    // tabs react immediately when an admin toggles maintenance mode.
    let topics = vec![format!("user/{}/+", claims.sub), crate::routes::maintenance::MAINTENANCE_TOPIC.to_string()];
    let identity = crate::presence::RelayIdentity::presence_with_tab(&headers, query.tab.as_deref(), claims.sub, ACTIVITY_RELAY);
    ws.on_upgrade(move |socket| relay_topics(socket, topics, broker_host, broker_port, identity))
}

/// Forwards everything published on `topic` to the socket until either side goes away. A presence
/// connection says `online` once subscribed and passes on the app's `presence` frames; when the
/// socket goes, dropping the broker connection sends its `offline` last will.
pub(crate) async fn relay_topic(socket: WebSocket, topic: String, broker_host: String, broker_port: u16, identity: crate::presence::RelayIdentity) {
    relay_topics(socket, vec![topic], broker_host, broker_port, identity).await;
}

const SOCKET_KEEPALIVE: std::time::Duration = std::time::Duration::from_secs(20);

fn pong() -> Message {
    Message::Text(serde_json::json!({ "kind": "Pong" }).to_string())
}

fn is_ping(text: &str) -> bool {
    matches!(serde_json::from_str(text), Ok(nomi_realtime::ClientFrame::Ping))
}

fn socket_keepalive() -> tokio::time::Interval {
    let mut keepalive = tokio::time::interval_at(tokio::time::Instant::now() + SOCKET_KEEPALIVE, SOCKET_KEEPALIVE);
    keepalive.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    keepalive
}

pub(crate) async fn relay_topics(mut socket: WebSocket, topics: Vec<String>, broker_host: String, broker_port: u16, identity: crate::presence::RelayIdentity) {
    let (client, mut eventloop) = AsyncClient::new(identity.options(broker_host.clone(), broker_port), 16);
    for topic in &topics {
        if let Err(e) = client.subscribe(topic, QoS::AtMostOnce).await {
            tracing::warn!(
                %topic,
                client_id = %identity.client_id,
                broker = %broker_host,
                port = broker_port,
                error = %e,
                "relay_topic: failed to subscribe to MQTT broker; closing WebSocket"
            );
            return; // socket closes on drop
        }
    }
    let topic = topics.first().cloned().unwrap_or_default();
    if let Some(speaker) = &identity.presence {
        speaker.say(&client, nomi_realtime::PresenceState::Online).await;
    }
    let mut keepalive = socket_keepalive();

    loop {
        tokio::select! {
            _ = keepalive.tick() => {
                if socket.send(pong()).await.is_err() {
                    break;
                }
            }
            event = eventloop.poll() => {
                match event {
                    Ok(Event::Incoming(Packet::Publish(publish))) => {
                        if socket.send(Message::Text(String::from_utf8_lossy(&publish.payload).into_owned())).await.is_err() {
                            break; // client disconnected
                        }
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        let err_str = e.to_string();
                        if err_str.contains("closed by peer abruptly") {
                            tracing::debug!(
                                %topic,
                                client_id = %identity.client_id,
                                broker = %broker_host,
                                port = broker_port,
                                error = %e,
                                "relay_topic: MQTT broker connection closed by peer (reconnected or superseded)"
                            );
                        } else {
                            tracing::warn!(
                                %topic,
                                client_id = %identity.client_id,
                                broker = %broker_host,
                                port = broker_port,
                                error = %e,
                                "relay_topic: MQTT broker connection error; closing WebSocket"
                            );
                        }
                        break; // broker connection lost; let the client reconnect
                    }
                }
            }
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else {
                    break;
                }; // client closed the socket
                let Message::Text(text) = message else { continue };
                if is_ping(&text) {
                    if socket.send(pong()).await.is_err() {
                        break;
                    }
                } else if let Some(speaker) = &identity.presence {
                    if let Ok(nomi_realtime::ClientFrame::Presence { state }) = serde_json::from_str(&text) {
                        speaker.say(&client, state).await;
                    }
                }
            }
        }
    }
    let _ = client.disconnect().await;
}

/// Relays a project's live topic (`project/{id}/stream`) and keeps the person's project presence,
/// whereabouts, cursor and typing updated over the same WebSocket.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn relay_project_topic(
    mut socket: WebSocket,
    pool: sqlx::PgPool,
    project_id: Uuid,
    user_id: Uuid,
    topic: String,
    broker_host: String,
    broker_port: u16,
    identity: crate::presence::RelayIdentity,
) {
    let (client, mut eventloop) = AsyncClient::new(identity.options(broker_host.clone(), broker_port), 16);
    if let Err(e) = client.subscribe(&topic, QoS::AtMostOnce).await {
        tracing::warn!(
            %topic,
            client_id = %identity.client_id,
            broker = %broker_host,
            port = broker_port,
            error = %e,
            "relay_project_topic: failed to subscribe to MQTT broker; closing WebSocket"
        );
        return;
    }
    let name = crate::routes::project_presence::person_name(&pool, user_id).await.unwrap_or_default();
    let _ = crate::routes::project_presence::record_heartbeat(&pool, project_id, user_id, Default::default()).await;
    if let Ok(mut conn) = pool.acquire().await {
        let _ = crate::sandbox_store::touch_active(&mut conn, project_id).await;
    }
    let mut keepalive = socket_keepalive();

    loop {
        tokio::select! {
            _ = keepalive.tick() => {
                let _ = crate::routes::project_presence::record_heartbeat(&pool, project_id, user_id, Default::default()).await;
                if let Ok(mut conn) = pool.acquire().await {
                    let _ = crate::sandbox_store::touch_active(&mut conn, project_id).await;
                }
                if socket.send(pong()).await.is_err() {
                    break;
                }
            }
            event = eventloop.poll() => {
                match event {
                    Ok(Event::Incoming(Packet::Publish(publish))) => {
                        if socket.send(Message::Text(String::from_utf8_lossy(&publish.payload).into_owned())).await.is_err() {
                            break;
                        }
                    }
                    Ok(_) => continue,
                    Err(_) => break,
                }
            }
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else {
                    break;
                };
                let Message::Text(text) = message else { continue };
                if is_ping(&text) {
                    if socket.send(pong()).await.is_err() {
                        break;
                    }
                } else {
                    crate::routes::project_presence::handle_ws_frame(&pool, project_id, user_id, &name, &text).await;
                }
            }
        }
    }
    let _ = crate::routes::project_presence::record_leave(&pool, project_id, user_id).await;
    let _ = client.disconnect().await;
}

/// Default (medium), Low, High and Max, as the composer offers them.
const THINKING_LEVELS: [&str; 4] = ["low", "medium", "high", "max"];

#[derive(Serialize, Deserialize)]
pub struct ThinkingLevel {
    pub level: String,
}

/// The chat's thinking level (see migration 0034).
pub async fn get_thinking_level(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
) -> Result<Json<ThinkingLevel>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    let level: String = sqlx::query_scalar("SELECT thinking_level FROM sessions WHERE id = $1")
        .bind(session_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load thinking level"))?;
    Ok(Json(ThinkingLevel { level }))
}

pub async fn set_thinking_level(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(session_id): Path<Uuid>,
    Json(req): Json<ThinkingLevel>,
) -> Result<Json<ThinkingLevel>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    if !THINKING_LEVELS.contains(&req.level.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "level must be off, low, medium or high"));
    }
    sqlx::query("UPDATE sessions SET thinking_level = $1 WHERE id = $2")
        .bind(&req.level)
        .bind(session_id)
        .execute(&state.pool)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to save thinking level"))?;
    Ok(Json(req))
}

#[derive(Serialize)]
pub struct UsedMemory {
    pub id: Uuid,
    pub content: String,
    pub kind: String,
    /// Replaced, merged or faded since the reply: no longer recalled.
    pub archived: bool,
}

#[derive(Serialize)]
pub struct UsedMemoriesResponse {
    pub memories: Vec<UsedMemory>,
}

/// The memories a reply drew on, so the person can see why Nomi said it, and forget or fix one.
pub async fn list_message_memories(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path((session_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<UsedMemoriesResponse>, (StatusCode, &'static str)> {
    authorize_session_access(&state.pool, claims.sub, session_id).await?;
    authorize_message_in_session(&state.pool, session_id, message_id).await?;
    let rows: Vec<(Uuid, String, String, bool)> = sqlx::query_as(
        "SELECT mi.id, mi.content, mi.kind, mi.archived_at IS NOT NULL FROM message_memory_usage u \
         JOIN memory_items mi ON mi.id = u.memory_id \
         WHERE u.message_id = $1 AND mi.user_id = $2 ORDER BY mi.weight DESC",
    )
    .bind(message_id)
    .bind(claims.sub)
    .fetch_all(&state.pool)
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load memories"))?;
    Ok(Json(UsedMemoriesResponse {
        memories: rows.into_iter().map(|(id, content, kind, archived)| UsedMemory { id, content, kind, archived }).collect(),
    }))
}

#[cfg(test)]
mod plan_item_tests {
    use super::set_plan_item_done;

    const PLAN: &str = "# Bali\n\n- [x] Pick dates\n- [ ] Book flights\n  * [ ] Compare airlines\n- not a task\n- [ ]\n+ [X] Budget";

    #[test]
    fn ticks_the_nth_item_and_leaves_the_rest() {
        let updated = set_plan_item_done(PLAN, 1, true).unwrap();
        assert_eq!(updated, PLAN.replace("- [ ] Book flights", "- [x] Book flights"));
    }

    #[test]
    fn unticks_and_counts_nested_and_other_bullets() {
        assert_eq!(set_plan_item_done(PLAN, 2, true).unwrap(), PLAN.replace("* [ ] Compare", "* [x] Compare"));
        assert_eq!(set_plan_item_done(PLAN, 3, false).unwrap(), PLAN.replace("+ [X] Budget", "+ [ ] Budget"));
        assert_eq!(set_plan_item_done(PLAN, 0, false).unwrap(), PLAN.replace("- [x] Pick", "- [ ] Pick"));
    }

    #[test]
    fn no_such_item_is_none() {
        assert_eq!(set_plan_item_done(PLAN, 4, true), None);
        assert_eq!(set_plan_item_done("no tasks", 0, true), None);
    }
}

/// The `agent_type` a name in a chat stands for: a built-in crew name always means its crew
/// member; any other name is the caller's visible custom agent of that name (its id), else the
/// name's lowercase form.
fn resolve_agent_type(dynamic: &std::collections::HashMap<String, String>, name: &str) -> String {
    let built_in = nomi_agent_core::crew::agent_type_for_name(name);
    if built_in != name.to_lowercase() {
        return built_in;
    }
    dynamic.get(name).cloned().unwrap_or(built_in)
}

#[cfg(test)]
mod resolve_tests {
    use super::*;

    #[test]
    fn a_custom_agent_never_takes_a_crew_name_and_unknown_names_stay_plain() {
        let dynamic: std::collections::HashMap<String, String> =
            [("Koda".to_string(), "u-koda".to_string()), ("Scout".to_string(), "u-scout".to_string())].into_iter().collect();
        assert_eq!(resolve_agent_type(&dynamic, "Koda"), nomi_agent_core::crew::CODING_AGENT_TYPE);
        assert_eq!(resolve_agent_type(&dynamic, "Scout"), "u-scout");
        assert_eq!(resolve_agent_type(&dynamic, "Other"), "other");
    }
}
