use std::time::Duration;

use sqlx::PgPool;

const BATCH: i64 = 20;
const IDLE: Duration = Duration::from_secs(5);
const EVENTS_KEPT_DAYS: i64 = 90;
const FORGET_EVERY: u32 = 17_280;

pub fn pause_between_batches(per_second: Option<&str>) -> Duration {
    let rate = per_second.and_then(|v| v.trim().parse::<u64>().ok()).filter(|r| (1..=100).contains(r)).unwrap_or(5);
    Duration::from_millis(BATCH as u64 * 1000 / rate)
}

pub async fn run(pool: PgPool) {
    let pause = pause_between_batches(std::env::var("WAITLIST_EMAILS_PER_SECOND").ok().as_deref());
    tracing::info!(?pause, "waitlist mail: started");
    let mut rounds: u32 = 0;
    loop {
        if rounds.is_multiple_of(FORGET_EVERY) {
            match nomi_server::waitlist::forget_old_events(&pool, EVENTS_KEPT_DAYS).await {
                Ok(0) => {}
                Ok(removed) => tracing::info!(removed, "waitlist mail: old page events deleted"),
                Err(e) => tracing::error!(error = %e, "waitlist mail: deleting old page events failed"),
            }
        }
        rounds = rounds.wrapping_add(1);
        let mailer = nomi_server::notifications::mailer();
        match nomi_server::waitlist::drain_outbox(&pool, mailer.as_ref(), BATCH).await {
            Ok(0) => tokio::time::sleep(IDLE).await,
            Ok(_) => tokio::time::sleep(pause).await,
            Err(e) => {
                tracing::error!(error = %e, "waitlist mail: pass failed");
                tokio::time::sleep(IDLE).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_sets_the_pause_and_nonsense_falls_back_to_five_a_second() {
        assert_eq!(pause_between_batches(None), Duration::from_secs(4));
        assert_eq!(pause_between_batches(Some("20")), Duration::from_secs(1));
        assert_eq!(pause_between_batches(Some("0")), Duration::from_secs(4));
        assert_eq!(pause_between_batches(Some("lots")), Duration::from_secs(4));
    }
}
