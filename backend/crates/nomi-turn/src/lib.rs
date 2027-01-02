pub mod routine_runs;
pub mod activity;
pub mod approval;
pub mod bootstrap;
pub mod build_first;
mod builder_history;
pub mod ingest;
pub mod lease;
pub mod projects;
pub mod queue;
pub mod routing;

use nomi_agent_core::turn_problems;
pub use nomi_agent_core::TurnError;

use std::sync::Arc;

use sqlx::pool::PoolConnection;
use sqlx::{Acquire, PgConnection, PgPool, Postgres};
use uuid::Uuid;

use lease::ChatLease;
use queue::Lane;
use nomi_agent_core::build::BuildOrder;
use nomi_agent_core::{AgentRegistry, Db};
use nomi_embedding::EmbeddingProvider;
use nomi_llm::ContentBlock as LlmContentBlock;
use nomi_llm::{ContentBlock, LlmMessage, LlmProvider, LlmRole};
use nomi_realtime::{MqttPublisher, StreamEnvelope};

// A chat's latest messages (`working_memory::recent_window`) are sent; older ones reach agents as
// the chat's running summary. Of those, the newest are sent whole and earlier ones clipped, and
// the whole history stays within a character budget (about 4 characters a token), oldest
// dropped first. A project's chat is held tighter: its agents get the plan and files from their
// brief, and its messages are long (build reports, summaries of what changed).
const WHOLE_RECENT_MESSAGES: usize = 6;
const OLDER_MESSAGE_CHARS: usize = 4_000;
const HISTORY_CHAR_BUDGET: usize = 48_000;
const PROJECT_WHOLE_RECENT_MESSAGES: usize = 4;
const PROJECT_OLDER_MESSAGE_CHARS: usize = 1_500;
const PROJECT_HISTORY_CHAR_BUDGET: usize = 24_000;
/// Room for an agent's reply (thinking gets its own budget on top). A ceiling, not a target:
/// plans, drafts and tables need far more than a chat line.
const SUBAGENT_MAX_TOKENS: u32 = 8192;

#[derive(Debug, Clone, PartialEq)]
pub struct TurnOutcome {
    pub session_id: Uuid,
    pub reply: String,
    pub message_id: Option<Uuid>,
}

pub async fn handle_inbound_message(
    pool: &PgPool,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    channel: &str,
    chat_type: &str,
    chat_id: &str,
    sender_channel_user_id: &str,
    text: &str,
    org_id_hint: Option<Uuid>,
) -> Result<TurnOutcome, TurnError> {
    let bootstrap::BootstrapResult { user_id, sender_channel_identity_id, session_id, .. } =
        bootstrap::bootstrap_identity_and_session(pool, channel, chat_type, chat_id, sender_channel_user_id, org_id_hint)
            .await?;

    tracing::info!(%session_id, %user_id, channel, chat_type, "handling inbound message");

    let lease = ChatLease::acquire(pool, session_id).await?;

    if nomi_agent_core::background::parse_wakeup_marker(text).is_none() {
        ingest::insert_inbound_message(pool, session_id, sender_channel_identity_id, text).await?;
    }
    let mut db = Db::new(pool);

    let work = run_locked_turn(&mut db, None, s3, provider, embedding_provider, registry, catalog, session_id, sender_channel_identity_id, user_id, text);
    let turn = Box::pin(nomi_agent_core::reply::within_reply(work));
    let result = lease.while_held(turn).await;

    match result {
        Ok((reply, message_id)) => {
            tracing::info!(%session_id, ?message_id, reply_len = reply.len(), "inbound turn finished successfully");
            db.rest();
            lease.release().await;
            Ok(TurnOutcome { session_id, reply, message_id })
        }
        Err(err) => {
            tracing::error!(%session_id, error = %err, "inbound turn failed");
            record_failed_turn(&mut db, None, session_id, &err).await;
            db.rest();
            lease.release().await;
            Err(err)
        }
    }
}

const DEFAULT_CONCURRENCY: u64 = 20;

/// Longest one turn may run (Admin → Configuration, or `TURN_TIME_LIMIT_SECS`; default 10
/// minutes). Long enough for a many-step task on a slow model; short enough that a stuck one
/// doesn't hold the queue.
pub async fn turn_time_limit() -> std::time::Duration {
    let agent_loop = nomi_settings::config::current(&nomi_settings::config::AGENT_LOOP).await;
    time_limit(agent_loop.get("turn_time_limit_secs").as_deref(), 600)
}

pub async fn concurrency(lane: Lane) -> usize {
    let agent_loop = nomi_settings::config::current(&nomi_settings::config::AGENT_LOOP).await;
    let setting = match lane {
        Lane::Chat => "turn_concurrency",
        Lane::Build => "build_concurrency",
    };
    agent_loop.number(setting).unwrap_or(DEFAULT_CONCURRENCY) as usize
}

/// Longest one background (delegated) run may take (Admin → Configuration, or
/// `DELEGATION_TIME_LIMIT_SECS`; default 30 minutes): a build writes, installs, checks and fixes,
/// but one that stalls mustn't hold the delegation worker, which runs them one at a time, forever.
pub async fn delegation_time_limit() -> std::time::Duration {
    let agent_loop = nomi_settings::config::current(&nomi_settings::config::AGENT_LOOP).await;
    time_limit(agent_loop.get("delegation_time_limit_secs").as_deref(), 1800)
}

/// Seconds from a setting, or `default_secs` when it's unset, unreadable or zero.
fn time_limit(setting: Option<&str>, default_secs: u64) -> std::time::Duration {
    let secs = setting.and_then(|v| v.trim().parse::<u64>().ok()).filter(|s| *s > 0).unwrap_or(default_secs);
    std::time::Duration::from_secs(secs)
}

#[cfg(test)]
mod history_budget_tests {
    use super::within_budget;

    #[test]
    fn the_oldest_go_first_and_the_newest_always_stays() {
        let said = |n: usize| (true, "x".repeat(n));
        assert_eq!(within_budget(vec![said(5), said(5), said(5)], 10).len(), 2);
        assert_eq!(within_budget(vec![said(5), said(5), said(5)], 15).len(), 3);
        assert_eq!(within_budget(vec![said(5), said(50)], 10), vec![said(50)]);
        assert!(within_budget(vec![], 10).is_empty());
    }
}

#[cfg(test)]
mod summary_history_tests {
    use super::*;

    fn row(from_person: bool, text: &str) -> HistoryRow {
        HistoryRow { id: Uuid::new_v4(), from_person, content: text.to_string(), created_at: chrono::Utc::now(), left_out: None, is_summary: false, went_back: None, asked_now: false }
    }

    fn summary_row(text: &str) -> HistoryRow {
        HistoryRow { is_summary: true, ..row(false, text) }
    }

    fn text_of(message: &LlmMessage) -> String {
        message.content.iter().map(|b| match b { ContentBlock::Text { text } => text.clone(), _ => String::new() }).collect()
    }

    #[test]
    fn a_summary_takes_the_place_of_the_messages_it_replaced() {
        // The query leaves out what the summary replaced; the history is the summary, then the kept messages.
        let history = history_messages(vec![summary_row("Planning a Bali trip."), row(true, "Book the flights"), row(false, "Done")], false);
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].role, LlmRole::User);
        let first = text_of(&history[0]);
        assert!(first.contains("Planning a Bali trip."));
        assert!(first.contains("Summary of the earlier part"));
        assert!(first.contains("Book the flights"));
        assert_eq!(history[1].role, LlmRole::Assistant);
        assert_eq!(text_of(&history[1]), "Done");
    }

    #[test]
    fn a_long_summary_is_not_clipped_like_an_older_message() {
        let long = "Z".repeat(OLDER_MESSAGE_CHARS + 500);
        let mut rows = vec![summary_row(&long)];
        rows.extend((0..WHOLE_RECENT_MESSAGES).map(|i| row(i % 2 == 0, "ok")));
        let history = history_messages(rows, false);
        assert_eq!(text_of(&history[0]).chars().filter(|c| *c == 'Z').count(), OLDER_MESSAGE_CHARS + 500);
    }

    #[test]
    fn without_a_summary_the_history_is_as_it_was() {
        let history = history_messages(vec![row(true, "hi"), row(false, "hello")], false);
        assert_eq!(history.iter().map(text_of).collect::<Vec<_>>(), vec!["hi", "hello"]);
    }
}

#[cfg(test)]
mod time_limit_tests {
    use super::time_limit;
    use std::time::Duration;

    #[test]
    fn a_time_limit_setting_needs_a_positive_number_of_seconds() {
        assert_eq!(time_limit(Some(" 120 "), 1800), Duration::from_secs(120));
        assert_eq!(time_limit(None, 1800), Duration::from_secs(1800));
        assert_eq!(time_limit(Some("0"), 1800), Duration::from_secs(1800));
        assert_eq!(time_limit(Some("soon"), 1800), Duration::from_secs(1800));
    }
}

/// The worker's entry point (see nomi_worker::worker): processes an already-ingested
/// message (see nomi_turn::ingest::ingest_inbound_message) — bootstrap and the inbound
/// message insert have already happened, so this only acquires the session lock and runs
/// routing/dispatch, threading `mqtt`/`turn_job_id` through for live delta publishing.
#[allow(clippy::too_many_arguments)]
pub async fn process_turn(
    pool: &PgPool,
    mqtt: &MqttPublisher,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    turn_job_id: Uuid,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
    text: &str,
) -> Result<TurnOutcome, TurnError> {
    tracing::info!(%session_id, %turn_job_id, %user_id, "processing turn job");
    let lease = ChatLease::acquire(pool, session_id).await?;
    if let Some((message_id, reply)) = answered_already(pool, turn_job_id).await? {
        lease.release().await;
        return Ok(TurnOutcome { session_id, reply, message_id: Some(message_id) });
    }

    let limit = match queue::lane_of(pool, turn_job_id).await? {
        Lane::Chat => turn_time_limit().await,
        Lane::Build => delegation_time_limit().await,
    };
    let free = queue::is_free(pool, turn_job_id).await?;
    let mut db = Db::for_turn(pool, turn_job_id);
    let work = run_locked_turn(
        &mut db,
        Some((mqtt, turn_job_id)),
        s3,
        provider,
        embedding_provider,
        registry,
        catalog,
        session_id,
        sender_channel_identity_id,
        user_id,
        text,
    );
    let turn = Box::pin(nomi_agent_core::reply::continuing_reply(Some(turn_job_id), work));
    let turn = Box::pin(async move {
        if free {
            nomi_usage::not_charged(turn).await
        } else {
            turn.await
        }
    });
    let result = lease.while_held(Box::pin(async { tokio::time::timeout(limit, turn).await.unwrap_or(Err(TurnError::TimedOut(limit))) })).await;

    match result {
        Ok((reply, message_id)) => {
            tracing::info!(%session_id, %turn_job_id, ?message_id, reply_len = reply.len(), "turn job completed successfully");
            db.rest();
            lease.release().await;
            Ok(TurnOutcome { session_id, reply, message_id })
        }
        Err(TurnError::HandedOver) => {
            db.rest();
            lease.release().await;
            Err(TurnError::HandedOver)
        }
        Err(err) => {
            tracing::error!(%session_id, %turn_job_id, %user_id, model = provider.model_label().as_deref().unwrap_or("unknown"), error = %err, "turn job execution failed");
            record_failed_turn(&mut db, Some(mqtt), session_id, &err).await;
            // Best-effort: an MQTT publish failure never changes the turn's outcome.
            let retry = nomi_agent_core::content_block::RetryTarget::Turn { turn_job_id };
            let explanation = post_failure_notice(&mut db, mqtt, session_id, &err, retry).await;
            let _ = mqtt
                .publish(session_id, &StreamEnvelope::TurnFailed { turn_job_id, error: explanation })
                .await;

            db.rest();
            lease.release().await;
            Err(err)
        }
    }
}

/// Resolves `agent_type` to a live `Arc<dyn SubAgent>` — a built-in agent from `registry` if
/// one matches, otherwise a `DynamicAgent` freshly built from the `dynamic_agents` table (its
/// row id, stringified, is what a dynamic agent's own `agent_type()` returns — see
/// `DynamicAgent::agent_type`). `None` when neither matches, e.g. a stale `agent_sessions` row
/// left over from a dynamic agent that's since been deleted... there is no delete in v1, so in
/// practice this only happens for a genuinely unrecognized `agent_type` string.
pub async fn resolve_agent(
    conn: &mut PoolConnection<Postgres>,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    agent_type: &str,
) -> Option<Arc<dyn nomi_agent_core::SubAgent>> {
    if let Some(agent) = registry.find(agent_type) {
        return Some(agent);
    }
    let id: Uuid = agent_type.parse().ok()?;
    let row = nomi_agent_core::dynamic_agent::find_dynamic_agent_by_id(conn, id).await.ok()??;
    Some(Arc::new(nomi_agent_core::DynamicAgent::from_row(row, catalog.clone())) as Arc<dyn nomi_agent_core::SubAgent>)
}

/// True when no saved plan, brief, directions, preview, or build blocks fast-tracking to Sora.
fn can_fast_track_facts(facts: &nomi_agent_core::build_flow::Facts) -> bool {
    facts.plan_at.is_none()
        && facts.brief_at.is_none()
        && facts.directions_at.is_none()
        && facts.preview_version.is_none()
        && !facts.building
        && !facts.built
}

/// Chooses `"design"` (fast-track) or `"planning"` for build/publish preemption and routing.
fn resolve_build_target(
    text: &str,
    build_request: bool,
    publish_request: bool,
    design_enabled: bool,
    planning_enabled: bool,
    facts: Option<&nomi_agent_core::build_flow::Facts>,
) -> Option<&'static str> {
    if publish_request {
        return planning_enabled.then_some(projects::PLANNING_AGENT_TYPE);
    }
    if !build_request {
        return None;
    }
    let fast_track = design_enabled
        && projects::is_specific_design_prompt(text)
        && facts.is_some_and(can_fast_track_facts);
    if fast_track {
        return Some(nomi_agent_core::crew::DESIGN_AGENT_TYPE);
    }
    planning_enabled.then_some(projects::PLANNING_AGENT_TYPE)
}

/// Whether an active `agent_type` should yield to `target` on a build or publish request.
fn should_preempt_active(active_agent_type: &str, target: &str) -> bool {
    active_agent_type != target && active_agent_type != projects::CODING_AGENT_TYPE
}

/// Shared by handle_inbound_message and process_turn: routing/classification and agent
/// dispatch through `registry`, assuming the session lock is already held by the caller and
/// the inbound message has already been persisted (by the caller, before this runs).
#[allow(clippy::too_many_arguments)]
async fn run_locked_turn(
    db: &mut Db,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
    text: &str,
) -> Result<(String, Option<Uuid>), TurnError> {
    let turn_job_id = db.turn_job_id();
    let conn = db.conn().await?;
    if let Some(turn_job_id) = turn_job_id {
        if let Some(run) = nomi_agent_core::worklog::open_run(conn, turn_job_id).await? {
            if let Some(agent) = resolve_agent(conn, registry, catalog, &run.agent_type).await {
                return run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, run.agent_session_id, sender_channel_identity_id, user_id).await;
            }
        }
    }
    if let Some(project) = build_first::project(conn, session_id, turn_job_id).await? {
        let ctx = HandOffContext { provider, embedding_provider, registry, catalog, s3, sender_channel_identity_id, user_id };
        if let Some(done) = build_first::run(db, mqtt, &ctx, session_id, &project, text).await? {
            return Ok(done);
        }
    }
    let conn = db.conn().await?;
    // A completed background task always spawns Nomi (the default assistant) to review its
    // output and reply or coordinate the next step, even if another specialist was active.
    if let Some(wakeup) = nomi_agent_core::background::parse_wakeup_marker(text) {
        if let Some(agent_session_id) = routing::find_active_agent_session(conn, session_id, sender_channel_identity_id).await? {
            let details = routing::load_active_agent_session_details(conn, agent_session_id).await?;
            routing::complete_agent_session(
                conn,
                mqtt,
                agent_session_id,
                session_id,
                &details.agent_type,
                "completed",
                "handed back to Nomi after background task finished",
            )
            .await?;
        }
        return run_background_wakeup_turn(
            db,
            mqtt,
            s3,
            provider,
            embedding_provider,
            registry,
            catalog,
            registry.default_agent(),
            session_id,
            sender_channel_identity_id,
            user_id,
            &wakeup,
        )
        .await;
    }

    let in_project = projects::session_project(conn, session_id).await?.is_some();

    // Attachments (files, voice notes) go to the Files agent first: it reads them and decides
    // whether to answer itself or hand parts to Money, Reminders, Planning or Coding. It runs
    // without an agent session of its own, so an ongoing conversation with another agent carries
    // on afterwards. In a project's chat a file is for the project (a logo to use, data to load):
    // Rena or Koda take it like any other message there, and see the file in it.
    // The members this person switched off: the router passes them by.
    let off = nomi_agent_core::personal_crew::disabled_agent_types(conn, user_id).await;

    // A presentation's or a video's chat is Sora's: she made it and changes it.
    if in_project && projects::session_project_kind(conn, session_id).await?.is_some_and(|kind| kind != "web") {
        let design = nomi_agent_core::crew::DESIGN_AGENT_TYPE;
        if let Some(sora) = registry.find(design).filter(|a| !off.contains(a.agent_type().as_ref())) {
            let agent_session_id = match routing::find_active_agent_session(conn, session_id, sender_channel_identity_id).await? {
                Some(active) if routing::load_active_agent_session_details(conn, active).await?.agent_type == design => active,
                Some(active) => {
                    let details = routing::load_active_agent_session_details(conn, active).await?;
                    routing::complete_agent_session(conn, mqtt, active, session_id, &details.agent_type, "completed", "handed over to design").await?;
                    routing::spawn_agent_session(conn, mqtt, session_id, sender_channel_identity_id, design, sora.display_name().as_ref()).await?
                }
                None => routing::spawn_agent_session(conn, mqtt, session_id, sender_channel_identity_id, design, sora.display_name().as_ref()).await?,
            };
            return run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, sora, session_id, agent_session_id, sender_channel_identity_id, user_id).await;
        }
    }
    if !in_project && nomi_agent_core::attachments::has_attachments(text) {
        if let Some(files) = registry.find(nomi_agent_core::attachments::FILES_AGENT_TYPE).filter(|a| !off.contains(a.agent_type().as_ref())) {
            return run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, files, session_id, session_id, sender_channel_identity_id, user_id).await;
        }
    }

    // Building something is a project's job (Rena plans it, Koda builds it), whoever was talking.
    let planning = registry.find(projects::PLANNING_AGENT_TYPE).filter(|a| !off.contains(a.agent_type().as_ref()));
    let design = registry.find(nomi_agent_core::crew::DESIGN_AGENT_TYPE).filter(|a| !off.contains(a.agent_type().as_ref()));
    let build_request = projects::wants_to_build(text);
    let fast_track_candidate = build_request && design.is_some() && projects::is_specific_design_prompt(text);
    if build_request && !in_project && nomi_settings::config::new_project_build_order(&mut **conn, user_id).await? == BuildOrder::BuildFirst.as_str() {
        let koda = registry.find(projects::CODING_AGENT_TYPE).filter(|a| !off.contains(a.agent_type().as_ref()));
        if let (Some(koda), true) = (koda, projects::is_web_session(conn, session_id).await?) {
            let (lead, first) = match &planning {
                Some(rena) if projects::plans_first(conn, turn_job_id, text).await? => (projects::Lead::Rena, rena),
                _ => (projects::Lead::Koda, &koda),
            };
            let name = first.display_name();
            return projects::move_to_new_project_with_mode(conn, mqtt, session_id, sender_channel_identity_id, user_id, text, name.as_ref(), lead).await;
        }
    }
    if let (Some(planning), true) = (&planning, build_request) {
        if !in_project && projects::is_web_session(conn, session_id).await? {
            let display_name = if fast_track_candidate {
                design.as_ref().map(|d| d.display_name()).unwrap_or_else(|| planning.display_name())
            } else {
                planning.display_name()
            };
            return projects::move_to_new_project_with_mode(
                conn,
                mqtt,
                session_id,
                sender_channel_identity_id,
                user_id,
                text,
                display_name.as_ref(),
                if fast_track_candidate { projects::Lead::Sora } else { projects::Lead::Rena },
            )
            .await;
        }
    }

    // Addressed by name ("@Dana"): that member answers, whoever was talking before.
    let mentioned = match routing::mentioned_agent(conn, registry, catalog, user_id, text).await {
        Some(routing::Mentioned::Agent(agent)) => Some(agent),
        Some(routing::Mentioned::SwitchedOff(name)) => {
            routing::announce_switched_off(conn, mqtt, registry, session_id, user_id, &name).await;
            None
        }
        None => None,
    };
    if let Some(agent) = mentioned {
        if let Some(agent_session_id) = routing::find_active_agent_session(conn, session_id, sender_channel_identity_id).await? {
            let details = routing::load_active_agent_session_details(conn, agent_session_id).await?;
            if details.agent_type == agent.agent_type().as_ref() {
                return run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, agent_session_id, sender_channel_identity_id, user_id).await;
            }
            routing::complete_agent_session(conn, mqtt, agent_session_id, session_id, &details.agent_type, "completed", "handed over by mention").await?;
        }
        // The default agent never gets an agent_sessions row (see the classification branch below).
        let agent_session_id = if agent.agent_type() == registry.default_agent().agent_type() {
            session_id
        } else {
            routing::spawn_agent_session(conn, mqtt, session_id, sender_channel_identity_id, agent.agent_type().as_ref(), agent.display_name().as_ref()).await?
        };
        return run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, agent_session_id, sender_channel_identity_id, user_id).await;
    }

    let mut active = routing::find_active_agent_session(conn, session_id, sender_channel_identity_id).await?;
    // Publishing a project is Rena's or Koda's (only they have the tool): a "publish it" said to Iris
    // after she looked into the app goes to Rena instead of Iris saying she isn't allowed.
    let publish_request = in_project && projects::wants_to_publish(text);
    let flow_facts = if fast_track_candidate && !publish_request {
        nomi_agent_core::build_flow::facts(&mut **conn, session_id).await.ok()
    } else {
        None
    };
    let build_target = resolve_build_target(
        text,
        build_request,
        publish_request,
        design.is_some(),
        planning.is_some(),
        flow_facts.as_ref(),
    );
    if let (Some(target), Some(agent_session_id)) = (build_target, active) {
        let details = routing::load_active_agent_session_details(conn, agent_session_id).await?;
        if should_preempt_active(&details.agent_type, target) {
            let reason = if target == nomi_agent_core::crew::DESIGN_AGENT_TYPE {
                "handed over to design"
            } else {
                "handed over to planning"
            };
            routing::complete_agent_session(conn, mqtt, agent_session_id, session_id, &details.agent_type, "completed", reason).await?;
            active = None;
        }
    }

    enum RoutingOutcome {
        Continue { agent: Arc<dyn nomi_agent_core::SubAgent>, agent_session_id: Uuid },
        NeedsClassification,
    }

    let routing_outcome = match active {
        Some(agent_session_id) => {
            let details = routing::load_active_agent_session_details(conn, agent_session_id).await?;
            if routing::is_stale(details.last_activity_at) {
                routing::mark_expired(conn, mqtt, agent_session_id, session_id, &details.agent_type).await?;
                RoutingOutcome::NeedsClassification
            } else if off.contains(&details.agent_type) {
                // Switched off since this conversation started: it ends here, and the person hears why.
                let name = match resolve_agent(conn, registry, catalog, &details.agent_type).await {
                    Some(agent) => agent.display_name().into_owned(),
                    None => nomi_agent_core::crew::display_name_for(&details.agent_type),
                };
                routing::complete_agent_session(conn, mqtt, agent_session_id, session_id, &details.agent_type, "completed", "switched off").await?;
                routing::announce_switched_off(conn, mqtt, registry, session_id, user_id, &name).await;
                RoutingOutcome::NeedsClassification
            } else {
                match resolve_agent(conn, registry, catalog, &details.agent_type).await {
                    // The active session's agent_type isn't registered anymore (e.g. an
                    // agent crate was removed, or a dynamic agent row was somehow deleted) —
                    // fall back to classifying fresh, same as an unrecognized/stale session.
                    Some(agent) => RoutingOutcome::Continue { agent, agent_session_id },
                    None => RoutingOutcome::NeedsClassification,
                }
            }
        }
        None => RoutingOutcome::NeedsClassification,
    };

    match routing_outcome {
        RoutingOutcome::Continue { agent, agent_session_id } => {
            run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, agent_session_id, sender_channel_identity_id, user_id).await
        }
        RoutingOutcome::NeedsClassification => {
            let agent = match build_target {
                Some(nomi_agent_core::crew::DESIGN_AGENT_TYPE) => design.clone().expect("design enabled when chosen as build target"),
                Some(_) => planning.clone().expect("planning enabled when chosen as build target"),
                None if in_project => {
                    let stage = nomi_agent_core::build_flow::facts(conn, session_id).await?.stage(design.is_some());
                    let wanted = routing::project_default(stage);
                    registry
                        .find(wanted)
                        .filter(|_| !off.contains(wanted))
                        .or_else(|| planning.clone())
                        .unwrap_or_else(|| registry.default_agent())
                }
                None if mqtt.is_some() && routing::is_casual_chitchat(text) => {
                    tracing::info!("fast-pathed casual chitchat message directly to default agent");
                    registry.default_agent()
                }
                None => routing::classify_intent_for(db, provider, registry, catalog, Some(user_id), text).await,
            };

            if agent.agent_type() == registry.default_agent().agent_type() {
                // The default agent (chitchat) never gets a persistent agent_sessions row —
                // matching today's behavior, where chitchat has no agent_session_id at all.
                // agent_session_id == session_id here purely as a stand-in for logging
                // (see nomi-agent-chitchat's own comment on this at its call site's origin).
                run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, session_id, sender_channel_identity_id, user_id).await
            } else {
                let conn = db.conn().await?;
                let agent_session_id =
                    routing::spawn_agent_session(conn, mqtt, session_id, sender_channel_identity_id, agent.agent_type().as_ref(), agent.display_name().as_ref()).await?;
                run_subagent_turn(db, mqtt, s3, provider, embedding_provider, registry, catalog, agent, session_id, agent_session_id, sender_channel_identity_id, user_id).await
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_subagent_turn(
    db: &mut Db,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    agent: Arc<dyn nomi_agent_core::SubAgent>,
    session_id: Uuid,
    agent_session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
) -> Result<(String, Option<Uuid>), TurnError> {
    let ctx = HandOffContext { provider, embedding_provider, registry, catalog, s3, sender_channel_identity_id, user_id };
    run_with_note(db, mqtt, &ctx, session_id, agent, agent_session_id, None).await
}

pub(crate) async fn run_with_note(
    db: &mut Db,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    ctx: &HandOffContext<'_>,
    session_id: Uuid,
    agent: Arc<dyn nomi_agent_core::SubAgent>,
    agent_session_id: Uuid,
    note: Option<String>,
) -> Result<(String, Option<Uuid>), TurnError> {
    let turn_job_id = db.turn_job_id();
    let conn = db.conn().await?;
    tracing::info!(
        %session_id,
        %agent_session_id,
        agent = %agent.agent_type(),
        display_name = %agent.display_name(),
        "running subagent turn"
    );
    let mut messages = builder_history::for_agent(conn, session_id, agent_session_id, turn_job_id).await?;
    nomi_agent_core::attachments::expand_messages(conn, ctx.user_id, &mut messages).await;
    if let Some(note) = note {
        append_note(&mut messages, note);
    }
    let outcome = nomi_agent_core::run_agent_turn(
        db,
        mqtt,
        ctx.s3,
        ctx.provider,
        ctx.embedding_provider,
        ctx.registry,
        agent.as_ref(),
        session_id,
        agent_session_id,
        ctx.user_id,
        messages,
        agent.max_output_tokens().unwrap_or(SUBAGENT_MAX_TOKENS),
    )
    .await?;
    follow_hand_offs(db, mqtt, ctx, session_id, agent, agent_session_id, outcome).await
}

#[allow(clippy::too_many_arguments)]
async fn run_background_wakeup_turn(
    db: &mut Db,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    agent: Arc<dyn nomi_agent_core::SubAgent>,
    session_id: Uuid,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
    wakeup: &nomi_agent_core::background::BackgroundWakeup,
) -> Result<(String, Option<Uuid>), TurnError> {
    let ctx = HandOffContext { provider, embedding_provider, registry, catalog, s3, sender_channel_identity_id, user_id };
    run_with_note(db, mqtt, &ctx, session_id, agent, session_id, Some(wakeup.prompt_note())).await
}

pub fn append_background_wakeup_note(
    messages: &mut Vec<LlmMessage>,
    wakeup: &nomi_agent_core::background::BackgroundWakeup,
) {
    append_note(messages, wakeup.prompt_note());
}

fn append_note(messages: &mut Vec<LlmMessage>, note: String) {
    match messages.last_mut() {
        Some(last) if last.role == LlmRole::User => last.content.push(ContentBlock::Text { text: note }),
        _ => messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: note }] }),
    }
}

/// What running a handed-off specialist needs, beyond the chat it runs in.
pub(crate) struct HandOffContext<'a> {
    provider: &'a dyn LlmProvider,
    embedding_provider: &'a dyn EmbeddingProvider,
    registry: &'a AgentRegistry,
    catalog: &'a Arc<nomi_agent_core::ToolCatalog>,
    s3: Option<&'a nomi_storage::S3Config>,
    sender_channel_identity_id: Uuid,
    user_id: Uuid,
}

/// How many times one turn may pass the conversation on. A hand-off past this is queued as a
/// background delegation instead, so agents can't bounce a request between them forever.
const MAX_HAND_OFFS: usize = 2;

/// When an agent hands the conversation to a specialist, the specialist runs now, in this turn,
/// with the conversation so far, and its answer is the turn's reply: one request, one answer, in
/// the voice of whoever did the work. The specialist keeps the conversation for follow-ups.
#[allow(clippy::too_many_arguments)]
async fn follow_hand_offs(
    db: &mut Db,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    ctx: &HandOffContext<'_>,
    session_id: Uuid,
    mut agent: Arc<dyn nomi_agent_core::SubAgent>,
    mut agent_session_id: Uuid,
    mut outcome: nomi_agent_core::LoopOutcome,
) -> Result<(String, Option<Uuid>), TurnError> {
    let mut hand_offs = 0;
    let turn_job_id = db.turn_job_id();
    while let nomi_agent_core::LoopOutcome::HandOff { target_agent, task } = outcome.clone() {
        let conn = db.conn().await?;
        tracing::info!(%session_id, from_agent = %agent.agent_type(), to_agent = %target_agent, %task, "following agent handoff");
        let target = if hand_offs < MAX_HAND_OFFS { resolve_agent(conn, ctx.registry, ctx.catalog, &target_agent).await } else { None };
        let Some(target) = target else {
            let locale = nomi_agent_core::chat_locale(conn, ctx.user_id, session_id).await;
            let handed = nomi_agent_core::delegation::create_delegation(conn, mqtt, session_id, agent.agent_type().as_ref(), &target_agent, &task, ctx.user_id).await;
            let ack = match handed {
                Ok(_) => locale.tf("turn.handed_off", &[("agent", &capitalize(&target_agent))]),
                Err(why) => {
                    let agent_type = agent.agent_type();
                    let problem = turn_problems::Problem {
                        session_id,
                        turn_job_id,
                        agent_type: agent_type.as_ref(),
                        model: None,
                        kind: turn_problems::Kind::HandOff,
                        detail: format!("Passing the work to {target_agent} failed: {why}"),
                    };
                    turn_problems::record(conn, problem).await;
                    locale.t("engine.no_answer")
                }
            };
            outcome = nomi_agent_core::LoopOutcome::Reply { text: ack, memory_ids_used: vec![], input_tokens: 0, output_tokens: 0 };
            break;
        };

        // The agent that handed off is done with this conversation; the default agent has no
        // session of its own to close.
        if agent_session_id != session_id {
            routing::complete_agent_session(conn, mqtt, agent_session_id, session_id, agent.agent_type().as_ref(), "completed", &format!("Handed to {target_agent}"))
                .await?;
        }
        agent_session_id = if target.is_default() {
            session_id
        } else {
            build_first::session_for(conn, mqtt, session_id, ctx.sender_channel_identity_id, target.as_ref()).await?
        };

        let mut messages = builder_history::for_agent(conn, session_id, agent_session_id, turn_job_id).await?;
        nomi_agent_core::attachments::expand_messages(conn, ctx.user_id, &mut messages).await;
        add_hand_off_note(&mut messages, agent.display_name().as_ref(), &task);
        outcome = nomi_agent_core::run_agent_turn(
            db,
            mqtt,
            ctx.s3,
            ctx.provider,
            ctx.embedding_provider,
            ctx.registry,
            target.as_ref(),
            session_id,
            agent_session_id,
            ctx.user_id,
            messages,
            target.max_output_tokens().unwrap_or(SUBAGENT_MAX_TOKENS),
        )
        .await?;
        agent = target;
        hand_offs += 1;
    }

    finish_agent_turn(db.conn().await?, mqtt, session_id, agent_session_id, agent.as_ref(), outcome).await
}

/// Tells the specialist what it was handed, on the user's latest message.
fn add_hand_off_note(messages: &mut Vec<LlmMessage>, from: &str, task: &str) {
    append_note(messages, format!("({from} handed this to you: {task})"));
}

fn capitalize(agent_type: &str) -> String {
    nomi_agent_core::crew::display_name_for(agent_type)
}

/// Persists a `LoopOutcome` (insert the final reply / completion message, record bookkeeping
/// events, update `last_activity_at`) and returns the reply text plus the persisted message's
/// id (`None` for `AwaitingApproval`, which already inserted its own approval message inside
/// `resolve_tool_batch` — nothing more to persist here). Shared by the fresh-turn path
/// (`run_subagent_turn`) and the resume path (`resume_paused_turn`) below, since both end up
/// with a `LoopOutcome` to finish the same way.
#[allow(clippy::too_many_arguments)]
async fn finish_agent_turn(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    agent_session_id: Uuid,
    agent: &dyn nomi_agent_core::SubAgent,
    outcome: nomi_agent_core::LoopOutcome,
) -> Result<(String, Option<Uuid>), TurnError> {
    // A recording or view that was the whole reply is already in the chat.
    let turn = mqtt.map(|(_, turn_job_id)| turn_job_id);
    let posted = match &outcome {
        nomi_agent_core::LoopOutcome::Posted { message_id, .. } => Some(*message_id),
        _ => None,
    };
    match outcome {
        nomi_agent_core::LoopOutcome::Reply { text: reply_text, memory_ids_used, input_tokens, output_tokens }
        | nomi_agent_core::LoopOutcome::Posted { text: reply_text, memory_ids_used, input_tokens, output_tokens, .. } => {
            // Next steps it offered become buttons after the reply, not part of it.
            let (reply_text, suggestions) = nomi_agent_core::suggestions::split_suggestions(&reply_text);
            let mut tx = conn.begin().await?;
            let reply_message_id: Uuid = match posted {
                Some(message_id) => message_id,
                None => {
                    sqlx::query_scalar(
                        "INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3) RETURNING id",
                    )
                    .bind(session_id)
                    .bind(&reply_text)
                    .bind(agent.display_name().as_ref())
                    .fetch_one(&mut *tx)
                    .await?
                }
            };
            for memory_id in &memory_ids_used {
                sqlx::query("INSERT INTO message_memory_usage (message_id, memory_id) VALUES ($1, $2)")
                    .bind(reply_message_id)
                    .bind(memory_id)
                    .execute(&mut *tx)
                    .await?;
            }
            nomi_agent_core::memory::mark_used(&mut *tx, &memory_ids_used).await?;
            // The default agent (chitchat) has no real agent_sessions row — run_locked_turn
            // reuses session_id as agent_session_id for it as a sentinel (see its call site).
            // agent_events.agent_session_id has a foreign key into agent_sessions, so binding
            // that sentinel directly would fail every default-agent reply; NULL it out instead.
            let agent_session_id_for_event = if agent_session_id == session_id { None } else { Some(agent_session_id) };
            sqlx::query(
                "INSERT INTO agent_events (session_id, agent_session_id, agent_type, event_type, payload) VALUES ($1, $2, $3, 'AgentReplied', $4)",
            )
            .bind(session_id)
            .bind(agent_session_id_for_event)
            .bind(agent.agent_type().as_ref())
            .bind(serde_json::json!({"input_tokens": input_tokens, "output_tokens": output_tokens}))
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE agent_sessions SET last_activity_at = now() WHERE id = $1")
                .bind(agent_session_id)
                .execute(&mut *tx)
                .await?;
            mark_answered(&mut tx, turn, reply_message_id).await?;
            tx.commit().await?;
            if posted.is_none() {
                nomi_agent_core::suggestions::post_suggestions(conn, mqtt.map(|(p, _)| p), session_id, agent.display_name().as_ref(), suggestions).await;
            }
            build_first::guest_is_done(conn, mqtt, session_id, agent_session_id, agent).await?;
            Ok((reply_text, Some(reply_message_id)))
        }
        nomi_agent_core::LoopOutcome::Completed { status, summary } => {
            let (summary, suggestions) = nomi_agent_core::suggestions::split_suggestions(&summary);
            // Finishing with nothing more to say (what it did is already in the chat, e.g. as a
            // view) posts no empty bubble.
            let message_id: Option<Uuid> = if summary.trim().is_empty() {
                None
            } else {
                let mut tx = conn.begin().await?;
                let message_id: Uuid = sqlx::query_scalar(
                    "INSERT INTO messages (session_id, sender_channel_identity_id, content, agent_display_name) VALUES ($1, NULL, $2, $3) RETURNING id",
                )
                .bind(session_id)
                .bind(&summary)
                .bind(agent.display_name().as_ref())
                .fetch_one(&mut *tx)
                .await?;
                mark_answered(&mut tx, turn, message_id).await?;
                tx.commit().await?;
                Some(message_id)
            };

            if message_id.is_some() {
                nomi_agent_core::suggestions::post_suggestions(conn, mqtt.map(|(p, _)| p), session_id, agent.display_name().as_ref(), suggestions).await;
            }
            routing::complete_agent_session(conn, mqtt, agent_session_id, session_id, agent.agent_type().as_ref(), &status, &summary).await?;

            Ok((summary, message_id))
        }
        nomi_agent_core::LoopOutcome::AwaitingApproval { message_id } => {
            mark_answered(conn, turn, message_id).await?;
            Ok(("Waiting for approval.".to_string(), None))
        }
        // The questions are already in the chat; the agent keeps the conversation for the answer.
        nomi_agent_core::LoopOutcome::AwaitingAnswer { message_id, text } => {
            sqlx::query("UPDATE agent_sessions SET last_activity_at = now() WHERE id = $1")
                .bind(agent_session_id)
                .execute(&mut **conn)
                .await?;
            mark_answered(conn, turn, message_id).await?;
            Ok((text, Some(message_id)))
        }
        // follow_hand_offs runs the specialist before anything is finished.
        nomi_agent_core::LoopOutcome::HandOff { .. } => Ok((String::new(), None)),
        // Stopped by the user mid-turn: the supervisor already replied, so nothing is posted.
        nomi_agent_core::LoopOutcome::Cancelled => Ok((String::new(), None)),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn resume_paused_turn(
    pool: &PgPool,
    mqtt: &MqttPublisher,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    message_id: Uuid,
    decision: &str,
    remember: bool,
) -> Result<TurnOutcome, TurnError> {
    resume_paused_turn_with(pool, mqtt, s3, provider, embedding_provider, registry, catalog, message_id, decision, remember, &approval::Extras::default()).await
}

/// `resume_paused_turn` with what the decision carries beyond approve or deny: the person's
/// edits to the input, and a "don't ask again" limited to one recipient.
#[allow(clippy::too_many_arguments)]
pub async fn resume_paused_turn_with(
    pool: &PgPool,
    mqtt: &MqttPublisher,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    message_id: Uuid,
    decision: &str,
    remember: bool,
    extras: &approval::Extras,
) -> Result<TurnOutcome, TurnError> {
    let session_id: Uuid = sqlx::query_scalar("SELECT session_id FROM messages WHERE id = $1")
        .bind(message_id)
        .fetch_one(pool)
        .await?;

    let lease = ChatLease::acquire(pool, session_id).await?;

    let mut db = Db::new(pool);
    // The resumed turn carries on the reply it paused in, so its file changes stay one version.
    let reply_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT (state->>'reply_id')::uuid FROM agent_sessions \
         WHERE state->>'pending_approval_message_id' = $1 AND (state->>'paused_for_approval')::boolean = true",
    )
    .bind(message_id.to_string())
    .fetch_optional(pool)
    .await?
    .flatten();
    let result = lease
        .while_held(Box::pin(nomi_agent_core::reply::continuing_reply(
            reply_id,
            resume_locked(&mut db, mqtt, s3, provider, embedding_provider, registry, catalog, session_id, message_id, decision, remember, extras),
        )))
        .await;
    let resumed = result.as_ref().map(|(reply, message)| (reply.as_str(), *message)).map_err(|_| ());
    let settled = match db.conn().await {
        Ok(conn) => routine_runs::settle_after_approval(conn, session_id, message_id, resumed).await,
        Err(e) => Err(e),
    };
    if let Err(e) = settled {
        tracing::warn!(error = %e, %session_id, "couldn't record how a routine's approved run ended");
    }

    match result {
        Ok((reply, resumed_message_id)) => {
            db.rest();
            lease.release().await;
            Ok(TurnOutcome { session_id, reply, message_id: resumed_message_id })
        }
        Err(err) => {
            tracing::error!(%session_id, %message_id, model = provider.model_label().as_deref().unwrap_or("unknown"), error = %err, "resumed turn failed");
            close_approved_run(&mut db, mqtt, session_id, message_id, &err).await;
            record_failed_turn(&mut db, Some(mqtt), session_id, &err).await;
            let retry = nomi_agent_core::content_block::RetryTarget::LastMessage;
            let explanation = post_failure_notice(&mut db, mqtt, session_id, &err, retry).await;
            let _ = mqtt.publish(session_id, &StreamEnvelope::TurnFailed { turn_job_id: Uuid::nil(), error: explanation }).await;
            db.rest();
            lease.release().await;
            Err(err)
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn resume_locked(
    db: &mut Db,
    mqtt: &MqttPublisher,
    s3: Option<&nomi_storage::S3Config>,
    provider: &dyn LlmProvider,
    embedding_provider: &dyn EmbeddingProvider,
    registry: &AgentRegistry,
    catalog: &Arc<nomi_agent_core::ToolCatalog>,
    session_id: Uuid,
    message_id: Uuid,
    decision: &str,
    remember: bool,
    extras: &approval::Extras,
) -> Result<(String, Option<Uuid>), TurnError> {
    let conn = db.conn().await?;
    let row: Option<(Uuid, String, serde_json::Value, Uuid)> = sqlx::query_as(
        "SELECT id, agent_type, state, sender_channel_identity_id FROM agent_sessions \
         WHERE state->>'pending_approval_message_id' = $1 AND (state->>'paused_for_approval')::boolean = true",
    )
    .bind(message_id.to_string())
    .fetch_optional(&mut **conn)
    .await?;

    let Some((agent_session_id, agent_type, state, sender_channel_identity_id)) = row else {
        return Err(TurnError::ApprovalNoLongerPending);
    };

    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1")
        .bind(sender_channel_identity_id)
        .fetch_one(&mut **conn)
        .await?;

    let agent = resolve_agent(conn, registry, catalog, &agent_type).await.ok_or(TurnError::ApprovalNoLongerPending)?;

    let mut tool_use_blocks: Vec<LlmContentBlock> =
        serde_json::from_value(state["tool_use_blocks"].clone()).map_err(|_| TurnError::ApprovalNoLongerPending)?;
    let mut messages: Vec<LlmMessage> =
        serde_json::from_value(state["messages"].clone()).map_err(|_| TurnError::ApprovalNoLongerPending)?;
    let pending_tool_use_id = state["pending_tool_use_id"].as_str().unwrap_or_default().to_string();

    // The person edited the card: the tool runs on their input, and the model's own history shows it.
    if let Some(edited_input) = extras.edited_input.as_ref().filter(|_| decision == "approve") {
        apply_edited_input(&mut tool_use_blocks, &mut messages, &pending_tool_use_id, edited_input);
        let _ = sqlx::query(
            "UPDATE messages SET content_blocks = jsonb_set(jsonb_set(content_blocks, '{0,input}', $1), '{0,edited}', 'true'::jsonb) WHERE id = $2",
        )
        .bind(edited_input)
        .bind(message_id)
        .execute(&mut **conn)
        .await;
    }

    let mut decided_tool_use_ids: Vec<(String, bool)> =
        serde_json::from_value(state["decided_tool_use_ids"].clone()).unwrap_or_default();

    if remember || extras.remember_scope.is_some() {
        if let Some(LlmContentBlock::ToolUse { name, input, .. }) =
            tool_use_blocks.iter().find(|b| matches!(b, LlmContentBlock::ToolUse { id, .. } if *id == pending_tool_use_id))
        {
            let rule_decision = if decision == "approve" { "allow" } else { "deny" };
            let kept = match (extras.remember_scope.as_deref(), extras.remember_value.as_deref()) {
                (Some(scope), Some(value)) => {
                    let _ = nomi_agent_core::permissions::remember_scoped_decision(conn, user_id, name, scope, value, rule_decision).await;
                    serde_json::json!({"scope": scope, "value": value.trim().to_lowercase()})
                }
                _ => {
                    let path = input.get("path").and_then(|v| v.as_str());
                    let _ = nomi_agent_core::permissions::remember_decision(conn, user_id, name, path, rule_decision).await;
                    serde_json::json!({"scope": "tool"})
                }
            };
            let _ = sqlx::query("UPDATE messages SET content_blocks = jsonb_set(content_blocks, '{0,remembered}', $1) WHERE id = $2")
                .bind(kept)
                .bind(message_id)
                .execute(&mut **conn)
                .await;
        }
    }

    // Reused for identical calls later in this chat (check_tool_permission_in_session), so a
    // repeated or retried call doesn't ask again.
    if let Some(LlmContentBlock::ToolUse { name, input, .. }) =
        tool_use_blocks.iter().find(|b| matches!(b, LlmContentBlock::ToolUse { id, .. } if *id == pending_tool_use_id))
    {
        nomi_agent_core::permissions::record_session_decision(conn, session_id, user_id, name, input, decision == "approve").await?;
    }

    let new_status = if decision == "approve" { "approved" } else { "denied" };
    let _ = sqlx::query(
        "UPDATE messages SET content_blocks = jsonb_set(jsonb_set(content_blocks, '{0,status}', to_jsonb($1::text)), '{0,decided_at}', to_jsonb(now())) WHERE id = $2",
    )
    .bind(new_status)
    .bind(message_id)
    .execute(&mut **conn)
    .await;
    let _ = mqtt.publish(session_id, &StreamEnvelope::MessageUpdated { message_id }).await;

    // Clear the paused-state keys before resolving — resolving may pause again on a different
    // block in the same batch, in which case it writes fresh paused keys right back.
    let _ = sqlx::query(
        "UPDATE agent_sessions SET state = state - 'paused_for_approval' - 'pending_approval_message_id' - 'pending_tool_use_id' - 'tool_use_blocks' - 'messages' - 'decided_tool_use_ids' - 'reply_id' \
         || jsonb_build_object('resumed_approval_message_id', $2::text) WHERE id = $1",
    )
    .bind(agent_session_id)
    .bind(message_id.to_string())
    .execute(&mut **conn)
    .await?;

    // Record the decision being resolved by THIS call, appended to the accumulator carried across
    // earlier resumes of the same batch — so every previously-decided block stays decided on the
    // next pre-scan pass and the batch converges instead of ping-ponging between cards.
    decided_tool_use_ids.push((pending_tool_use_id.clone(), decision == "approve"));

    let batch_outcome = nomi_agent_core::resolve_tool_batch(
        db,
        Some((mqtt, Uuid::nil())),
        s3,
        Some(provider),
        Some(embedding_provider),
        registry,
        agent.as_ref(),
        session_id,
        agent_session_id,
        user_id,
        &tool_use_blocks,
        &messages,
        &decided_tool_use_ids,
    )
    .await?;

    let outcome = match batch_outcome {
        nomi_agent_core::ToolBatchOutcome::AwaitingApproval { .. } => return Ok(("Waiting for another approval.".to_string(), None)),
        nomi_agent_core::ToolBatchOutcome::Completed { status, summary } => nomi_agent_core::LoopOutcome::Completed { status, summary },
        nomi_agent_core::ToolBatchOutcome::HandOff { target_agent, task } => nomi_agent_core::LoopOutcome::HandOff { target_agent, task },
        nomi_agent_core::ToolBatchOutcome::Resolved(tool_results) => {
            link_results_to_cards(db.conn().await?, session_id, &tool_results).await;
            let mut full_messages = messages;
            full_messages.push(LlmMessage { role: LlmRole::User, content: tool_results });

            nomi_agent_core::run_agent_turn(
                db, Some((mqtt, Uuid::nil())), s3, provider, embedding_provider, registry, agent.as_ref(), session_id, agent_session_id, user_id,
                full_messages, agent.max_output_tokens().unwrap_or(SUBAGENT_MAX_TOKENS),
            )
            .await?
        }
    };
    if matches!(outcome, nomi_agent_core::LoopOutcome::AwaitingApproval { .. } | nomi_agent_core::LoopOutcome::AwaitingAnswer { .. } | nomi_agent_core::LoopOutcome::Cancelled) {
        return finish_agent_turn(db.conn().await?, Some((mqtt, Uuid::nil())), session_id, agent_session_id, agent.as_ref(), outcome).await;
    }

    let handoff = HandOffContext { provider, embedding_provider, registry, catalog, s3, sender_channel_identity_id, user_id };
    let (reply, reply_message_id) = follow_hand_offs(db, Some((mqtt, Uuid::nil())), &handoff, session_id, agent, agent_session_id, outcome).await?;

    let conn = db.conn().await?;
    // A row the engine created only to hold this pause (default agent / delegated turn — see
    // resolve_tool_batch) has served its purpose once the turn finishes.
    sqlx::query("UPDATE agent_sessions SET status = 'completed', ended_at = now() WHERE id = $1 AND status = 'awaiting_approval'")
        .bind(agent_session_id)
        .execute(&mut **conn)
        .await?;

    // A delegated turn that paused for approval left its delegation 'processing' (the delegation
    // worker tags the paused state with its id); now that it has finished, close it out.
    if let Some(delegation_id) = state["delegation_id"].as_str().and_then(|id| id.parse::<Uuid>().ok()) {
        sqlx::query("UPDATE agent_delegations SET status = 'completed', completed_at = now(), result = $2 WHERE id = $1")
            .bind(delegation_id)
            .bind(&reply)
            .execute(&mut **conn)
            .await?;
        let _ = mqtt.publish(session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id }).await;
    }

    Ok((reply, reply_message_id))
}

/// Puts `edited` in place of the input of call `tool_use_id`, in the batch and in the history the
/// model reads, so it sees what was really run.
fn apply_edited_input(batch: &mut [LlmContentBlock], history: &mut [LlmMessage], tool_use_id: &str, edited: &serde_json::Value) {
    let swap = |block: &mut LlmContentBlock| {
        if let LlmContentBlock::ToolUse { id, input, .. } = block {
            if id == tool_use_id {
                *input = edited.clone();
            }
        }
    };
    batch.iter_mut().for_each(swap);
    history.iter_mut().flat_map(|m| m.content.iter_mut()).for_each(swap);
}

/// Where a tool that ran says its result can be seen (the sent mail) goes on its approval card.
async fn link_results_to_cards(conn: &mut PoolConnection<Postgres>, session_id: Uuid, results: &[LlmContentBlock]) {
    for result in results {
        let LlmContentBlock::ToolResult { tool_use_id, content, is_error: false } = result else { continue };
        let Some(url) = nomi_agent_core::input_check::result_url_in(content) else { continue };
        let _ = sqlx::query(
            "UPDATE messages SET content_blocks = jsonb_set(content_blocks, '{0,result_url}', to_jsonb($3::text)) \
             WHERE session_id = $1 AND content_blocks->0->>'kind' = 'approval_request' AND content_blocks->0->>'tool_use_id' = $2",
        )
        .bind(session_id)
        .bind(tool_use_id)
        .bind(url)
        .execute(&mut **conn)
        .await;
    }
}

/// The chat so far as the agents read it (what was said, oldest first).
pub async fn fetch_recent_messages(
    conn: &mut PoolConnection<Postgres>,
    session_id: Uuid,
    turn_job_id: Option<Uuid>,
) -> Result<Vec<LlmMessage>, TurnError> {
    let project_chat = nomi_agent_core::working_memory::is_project_chat(&mut **conn, session_id).await?;
    let rows = said_in_chat(conn, session_id, turn_job_id, nomi_agent_core::working_memory::recent_window(project_chat), None).await?;
    Ok(history_messages(rows, project_chat))
}

async fn said_in_chat(
    conn: &mut PoolConnection<Postgres>,
    session_id: Uuid,
    turn_job_id: Option<Uuid>,
    window: i64,
    since: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<Vec<HistoryRow>, sqlx::Error> {
    // Only what was actually said: shown thinking (🧠) and progress notes (💭) are a window
    // into the work, not replies, and fed back as replies they confuse the next agent. What a
    // summary replaced (`summarized_by`) isn't sent: the summary message stands in for it.
    let said = format!(
        "FROM messages WHERE session_id = $1 AND summarized_by IS NULL AND ({} OR content_blocks->0->>'kind' = 'went_back') \
         AND NOT EXISTS (SELECT 1 FROM turn_jobs j WHERE j.message_id = messages.id AND j.status = 'pending' AND j.delivery = 'after')",
        nomi_agent_core::working_memory::SAID_IN_CHAT
    );
    sqlx::query_as(&format!(
        "WITH asked AS (SELECT message_id FROM turn_jobs WHERE id = $3 AND message_id IS NOT NULL) \
         SELECT id, sender_channel_identity_id IS NOT NULL AS from_person, content, created_at, left_out, \
                COALESCE(content_blocks->0->>'kind', '') = 'summary' AS is_summary, \
                CASE WHEN content_blocks->0->>'kind' = 'went_back' THEN content_blocks->0 END AS went_back, id IN (SELECT message_id FROM asked) AS asked_now \
         FROM messages WHERE id = ANY( \
             ARRAY(SELECT id {said} ORDER BY created_at DESC, id DESC LIMIT GREATEST($2, (SELECT count(*) {said} AND created_at >= $4))) \
             || ARRAY(SELECT message_id FROM asked)) \
         ORDER BY asked_now, created_at, id"
    ))
    .bind(session_id)
    .bind(window)
    .bind(turn_job_id)
    .bind(since)
    .fetch_all(&mut **conn)
    .await
}

/// One said message as read from the chat: who sent it, its text, id, the files it went without
/// and whether it is a summary of earlier messages.
#[derive(sqlx::FromRow)]
struct HistoryRow {
    id: Uuid,
    from_person: bool,
    content: String,
    created_at: chrono::DateTime<chrono::Utc>,
    left_out: Option<serde_json::Value>,
    is_summary: bool,
    went_back: Option<sqlx::types::Json<nomi_agent_core::going_back::WentBack>>,
    asked_now: bool,
}

struct Lengths {
    whole_recent: usize,
    older_chars: usize,
    budget: usize,
}

impl Lengths {
    const PROJECT: Lengths = Lengths { whole_recent: PROJECT_WHOLE_RECENT_MESSAGES, older_chars: PROJECT_OLDER_MESSAGE_CHARS, budget: PROJECT_HISTORY_CHAR_BUDGET };
    const CHAT: Lengths = Lengths { whole_recent: WHOLE_RECENT_MESSAGES, older_chars: OLDER_MESSAGE_CHARS, budget: HISTORY_CHAR_BUDGET };
}

/// The model's view of the chat's latest messages (oldest first): the newest few whole, older
/// long ones clipped, all within a character budget. A summary stands in for the messages it
/// replaced: it is never clipped, is introduced as a summary, and reads as context from the
/// person's side so turns still alternate.
fn history_messages(rows: Vec<HistoryRow>, project_chat: bool) -> Vec<LlmMessage> {
    let lengths = if project_chat { Lengths::PROJECT } else { Lengths::CHAT };
    let budget = lengths.budget;
    merge_turns(within_budget(clipped(rows, lengths), budget).into_iter().map(|(from_person, text)| LlmMessage {
        role: if from_person { LlmRole::User } else { LlmRole::Assistant },
        content: vec![ContentBlock::Text { text }],
    }))
}

fn clipped(rows: Vec<HistoryRow>, lengths: Lengths) -> Vec<(bool, String)> {
    let whole_from = rows.len().saturating_sub(lengths.whole_recent);
    rows.into_iter()
        .enumerate()
        .map(|(i, row)| {
            if row.is_summary {
                return (true, nomi_agent_core::chat_summary::history_text(&row.content, true));
            }
            if let Some(went_back) = row.went_back {
                return (true, went_back.for_the_crew());
            }
            let content = with_left_out_notes(row.content, row.left_out.as_ref());
            (row.from_person, if i < whole_from { nomi_agent_core::context::clip_older_message(content, lengths.older_chars) } else { content })
        })
        .collect()
}

/// A person's message followed by a line for each file they sent it without, so the crew can say
/// they didn't get it.
fn with_left_out_notes(mut content: String, left_out: Option<&serde_json::Value>) -> String {
    let Some(files) = left_out.and_then(|v| v.as_array()) else { return content };
    for file in files {
        let name = file.get("name").and_then(|v| v.as_str()).unwrap_or("a file");
        let model = file.get("model_label").and_then(|v| v.as_str()).unwrap_or("The model you picked");
        content.push('\n');
        content.push_str(&nomi_agent_core::prompts::LEFT_OUT_NOTE.replace("{name}", name).replace("{model}", model));
    }
    content
}

/// The newest messages that fit in `budget` characters, oldest dropped first. The newest one
/// always stays, however long: it's what the turn answers.
fn within_budget(messages: Vec<(bool, String)>, budget: usize) -> Vec<(bool, String)> {
    let keep_from = first_within(&messages, budget);
    messages.into_iter().skip(keep_from).collect()
}

fn first_within(messages: &[(bool, String)], budget: usize) -> usize {
    let mut used = 0;
    let mut keep_from = messages.len();
    for (i, (_, text)) in messages.iter().enumerate().rev() {
        let size = text.chars().count();
        if keep_from < messages.len() && used + size > budget {
            break;
        }
        used += size;
        keep_from = i;
    }
    keep_from
}

/// Runs of messages from the same side become one turn. Turns must alternate for some providers
/// (Gemini refuses the request otherwise), and a request whose reply failed is followed directly
/// by the person's next message once the failure notice is left out.
pub fn merge_turns(messages: impl IntoIterator<Item = LlmMessage>) -> Vec<LlmMessage> {
    let mut merged: Vec<LlmMessage> = Vec::new();
    for message in messages {
        match merged.last_mut() {
            Some(last) if last.role == message.role => last.content.extend(message.content),
            _ => merged.push(message),
        }
    }
    merged
}

/// The language of the person whose chat this is (English if it has no owner).
async fn session_owner_locale(conn: &mut PoolConnection<Postgres>, session_id: Uuid) -> nomi_agent_core::Locale {
    let owner: Option<Uuid> = sqlx::query_scalar("SELECT user_id FROM sessions WHERE id = $1")
        .bind(session_id)
        .fetch_optional(&mut **conn)
        .await
        .ok()
        .flatten();
    match owner {
        Some(user_id) => nomi_agent_core::user_locale(conn, user_id).await,
        None => nomi_agent_core::Locale::En,
    }
}

async fn answered_already(pool: &PgPool, turn_job_id: Uuid) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT m.id, m.content FROM turn_jobs j JOIN messages m ON m.id = j.reply_message_id WHERE j.id = $1")
        .bind(turn_job_id)
        .fetch_optional(pool)
        .await
}

async fn link_versions(conn: &mut PgConnection, message_id: Uuid) -> Result<(), sqlx::Error> {
    let Some(reply) = nomi_agent_core::reply::current_reply() else { return Ok(()) };
    sqlx::query("UPDATE project_versions SET message_id = $2 WHERE reply_id = $1 AND project_id = (SELECT chat_project(session_id) FROM messages WHERE id = $2)")
        .bind(reply)
        .bind(message_id)
        .execute(conn)
        .await?;
    Ok(())
}

async fn mark_answered(conn: &mut PgConnection, turn: Option<Uuid>, message_id: Uuid) -> Result<(), TurnError> {
    link_versions(conn, message_id).await?;
    let Some(turn_job_id) = turn else { return Ok(()) };
    let marked = sqlx::query("UPDATE turn_jobs SET reply_message_id = $2 WHERE id = $1 AND reply_message_id IS NULL")
        .bind(turn_job_id)
        .bind(message_id)
        .execute(&mut *conn)
        .await?;
    if marked.rows_affected() == 1 {
        return Ok(());
    }
    let answered_elsewhere: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM turn_jobs WHERE id = $1)").bind(turn_job_id).fetch_one(conn).await?;
    if answered_elsewhere {
        return Err(TurnError::HandedOver);
    }
    Ok(())
}

pub async fn give_up_turn(pool: &PgPool, mqtt: &MqttPublisher, turn_job_id: Uuid, session_id: Uuid) {
    let mut db = Db::new(pool);
    record_failed_turn(&mut db, Some(mqtt), session_id, &TurnError::Interrupted).await;
    let retry = nomi_agent_core::content_block::RetryTarget::Turn { turn_job_id };
    let explanation = post_failure_notice(&mut db, mqtt, session_id, &TurnError::Interrupted, retry).await;
    let _ = mqtt.publish(session_id, &StreamEnvelope::TurnFailed { turn_job_id, error: explanation }).await;
}

pub async fn give_up_approval(pool: &PgPool, mqtt: &MqttPublisher, session_id: Uuid, message_id: Uuid) {
    let mut db = Db::new(pool);
    let err = TurnError::Interrupted;
    close_approved_run(&mut db, mqtt, session_id, message_id, &err).await;
    if let Ok(conn) = db.conn().await {
        if let Err(e) = routine_runs::settle_after_approval(conn, session_id, message_id, Err(())).await {
            tracing::warn!(error = %e, %session_id, "couldn't record how a routine's approved run ended");
        }
    }
    record_failed_turn(&mut db, Some(mqtt), session_id, &err).await;
    let explanation = post_failure_notice(&mut db, mqtt, session_id, &err, nomi_agent_core::content_block::RetryTarget::LastMessage).await;
    let _ = mqtt.publish(session_id, &StreamEnvelope::TurnFailed { turn_job_id: Uuid::nil(), error: explanation }).await;
    db.rest();
    let owner: Result<Option<Uuid>, sqlx::Error> = sqlx::query_scalar("SELECT user_id FROM sessions WHERE id = $1").bind(session_id).fetch_one(pool).await;
    if let Ok(Some(user_id)) = owner {
        activity::announce(pool, mqtt, session_id, user_id, activity::Ended::Failed).await;
    }
}

async fn close_approved_run(db: &mut Db, mqtt: &MqttPublisher, session_id: Uuid, message_id: Uuid, err: &TurnError) {
    let closed = async {
        let conn = db.conn().await?;
        let delegations: Vec<Option<String>> = sqlx::query_scalar(
            "UPDATE agent_sessions SET status = 'completed', ended_at = now() \
             WHERE session_id = $1 AND status = 'awaiting_approval' AND state->>'resumed_approval_message_id' = $2 \
               AND NOT COALESCE((state->>'paused_for_approval')::boolean, false) RETURNING state->>'delegation_id'",
        )
        .bind(session_id)
        .bind(message_id.to_string())
        .fetch_all(&mut **conn)
        .await?;
        for delegation_id in delegations.into_iter().flatten().filter_map(|id| id.parse::<Uuid>().ok()) {
            sqlx::query("UPDATE agent_delegations SET status = 'failed', completed_at = now(), error = $2 WHERE id = $1 AND status = 'processing'")
                .bind(delegation_id)
                .bind(nomi_llm::redact::redacted(err.to_string()))
                .execute(&mut **conn)
                .await?;
            let _ = mqtt.publish(session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id }).await;
        }
        Ok::<(), sqlx::Error>(())
    };
    if let Err(e) = closed.await {
        tracing::warn!(error = %e, %session_id, "couldn't close the work an approved action belonged to");
    }
}

async fn record_failed_turn(db: &mut Db, mqtt: Option<&MqttPublisher>, session_id: Uuid, err: &TurnError) {
    db.rest();
    let conn = match db.conn().await {
        Ok(conn) => conn,
        Err(e) => return tracing::error!(%session_id, error = %e, "couldn't record a failed turn"),
    };
    let _ = sqlx::query("INSERT INTO agent_events (session_id, event_type, payload) VALUES ($1, 'TurnFailed', $2)")
        .bind(session_id)
        .bind(serde_json::json!({"error": nomi_llm::redact::redacted(err.to_string())}))
        .execute(&mut **conn)
        .await;
    settle_agent_phases(conn, mqtt, session_id).await;
}

/// Tells the user in the chat why their message got no reply (out of credits, a rejected API
/// key, ...) and returns that explanation. Best-effort, like the rest of the failure path.
/// After a turn fails: every agent in the chat that was thinking, writing or calling a tool is
/// set back to waiting (and the chat is told), since the failure ended whatever it was doing.
async fn settle_agent_phases(conn: &mut PoolConnection<Postgres>, mqtt: Option<&MqttPublisher>, session_id: Uuid) {
    let settled: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(&format!(
        "UPDATE agent_sessions a SET current_phase = 'waiting', current_phase_detail = NULL \
         WHERE a.session_id = $1 AND a.current_phase <> 'waiting' RETURNING a.id, {}",
        nomi_agent_core::crew::SESSION_AGENT_COLUMNS
    ))
    .bind(session_id)
    .fetch_all(&mut **conn)
    .await
    .unwrap_or_default();
    let Some(mqtt) = mqtt else { return };
    for (agent_session_id, agent_type, dynamic_name) in settled {
        let envelope = StreamEnvelope::AgentPhaseChanged {
            agent_session_id,
            phase: "waiting".to_string(),
            detail: None,
            agent_display_name: Some(nomi_agent_core::crew::session_agent_name(&agent_type, dynamic_name)),
            subject: None,
            model: None,
        };
        let _ = mqtt.publish(session_id, &envelope).await;
    }
}

async fn post_failure_notice(
    db: &mut Db,
    mqtt: &MqttPublisher,
    session_id: Uuid,
    err: &TurnError,
    retry: nomi_agent_core::content_block::RetryTarget,
) -> String {
    let conn = match db.conn().await {
        Ok(conn) => conn,
        Err(_) => return err.user_message_in(nomi_agent_core::Locale::En),
    };
    let locale = session_owner_locale(conn, session_id).await;
    let explanation = err.user_message_in(locale);
    let blocks = err.notice_blocks(Some(retry));
    let trailing: Option<(Uuid, bool)> = sqlx::query_as(
        "SELECT id, (is_notice AND sender_channel_identity_id IS NULL AND agent_display_name IS NULL \
         AND content_blocks->0->>'kind' = 'run_failed') \
         FROM messages WHERE session_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(session_id)
    .fetch_optional(&mut **conn)
    .await
    .ok()
    .flatten();
    if let Some((existing_id, true)) = trailing {
        let updated = sqlx::query("UPDATE messages SET content = $2, content_blocks = $3, created_at = now() WHERE id = $1")
            .bind(existing_id)
            .bind(&explanation)
            .bind(&blocks)
            .execute(&mut **conn)
            .await;
        if updated.is_ok() {
            let _ = mqtt.publish(session_id, &StreamEnvelope::MessageUpdated { message_id: existing_id }).await;
            return explanation;
        }
    }
    let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, agent_display_name, is_notice) VALUES ($1, NULL, $2, $3, NULL, true) RETURNING id",
    )
    .bind(session_id)
    .bind(&explanation)
    .bind(&blocks)
    .fetch_one(&mut **conn)
    .await;
    if let Ok(message_id) = inserted {
        let _ = mqtt.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
    }
    explanation
}

/// Gives the conversation to `agent_type`, so the person's next message reaches it: used when a
/// specialist working in the background asks them something (`ask_user`).
pub async fn hand_conversation_to(
    conn: &mut PoolConnection<Postgres>,
    mqtt: Option<(&MqttPublisher, Uuid)>,
    session_id: Uuid,
    user_id: Uuid,
    agent: &dyn nomi_agent_core::SubAgent,
) -> Result<(), TurnError> {
    let sender: Option<Uuid> = sqlx::query_scalar("SELECT id FROM channel_identities WHERE user_id = $1 ORDER BY created_at LIMIT 1")
        .bind(user_id)
        .fetch_optional(&mut **conn)
        .await?;
    let Some(sender) = sender else { return Ok(()) };
    if let Some(active) = routing::find_active_agent_session(conn, session_id, sender).await? {
        if routing::load_active_agent_session_details(conn, active).await?.agent_type == agent.agent_type() {
            return Ok(());
        }
    }
    routing::spawn_agent_session(conn, mqtt, session_id, sender, agent.agent_type().as_ref(), agent.display_name().as_ref()).await?;
    Ok(())
}

#[cfg(test)]
mod background_wakeup_tests {
    use super::*;
    use nomi_agent_core::background::BackgroundWakeup;

    #[test]
    fn wakeup_note_appends_to_trailing_user_turn_or_pushes_new_user_turn() {
        let wakeup = BackgroundWakeup {
            task_id: Uuid::nil(),
            agent_type: "coding".to_string(),
            label: "full-test-suite".to_string(),
            command: "cargo test --workspace".to_string(),
            status: "completed".to_string(),
            exit_code: Some(0),
            output: "test result: ok.".to_string(),
        };

        let mut after_assistant = vec![LlmMessage {
            role: LlmRole::Assistant,
            content: vec![ContentBlock::Text { text: "Started full-test-suite in background; meanwhile I updated README.".to_string() }],
        }];
        append_background_wakeup_note(&mut after_assistant, &wakeup);
        assert_eq!(after_assistant.len(), 2);
        assert_eq!(after_assistant[1].role, LlmRole::User);

        let mut after_user = vec![LlmMessage {
            role: LlmRole::User,
            content: vec![ContentBlock::Text { text: "What else is left?".to_string() }],
        }];
        append_background_wakeup_note(&mut after_user, &wakeup);
        assert_eq!(after_user.len(), 1);
        assert_eq!(after_user[0].content.len(), 2);
    }
}

#[cfg(test)]
mod edit_tests {
    use super::*;

    fn call(id: &str, to: &str) -> LlmContentBlock {
        LlmContentBlock::ToolUse { id: id.to_string(), name: "gmail.send".to_string(), input: serde_json::json!({"to": to}), thought_signature: None }
    }

    #[test]
    fn edited_input_replaces_only_that_call_in_the_batch_and_the_history() {
        let mut batch = vec![call("a", "old@x.co"), call("b", "other@x.co")];
        let mut history = vec![LlmMessage { role: LlmRole::Assistant, content: vec![call("a", "old@x.co"), call("b", "other@x.co")] }];
        apply_edited_input(&mut batch, &mut history, "a", &serde_json::json!({"to": "new@x.co"}));
        let to = |block: &LlmContentBlock| match block {
            LlmContentBlock::ToolUse { input, .. } => input["to"].as_str().unwrap().to_string(),
            _ => panic!(),
        };
        assert_eq!((to(&batch[0]), to(&batch[1])), ("new@x.co".to_string(), "other@x.co".to_string()));
        assert_eq!((to(&history[0].content[0]), to(&history[0].content[1])), ("new@x.co".to_string(), "other@x.co".to_string()));
    }
}

#[cfg(test)]
mod fast_track_routing_tests {
    use super::*;
    use chrono::Utc;
    use nomi_agent_core::build_flow::Facts;
    use nomi_agent_core::crew::DESIGN_AGENT_TYPE;

    #[test]
    fn fast_track_routes_specific_design_prompts_to_sora_only_when_enabled_and_fresh() {
        let specific = "Bikin landing page kopi specialty gaya warm editorial untuk brand Kopi Teduh";
        let vague = "bikinin aplikasi kasir dong";
        let habit = "Create a web app to track my habits";

        let fresh = Facts { has_project: true, ..Facts::default() };
        assert!(can_fast_track_facts(&fresh));

        assert_eq!(
            resolve_build_target(specific, true, false, true, true, Some(&fresh)),
            Some(DESIGN_AGENT_TYPE)
        );
        assert_eq!(
            resolve_build_target(specific, true, false, false, true, Some(&fresh)),
            Some(projects::PLANNING_AGENT_TYPE)
        );
        assert_eq!(
            resolve_build_target(specific, true, false, true, false, Some(&fresh)),
            Some(DESIGN_AGENT_TYPE)
        );
        assert_eq!(
            resolve_build_target(vague, true, false, true, true, Some(&fresh)),
            Some(projects::PLANNING_AGENT_TYPE)
        );
        assert_eq!(
            resolve_build_target(habit, true, false, true, true, Some(&fresh)),
            Some(projects::PLANNING_AGENT_TYPE)
        );
        assert_eq!(
            resolve_build_target(specific, true, true, true, true, Some(&fresh)),
            Some(projects::PLANNING_AGENT_TYPE)
        );
        assert_eq!(resolve_build_target("hello there", false, false, true, true, Some(&fresh)), None);
        assert_eq!(resolve_build_target("publish it", false, true, true, true, Some(&fresh)), Some(projects::PLANNING_AGENT_TYPE));

        let with_plan = Facts { plan_at: Some(Utc::now()), ..fresh.clone() };
        let with_brief = Facts { brief_at: Some(Utc::now()), ..fresh.clone() };
        let with_directions = Facts { directions_at: Some(Utc::now()), ..fresh.clone() };
        let with_preview = Facts { preview_version: Some(1), ..fresh.clone() };
        let building = Facts { building: true, ..fresh.clone() };
        let built = Facts { built: true, ..fresh };
        for blocked in [with_plan, with_brief, with_directions, with_preview, building, built] {
            assert!(!can_fast_track_facts(&blocked));
            assert_eq!(
                resolve_build_target(specific, true, false, true, true, Some(&blocked)),
                Some(projects::PLANNING_AGENT_TYPE)
            );
        }
        assert_eq!(
            resolve_build_target(specific, true, false, true, true, None),
            Some(projects::PLANNING_AGENT_TYPE)
        );
    }

    #[test]
    fn active_session_preemption_matches_chosen_build_target() {
        assert!(should_preempt_active("money", DESIGN_AGENT_TYPE));
        assert!(should_preempt_active("planning", DESIGN_AGENT_TYPE));
        assert!(!should_preempt_active(DESIGN_AGENT_TYPE, DESIGN_AGENT_TYPE));
        assert!(!should_preempt_active("coding", DESIGN_AGENT_TYPE));

        assert!(should_preempt_active("money", projects::PLANNING_AGENT_TYPE));
        assert!(should_preempt_active(DESIGN_AGENT_TYPE, projects::PLANNING_AGENT_TYPE));
        assert!(!should_preempt_active(projects::PLANNING_AGENT_TYPE, projects::PLANNING_AGENT_TYPE));
        assert!(!should_preempt_active("coding", projects::PLANNING_AGENT_TYPE));
    }
}
