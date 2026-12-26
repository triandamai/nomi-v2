use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::build_flow::Stage;
use nomi_agent_core::crew::{CODING_AGENT_TYPE, PLANNING_AGENT_TYPE};
use nomi_agent_core::{AgentRegistry, Db, DynamicAgent, SubAgent, TurnError};
use nomi_agent_core::ToolCatalog;
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRequest, LlmRole};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

// Generous for a single-word reply: some models don't reliably follow "reply with only one
// word" and add a short sentence around the label instead — find_by_intent_label's whole-word
// fallback handles that, but only if the label isn't truncated out of the response first.
const INTENT_CLASSIFICATION_MAX_TOKENS: u32 = 20;
const ROUTER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

async fn complete_router_with_timeout(
    provider: &dyn LlmProvider,
    request: LlmRequest,
    timeout: std::time::Duration,
) -> Option<nomi_llm::LlmResponse> {
    match tokio::time::timeout(timeout, nomi_llm::complete(provider, request)).await {
        Ok(Ok(response)) => Some(response),
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "intent classification failed; falling back to default agent");
            None
        }
        Err(_) => {
            tracing::warn!(timeout_ms = timeout.as_millis() as u64, "intent classification timed out; falling back to default agent");
            None
        }
    }
}

/// Classifies `text` against every built-in agent in `registry` plus every currently-active
/// dynamic agent (fetched fresh from the DB, no cache), returning the matching agent — built-in
/// or dynamic — or the registry's default agent on no match, a parse failure, or an LLM error.
pub async fn classify_intent(
    db: &mut Db,
    provider: &dyn LlmProvider,
    registry: &AgentRegistry,
    catalog: &Arc<ToolCatalog>,
    text: &str,
) -> Arc<dyn SubAgent> {
    classify_intent_for(db, provider, registry, catalog, None, text).await
}

/// Short casual greetings and acknowledgements that never need a specialist LLM router call.
pub(crate) fn is_casual_chitchat(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 32 || trimmed.contains('@') || trimmed.contains("http://") || trimmed.contains("https://") {
        return false;
    }
    let cleaned: String = trimmed
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    matches!(
        cleaned.as_str(),
        "hi" | "hello" | "hey" | "heyy" | "yo" | "sup" | "ping" | "test" | "testing"
            | "halo" | "hallo" | "hai" | "hei" | "p"
            | "pagi" | "siang" | "sore" | "malam"
            | "selamat pagi" | "selamat siang" | "selamat sore" | "selamat malam"
            | "good morning" | "good afternoon" | "good evening" | "good night" | "morning" | "gm"
            | "ok" | "okay" | "oke" | "okey" | "sip" | "siap" | "mantap" | "nice" | "cool" | "great" | "got it"
            | "thanks" | "thank you" | "thx" | "ty" | "makasih" | "terima kasih" | "makasih ya" | "terima kasih ya"
            | "bye" | "goodbye" | "dadah" | "see you"
    )
}

pub fn project_default(stage: Stage) -> &'static str {
    match stage {
        Stage::Built => CODING_AGENT_TYPE,
        _ => PLANNING_AGENT_TYPE,
    }
}

/// `classify_intent` for `user_id`'s own crew: their own members join the admins' ones, and the
/// members they switched off are left out (a reply naming one anyway goes to the default agent).
pub async fn classify_intent_for(
    db: &mut Db,
    provider: &dyn LlmProvider,
    registry: &AgentRegistry,
    catalog: &Arc<ToolCatalog>,
    user_id: Option<Uuid>,
    text: &str,
) -> Arc<dyn SubAgent> {
    let conn = match db.conn().await {
        Ok(conn) => conn,
        Err(e) => {
            tracing::warn!(error = %e, "no database for routing; the default agent answers");
            return registry.default_agent();
        }
    };
    let (dynamic_rows, off) = match user_id {
        Some(user_id) => (
            nomi_agent_core::dynamic_agent::fetch_crew_dynamic_agents(conn, user_id).await.unwrap_or_default(),
            nomi_agent_core::personal_crew::disabled_agent_types(conn, user_id).await,
        ),
        None => (nomi_agent_core::dynamic_agent::fetch_active_dynamic_agents(conn).await.unwrap_or_default(), Default::default()),
    };
    let extra_labels: Vec<String> = dynamic_rows.iter().map(|r| r.intent_label.clone()).collect();
    let extra_options: Vec<String> =
        dynamic_rows.iter().map(|r| format!("{}: {}", r.intent_label, r.intent_description)).collect();

    let request = LlmRequest {
        system: Some(registry.classification_prompt_excluding(&off, &extra_labels, &extra_options)),
        messages: vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: text.to_string() }] }],
        tools: vec![],
        max_tokens: INTENT_CLASSIFICATION_MAX_TOKENS,
        enable_reasoning: false,
        reasoning_effort: Default::default(),
    };

    db.rest();
    let route_started = std::time::Instant::now();
    let Some(response) = complete_router_with_timeout(provider, request, ROUTER_TIMEOUT).await else {
        return registry.default_agent();
    };
    let route_ms = route_started.elapsed().as_millis() as u64;

    let label_text = response
        .content
        .into_iter()
        .find_map(|block| match block {
            ContentBlock::Text { text } => Some(text),
            _ => None,
        })
        .unwrap_or_default();

    if let Some(agent) = registry.find_by_intent_label(&label_text) {
        if off.contains(agent.agent_type().as_ref()) {
            tracing::info!(agent = %agent.agent_type(), "classified intent to a switched-off agent; the default agent answers");
            return registry.default_agent();
        }
        tracing::info!(agent = %agent.agent_type(), display_name = %agent.display_name(), label = %label_text.trim(), route_ms, "classified intent to built-in agent");
        return agent;
    }

    let normalized = label_text.trim().to_lowercase();
    let matched = dynamic_rows
        .iter()
        .find(|r| r.intent_label == normalized)
        .or_else(|| dynamic_rows.iter().find(|r| normalized.split(|c: char| !c.is_alphanumeric()).any(|w| w == r.intent_label)));

    let agent = match matched {
        Some(row) => Arc::new(DynamicAgent::from_row(row.clone(), catalog.clone())) as Arc<dyn SubAgent>,
        None => registry.default_agent(),
    };
    tracing::info!(agent = %agent.agent_type(), display_name = %agent.display_name(), label = %label_text.trim(), route_ms, "classified intent to agent");
    agent
}

pub async fn find_active_agent_session(
    conn: &mut PoolConnection<Postgres>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
) -> Result<Option<Uuid>, TurnError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM agent_sessions WHERE session_id = $1 AND sender_channel_identity_id = $2 AND status = 'active'",
    )
    .bind(session_id)
    .bind(sender_channel_identity_id)
    .fetch_optional(&mut **conn)
    .await?;
    Ok(id)
}

const AGENT_EXPIRY_HOURS: i64 = 24;

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveAgentSessionDetails {
    pub agent_type: String,
    pub last_activity_at: DateTime<Utc>,
}

pub async fn load_active_agent_session_details(
    conn: &mut PoolConnection<Postgres>,
    agent_session_id: Uuid,
) -> Result<ActiveAgentSessionDetails, TurnError> {
    let (agent_type, last_activity_at): (String, DateTime<Utc>) =
        sqlx::query_as("SELECT agent_type, last_activity_at FROM agent_sessions WHERE id = $1")
            .bind(agent_session_id)
            .fetch_one(&mut **conn)
            .await?;
    Ok(ActiveAgentSessionDetails { agent_type, last_activity_at })
}

pub fn is_stale(last_activity_at: DateTime<Utc>) -> bool {
    Utc::now() - last_activity_at > chrono::Duration::hours(AGENT_EXPIRY_HOURS)
}

pub async fn mark_expired(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    agent_session_id: Uuid,
    session_id: Uuid,
    agent_type: &str,
) -> Result<(), TurnError> {
    tracing::info!(%session_id, %agent_session_id, %agent_type, "agent session marked expired due to inactivity");
    sqlx::query("UPDATE agent_sessions SET status = 'expired', ended_at = now() WHERE id = $1")
        .bind(agent_session_id)
        .execute(&mut **conn)
        .await?;

    sqlx::query("INSERT INTO agent_events (session_id, agent_session_id, agent_type, event_type) VALUES ($1, $2, $3, 'AgentExpired')")
        .bind(session_id)
        .bind(agent_session_id)
        .bind(agent_type)
        .execute(&mut **conn)
        .await?;

    if let Some((publisher, _)) = mqtt {
        let envelope = StreamEnvelope::AgentSessionEnded { agent_session_id, session_id, reason: "expired".to_string() };
        let _ = publisher.publish(session_id, &envelope).await;
    }

    Ok(())
}

pub async fn spawn_agent_session(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    agent_type: &str,
    agent_display_name: &str,
) -> Result<Uuid, TurnError> {
    // One agent has the conversation at a time. Agents that run without a session of their own
    // (Files, the default agent) can hand a chat on while another agent's session is still
    // active; that agent is done with it now, so close its session before opening the new one.
    if let Some(previous) = find_active_agent_session(conn, session_id, sender_channel_identity_id).await? {
        let details = load_active_agent_session_details(conn, previous).await?;
        complete_agent_session(conn, mqtt, previous, session_id, &details.agent_type, "completed", &format!("Handed to {agent_type}")).await?;
    }

    let agent_session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) VALUES ($1, $2, $3, 'active') RETURNING id",
    )
    .bind(session_id)
    .bind(sender_channel_identity_id)
    .bind(agent_type)
    .fetch_one(&mut **conn)
    .await?;

    sqlx::query("INSERT INTO agent_events (session_id, agent_session_id, agent_type, event_type) VALUES ($1, $2, $3, 'AgentSpawned')")
        .bind(session_id)
        .bind(agent_session_id)
        .bind(agent_type)
        .execute(&mut **conn)
        .await?;

    tracing::info!(
        %session_id,
        %agent_session_id,
        %agent_type,
        %agent_display_name,
        "spawned active agent session"
    );

    announce_started(conn, mqtt, session_id, agent_session_id, sender_channel_identity_id, agent_type, agent_display_name).await;
    Ok(agent_session_id)
}

pub(crate) async fn announce_started(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    agent_session_id: Uuid,
    sender_channel_identity_id: Uuid,
    agent_type: &str,
    agent_display_name: &str,
) {
    if let Some((publisher, _)) = mqtt {
        // Best-effort, and only resolved when there's actually a publisher to send it to —
        // mirrors this codebase's existing "MQTT is optional infrastructure" convention.
        let row: Option<(Option<String>, String, String)> = sqlx::query_as(
            "SELECT wc.email, ci.channel, ci.channel_user_id \
             FROM channel_identities ci \
             LEFT JOIN web_credentials wc ON wc.user_id = ci.user_id \
             WHERE ci.id = $1",
        )
        .bind(sender_channel_identity_id)
        .fetch_optional(&mut **conn)
        .await
        .ok()
        .flatten();

        if let Some((email, channel, channel_user_id)) = row {
            let sender_label = email.unwrap_or_else(|| format!("{channel}:{channel_user_id}"));
            let envelope = StreamEnvelope::AgentSessionStarted {
                agent_session_id,
                session_id,
                agent_type: agent_type.to_string(),
                agent_display_name: agent_display_name.to_string(),
                channel,
                sender_label,
            };
            let _ = publisher.publish(session_id, &envelope).await;
        }
    }
}

pub async fn complete_agent_session(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    agent_session_id: Uuid,
    session_id: Uuid,
    agent_type: &str,
    status: &str,
    summary: &str,
) -> Result<(), TurnError> {
    tracing::info!(
        %session_id,
        %agent_session_id,
        %agent_type,
        %status,
        %summary,
        "completed agent session"
    );
    sqlx::query("UPDATE agent_sessions SET status = $1, ended_at = now() WHERE id = $2")
        .bind(status)
        .bind(agent_session_id)
        .execute(&mut **conn)
        .await?;

    let event_type = if status == "cancelled" { "AgentCancelled" } else { "AgentCompleted" };

    sqlx::query("INSERT INTO agent_events (session_id, agent_session_id, agent_type, event_type, payload) VALUES ($1, (SELECT id FROM agent_sessions WHERE id = $2), $3, $4, $5)")
        .bind(session_id)
        .bind(agent_session_id)
        .bind(agent_type)
        .bind(event_type)
        .bind(serde_json::json!({"summary": summary}))
        .execute(&mut **conn)
        .await?;

    if let Some((publisher, _)) = mqtt {
        let reason = if status == "cancelled" { "cancelled" } else { "completed" };
        let envelope = StreamEnvelope::AgentSessionEnded { agent_session_id, session_id, reason: reason.to_string() };
        let _ = publisher.publish(session_id, &envelope).await;
    }

    Ok(())
}

/// Who the person addressed by name ("@Dana").
pub enum Mentioned {
    /// That member answers.
    Agent(Arc<dyn SubAgent>),
    /// A member they switched off, by name: nobody takes it over by mention.
    SwitchedOff(String),
}

/// The crew member the person addressed by name ("@Dana"), built-in or dynamic (the admins' and
/// their own): the first name in the message that is one of theirs, matched without case. `None`
/// when nobody is addressed.
pub async fn mentioned_agent(
    conn: &mut PoolConnection<Postgres>,
    registry: &AgentRegistry,
    catalog: &Arc<ToolCatalog>,
    user_id: Uuid,
    text: &str,
) -> Option<Mentioned> {
    let names = nomi_agent_core::mention::mentioned_names(text);
    if names.is_empty() {
        return None;
    }
    let off = nomi_agent_core::personal_crew::disabled_agent_types(conn, user_id).await;
    let everyone_off = nomi_settings::config::agents_off_now().await;
    let dynamic = nomi_agent_core::dynamic_agent::fetch_visible_dynamic_agents(conn, user_id).await.unwrap_or_default();
    for name in names {
        // A member an admin switched off for everyone isn't there to be addressed (a member of
        // their own may carry its name).
        let addressable = |a: &&Arc<dyn SubAgent>| !everyone_off.contains(a.agent_type().as_ref());
        if let Some(agent) = registry.agents().iter().filter(addressable).find(|a| a.display_name().eq_ignore_ascii_case(name)) {
            if off.contains(agent.agent_type().as_ref()) {
                tracing::info!(%name, agent = %agent.agent_type(), "addressed a switched-off agent by mention");
                return Some(Mentioned::SwitchedOff(agent.display_name().into_owned()));
            }
            tracing::info!(%name, agent = %agent.agent_type(), "addressed agent by mention");
            return Some(Mentioned::Agent(agent.clone()));
        }
        if let Some(row) = dynamic.iter().find(|row| row.name.eq_ignore_ascii_case(name)) {
            if off.contains(&row.id.to_string()) {
                tracing::info!(%name, agent = %row.id, "addressed a switched-off dynamic agent by mention");
                return Some(Mentioned::SwitchedOff(row.name.clone()));
            }
            tracing::info!(%name, agent = %row.id, "addressed dynamic agent by mention");
            return Some(Mentioned::Agent(Arc::new(DynamicAgent::from_row(row.clone(), catalog.clone())) as Arc<dyn SubAgent>));
        }
    }
    None
}

/// Tells the person, in the chat and from the default agent, that `member` is switched off and
/// the default agent answers instead.
pub async fn announce_switched_off(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    registry: &AgentRegistry,
    session_id: Uuid,
    user_id: Uuid,
    member: &str,
) {
    let locale = nomi_agent_core::chat_locale(conn, user_id, session_id).await;
    let text = locale.tf("crew.switched_off", &[("name", member)]);
    let default_name = registry.default_agent().display_name().into_owned();
    nomi_agent_core::engine::post_activity_message(conn, mqtt.map(|(p, _)| p), session_id, &default_name, &text, None).await;
}

#[cfg(test)]
mod tests {
    use super::is_casual_chitchat;

    #[test]
    fn fast_paths_short_greetings_and_acknowledgements() {
        for msg in ["hi", "Hi!", "hello...", "halo", "Selamat pagi!", "thanks!", "terima kasih", "ok", "oke", "sip", "ping"] {
            assert!(is_casual_chitchat(msg), "expected casual chitchat for {msg:?}");
        }
    }

    #[test]
    fn does_not_fast_path_real_requests_or_mentions() {
        for msg in [
            "check my spending this month",
            "build a landing page",
            "@Dana hi",
            "hi can you check Jakarta weather",
            "https://example.com",
            "remind me at 5pm",
        ] {
            assert!(!is_casual_chitchat(msg), "expected router classification for {msg:?}");
        }
    }

    #[tokio::test]
    async fn complete_router_with_timeout_returns_none_when_provider_stalls() {
        use std::future::Future;
        use std::pin::Pin;
        use std::time::{Duration, Instant};
        use nomi_llm::{ContentBlock, LlmError, LlmEventStream, LlmMessage, LlmProvider, LlmRequest, LlmRole};

        struct SlowProvider(Duration);

        impl LlmProvider for SlowProvider {
            fn complete_stream<'life0, 'async_trait>(
                &'life0 self,
                _request: LlmRequest,
            ) -> Pin<Box<dyn Future<Output = Result<LlmEventStream, LlmError>> + Send + 'async_trait>>
            where
                'life0: 'async_trait,
                Self: 'async_trait,
            {
                let delay = self.0;
                Box::pin(async move {
                    tokio::time::sleep(delay).await;
                    Err(LlmError::ProviderError("delayed".to_string()))
                })
            }
        }

        let provider = SlowProvider(Duration::from_millis(250));
        let request = LlmRequest {
            system: Some("route".to_string()),
            messages: vec![LlmMessage {
                role: LlmRole::User,
                content: vec![ContentBlock::Text { text: "hello world".to_string() }],
            }],
            tools: vec![],
            max_tokens: 20,
            enable_reasoning: false,
            reasoning_effort: Default::default(),
        };
        let started = Instant::now();
        let response = super::complete_router_with_timeout(&provider, request, Duration::from_millis(30)).await;
        assert!(response.is_none());
        assert!(started.elapsed() < Duration::from_millis(200), "router timeout should return quickly");
    }
}
