use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use sqlx::PgPool;
use tokio::sync::Notify;

const LIMIT_MAY_HAVE_CHANGED: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Line {
    running: Mutex<u64>,
    freed: Notify,
}

impl Line {
    fn take(self: &Arc<Self>, limit: Option<u64>) -> Option<Place> {
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        if limit.is_some_and(|limit| *running >= limit) {
            return None;
        }
        *running += 1;
        Some(Place(self.clone()))
    }
}

pub(crate) struct Place(Arc<Line>);

impl Drop for Place {
    fn drop(&mut self) {
        *self.0.running.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        self.0.freed.notify_one();
    }
}

static LINES: LazyLock<Mutex<HashMap<String, Arc<Line>>>> = LazyLock::new(Default::default);

async fn limit() -> Option<u64> {
    nomi_settings::config::current(&nomi_settings::config::AGENT_LOOP).await.number("requests_per_provider")
}

pub(crate) async fn place_at(provider: &str) -> Place {
    let line = LINES.lock().unwrap_or_else(|e| e.into_inner()).entry(provider.to_string()).or_default().clone();
    loop {
        if let Some(place) = line.take(limit().await) {
            return place;
        }
        let _ = tokio::time::timeout(LIMIT_MAY_HAVE_CHANGED, line.freed.notified()).await;
    }
}

pub(crate) async fn note_refusal(pool: &PgPool, provider: &str) {
    let noted = sqlx::query(
        "INSERT INTO provider_refusals (provider, minute) VALUES ($1, date_trunc('minute', now())) \
         ON CONFLICT (provider, minute) DO UPDATE SET refused = provider_refusals.refused + 1",
    )
    .bind(provider)
    .execute(pool)
    .await;
    if let Err(e) = noted {
        tracing::warn!(error = %e, provider, "failed to count a provider's refusal");
    }
}
