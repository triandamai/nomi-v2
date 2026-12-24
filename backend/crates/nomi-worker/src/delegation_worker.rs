use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::FutureExt;
use sqlx::PgPool;
use tokio::sync::Notify;
use uuid::Uuid;

use nomi_agent_core::content_block::RetryTarget;
use nomi_agent_core::{handover, LoopOutcome, TurnError};
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use nomi_realtime::{MqttPublisher, StreamEnvelope};
use nomi_turn::queue::{self, Jobs, Lane};

use nomi_server::bootstrap::build_embedding_provider_from_settings_or_env;

const NOTIFY_CHANNEL: &str = "agent_delegations_channel";
const POLL_FALLBACK_INTERVAL: Duration = Duration::from_secs(5);
/// Room for an agent's reply (thinking gets its own budget on top). A ceiling, not a target:
/// plans, drafts and tables need far more than a chat line.
const DELEGATED_MAX_TOKENS: u32 = 8192;

struct ClaimedDelegation {
    id: Uuid,
    session_id: Uuid,
    user_id: Uuid,
    target_agent_type: String,
    task: String,
}

#[derive(Clone, Default)]
struct DelegationSlots(Arc<AtomicUsize>);

struct DelegationSlot {
    counter: Arc<AtomicUsize>,
    finished: Arc<Notify>,
    _working: handover::Working,
}

impl DelegationSlots {
    fn try_take(&self, limit: usize, finished: Arc<Notify>) -> Option<DelegationSlot> {
        self.0
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |running| (running < limit).then_some(running + 1))
            .ok()?;
        Some(DelegationSlot { counter: self.0.clone(), finished, _working: handover::working() })
    }
}

impl Drop for DelegationSlot {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
        self.finished.notify_one();
    }
}

struct Delegations {
    pool: PgPool,
    mqtt: MqttPublisher,
    s3: Option<nomi_storage::S3Config>,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
    registry: nomi_agent_core::AgentRegistry,
}

async fn claim_next(pool: &PgPool) -> Result<Option<ClaimedDelegation>, sqlx::Error> {
    if handover::requested() {
        return Ok(None);
    }
    let row: Option<(Uuid, Uuid, Uuid, String, String)> = sqlx::query_as(
        "WITH claimed AS ( \
             SELECT id FROM agent_delegations d \
             WHERE d.status = 'pending' \
               AND NOT EXISTS ( \
                   SELECT 1 FROM agent_delegations busy \
                   WHERE busy.session_id = d.session_id \
                     AND busy.target_agent_type = d.target_agent_type \
                     AND busy.status = 'processing' \
               ) \
             ORDER BY d.created_at \
             FOR UPDATE SKIP LOCKED \
             LIMIT 1 \
         ) \
         UPDATE agent_delegations SET status = 'processing', claimed_at = now(), attempts = attempts + 1, lease_until = now() + make_interval(secs => $1) \
         WHERE id IN (SELECT id FROM claimed) \
         RETURNING id, session_id, user_id, target_agent_type, task",
    )
    .bind(queue::LEASE.as_secs_f64())
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id, session_id, user_id, target_agent_type, task)| ClaimedDelegation {
        id,
        session_id,
        user_id,
        target_agent_type,
        task,
    }))
}

/// The error with any key or token stripped (see nomi_llm::redact).
fn sanitize_error_message(err: &str) -> String {
    nomi_llm::redact::redacted(err)
}

async fn fail_and_notify(pool: &PgPool, mqtt: &MqttPublisher, delegation_id: Uuid, session_id: Uuid, error: &str) {
    let clean_error = sanitize_error_message(error);
    let _ = sqlx::query("UPDATE agent_delegations SET status = 'failed', completed_at = now(), error = $2 WHERE id = $1 AND status <> 'cancelled'")
        .bind(delegation_id)
        .bind(&clean_error)
        .execute(pool)
        .await;
    let _ = mqtt.publish(session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id }).await;
}

/// Posts a message into the chat and tells the open chat about it right away.
async fn post(conn: &mut sqlx::PgConnection, mqtt: &MqttPublisher, session_id: Uuid, author: &str, text: &str) {
    post_with_blocks(conn, mqtt, session_id, author, text, None).await;
}

/// `post`, with content blocks (a card) shown in place of the text.
async fn post_with_blocks(conn: &mut sqlx::PgConnection, mqtt: &MqttPublisher, session_id: Uuid, author: &str, text: &str, blocks: Option<serde_json::Value>) {
    let message_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, content, content_blocks, agent_display_name) VALUES ($1, NULL, $2, $3, $4) RETURNING id",
    )
    .bind(session_id)
    .bind(text)
    .bind(blocks)
    .bind(author)
    .fetch_one(conn)
    .await
    .ok();
    if let Some(message_id) = message_id {
        let _ = mqtt.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
    }
}

/// Planning's delegation task is always formatted "Project <uuid>: ..." (see
/// nomi-agent-planning's system prompt): which project a build was about, to report on its checks
/// and mark it ready. A malformed or missing UUID here is silently ignored, not an error: there's
/// simply no report, the project stays "building", and the delegation itself doesn't fail.
fn extract_project_id(task: &str) -> Option<Uuid> {
    task.strip_prefix("Project ")?.split_once(':').map(|(id, _)| id.trim()).and_then(|id| id.parse().ok())
}

/// Runs the delegation-processing worker loop forever: claims pending `agent_delegations` (via
/// LISTEN/NOTIFY with a polling fallback, mirroring worker.rs's turn_jobs loop), spawns each
/// concurrently up to `build_concurrency` so one long Koda build never blocks other
/// delegations, and posts the agent's own answer.
/// Deliberately does NOT take the conversational session's advisory lock (see the design spec) — this must never block a user's live conversation.
pub async fn run(pool: PgPool, mqtt: MqttPublisher, s3: Option<nomi_storage::S3Config>, settings_key: [u8; 32], http_client: reqwest::Client, database_url: String, project_storage: nomi_storage::ProjectStore) {
    let mut listener = match sqlx::postgres::PgListener::connect(&database_url).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(error = %e, "delegation worker: failed to connect LISTEN client; not started");
            return;
        }
    };
    if let Err(e) = listener.listen(NOTIFY_CHANNEL).await {
        tracing::error!(error = %e, "delegation worker: failed to LISTEN on agent_delegations_channel; not started");
        return;
    }
    tracing::info!("delegation worker: listening for new agent delegations");

    let registry = nomi_server::build_agent_registry_with_runtime(&pool, project_storage.clone(), nomi_server::build_tool_catalog(project_storage), settings_key, http_client.clone());
    let ctx = Arc::new(Delegations { pool: pool.clone(), mqtt, s3, settings_key, http_client, registry });
    let slots = DelegationSlots::default();
    let finished = Arc::new(Notify::new());

    loop {
        tokio::select! {
            _ = tokio::time::timeout(POLL_FALLBACK_INTERVAL, listener.recv()) => {}
            _ = finished.notified() => {}
        }

        match queue::reclaim_lost(&pool, Jobs::Delegations).await {
            Ok(lost) => {
                if lost.again > 0 {
                    tracing::warn!(count = lost.again, "delegation worker: carrying on work whose server stopped");
                }
                for job in lost.gave_up {
                    give_up(&ctx, job).await;
                }
            }
            Err(e) => tracing::error!(error = %e, "delegation worker: failed to take back lost work"),
        }

        loop {
            let Some(slot) = slots.try_take(nomi_turn::concurrency(Lane::Build).await, finished.clone()) else {
                break;
            };
            let claimed = match claim_next(&pool).await {
                Ok(Some(job)) => job,
                Ok(None) => break,
                Err(e) => {
                    tracing::error!(error = %e, "delegation worker: failed to claim next delegation");
                    break;
                }
            };
            let ctx = ctx.clone();
            let delegation_id = claimed.id;
            let session_id = claimed.session_id;
            tokio::spawn(async move {
                let _slot = slot;
                let _lease = queue::keep_lease(&ctx.pool, Jobs::Delegations, delegation_id);
                if let Err(panic_err) = AssertUnwindSafe(run_delegation(&ctx, claimed)).catch_unwind().await {
                    let msg = if let Some(s) = panic_err.downcast_ref::<&str>() {
                        (*s).to_string()
                    } else if let Some(s) = panic_err.downcast_ref::<String>() {
                        s.clone()
                    } else {
                        "An unexpected error occurred while running the delegated task".to_string()
                    };
                    tracing::error!(%delegation_id, panic = %msg, "delegation worker: delegation task panicked");
                    fail_and_notify(&ctx.pool, &ctx.mqtt, delegation_id, session_id, &msg).await;
                }
            });
        }
    }
}

async fn give_up(ctx: &Delegations, job: queue::LostJob) {
    tracing::error!(delegation_id = %job.id, "delegation worker: gave up work its servers never finished");
    let owner: Result<(Uuid, String), sqlx::Error> =
        sqlx::query_as("SELECT user_id, target_agent_type FROM agent_delegations WHERE id = $1").bind(job.id).fetch_one(&ctx.pool).await;
    let Ok((user_id, agent_type)) = owner else { return };
    if let Ok(mut conn) = ctx.pool.acquire().await {
        let locale = nomi_agent_core::user_locale(&mut conn, user_id).await;
        let author = ctx.registry.find(&agent_type).map(|agent| agent.display_name().into_owned()).unwrap_or(agent_type);
        let failed = TurnError::Interrupted;
        let retry = failed.notice_blocks(Some(RetryTarget::Delegation { delegation_id: job.id }));
        post_with_blocks(&mut conn, &ctx.mqtt, job.session_id, &author, &failed.user_message_in(locale), Some(retry)).await;
    }
    let _ = ctx.mqtt.publish(job.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: job.id }).await;
    nomi_turn::activity::announce(&ctx.pool, &ctx.mqtt, job.session_id, user_id, nomi_turn::activity::Ended::Failed).await;
}

async fn run_delegation(ctx: &Delegations, claimed: ClaimedDelegation) {
    let pool = &ctx.pool;
    let mqtt = &ctx.mqtt;
    let s3 = &ctx.s3;
    let settings_key = ctx.settings_key;
    let http_client = &ctx.http_client;
    let registry = &ctx.registry;

    tracing::info!(
        delegation_id = %claimed.id,
        session_id = %claimed.session_id,
        target_agent = %claimed.target_agent_type,
        task = %claimed.task,
        "delegation worker: claimed and running delegation"
    );

    let Some(agent) = registry.find(&claimed.target_agent_type) else {
        tracing::warn!(delegation_id = %claimed.id, target = %claimed.target_agent_type, "delegation worker: unknown target agent");
        fail_and_notify(pool, mqtt, claimed.id, claimed.session_id, "unknown target agent").await;
        return;
    };

    // Koda builds with the coding model; everyone else with the person's chat model.
    let purpose = nomi_server::bootstrap::purpose_for_agent(&claimed.target_agent_type);
    let provider = nomi_server::bootstrap::build_llm_provider_in_session(pool, claimed.user_id, claimed.session_id, &settings_key, http_client.clone(), purpose).await;
    let embedding_provider =
        build_embedding_provider_from_settings_or_env(pool, &settings_key, http_client.clone(), Some(claimed.user_id)).await;

    let mut conn = match pool.acquire().await {
        Ok(conn) => conn,
        Err(e) => {
            fail_and_notify(pool, mqtt, claimed.id, claimed.session_id, &e.to_string()).await;
            return;
        }
    };

    let locale = nomi_agent_core::user_locale(&mut conn, claimed.user_id).await;
    // Instant localized notice instead of burning an extra synchronous LLM round-trip before starting work.
    let started_message = locale.tf("turn.working_with", &[("agent", agent.display_name().as_ref())]);

    // Posted by the agent picking the work up: the chat reads as the crew handing it along.
    let carrying_on = matches!(nomi_agent_core::worklog::open_run(&mut conn, claimed.id).await, Ok(Some(_)));
    if !carrying_on {
        post(&mut conn, mqtt, claimed.session_id, agent.display_name().as_ref(), &started_message).await;
    }

    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;

    // The conversation so far, then the task: the specialist sees what the person said and
    // agreed (answers to questions, feedback on the plan), not just a one-line summary.
    let mut messages = nomi_turn::fetch_recent_messages(&mut conn, claimed.session_id).await.unwrap_or_default();
    let task = format!("(Handed to you to do now: {})", claimed.task);
    match messages.last_mut() {
        Some(last) if last.role == LlmRole::User => last.content.push(ContentBlock::Text { text: task }),
        _ => messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: task }] }),
    }
    // A task can carry the user's files (the Files agent passes their tags along).
    nomi_agent_core::attachments::expand_messages(&mut conn, claimed.user_id, &mut messages).await;

    drop(conn);

    // A stalled model or command mustn't hold a delegation slot forever.
    let limit = nomi_turn::delegation_time_limit().await;
    let outcome = match tokio::time::timeout(
        limit,
        nomi_agent_core::run_agent_turn(
            &mut nomi_agent_core::Db::for_turn(pool, claimed.id),
            Some((mqtt, claimed.id)),
            s3.as_ref(),
            provider.as_ref(),
            embedding_provider.as_ref(),
            registry,
            agent.as_ref(),
            claimed.session_id,
            claimed.session_id,
            claimed.user_id,
            messages,
            agent.max_output_tokens().unwrap_or(DELEGATED_MAX_TOKENS),
        ),
    )
    .await
    {
        Ok(outcome) => outcome,
        Err(_) => Err(TurnError::TimedOut(limit)),
    };
    if matches!(outcome, Err(TurnError::HandedOver)) {
        if let Err(e) = queue::give_back(pool, Jobs::Delegations, claimed.id).await {
            tracing::warn!(delegation_id = %claimed.id, error = %e, "delegation worker: couldn't hand the work over; its lease will");
        }
        return;
    }
    let mut conn = match pool.acquire().await {
        Ok(conn) => conn,
        Err(e) => {
            fail_and_notify(pool, mqtt, claimed.id, claimed.session_id, &e.to_string()).await;
            return;
        }
    };

    // The delegated run streamed its progress into the chat under the delegation's id;
    // close it so the chat stops showing it as working.
    let _ = mqtt
        .publish(claimed.session_id, &StreamEnvelope::TurnCompleted { turn_job_id: claimed.id, message_id: Uuid::nil() })
        .await;

    let posted = matches!(outcome, Ok(LoopOutcome::Posted { .. }));
    // How it went, for the person wherever they are in the app (not when they stopped it).
    let ended = if outcome.is_err() { nomi_turn::activity::Ended::Failed } else { nomi_turn::activity::Ended::Completed };
    let stopped = matches!(outcome, Ok(LoopOutcome::Cancelled));
    let mut failure = None;
    match outcome {
                Ok(LoopOutcome::Reply { text, .. }) | Ok(LoopOutcome::Completed { summary: text, .. }) | Ok(LoopOutcome::Posted { text, .. }) => {
                    // A build ends with what its checks showed on the final files, whatever the
                    // summary says (and the project is ready only if none of them failed).
                    let build = match extract_project_id(&claimed.task) {
                        Some(project_id) if claimed.target_agent_type == nomi_agent_coding::CODING_AGENT_TYPE => {
                            nomi_agent_coding::report::finish_build(&mut conn, claimed.id, claimed.session_id, project_id)
                                .await
                                .map_err(|e| tracing::warn!(delegation_id = %claimed.id, error = %e, "delegation worker: couldn't report on the build"))
                                .ok()
                        }
                        _ => None,
                    };
                    let checks = build.as_ref().map(|report| report.summary_line(locale));
                    // Next steps it offered become buttons after the answer, not part of it.
                    let (text, suggestions) = if posted { (text, Vec::new()) } else { nomi_agent_core::suggestions::split_suggestions(&text) };

                    // The agent's own answer, whole: rewording it through a short supervisor
                    // completion cut long plans and lists off mid-sentence. An answer that was a
                    // recording or a view is already in the chat.
                    if !text.trim().is_empty() && !posted {
                        let answer = match &checks {
                            Some(checks) => format!("{}\n\n{checks}", text.trim_end()),
                            None => text.clone(),
                        };
                        post(&mut conn, mqtt, claimed.session_id, agent.display_name().as_ref(), &answer).await;
                    } else if let Some(checks) = &checks {
                        post(&mut conn, mqtt, claimed.session_id, agent.display_name().as_ref(), checks).await;
                    }
                    nomi_agent_core::suggestions::post_suggestions(&mut conn, Some(mqtt), claimed.session_id, agent.display_name().as_ref(), suggestions).await;

                    let _ = sqlx::query(
                        "UPDATE agent_delegations SET status = 'completed', completed_at = now(), result = $2 WHERE id = $1 AND status = 'processing'",
                    )
                    .bind(claimed.id)
                    .bind(&text)
                    .execute(&mut *conn)
                    .await;

                    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;

                    tracing::info!(delegation_id = %claimed.id, "delegation worker: delegation completed");
                }
                // Nobody is waiting in a live turn here: the specialist it handed to is queued
                // as its own background delegation, and this one is done.
                Ok(LoopOutcome::HandOff { target_agent, task }) => {
                    let _ = nomi_agent_core::delegation::create_delegation(
                        &mut conn,
                        Some((mqtt, claimed.id)),
                        claimed.session_id,
                        &claimed.target_agent_type,
                        &target_agent,
                        &task,
                        claimed.user_id,
                    )
                    .await;
                    let _ = sqlx::query(
                        "UPDATE agent_delegations SET status = 'completed', completed_at = now(), result = $2 WHERE id = $1 AND status = 'processing'",
                    )
                    .bind(claimed.id)
                    .bind(format!("Handed to {target_agent}"))
                    .execute(&mut *conn)
                    .await;
                    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;
                }
                // The engine parked the paused turn in its own agent_sessions row; the approval
                // worker resumes it from there (nomi_turn::resume_paused_turn). Tag that row with
                // this delegation so the resume can mark the delegation completed once the
                // delegated agent finishes. Until then it stays 'processing', since it isn't
                // done yet.
                Ok(LoopOutcome::AwaitingApproval { message_id }) => {
                    tracing::info!(delegation_id = %claimed.id, %message_id, "delegation worker: delegated turn is awaiting tool approval");
                    let _ = sqlx::query(
                        "UPDATE agent_sessions SET state = state || jsonb_build_object('delegation_id', $1::text) \
                         WHERE state->>'pending_approval_message_id' = $2",
                    )
                    .bind(claimed.id.to_string())
                    .bind(message_id.to_string())
                    .execute(&mut *conn)
                    .await;
                    let _ = sqlx::query("UPDATE agent_delegations SET lease_until = NULL WHERE id = $1").bind(claimed.id).execute(&mut *conn).await;
                    let notice = format!(
                        "The {} agent is waiting on your approval for a tool call before it can continue.",
                        claimed.target_agent_type
                    );
                    post(&mut conn, mqtt, claimed.session_id, agent.display_name().as_ref(), &notice).await;
                    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;
                }
                // The specialist asked the person something (the card is in the chat). Their answer
                // goes straight to it as a normal turn, so this background run is done.
                Ok(LoopOutcome::AwaitingAnswer { text, .. }) => {
                    let _ = nomi_turn::hand_conversation_to(&mut conn, Some((mqtt, claimed.id)), claimed.session_id, claimed.user_id, agent.as_ref()).await;
                    let _ = sqlx::query(
                        "UPDATE agent_delegations SET status = 'completed', completed_at = now(), result = $2 WHERE id = $1 AND status = 'processing'",
                    )
                    .bind(claimed.id)
                    .bind(&text)
                    .execute(&mut *conn)
                    .await;
                    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;
                }
                // Stopped by the user (nomi-agent-supervisor's stop). The supervisor already marked
                // the delegation cancelled and told the user; this only refreshes the crew panel.
                Ok(LoopOutcome::Cancelled) => {
                    tracing::info!(delegation_id = %claimed.id, "delegation worker: delegated turn was stopped by the user");
                    let _ = sqlx::query(
                        "UPDATE agent_delegations SET status = 'cancelled', completed_at = now() WHERE id = $1 AND status = 'processing'",
                    )
                    .bind(claimed.id)
                    .execute(&mut *conn)
                    .await;
                    let _ = mqtt.publish(claimed.session_id, &StreamEnvelope::AgentDelegationUpdated { delegation_id: claimed.id }).await;
                }
                Err(e) => {
                    tracing::warn!(delegation_id = %claimed.id, error = %e, "delegation worker: delegated turn failed");
                    // What the build got to before it stopped, for whoever picks it up.
                    if claimed.target_agent_type == nomi_agent_coding::CODING_AGENT_TYPE {
                        if let Some(project_id) = extract_project_id(&claimed.task) {
                            let _ = nomi_agent_coding::report::save_report(&mut conn, claimed.id, claimed.session_id, project_id).await;
                        }
                    }
                    let sorry = locale.tf("turn.agent_failed", &[("agent", &claimed.target_agent_type), ("reason", &e.user_message_in(locale))]);
                    // An error bubble that can hand the same task back (or, out of allowance, the
                    // card saying where to go next).
                    post_with_blocks(&mut conn, mqtt, claimed.session_id, agent.display_name().as_ref(), &sorry, Some(e.notice_blocks(Some(RetryTarget::Delegation { delegation_id: claimed.id })))).await;
                    failure = Some(e.to_string());
                }
            }
            drop(conn);
            if let Some(error) = failure {
                fail_and_notify(pool, mqtt, claimed.id, claimed.session_id, &error).await;
            }
            if !stopped {
                nomi_turn::activity::announce(pool, mqtt, claimed.session_id, claimed.user_id, ended).await;
            }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_error_message_redacts_api_keys_and_tokens_in_urls() {
        let raw = "llm call failed: http request failed: error sending request for url (https://generativelanguage.googleapis.com/v1beta/models/gemini-pro-latest:streamGenerateContent?alt=sse&key=AQ.Ab8xxredactedxx)";
        let clean = sanitize_error_message(raw);
        assert!(!clean.contains("AQ.Ab8xxredactedxx"));
        assert!(clean.contains("&key=[REDACTED])"));

        let multi = "https://example.com/api?token=sec123&api_key=sec456&safe=true";
        let clean_multi = sanitize_error_message(multi);
        assert_eq!(clean_multi, "https://example.com/api?token=[REDACTED]&api_key=[REDACTED]&safe=true");
    }

    #[test]
    fn delegation_slots_bound_concurrency_and_release_on_drop() {
        let slots = DelegationSlots::default();
        let notify = Arc::new(Notify::new());
        let a = slots.try_take(2, notify.clone()).unwrap();
        let b = slots.try_take(2, notify.clone()).unwrap();
        assert!(slots.try_take(2, notify.clone()).is_none(), "slot limit reached");
        drop(a);
        let _c = slots.try_take(2, notify.clone()).unwrap();
        assert!(slots.try_take(2, notify).is_none());
        drop(b);
    }
}
