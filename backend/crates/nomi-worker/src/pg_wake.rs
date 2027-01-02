//! Cancel-safe Postgres LISTEN wakeup bridge.
//!
//! In `sqlx` 0.7, `PgListener::recv()` is not cancel-safe: dropping its future inside
//! `tokio::select!` or `tokio::time::timeout` can leave `PgStream`'s read buffer desynchronized
//! (5-byte header consumed without its payload), causing `unknown message type: '\0'` when the
//! connection is later read or tested on release. Driving `recv()` to completion inside a
//! dedicated background task and exposing a cancel-safe `tokio::sync::Notify` prevents callers
//! from ever cancelling an in-flight read.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use sqlx::postgres::PgListener;
use sqlx::PgPool;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

const RETRY_BACKOFF: Duration = Duration::from_secs(1);

trait WakeSource: Send + 'static {
    type Error: std::fmt::Display + Send;
    fn recv(&mut self) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

impl WakeSource for PgListener {
    type Error = sqlx::Error;

    async fn recv(&mut self) -> Result<(), sqlx::Error> {
        PgListener::recv(self).await.map(|_| ())
    }
}

pub struct PgWake {
    notify: Arc<Notify>,
    task: JoinHandle<()>,
}

impl PgWake {
    pub async fn connect(database_url: &str, channels: &[&str], label: &'static str) -> Result<Self, sqlx::Error> {
        let mut listener = PgListener::connect(database_url).await?;
        listener.listen_all(channels.iter().copied()).await?;
        Ok(Self::from_listener(listener, label))
    }

    pub async fn connect_with(pool: &PgPool, channels: &[&str], label: &'static str) -> Result<Self, sqlx::Error> {
        let mut listener = PgListener::connect_with(pool).await?;
        listener.listen_all(channels.iter().copied()).await?;
        Ok(Self::from_listener(listener, label))
    }

    pub fn from_listener(listener: PgListener, label: &'static str) -> Self {
        Self::spawn(listener, label, RETRY_BACKOFF)
    }

    fn spawn<S: WakeSource>(mut source: S, label: &'static str, retry_backoff: Duration) -> Self {
        let notify = Arc::new(Notify::new());
        let wake = notify.clone();
        let task = tokio::spawn(async move {
            loop {
                match source.recv().await {
                    Ok(()) => wake.notify_one(),
                    Err(e) => {
                        tracing::warn!(error = %e, worker = label, "LISTEN receive failed; retrying");
                        tokio::time::sleep(retry_backoff).await;
                    }
                }
            }
        });
        Self { notify, task }
    }

    pub async fn notified(&self) {
        self.notify.notified().await;
    }
}

impl Drop for PgWake {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::mpsc;

    struct DropGuard {
        armed: bool,
        cancelled: Arc<AtomicUsize>,
    }

    impl Drop for DropGuard {
        fn drop(&mut self) {
            if self.armed {
                self.cancelled.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    struct NonCancelSafeSource {
        rx: mpsc::UnboundedReceiver<Result<(), &'static str>>,
        cancelled_mid_read: Arc<AtomicUsize>,
    }

    impl WakeSource for NonCancelSafeSource {
        type Error = &'static str;

        async fn recv(&mut self) -> Result<(), &'static str> {
            let mut guard = DropGuard { armed: true, cancelled: self.cancelled_mid_read.clone() };
            let next = match self.rx.recv().await {
                Some(res) => res,
                None => std::future::pending().await,
            };
            guard.armed = false;
            next
        }
    }

    #[tokio::test]
    async fn cancelling_notified_never_drops_in_flight_recv() {
        let (tx, rx) = mpsc::unbounded_channel();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let wake = PgWake::spawn(NonCancelSafeSource { rx, cancelled_mid_read: cancelled.clone() }, "test", Duration::from_millis(5));

        for _ in 0..5 {
            let _ = tokio::time::timeout(Duration::from_millis(10), wake.notified()).await;
        }

        tokio::select! {
            _ = wake.notified() => {}
            _ = tokio::time::sleep(Duration::from_millis(10)) => {}
        }

        assert_eq!(cancelled.load(Ordering::SeqCst), 0, "underlying recv() must never be cancelled mid-read");

        tx.send(Ok(())).unwrap();
        tokio::time::timeout(Duration::from_millis(200), wake.notified()).await.expect("notification wakes caller");
        assert_eq!(cancelled.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn notification_arriving_between_waits_wakes_next_wait_immediately() {
        let (tx, rx) = mpsc::unbounded_channel();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let wake = PgWake::spawn(NonCancelSafeSource { rx, cancelled_mid_read: cancelled }, "test", Duration::from_millis(5));

        tx.send(Ok(())).unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;

        tokio::time::timeout(Duration::from_millis(50), wake.notified()).await.expect("buffered permit wakes immediately");
    }

    #[tokio::test]
    async fn error_from_recv_recovers_and_delivers_later_notifications() {
        let (tx, rx) = mpsc::unbounded_channel();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let wake = PgWake::spawn(NonCancelSafeSource { rx, cancelled_mid_read: cancelled }, "test", Duration::from_millis(5));

        tx.send(Err("transient protocol error")).unwrap();
        tx.send(Ok(())).unwrap();

        tokio::time::timeout(Duration::from_millis(200), wake.notified()).await.expect("pump recovers after error");
    }
}
