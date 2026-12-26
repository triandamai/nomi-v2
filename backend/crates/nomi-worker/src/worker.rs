use std::time::Duration;

use futures_util::FutureExt;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_server::bootstrap::{build_embedding_provider_from_settings_or_env, Work};
use nomi_realtime::{MqttPublisher, StreamEnvelope};
use nomi_agent_core::{handover, TurnError};
use nomi_turn::queue::{self, Jobs, Lane};

const NOTIFY_CHANNEL: &str = "turn_jobs_channel";
const APPROVAL_NOTIFY_CHANNEL: &str = "approval_resumes_channel";
const POLL_FALLBACK_INTERVAL: Duration = Duration::from_secs(5);

/// Runs the turn-processing worker loop forever: claims pending `turn_jobs` (via LISTEN/NOTIFY
/// with a polling fallback), runs each through `turn::process_turn`, and publishes the terminal
/// MQTT envelope. Started by `spawn::spawn_all`, from the standalone `worker` binary and, when
/// `RUN_WORKER_INLINE` isn't set to `false`, from the server binary (both in `nomi-app`) — see
/// `nomi-orchestrator.rs` for why embedding it there is opt-out rather than a
/// separate always-required process for local/single-instance use.

pub async fn run(pool: PgPool, mqtt: MqttPublisher, s3: Option<nomi_storage::S3Config>, settings_key: [u8; 32], http_client: reqwest::Client, database_url: String, project_storage: nomi_storage::ProjectStore) {
    let mut listener = match sqlx::postgres::PgListener::connect(&database_url).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(error = %e, "worker: failed to connect LISTEN client; worker loop not started");
            return;
        }
    };
    if let Err(e) = listener.listen(NOTIFY_CHANNEL).await {
        tracing::error!(error = %e, "worker: failed to LISTEN on turn_jobs_channel; worker loop not started");
        return;
    }
    tracing::info!("worker: listening for new turn jobs");

    let mut approval_listener = match sqlx::postgres::PgListener::connect(&database_url).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(error = %e, "worker: failed to connect approval-resume LISTEN client; worker loop not started");
            return;
        }
    };
    if let Err(e) = approval_listener.listen(APPROVAL_NOTIFY_CHANNEL).await {
        tracing::error!(error = %e, "worker: failed to LISTEN on approval_resumes_channel; worker loop not started");
        return;
    }

    let catalog = nomi_server::build_tool_catalog(project_storage.clone());
    let turn_registry = nomi_server::build_agent_registry_with_runtime(&pool, project_storage, catalog.clone(), settings_key, http_client.clone());
    let turns = std::sync::Arc::new(Turns {
        pool: pool.clone(),
        mqtt,
        s3,
        settings_key,
        http_client,
        registry: turn_registry,
        catalog,
    });
    let (chats, builds) = (Slots::default(), Slots::default());
    let finished = std::sync::Arc::new(tokio::sync::Notify::new());

    loop {
        // Wake on NOTIFY from either channel, or on the fallback interval if a NOTIFY is ever
        // missed — either way, fall through to draining every currently-pending job on both
        // queues before waiting again.
        tokio::select! {
            _ = tokio::time::timeout(POLL_FALLBACK_INTERVAL, listener.recv()) => {}
            _ = tokio::time::timeout(POLL_FALLBACK_INTERVAL, approval_listener.recv()) => {}
            _ = finished.notified() => {}
        }

        match queue::reclaim_lost(&pool, Jobs::Turns).await {
            Ok(lost) => {
                if lost.again > 0 {
                    tracing::warn!(count = lost.again, "worker: carrying on turns whose server stopped");
                }
                for job in lost.gave_up {
                    tracing::error!(job_id = %job.id, "worker: gave up a turn its servers never finished");
                    nomi_turn::give_up_turn(&pool, &turns.mqtt, job.id, job.session_id).await;
                }
            }
            Err(e) => tracing::error!(error = %e, "worker: failed to take back lost turn jobs"),
        }
        match nomi_turn::approval::reclaim_lost(&pool).await {
            Ok(lost) => {
                if lost.again > 0 {
                    tracing::warn!(count = lost.again, "worker: carrying on approved actions whose server stopped");
                }
                for approval in lost.gave_up {
                    tracing::error!(message_id = %approval.message_id, "worker: gave up an approved action its server never finished");
                    nomi_turn::give_up_approval(&pool, &turns.mqtt, approval.session_id, approval.message_id).await;
                }
            }
            Err(e) => tracing::error!(error = %e, "worker: failed to take back lost approved actions"),
        }

        // Turns from different chats run side by side, so one slow model call never holds up
        // everyone else's; claim_next never hands out a chat's next message while one of its
        // turns is still running, so each chat stays in order.
        for (lane, slots) in [(Lane::Chat, &chats), (Lane::Build, &builds)] {
            start_waiting(&turns, lane, slots, &finished).await;
        }
    }
}

async fn start_waiting(turns: &std::sync::Arc<Turns>, lane: Lane, slots: &Slots, finished: &std::sync::Arc<tokio::sync::Notify>) {
    loop {
        let Some(slot) = slots.try_take(nomi_turn::concurrency(lane).await) else {
            break;
        };
        let claimed = match queue::claim_next(&turns.pool, lane).await {
            Ok(Some(job)) => job,
            Ok(None) => break,
            Err(e) => {
                tracing::error!(error = %e, "worker: failed to claim next turn job");
                break;
            }
        };
        let turns = turns.clone();
        let finished = finished.clone();
        let (claimed_id, attempt) = (claimed.id, claimed.attempt);
        let session_id = claimed.session_id;
        tokio::spawn(async move {
            let _slot = slot;
            let lease = queue::keep_lease(&turns.pool, Jobs::Turns, claimed_id, attempt);
            let task = std::panic::AssertUnwindSafe(run_turn_job(&turns, claimed, &lease));
            if let Err(panic_err) = task.catch_unwind().await {
                let msg = if let Some(s) = panic_err.downcast_ref::<&str>() {
                    (*s).to_string()
                } else if let Some(s) = panic_err.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "An unexpected error occurred while processing your message".to_string()
                };
                tracing::error!(job_id = %claimed_id, panic = %msg, "worker: turn job panicked");
                let _ = queue::mark_failed(&turns.pool, claimed_id, attempt, &msg).await;

                let error_msg = format!("Turn error: {}", msg);
                let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
                    "INSERT INTO messages (session_id, sender_channel_identity_id, content, is_notice) VALUES ($1, NULL, $2, true) RETURNING id"
                )
                .bind(session_id)
                .bind(&error_msg)
                .fetch_one(&turns.pool)
                .await;
                if let Ok(message_id) = inserted {
                    let _ = turns.mqtt.publish(session_id, &StreamEnvelope::MessageCreated { message_id }).await;
                }
                let _ = turns.mqtt.publish(session_id, &StreamEnvelope::TurnFailed {
                    turn_job_id: claimed_id,
                    error: error_msg,
                }).await;
            }
            finished.notify_one();
        });
    }

    loop {
        let Some(slot) = slots.try_take(nomi_turn::concurrency(lane).await) else {
            break;
        };
        let claimed = match nomi_turn::approval::claim_next(&turns.pool, lane).await {
            Ok(Some(job)) => job,
            Ok(None) => break,
            Err(e) => {
                tracing::error!(error = %e, "worker: failed to claim next approval resume");
                break;
            }
        };

        let turns = turns.clone();
        let finished = finished.clone();
        tokio::spawn(async move {
            let _slot = slot;
            run_approval_resume(&turns, claimed).await;
            finished.notify_one();
        });
    }
}

async fn run_approval_resume(turns: &Turns, claimed: nomi_turn::approval::ClaimedApprovalResume) {
    let lease = queue::keep_lease(&turns.pool, Jobs::Approvals, claimed.id, claimed.attempt);
    let session_id: Result<Uuid, sqlx::Error> = sqlx::query_scalar("SELECT session_id FROM messages WHERE id = $1")
        .bind(claimed.message_id)
        .fetch_one(&turns.pool)
        .await;
    let session_id = match session_id {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, resume_id = %claimed.id, "worker: failed to resolve session_id for approval resume");
            let _ = nomi_turn::approval::mark_failed(&turns.pool, claimed.id, claimed.attempt, &e.to_string()).await;
            return;
        }
    };
    let user_id: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "SELECT ci.user_id FROM agent_sessions ags JOIN channel_identities ci ON ci.id = ags.sender_channel_identity_id \
         WHERE ags.state->>'pending_approval_message_id' = $1",
    )
    .bind(claimed.message_id.to_string())
    .fetch_one(&turns.pool)
    .await;
    let user_id = match user_id {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, resume_id = %claimed.id, "worker: failed to resolve user_id for approval resume");
            let _ = nomi_turn::approval::mark_failed(&turns.pool, claimed.id, claimed.attempt, &e.to_string()).await;
            return;
        }
    };

    let handle = std::panic::AssertUnwindSafe(Box::pin(async {
        let (provider, embedding_provider) = tokio::join!(
            nomi_server::bootstrap::build_llm_provider_for_turn(
                &turns.pool,
                user_id,
                session_id,
                &turns.settings_key,
                turns.http_client.clone(),
                Work::AlreadyStarted,
            ),
            build_embedding_provider_from_settings_or_env(&turns.pool, &turns.settings_key, turns.http_client.clone(), Some(user_id)),
        );

        nomi_turn::resume_paused_turn_with(
            &turns.pool,
            &turns.mqtt,
            turns.s3.as_ref(),
            provider.as_ref(),
            embedding_provider.as_ref(),
            &turns.registry,
            &turns.catalog,
            claimed.message_id,
            &claimed.decision,
            claimed.remember,
            &claimed.extras,
        )
        .await
    }));

    let Some(ended) = lease.while_held(Box::pin(handle.catch_unwind())).await else { return };
    match ended {
        Ok(Ok(outcome)) => {
            let _ = nomi_turn::approval::mark_completed(&turns.pool, claimed.id, claimed.attempt).await;
            let _ = turns
                .mqtt
                .publish(
                    outcome.session_id,
                    &StreamEnvelope::TurnCompleted { turn_job_id: Uuid::nil(), message_id: outcome.message_id.unwrap_or(Uuid::nil()) },
                )
                .await;
            if let Some(message_id) = outcome.message_id {
                nomi_server::user_events::announce_chat_reply(&turns.pool, &turns.mqtt, user_id, outcome.session_id, message_id, &outcome.reply);
            }
            finish_build_in_chat(&turns.pool, outcome.session_id).await;
            nomi_turn::activity::announce(&turns.pool, &turns.mqtt, outcome.session_id, user_id, nomi_turn::activity::Ended::Completed).await;
            tracing::info!(resume_id = %claimed.id, "worker: approval resume completed");
        }
        Ok(Err(e)) => {
            let _ = nomi_turn::approval::mark_failed(&turns.pool, claimed.id, claimed.attempt, &e.to_string()).await;
            nomi_turn::activity::announce(&turns.pool, &turns.mqtt, session_id, user_id, nomi_turn::activity::Ended::Failed).await;
            let _ = turns
                .mqtt
                .publish(
                    session_id,
                    &StreamEnvelope::TurnFailed { turn_job_id: Uuid::nil(), error: e.to_string() },
                )
                .await;
            tracing::warn!(resume_id = %claimed.id, error = %e, "worker: approval resume failed");
        }
        Err(panic_err) => {
            let msg = if let Some(s) = panic_err.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = panic_err.downcast_ref::<String>() {
                s.clone()
            } else {
                "Internal error in approval resume".to_string()
            };
            tracing::error!(resume_id = %claimed.id, panic = %msg, "worker: approval resume panicked");
            let _ = nomi_turn::approval::mark_failed(&turns.pool, claimed.id, claimed.attempt, &msg).await;
            nomi_turn::activity::announce(&turns.pool, &turns.mqtt, session_id, user_id, nomi_turn::activity::Ended::Failed).await;
            let _ = turns
                .mqtt
                .publish(
                    session_id,
                    &StreamEnvelope::TurnFailed { turn_job_id: Uuid::nil(), error: format!("Approval resume error: {}", msg) },
                )
                .await;
        }
    }
}

/// What every running turn shares.
struct Turns {
    pool: PgPool,
    mqtt: MqttPublisher,
    s3: Option<nomi_storage::S3Config>,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
    registry: nomi_agent_core::AgentRegistry,
    catalog: std::sync::Arc<nomi_agent_core::ToolCatalog>,
}

/// The turns running now, against a limit that can change between claims (a semaphore's can't
/// shrink while its permits are out).
#[derive(Clone, Default)]
struct Slots(std::sync::Arc<std::sync::atomic::AtomicUsize>);

/// One running turn's place; dropping it frees the place.
struct Slot {
    running: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    _working: handover::Working,
}

impl Slots {
    fn try_take(&self, limit: usize) -> Option<Slot> {
        use std::sync::atomic::Ordering;
        self.0.fetch_update(Ordering::AcqRel, Ordering::Acquire, |running| (running < limit).then_some(running + 1)).ok()?;
        Some(Slot { running: self.0.clone(), _working: handover::working() })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.running.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

/// Runs one claimed turn and records how it ended.
async fn run_turn_job(turns: &Turns, claimed: queue::ClaimedJob, lease: &queue::KeptLease) {
    let user_id: Result<Uuid, sqlx::Error> =
        sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1")
            .bind(claimed.sender_channel_identity_id)
            .fetch_one(&turns.pool)
            .await;
    let user_id = match user_id {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, job_id = %claimed.id, "worker: failed to resolve user_id for claimed job");
            let _ = queue::mark_failed(&turns.pool, claimed.id, claimed.attempt, &e.to_string()).await;
            let _ = turns.mqtt.publish(claimed.session_id, &StreamEnvelope::TurnFailed {
                turn_job_id: claimed.id,
                error: format!("Failed to resolve sender identity: {}", e),
            }).await;
            return;
        }
    };

    let _ = turns.mqtt.publish(claimed.session_id, &StreamEnvelope::QueueChanged).await;

    let work = match queue::is_free(&turns.pool, claimed.id).await {
        Ok(true) => Work::Free,
        Ok(false) if claimed.attempt <= 1 => Work::New,
        _ => Work::AlreadyStarted,
    };
    // The chat's own model when someone picked one in the chat, else the person's.
    let (provider, embedding_provider) = tokio::join!(
        nomi_server::bootstrap::build_llm_provider_for_turn(
            &turns.pool,
            user_id,
            claimed.session_id,
            &turns.settings_key,
            turns.http_client.clone(),
            work,
        ),
        build_embedding_provider_from_settings_or_env(&turns.pool, &turns.settings_key, turns.http_client.clone(), Some(user_id)),
    );

    let turn = Box::pin(nomi_turn::process_turn(
        &turns.pool,
        &turns.mqtt,
        turns.s3.as_ref(),
        provider.as_ref(),
        embedding_provider.as_ref(),
        &turns.registry,
        &turns.catalog,
        claimed.id,
        claimed.session_id,
        claimed.sender_channel_identity_id,
        user_id,
        &claimed.text,
    ));
    let Some(result) = lease.while_held(turn).await else { return };

    match result {
        Ok(outcome) => {
            if matches!(queue::mark_completed(&turns.pool, claimed.id, claimed.attempt).await, Ok(false)) {
                return;
            }
            finish_build_in_chat(&turns.pool, claimed.session_id).await;
            let _ = turns.mqtt
                .publish(
                    claimed.session_id,
                    &StreamEnvelope::TurnCompleted { turn_job_id: claimed.id, message_id: outcome.message_id.unwrap_or(Uuid::nil()) },
                )
                .await;
            nomi_server::ask_built::announce(&turns.pool, &turns.mqtt, claimed.id, claimed.session_id).await;
            let own_fix = queue::is_own_fix(&turns.pool, claimed.id).await.unwrap_or(false);
            if let (Some(message_id), false) = (outcome.message_id, own_fix) {
                nomi_server::user_events::announce_chat_reply(&turns.pool, &turns.mqtt, user_id, claimed.session_id, message_id, &outcome.reply);
            }
            nomi_turn::activity::announce(&turns.pool, &turns.mqtt, claimed.session_id, user_id, nomi_turn::activity::Ended::Completed).await;
            tracing::info!(job_id = %claimed.id, reply_len = outcome.reply.len(), "worker: turn job completed");
        }
        Err(TurnError::HandedOver) => {
            if let Err(e) = queue::give_back(&turns.pool, Jobs::Turns, claimed.id, claimed.attempt).await {
                tracing::warn!(job_id = %claimed.id, error = %e, "worker: couldn't hand the turn over; its lease will");
            }
        }
        Err(e) => {
            // process_turn already published TurnFailed and recorded the agent_events row
            // internally (see turn::process_turn) — this only updates the job's own status.
            let _ = queue::mark_failed(&turns.pool, claimed.id, claimed.attempt, &e.to_string()).await;
            nomi_turn::activity::announce(&turns.pool, &turns.mqtt, claimed.session_id, user_id, nomi_turn::activity::Ended::Failed).await;
            tracing::warn!(job_id = %claimed.id, error = %e, "worker: turn job failed");
        }
    }
}

async fn finish_build_in_chat(pool: &PgPool, session_id: Uuid) {
    let settled = nomi_turn::activity::chat_activity(pool, session_id, nomi_turn::activity::Ended::Completed).await;
    if !matches!(settled, Ok(Some(nomi_realtime::UserEnvelope::ChatActivity { waiting: None, .. }))) {
        return;
    }
    let finished = match pool.acquire().await {
        Ok(mut conn) => nomi_agent_coding::report::finish_chat_build(&mut conn, session_id).await,
        Err(e) => Err(e),
    };
    if let Err(e) = finished {
        tracing::warn!(%session_id, error = %e, "worker: couldn't tell whether the build in this chat is done");
    }
}

#[cfg(test)]
mod slot_tests {
    use super::Slots;

    #[test]
    fn slots_follow_a_limit_that_changes_between_claims() {
        let slots = Slots::default();
        let first = slots.try_take(2).unwrap();
        let _second = slots.try_take(2).unwrap();
        assert!(slots.try_take(2).is_none(), "both places taken");
        // Lowered to 1: nothing new starts until the running ones finish.
        drop(first);
        assert!(slots.try_take(1).is_none());
        // Raised to 3: two more fit beside the one still running, and no more.
        let _third = slots.try_take(3).unwrap();
        let _fourth = slots.try_take(3).unwrap();
        assert!(slots.try_take(3).is_none());
    }
}
