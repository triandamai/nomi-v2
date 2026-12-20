//! The outbox worker: delivers queued writes in order per lane, retries with jittered backoff, and
//! replays whatever a previous run left behind.
//!
//! The backend has no idempotency keys, so a message whose attempt may have reached it (a timeout,
//! a dropped connection, a crash mid-request) is never simply posted again: the worker first looks
//! for it in the chat's newest page, and claims a match instead of sending a duplicate.

use std::sync::Arc;
use std::time::Duration;

use super::{Shared, MESSAGE_PAGE_SIZE};
use crate::error::NomiError;
use crate::network::realtime::backoff_delay;
use crate::storage::models::{Message, OutboxOperation, STATUS_FAILED};
use crate::storage::repositories::{messages, outbox as queue};

const ROLE_USER: &str = "user";

/// What a failed attempt means for its entry.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    /// Worth trying again later: offline, a timeout, the backend overloaded or failing.
    Retry,
    /// Not the entry's fault: there is no usable session right now. Wait without counting it.
    Wait,
    /// The account closed or the SDK stopped; leave everything as it is.
    Stop,
    /// The backend refused it; trying again won't help.
    Refused,
}

const HTTP_REQUEST_TIMEOUT: u16 = 408;
const HTTP_TOO_MANY_REQUESTS: u16 = 429;
const HTTP_SERVER_ERRORS: u16 = 500;

fn verdict(error: &NomiError) -> Verdict {
    match error {
        NomiError::Network { .. } | NomiError::InvalidResponse { .. } => Verdict::Retry,
        NomiError::Http { status, .. }
            if *status >= HTTP_SERVER_ERRORS
                || *status == HTTP_REQUEST_TIMEOUT
                || *status == HTTP_TOO_MANY_REQUESTS =>
        {
            Verdict::Retry
        }
        NomiError::Unauthorized | NomiError::NotSignedIn => Verdict::Wait,
        NomiError::AccountClosed | NomiError::ShutDown => Verdict::Stop,
        _ => Verdict::Refused,
    }
}

/// Whether the backend may have acted on a request that ended in `error`: it answered nothing
/// usable, so it can't be ruled out.
fn may_have_landed(error: &NomiError) -> bool {
    matches!(
        error,
        NomiError::Network { .. } | NomiError::InvalidResponse { .. }
    )
}

const MAX_PARALLEL_LANES: usize = 4;

pub(super) async fn run(shared: Arc<Shared>) {
    let mut session = shared.api.auth().watch_session();
    let semaphore = Arc::new(tokio::sync::Semaphore::new(MAX_PARALLEL_LANES));
    let busy_lanes: Arc<std::sync::Mutex<std::collections::HashSet<String>>> =
        Arc::new(std::sync::Mutex::new(std::collections::HashSet::new()));
    let lane_done = Arc::new(tokio::sync::Notify::new());
    shared.prune().await;
    loop {
        if !shared.is_owner() {
            tokio::select! {
                changed = session.changed() => if changed.is_err() { return },
                _ = shared.wake.notified() => {}
            }
            continue;
        }
        let permit = match semaphore.clone().try_acquire_owned() {
            Ok(permit) => permit,
            Err(_) => {
                tokio::select! {
                    _ = lane_done.notified() => {}
                    changed = session.changed() => if changed.is_err() { return },
                }
                continue;
            }
        };
        let now = Shared::now();
        let excluded: Vec<String> = busy_lanes
            .lock()
            .expect("busy_lanes poisoned")
            .iter()
            .cloned()
            .collect();
        match shared
            .store
            .read(move |connection| queue::next_due_excluding_lanes(connection, now, &excluded))
            .await
        {
            Ok(Some(item)) => {
                let lane = item.lane.clone();
                busy_lanes
                    .lock()
                    .expect("busy_lanes poisoned")
                    .insert(lane.clone());
                let shared_task = shared.clone();
                let busy_task = busy_lanes.clone();
                let done_task = lane_done.clone();
                tokio::spawn(async move {
                    let _permit = permit;
                    shared_task.attempt(item).await;
                    busy_task.lock().expect("busy_lanes poisoned").remove(&lane);
                    done_task.notify_one();
                    shared_task.wake.notify_one();
                });
            }
            Ok(None) => {
                drop(permit);
                let has_busy = !busy_lanes.lock().expect("busy_lanes poisoned").is_empty();
                let wake_at = match shared.store.read(queue::next_wake).await {
                    Ok(wake_at) => wake_at,
                    Err(NomiError::AccountClosed | NomiError::ShutDown) => return,
                    Err(error) => {
                        tracing::warn!(%error, "sync: can't read the outbox");
                        Some(now + millis(shared.settings.retry_base))
                    }
                };
                let sleep = if has_busy {
                    None
                } else {
                    wake_at.map(|at| Duration::from_millis((at - now).max(0) as u64))
                };
                tokio::select! {
                    _ = shared.wake.notified() => {}
                    _ = lane_done.notified(), if has_busy => {}
                    changed = session.changed() => if changed.is_err() { return },
                    _ = async { tokio::time::sleep(sleep.unwrap_or_default()).await }, if sleep.is_some() => {}
                }
            }
            Err(NomiError::AccountClosed | NomiError::ShutDown) => return,
            Err(error) => {
                drop(permit);
                tracing::warn!(%error, "sync: can't read the outbox");
                tokio::time::sleep(shared.settings.retry_base).await;
            }
        }
    }
}

fn millis(duration: Duration) -> i64 {
    duration.as_millis() as i64
}

impl Shared {
    /// Forgets idempotency records past their retention.
    async fn prune(&self) {
        let before = Self::now() - millis(self.settings.done_retention);
        match self.store.write(move |tx| queue::prune(tx, before)).await {
            Ok(0) => {}
            Ok(pruned) => tracing::debug!(pruned, "sync: pruned finished outbox entries"),
            Err(error) => tracing::warn!(%error, "sync: can't prune the outbox"),
        }
    }

    async fn attempt(&self, item: queue::Item) {
        match item.operation.clone() {
            OutboxOperation::SendMessage {
                session_id,
                text,
                local_message_id,
            } => {
                self.deliver_message(item, &session_id, &text, &local_message_id)
                    .await
            }
            OutboxOperation::MarkNotificationRead { notification_id } => {
                let api = self.api.clone();
                self.deliver(item, async move {
                    api.mark_notification_read(&notification_id).await
                })
                .await
            }
            OutboxOperation::MarkAllNotificationsRead => {
                let api = self.api.clone();
                self.deliver(item, async move { api.mark_all_notifications_read().await })
                    .await
            }
        }
    }

    /// Delivers an idempotent write (marking read): safe to repeat, so no echo check.
    async fn deliver(
        &self,
        item: queue::Item,
        request: impl std::future::Future<Output = Result<(), NomiError>>,
    ) {
        if !self.begin(&item).await {
            return;
        }
        let outcome = request.await;
        let (seq, now) = (item.seq, Self::now());
        let settled = match outcome {
            Ok(()) => {
                self.store
                    .write(move |tx| queue::complete(tx, seq, None, now))
                    .await
            }
            Err(error) if verdict(&error) == Verdict::Refused => {
                // A read marker the backend won't take isn't worth keeping around.
                tracing::warn!(%error, key = %item.key, "sync: the backend refused a read marker; dropped");
                self.store
                    .write(move |tx| queue::complete(tx, seq, None, now))
                    .await
            }
            Err(error) => return self.settle_failure(&item, error, false).await,
        };
        log_settle(settled);
    }

    async fn deliver_message(
        &self,
        item: queue::Item,
        session_id: &str,
        text: &str,
        local_message_id: &str,
    ) {
        if item.in_flight {
            match self.find_echo(&item, session_id, text).await {
                Ok(Some(found)) => {
                    tracing::info!(key = %item.key, message_id = %found.id, "sync: the backend already had a queued message");
                    return self
                        .finish_message(&item, local_message_id, vec![found])
                        .await;
                }
                Ok(None) => {}
                Err(error) => return self.settle_failure(&item, error, true).await,
            }
        }
        if !self.begin(&item).await {
            return;
        }
        let sent = self
            .api
            .send_message(session_id, text)
            .await
            .and_then(|sent| {
                let mut stored = vec![sent.user_message.into_message(session_id)?];
                if let Some(reply) = sent.supervisor_reply {
                    stored.push(reply.into_message(session_id)?);
                }
                Ok(stored)
            });
        match sent {
            Ok(stored) => self.finish_message(&item, local_message_id, stored).await,
            Err(error) => {
                let landed = may_have_landed(&error);
                self.settle_failure(&item, error, landed).await
            }
        }
    }

    /// The server's copy of `item`'s message, if an earlier attempt landed: the person's message
    /// with the same text, created no earlier than the entry (less the clock-skew window), and not
    /// already claimed by an earlier entry of the chat.
    async fn find_echo(
        &self,
        item: &queue::Item,
        session_id: &str,
        text: &str,
    ) -> Result<Option<Message>, NomiError> {
        let page = self
            .api
            .messages(session_id, None, MESSAGE_PAGE_SIZE)
            .await?;
        let lane = item.lane.clone();
        let claimed = self
            .store
            .read(move |connection| queue::results_in_lane(connection, &lane))
            .await?;
        let since = item.created_at - millis(self.settings.echo_window);
        for dto in page.messages {
            if dto.sender != ROLE_USER || dto.content != text {
                continue;
            }
            let message = dto.into_message(session_id)?;
            if message.created_at >= since && !claimed.contains(&message.id) {
                return Ok(Some(message));
            }
        }
        Ok(None)
    }

    /// The backend has the message: its copy replaces the local one, and the entry is done.
    async fn finish_message(
        &self,
        item: &queue::Item,
        local_message_id: &str,
        stored: Vec<Message>,
    ) {
        let (seq, now, local) = (item.seq, Self::now(), local_message_id.to_owned());
        let now_u64 = now.max(0) as u64;
        let outbox_id = item.key.clone();
        let session_id = match &item.operation {
            OutboxOperation::SendMessage { session_id, .. } => session_id.clone(),
            _ => String::new(),
        };
        let settled = self
            .store
            .write_committed(None, None, move |tx| {
                messages::delete(tx, &local)?;
                messages::upsert(tx, &stored)?;
                let result_id = stored.first().map(|message| message.id.clone());
                queue::complete(tx, seq, result_id.as_deref(), now)?;
                tx.queue_event(
                    format!("ev-{now_u64}-{}", fastrand::u64(..)),
                    now_u64,
                    nomi_core::DomainEventType::MessageDeliveryChanged,
                    nomi_core::DomainEvent::MessageDeliveryChanged {
                        session_id,
                        outbox_id,
                        local_id: Some(local),
                        server_message_id: result_id,
                        status: nomi_core::MessageDeliveryStatus::Sent,
                        error: None,
                    },
                );
                Ok(())
            })
            .await;
        match settled {
            Ok(((), committed)) => self.emit_committed(&committed),
            Err(error) => log_settle(Err(error)),
        }
        self.prune().await;
    }

    /// Records that an attempt is going out. False when the entry can't be touched any more.
    async fn begin(&self, item: &queue::Item) -> bool {
        let (seq, now) = (item.seq, Self::now());
        match self
            .store
            .write(move |tx| queue::begin_attempt(tx, seq, now))
            .await
        {
            Ok(()) => true,
            Err(error) => {
                if !matches!(error, NomiError::AccountClosed | NomiError::ShutDown) {
                    tracing::warn!(%error, "sync: can't record an outbox attempt");
                }
                false
            }
        }
    }

    /// Reschedules or fails `item` after `error`. `in_flight`: the backend may have it.
    async fn settle_failure(&self, item: &queue::Item, error: NomiError, in_flight: bool) {
        let (seq, now, reason) = (item.seq, Self::now(), error.to_string());
        let now_u64 = now.max(0) as u64;
        let attempts = item.attempts + 1;
        let settings = &self.settings;
        let give_up = |reason: String, core_error: nomi_core::CoreError, keep_in_flight: bool| {
            let (session_id, local) = match &item.operation {
                OutboxOperation::SendMessage {
                    session_id,
                    local_message_id,
                    ..
                } => (Some(session_id.clone()), Some(local_message_id.clone())),
                _ => (None, None),
            };
            let outbox_id = item.key.clone();
            let store = self.store.clone();
            async move {
                store
                    .write_committed(None, None, move |tx: &mut crate::storage::Tx<'_>| {
                        queue::fail_with_in_flight(tx, seq, keep_in_flight, &reason, now)?;
                        if let Some(local) = &local {
                            messages::set_status(tx, local, STATUS_FAILED)?;
                        }
                        if let Some(session_id) = session_id {
                            tx.queue_event(
                                format!("ev-{now_u64}-{}", fastrand::u64(..)),
                                now_u64,
                                nomi_core::DomainEventType::MessageDeliveryChanged,
                                nomi_core::DomainEvent::MessageDeliveryChanged {
                                    session_id,
                                    outbox_id,
                                    local_id: local,
                                    server_message_id: None,
                                    status: nomi_core::MessageDeliveryStatus::Failed,
                                    error: Some(core_error),
                                },
                            );
                        }
                        Ok(())
                    })
                    .await
            }
        };
        let verdict = match verdict(&error) {
            // Refused although the session is still there: the backend's problem, so it counts.
            Verdict::Wait if self.is_owner() => Verdict::Retry,
            other => other,
        };
        match verdict {
            Verdict::Stop => {}
            Verdict::Refused => {
                tracing::warn!(%error, key = %item.key, "sync: the backend refused an outbox entry");
                let core_error = error.to_core_error();
                match give_up(reason, core_error, false).await {
                    Ok(((), committed)) => self.emit_committed(&committed),
                    Err(e) => log_settle(Err(e)),
                }
            }
            Verdict::Retry if attempts >= settings.max_attempts => {
                tracing::warn!(%error, key = %item.key, attempts, "sync: an outbox entry ran out of retries");
                let core_error = error.to_core_error();
                match give_up(reason, core_error, in_flight).await {
                    Ok(((), committed)) => self.emit_committed(&committed),
                    Err(e) => log_settle(Err(e)),
                }
            }
            Verdict::Retry => {
                let delay = backoff_delay(attempts, settings.retry_base, settings.retry_max);
                let next = now + millis(delay);
                tracing::info!(%error, key = %item.key, attempts, "sync: an outbox entry will be retried");
                let settled = self
                    .store
                    .write(move |tx| {
                        queue::reschedule(tx, seq, attempts, next, in_flight, &reason, now)
                    })
                    .await;
                log_settle(settled);
            }
            Verdict::Wait => {
                // Not counted against the entry: it goes again once there is a session.
                let (previous, next) = (item.attempts, now + millis(settings.retry_base));
                let settled = self
                    .store
                    .write(move |tx| {
                        queue::reschedule(tx, seq, previous, next, in_flight, &reason, now)
                    })
                    .await;
                log_settle(settled);
            }
        }
    }

    fn emit_committed(&self, committed: &[nomi_core::DomainEventEnvelope]) {
        if committed.is_empty() {
            return;
        }
        let envelopes_json = committed
            .iter()
            .filter_map(|env| serde_json::to_string(env).ok())
            .collect::<Vec<_>>();
        if !envelopes_json.is_empty() {
            self.bus
                .emit(crate::event::SdkEvent::DomainEventsCommitted { envelopes_json });
        }
    }
}

fn log_settle(settled: Result<(), NomiError>) {
    match settled {
        Ok(()) | Err(NomiError::AccountClosed | NomiError::ShutDown) => {}
        Err(error) => tracing::warn!(%error, "sync: can't record an outbox result"),
    }
}
