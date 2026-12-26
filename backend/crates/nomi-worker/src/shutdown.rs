use std::future::{ready, Future, IntoFuture};
use std::io;
use std::time::Duration;

use nomi_agent_core::handover;
use tokio::signal::unix::{signal, SignalKind};

const DEFAULT_GRACE_SECS: u64 = 25;

pub async fn asked_to_stop() {
    let mut terminate = signal(SignalKind::terminate()).expect("the system lets a program listen for its stop signal");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

fn grace(setting: Option<&str>) -> Duration {
    Duration::from_secs(setting.and_then(|secs| secs.trim().parse().ok()).unwrap_or(DEFAULT_GRACE_SECS))
}

pub async fn wind_down(open_requests: impl Future<Output = ()>) {
    let grace = grace(std::env::var("SHUTDOWN_GRACE_SECS").ok().as_deref());
    tracing::info!(running = handover::jobs_running(), ?grace, "asked to stop: taking no new work, handing over what runs");
    handover::request();
    let finished = async { tokio::join!(open_requests, handover::when_idle()) };
    let handed_over = tokio::select! {
        _ = finished => true,
        _ = asked_to_stop() => false,
        _ = tokio::time::sleep(grace) => false,
    };
    match handed_over {
        true => tracing::info!("everything handed over; stopping"),
        false => tracing::warn!(running = handover::jobs_running(), "stopping anyway: another server carries the rest on once its lease runs out"),
    }
}

pub async fn run_until_asked_to_stop<T>(running: impl Future<Output = T>) -> Option<T> {
    tokio::select! {
        ended = running => Some(ended),
        _ = asked_to_stop() => {
            wind_down(ready(())).await;
            None
        }
    }
}

pub async fn serve_until_asked_to_stop<S>(serving: S)
where
    S: IntoFuture<Output = io::Result<()>>,
    S::IntoFuture: Send + 'static,
{
    let mut server = tokio::spawn(serving.into_future());
    let ended = tokio::select! {
        ended = &mut server => ended,
        _ = asked_to_stop() => return wind_down(async { let _ = server.await; }).await,
    };
    ended.expect("server error").expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grace_is_25_seconds_unless_set() {
        assert_eq!(grace(None), Duration::from_secs(25));
        assert_eq!(grace(Some(" 5 ")), Duration::from_secs(5));
        assert_eq!(grace(Some("soon")), Duration::from_secs(25));
    }
}
