use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, Packet, QoS};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use nomi_auth::extractor::AuthClaims;

#[derive(Serialize)]
pub struct DashboardResponse {
    pub total_users: i64,
    pub tokens_today: i64,
    pub tokens_all_time: i64,
    pub running_agents: i64,
    pub sandbox: SandboxStats,
}

/// The sandbox runtime at a glance. Rate-limited retries are not counted: a deferral leaves no
/// trace in the row (only `retry_at`, which a failed attempt sets too), so there is no reliable
/// count to show without a new table.
#[derive(Serialize)]
pub struct SandboxStats {
    pub running: i64,
    /// Being created or started.
    pub starting: i64,
    pub error: i64,
    pub minutes_this_month: i64,
}

#[tracing::instrument(skip(state, claims))]
pub async fn get_dashboard(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<DashboardResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;

    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to count users");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to count users")
        })?;

    let running_agents: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM agent_sessions WHERE status = 'active'")
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to count running agents");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to count running agents")
        })?;

    let (tokens_all_time, tokens_today): (i64, i64) = sqlx::query_as(
        "SELECT \
             COALESCE(SUM((payload->>'input_tokens')::bigint + (payload->>'output_tokens')::bigint), 0)::bigint AS all_time, \
             COALESCE(SUM((payload->>'input_tokens')::bigint + (payload->>'output_tokens')::bigint) \
                       FILTER (WHERE created_at >= date_trunc('day', now())), 0)::bigint AS today \
         FROM agent_events WHERE event_type = 'AgentReplied'",
    )
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to sum token usage");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to sum token usage")
    })?;

    let sandbox = sandbox_stats(&state.pool).await.map_err(|e| {
        tracing::error!(error = %e, "failed to count sandboxes");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to count sandboxes")
    })?;

    Ok(Json(DashboardResponse { total_users, tokens_today, tokens_all_time, running_agents, sandbox }))
}

async fn sandbox_stats(pool: &sqlx::PgPool) -> Result<SandboxStats, sqlx::Error> {
    let (running, starting, error): (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE state = 'running'), COUNT(*) FILTER (WHERE state IN ('creating', 'starting')), \
                COUNT(*) FILTER (WHERE state = 'error') FROM project_sandboxes",
    )
    .fetch_one(pool)
    .await?;
    let mut conn = pool.acquire().await?;
    let minutes_this_month = crate::sandbox_usage::minutes_this_month_all(&mut conn).await?;
    Ok(SandboxStats { running, starting, error, minutes_this_month })
}

#[derive(Serialize)]
pub struct RunningAgentItem {
    pub agent_session_id: Uuid,
    /// A single agent_type can be active in more than one session at once (the same user with
    /// two open conversations, or two different users both mid-turn with the planning agent) —
    /// this is what actually disambiguates one running row from another, not agent_type alone.
    pub session_id: Uuid,
    pub agent_type: String,
    pub agent_display_name: String,
    pub channel: String,
    pub started_at: DateTime<Utc>,
    pub last_activity_at: DateTime<Utc>,
    pub current_phase: String,
    pub current_phase_detail: Option<String>,
}

#[derive(Serialize)]
pub struct UserAgentGroup {
    pub user_id: Uuid,
    pub label: String,
    pub agents: Vec<RunningAgentItem>,
}

#[derive(Serialize)]
pub struct AgentsResponse {
    pub users: Vec<UserAgentGroup>,
}

#[tracing::instrument(skip(state, claims))]
pub async fn get_agents(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<AgentsResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;

    let rows: Vec<(Uuid, Option<String>, String, String, Uuid, Uuid, String, String, DateTime<Utc>, DateTime<Utc>, String, Option<String>)> = sqlx::query_as(
        "SELECT \
             u.id, wc.email, ci.channel, ci.channel_user_id, \
             ags.id, ags.session_id, ags.agent_type, \
             COALESCE(da.name, CASE WHEN ags.agent_type = 'chitchat' THEN 'Nomi' ELSE initcap(ags.agent_type) END), \
             ags.started_at, ags.last_activity_at, ags.current_phase, ags.current_phase_detail \
         FROM agent_sessions ags \
         JOIN channel_identities ci ON ci.id = ags.sender_channel_identity_id \
         JOIN users u ON u.id = ci.user_id \
         LEFT JOIN web_credentials wc ON wc.user_id = u.id \
         LEFT JOIN dynamic_agents da ON da.id::text = ags.agent_type \
         WHERE ags.status = 'active' \
         ORDER BY u.id, ags.started_at DESC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to load running agents");
        (StatusCode::INTERNAL_SERVER_ERROR, "failed to load running agents")
    })?;

    // Rows are ORDER BY u.id, so every row for the same user is contiguous — grouping by
    // checking the last-pushed group's user_id needs no HashMap or second pass.
    let mut groups: Vec<UserAgentGroup> = Vec::new();
    for (user_id, email, channel, channel_user_id, agent_session_id, session_id, agent_type, agent_display_name, started_at, last_activity_at, current_phase, current_phase_detail) in rows {
        let agent = RunningAgentItem {
            agent_session_id, session_id, agent_type, agent_display_name, channel: channel.clone(),
            started_at, last_activity_at, current_phase, current_phase_detail,
        };
        match groups.last_mut() {
            Some(group) if group.user_id == user_id => group.agents.push(agent),
            _ => {
                let label = email.unwrap_or_else(|| format!("{channel}:{channel_user_id}"));
                groups.push(UserAgentGroup { user_id, label, agents: vec![agent] });
            }
        }
    }

    Ok(Json(AgentsResponse { users: groups }))
}

/// The wire shape forwarded to an admin's browser — deliberately narrower than
/// `StreamEnvelope`: only these three kinds ever reach this connection, and only with the
/// fields named here. `AgentPhaseChanged`'s `detail` is a tool *name* (safe); nothing here can
/// carry message content — that boundary is enforced in `admin_frame_for` below, not by the
/// frontend choosing not to render something it already received.
// Every variant is deliberately prefixed "Agent" — this enum is the allow-list of
// agent-lifecycle events forwarded to admins, and the prefix carries wire-format meaning:
// frontend/src/lib/types.ts's AdminStreamFrame union matches on these exact "kind" strings.
#[allow(clippy::enum_variant_names)]
#[derive(Serialize)]
#[serde(tag = "kind")]
enum AdminStreamFrame {
    AgentSessionStarted {
        agent_session_id: Uuid,
        session_id: Uuid,
        agent_type: String,
        agent_display_name: String,
        channel: String,
        sender_label: String,
    },
    AgentSessionEnded { agent_session_id: Uuid, session_id: Uuid, reason: String },
    AgentPhaseChanged { agent_session_id: Uuid, session_id: Uuid, phase: String, detail: Option<String> },
}

pub async fn admin_agents_stream(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    headers: axum::http::HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let broker_host = state.mqtt_broker_host.clone();
    let broker_port = state.mqtt_broker_port;
    let identity = crate::presence::RelayIdentity::relay(&headers, ADMIN_RELAY);
    Ok(ws.on_upgrade(move |socket| relay_admin_agents_stream(socket, broker_host, broker_port, identity)))
}

/// Extracts the session id from a `chat/{session_id}/stream` topic — the only way this relay
/// learns which session an `AgentPhaseChanged` event (which doesn't carry `session_id` itself)
/// belongs to, since every session's topic arrives on one wildcard subscription.
fn session_id_from_topic(topic: &str) -> Option<Uuid> {
    topic.strip_prefix("chat/")?.strip_suffix("/stream")?.parse().ok()
}

/// The content boundary: deserializes the raw MQTT payload and maps only the three allow-listed
/// `StreamEnvelope` kinds to `AdminStreamFrame`; every other kind (`Delta`, `MessageCreated`,
/// `MessageUpdated`, `AgentDelegationUpdated`, `TurnCompleted`, `TurnFailed`) returns `None` and
/// is silently dropped by the caller — message content is never even considered for forwarding.
fn admin_frame_for(topic_session_id: Uuid, payload: &[u8]) -> Option<AdminStreamFrame> {
    let envelope: nomi_realtime::StreamEnvelope = serde_json::from_slice(payload).ok()?;
    match envelope {
        nomi_realtime::StreamEnvelope::AgentSessionStarted { agent_session_id, session_id, agent_type, agent_display_name, channel, sender_label } => {
            Some(AdminStreamFrame::AgentSessionStarted { agent_session_id, session_id, agent_type, agent_display_name, channel, sender_label })
        }
        nomi_realtime::StreamEnvelope::AgentSessionEnded { agent_session_id, session_id, reason } => {
            Some(AdminStreamFrame::AgentSessionEnded { agent_session_id, session_id, reason })
        }
        nomi_realtime::StreamEnvelope::AgentPhaseChanged { agent_session_id, phase, detail, .. } if agent_session_id != topic_session_id => {
            Some(AdminStreamFrame::AgentPhaseChanged { agent_session_id, session_id: topic_session_id, phase, detail })
        }
        _ => None,
    }
}

/// What the admin dashboard's broker connections are called, after the device id.
const ADMIN_RELAY: &str = "admin-agents-ws-bridge";

async fn relay_admin_agents_stream(mut socket: WebSocket, broker_host: String, broker_port: u16, identity: crate::presence::RelayIdentity) {
    let (client, mut eventloop) = AsyncClient::new(identity.options(broker_host.clone(), broker_port), 16);
    // Single-level MQTT wildcard: matches chat/{any session_id}/stream in one subscription —
    // this is what makes the relay admin-wide instead of per-session.
    if let Err(e) = client.subscribe("chat/+/stream", QoS::AtMostOnce).await {
        tracing::warn!(
            broker = %broker_host,
            port = broker_port,
            error = %e,
            "relay_admin_agents_stream: failed to subscribe to chat/+/stream; closing WebSocket"
        );
        return; // socket closes on drop
    }

    loop {
        tokio::select! {
            event = eventloop.poll() => {
                match event {
                    Ok(Event::Incoming(Packet::Publish(publish))) => {
                        let Some(session_id) = session_id_from_topic(&publish.topic) else { continue };
                        let Some(frame) = admin_frame_for(session_id, &publish.payload) else { continue };
                        let Ok(json) = serde_json::to_string(&frame) else { continue };
                        if socket.send(Message::Text(json)).await.is_err() {
                            break; // client disconnected
                        }
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        tracing::warn!(
                            broker = %broker_host,
                            port = broker_port,
                            error = %e,
                            "relay_admin_agents_stream: MQTT broker connection error; closing WebSocket"
                        );
                        break; // broker connection lost; let the client reconnect
                    }
                }
            }
            incoming = socket.recv() => {
                if incoming.is_none() { break; } // client closed the socket
            }
        }
    }
}

const AGENT_EVENT_TYPES: [&str; 6] =
    ["AgentSpawned", "AgentCompleted", "AgentCancelled", "AgentExpired", "ToolCalled", "AgentReplied"];

#[derive(Debug, Deserialize)]
pub struct AgentEventsQuery {
    pub limit: Option<i64>,
    pub session_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct AgentEventItem {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub agent_session_id: Option<Uuid>,
    pub agent_type: Option<String>,
    pub agent_display_name: Option<String>,
    pub event_type: String,
    pub created_at: DateTime<Utc>,
    /// Only ever a tool *name* — never the tool's `input`/`result`, which is where a tool
    /// call's actual data (file contents, transaction rows) lives. This is the same content
    /// boundary as the live relay, enforced at the same layer: the SQL projection below only
    /// ever reads `payload->>'tool_name'`/`payload->>'is_error'`, never `payload` itself.
    pub tool_name: Option<String>,
    pub is_error: Option<bool>,
}

#[tracing::instrument(skip(state, claims))]
pub async fn list_agent_events(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(query): Query<AgentEventsQuery>,
) -> Result<Json<Vec<AgentEventItem>>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);

    // agent_type is a nullable column on agent_events — the CASE has no ELSE, so a NULL
    // agent_type flows through as a NULL display name rather than being coerced into a bogus
    // "Nomi"/initcap('') result.
    const DISPLAY_NAME_SELECT: &str = "\
        COALESCE(da.name, CASE WHEN ae.agent_type = 'chitchat' THEN 'Nomi' WHEN ae.agent_type IS NOT NULL THEN initcap(ae.agent_type) END)";

    let rows: Vec<(Uuid, Option<Uuid>, Option<Uuid>, Option<String>, Option<String>, String, DateTime<Utc>, Option<String>, Option<bool>)> =
        match query.session_id {
            Some(session_id) => sqlx::query_as(&format!(
                "SELECT ae.id, ae.session_id, ae.agent_session_id, ae.agent_type, {DISPLAY_NAME_SELECT}, \
                        ae.event_type, ae.created_at, ae.payload->>'tool_name', (ae.payload->>'is_error')::boolean \
                 FROM agent_events ae \
                 LEFT JOIN dynamic_agents da ON da.id::text = ae.agent_type \
                 WHERE ae.session_id = $1 AND ae.event_type = ANY($2) \
                 ORDER BY ae.created_at DESC LIMIT $3",
            ))
            .bind(session_id)
            .bind(&AGENT_EVENT_TYPES[..])
            .bind(limit)
            .fetch_all(&state.pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "failed to list agent events");
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to list agent events")
            })?,
            None => sqlx::query_as(&format!(
                "SELECT ae.id, ae.session_id, ae.agent_session_id, ae.agent_type, {DISPLAY_NAME_SELECT}, \
                        ae.event_type, ae.created_at, ae.payload->>'tool_name', (ae.payload->>'is_error')::boolean \
                 FROM agent_events ae \
                 LEFT JOIN dynamic_agents da ON da.id::text = ae.agent_type \
                 WHERE ae.event_type = ANY($1) \
                 ORDER BY ae.created_at DESC LIMIT $2",
            ))
            .bind(&AGENT_EVENT_TYPES[..])
            .bind(limit)
            .fetch_all(&state.pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "failed to list agent events");
                (StatusCode::INTERNAL_SERVER_ERROR, "failed to list agent events")
            })?,
        };

    let items = rows
        .into_iter()
        .map(|(id, session_id, agent_session_id, agent_type, agent_display_name, event_type, created_at, tool_name, is_error)| AgentEventItem {
            id, session_id, agent_session_id, agent_type, agent_display_name, event_type, created_at, tool_name, is_error,
        })
        .collect();

    Ok(Json(items))
}
