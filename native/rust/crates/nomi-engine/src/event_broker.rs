use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, watch, Notify};

use nomi_core::{DomainEventEnvelope, LiveNotification};

const DEFAULT_SUBSCRIBER_CAPACITY: usize = 128;
const MIN_SUBSCRIBER_CAPACITY: usize = 16;
const MAX_SUBSCRIBER_CAPACITY: usize = 4_096;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventStreamItem {
    Event {
        envelope: Box<DomainEventEnvelope>,
    },
    GapDetected {
        expected_after_seq: u64,
        earliest_available_seq: u64,
        latest_seq: u64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventBatch {
    pub items: Vec<EventStreamItem>,
    pub closed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiveBatch {
    pub items: Vec<LiveNotification>,
    pub closed: bool,
}

struct GapState {
    pending_after_seq: Option<u64>,
    earliest_available_seq: u64,
    latest_seq: u64,
}

struct EventSubscriber {
    sender: mpsc::Sender<DomainEventEnvelope>,
    gap: Mutex<GapState>,
    wake: Notify,
    cancel_tx: watch::Sender<bool>,
    cancelled: AtomicBool,
}

struct BrokerInner {
    ring: VecDeque<DomainEventEnvelope>,
    ring_capacity: usize,
    subscribers: Vec<Arc<EventSubscriber>>,
    latest_seq: u64,
    earliest_seq: u64,
    closed: bool,
}

/// Durable-backed fan-out broker for committed [`DomainEventEnvelope`]s.
///
/// Publishing is strictly non-blocking: slow subscribers receive [`EventStreamItem::GapDetected`]
/// so they can recover from a fresh snapshot without stalling command execution or other listeners.
pub struct EventBroker {
    inner: Mutex<BrokerInner>,
}

impl EventBroker {
    pub fn new(ring_capacity: usize) -> Self {
        Self {
            inner: Mutex::new(BrokerInner {
                ring: VecDeque::with_capacity(ring_capacity.min(1024)),
                ring_capacity: ring_capacity.max(64),
                subscribers: Vec::new(),
                latest_seq: 0,
                earliest_seq: 1,
                closed: false,
            }),
        }
    }

    pub fn set_initial_seq(&self, latest_seq: u64, earliest_seq: Option<u64>) {
        let mut inner = self.inner.lock().expect("event broker poisoned");
        if latest_seq > inner.latest_seq {
            inner.latest_seq = latest_seq;
        }
        inner.earliest_seq = earliest_seq.unwrap_or(latest_seq.saturating_add(1));
    }

    pub fn latest_seq(&self) -> u64 {
        self.inner.lock().expect("event broker poisoned").latest_seq
    }

    pub fn publish(&self, event: DomainEventEnvelope) {
        let mut inner = self.inner.lock().expect("event broker poisoned");
        if inner.closed {
            return;
        }
        if event.seq > inner.latest_seq {
            inner.latest_seq = event.seq;
        }
        if inner.ring.is_empty() {
            inner.earliest_seq = event.seq;
        }
        inner.ring.push_back(event.clone());
        while inner.ring.len() > inner.ring_capacity {
            if let Some(evicted) = inner.ring.pop_front() {
                inner.earliest_seq = evicted.seq.saturating_add(1);
            }
        }
        let earliest = inner.earliest_seq;
        let latest = inner.latest_seq;
        inner
            .subscribers
            .retain(|sub| match sub.sender.try_send(event.clone()) {
                Ok(()) => {
                    sub.wake.notify_one();
                    true
                }
                Err(mpsc::error::TrySendError::Full(_)) => {
                    let mut gap = sub.gap.lock().expect("gap state poisoned");
                    if gap.pending_after_seq.is_none() {
                        gap.pending_after_seq = Some(event.seq.saturating_sub(1));
                    }
                    gap.earliest_available_seq = earliest;
                    gap.latest_seq = latest;
                    drop(gap);
                    sub.wake.notify_one();
                    true
                }
                Err(mpsc::error::TrySendError::Closed(_)) => false,
            });
    }

    pub fn subscribe(
        self: &Arc<Self>,
        after_seq: Option<u64>,
        buffer_capacity: usize,
        replayed: Vec<DomainEventEnvelope>,
        journal_earliest_seq: Option<u64>,
    ) -> Arc<DomainEventSubscription> {
        let capacity = clamp_capacity(buffer_capacity);
        let (sender, receiver) = mpsc::channel(capacity);
        let mut inner = self.inner.lock().expect("event broker poisoned");
        let earliest = journal_earliest_seq
            .map(|e| e.min(inner.earliest_seq))
            .unwrap_or(inner.earliest_seq);
        let latest = inner.latest_seq;
        let mut pending_gap = None;

        if let Some(cursor) = after_seq {
            if cursor > latest || (cursor + 1 < earliest && latest >= earliest) {
                pending_gap = Some(cursor);
            } else {
                // Deliver replayed SQLite rows first, then any in-ring rows newer than replay.
                let mut last_queued = cursor;
                for ev in replayed {
                    if ev.seq > last_queued {
                        match sender.try_send(ev.clone()) {
                            Ok(()) => last_queued = ev.seq,
                            Err(mpsc::error::TrySendError::Full(_)) => {
                                pending_gap = Some(last_queued);
                                break;
                            }
                            Err(mpsc::error::TrySendError::Closed(_)) => break,
                        }
                    }
                }
                if pending_gap.is_none() {
                    for ev in &inner.ring {
                        if ev.seq > last_queued {
                            match sender.try_send(ev.clone()) {
                                Ok(()) => last_queued = ev.seq,
                                Err(mpsc::error::TrySendError::Full(_)) => {
                                    pending_gap = Some(last_queued);
                                    break;
                                }
                                Err(mpsc::error::TrySendError::Closed(_)) => break,
                            }
                        }
                    }
                }
            }
        }

        let closed_now = inner.closed;
        let (cancel_tx, cancel_rx) = watch::channel(closed_now);
        let sub = Arc::new(EventSubscriber {
            sender,
            gap: Mutex::new(GapState {
                pending_after_seq: pending_gap,
                earliest_available_seq: earliest,
                latest_seq: latest,
            }),
            wake: Notify::new(),
            cancel_tx,
            cancelled: AtomicBool::new(closed_now),
        });
        if !closed_now {
            inner.subscribers.push(sub.clone());
        }
        Arc::new(DomainEventSubscription {
            receiver: tokio::sync::Mutex::new(receiver),
            subscriber: sub,
            cancel_rx,
        })
    }

    pub fn close(&self) {
        let mut inner = self.inner.lock().expect("event broker poisoned");
        inner.closed = true;
        for sub in inner.subscribers.drain(..) {
            sub.cancelled.store(true, Ordering::SeqCst);
            sub.cancel_tx.send_replace(true);
            sub.wake.notify_waiters();
        }
    }
}

pub struct DomainEventSubscription {
    receiver: tokio::sync::Mutex<mpsc::Receiver<DomainEventEnvelope>>,
    subscriber: Arc<EventSubscriber>,
    cancel_rx: watch::Receiver<bool>,
}

impl DomainEventSubscription {
    pub async fn next_batch(&self, max_items: usize, wait_timeout_ms: u64) -> EventBatch {
        let limit = max_items.clamp(1, 256);
        let mut items = Vec::new();
        if self.subscriber.cancelled.load(Ordering::SeqCst) {
            return EventBatch {
                items,
                closed: true,
            };
        }
        if let Some(gap) = self.take_gap() {
            items.push(gap);
            return EventBatch {
                items,
                closed: false,
            };
        }
        let mut receiver = self.receiver.lock().await;
        let mut closed = false;
        while items.len() < limit {
            match receiver.try_recv() {
                Ok(ev) => items.push(EventStreamItem::Event {
                    envelope: Box::new(ev),
                }),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    closed = true;
                    break;
                }
            }
        }
        if !items.is_empty() || closed {
            return EventBatch { items, closed };
        }
        let mut cancel_rx = self.cancel_rx.clone();
        if *cancel_rx.borrow() {
            return EventBatch {
                items,
                closed: true,
            };
        }
        let wait = tokio::time::sleep(std::time::Duration::from_millis(wait_timeout_ms.max(10)));
        tokio::select! {
            biased;
            changed = cancel_rx.changed() => {
                if changed.is_err() || *cancel_rx.borrow() {
                    return EventBatch { items, closed: true };
                }
            }
            _ = self.subscriber.wake.notified() => {
                if let Some(gap) = self.take_gap() {
                    items.push(gap);
                    return EventBatch { items, closed: false };
                }
            }
            maybe_ev = receiver.recv() => {
                match maybe_ev {
                    Some(ev) => items.push(EventStreamItem::Event { envelope: Box::new(ev) }),
                    None => closed = true,
                }
            }
            _ = wait => {}
        }
        if items.is_empty() && !closed {
            if let Some(gap) = self.take_gap() {
                items.push(gap);
                return EventBatch {
                    items,
                    closed: false,
                };
            }
        }
        while items.len() < limit {
            match receiver.try_recv() {
                Ok(ev) => items.push(EventStreamItem::Event {
                    envelope: Box::new(ev),
                }),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    closed = true;
                    break;
                }
            }
        }
        EventBatch { items, closed }
    }

    pub fn cancel(&self) {
        self.subscriber.cancelled.store(true, Ordering::SeqCst);
        self.subscriber.cancel_tx.send_replace(true);
        self.subscriber.wake.notify_waiters();
    }

    fn take_gap(&self) -> Option<EventStreamItem> {
        let mut gap = self.subscriber.gap.lock().expect("gap state poisoned");
        let expected_after_seq = gap.pending_after_seq.take()?;
        Some(EventStreamItem::GapDetected {
            expected_after_seq,
            earliest_available_seq: gap.earliest_available_seq,
            latest_seq: gap.latest_seq,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveFilter {
    pub session_id: Option<String>,
    pub include_logs: bool,
    pub include_transport: bool,
}

impl LiveFilter {
    fn matches(&self, notification: &LiveNotification) -> bool {
        match notification {
            LiveNotification::Log { .. } => self.include_logs,
            LiveNotification::TransportPayload { .. } => self.include_transport,
            LiveNotification::ChatDelta { session_id, .. }
            | LiveNotification::ChatThinkingDelta { session_id, .. }
            | LiveNotification::ChatPhase { session_id, .. }
            | LiveNotification::ChatDraftReset { session_id } => self
                .session_id
                .as_deref()
                .is_none_or(|wanted| wanted.eq_ignore_ascii_case(session_id)),
            LiveNotification::ConnectionChanged { .. }
            | LiveNotification::CompanionCueChanged { .. } => true,
        }
    }
}

struct LiveSubscriber {
    filter: LiveFilter,
    sender: mpsc::Sender<LiveNotification>,
}

/// Separate ephemeral notification broker for streaming deltas, phases, connection state,
/// companion cues, and diagnostic logs. Never shares capacity with [`EventBroker`].
pub struct LiveBroker {
    subscribers: Mutex<Vec<LiveSubscriber>>,
    closed: AtomicBool,
}

impl LiveBroker {
    pub fn new() -> Self {
        Self {
            subscribers: Mutex::new(Vec::new()),
            closed: AtomicBool::new(false),
        }
    }

    pub fn publish(&self, notification: LiveNotification) {
        if self.closed.load(Ordering::SeqCst) {
            return;
        }
        let mut subs = self.subscribers.lock().expect("live broker poisoned");
        subs.retain(|sub| {
            if !sub.filter.matches(&notification) {
                return !sub.sender.is_closed();
            }
            match sub.sender.try_send(notification.clone()) {
                Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => true,
                Err(mpsc::error::TrySendError::Closed(_)) => false,
            }
        });
    }

    pub fn subscribe(&self, filter: LiveFilter, buffer_capacity: usize) -> Arc<LiveSubscription> {
        let capacity = clamp_capacity(buffer_capacity);
        let (sender, receiver) = mpsc::channel(capacity);
        let closed_now = self.closed.load(Ordering::SeqCst);
        if !closed_now {
            self.subscribers
                .lock()
                .expect("live broker poisoned")
                .push(LiveSubscriber { filter, sender });
        }
        let (cancel_tx, cancel_rx) = watch::channel(closed_now);
        Arc::new(LiveSubscription {
            receiver: tokio::sync::Mutex::new(receiver),
            cancel_tx,
            cancel_rx,
            cancelled: AtomicBool::new(closed_now),
        })
    }

    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.subscribers
            .lock()
            .expect("live broker poisoned")
            .clear();
    }
}

impl Default for LiveBroker {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LiveSubscription {
    receiver: tokio::sync::Mutex<mpsc::Receiver<LiveNotification>>,
    cancel_tx: watch::Sender<bool>,
    cancel_rx: watch::Receiver<bool>,
    cancelled: AtomicBool,
}

impl LiveSubscription {
    pub async fn next_batch(&self, max_items: usize, wait_timeout_ms: u64) -> LiveBatch {
        let limit = max_items.clamp(1, 256);
        let mut items = Vec::new();
        if self.cancelled.load(Ordering::SeqCst) {
            return LiveBatch {
                items,
                closed: true,
            };
        }
        let mut receiver = self.receiver.lock().await;
        let mut closed = false;
        while items.len() < limit {
            match receiver.try_recv() {
                Ok(n) => items.push(n),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    closed = true;
                    break;
                }
            }
        }
        if !items.is_empty() || closed {
            return LiveBatch { items, closed };
        }
        let mut cancel_rx = self.cancel_rx.clone();
        if *cancel_rx.borrow() {
            return LiveBatch {
                items,
                closed: true,
            };
        }
        let wait = tokio::time::sleep(std::time::Duration::from_millis(wait_timeout_ms.max(10)));
        tokio::select! {
            biased;
            changed = cancel_rx.changed() => {
                if changed.is_err() || *cancel_rx.borrow() {
                    return LiveBatch { items, closed: true };
                }
            }
            maybe_n = receiver.recv() => {
                match maybe_n {
                    Some(n) => items.push(n),
                    None => closed = true,
                }
            }
            _ = wait => {}
        }
        while items.len() < limit {
            match receiver.try_recv() {
                Ok(n) => items.push(n),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    closed = true;
                    break;
                }
            }
        }
        LiveBatch { items, closed }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.cancel_tx.send_replace(true);
    }
}

fn clamp_capacity(raw: usize) -> usize {
    if raw == 0 {
        DEFAULT_SUBSCRIBER_CAPACITY
    } else {
        raw.clamp(MIN_SUBSCRIBER_CAPACITY, MAX_SUBSCRIBER_CAPACITY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_core::{DomainEvent, DomainEventType};

    fn sample_event(seq: u64) -> DomainEventEnvelope {
        DomainEventEnvelope {
            event_id: format!("ev-{seq}"),
            seq,
            timestamp_ms: 1_000 + seq,
            event_type: DomainEventType::PreferencesUpdated,
            account_id: Some("u1".into()),
            org_id: None,
            correlation_command_id: None,
            payload: DomainEvent::PreferencesUpdated,
        }
    }

    #[tokio::test]
    async fn fans_out_independently_to_multiple_subscribers() {
        let broker = Arc::new(EventBroker::new(64));
        let sub_a = broker.subscribe(None, 16, vec![], None);
        let sub_b = broker.subscribe(None, 16, vec![], None);
        broker.publish(sample_event(1));
        broker.publish(sample_event(2));
        let batch_a = sub_a.next_batch(10, 50).await;
        let batch_b = sub_b.next_batch(10, 50).await;
        assert_eq!(batch_a.items.len(), 2);
        assert!(!batch_a.closed);
        assert_eq!(batch_b.items.len(), 2);
        assert!(!batch_b.closed);
    }

    #[tokio::test]
    async fn detects_gap_when_subscriber_overflows() {
        let broker = Arc::new(EventBroker::new(64));
        let slow = broker.subscribe(None, 16, vec![], None);
        for seq in 1..=25 {
            broker.publish(sample_event(seq));
        }
        let first = slow.next_batch(10, 50).await;
        assert!(!first.closed);
        assert!(matches!(
            first.items.first(),
            Some(EventStreamItem::GapDetected { .. })
        ));
    }

    #[tokio::test]
    async fn replays_from_sqlite_cursor_and_detects_pruned_cursor_gap() {
        let broker = Arc::new(EventBroker::new(64));
        broker.set_initial_seq(10, Some(5));
        let gap_sub = broker.subscribe(Some(2), 16, vec![], Some(5));
        let batch = gap_sub.next_batch(10, 50).await;
        assert!(!batch.closed);
        assert!(matches!(
            batch.items.first(),
            Some(EventStreamItem::GapDetected {
                expected_after_seq: 2,
                earliest_available_seq: 5,
                latest_seq: 10
            })
        ));

        let replay_sub = broker.subscribe(
            Some(8),
            16,
            vec![sample_event(9), sample_event(10)],
            Some(5),
        );
        let replayed = replay_sub.next_batch(10, 50).await;
        assert_eq!(replayed.items.len(), 2);
        assert!(!replayed.closed);
    }

    #[tokio::test]
    async fn cancel_and_close_signal_eof_while_timeout_does_not() {
        let broker = Arc::new(EventBroker::new(64));
        let timeout_sub = broker.subscribe(None, 16, vec![], None);
        let timed_out = timeout_sub.next_batch(10, 20).await;
        assert!(timed_out.items.is_empty());
        assert!(!timed_out.closed);

        broker.close();
        let closed_batch = timeout_sub.next_batch(10, 100).await;
        assert!(closed_batch.items.is_empty());
        assert!(closed_batch.closed);

        let sub = broker.subscribe(None, 16, vec![], None);
        let sub_batch = sub.next_batch(10, 100).await;
        assert!(sub_batch.items.is_empty());
        assert!(sub_batch.closed);

        let live = LiveBroker::new();
        let lsub = live.subscribe(LiveFilter::default(), 16);
        let ltimeout = lsub.next_batch(10, 20).await;
        assert!(ltimeout.items.is_empty());
        assert!(!ltimeout.closed);
        lsub.cancel();
        let lclosed = lsub.next_batch(10, 100).await;
        assert!(lclosed.items.is_empty());
        assert!(lclosed.closed);
    }
}
