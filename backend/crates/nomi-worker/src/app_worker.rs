//! Published apps' housekeeping, every minute: takes down the apps of deleted projects and closes
//! publishes a restart cut off (`nomi_server::app_cleanup`).

use std::time::Duration;

use nomi_server::{app_cleanup, workspace_database};
use sqlx::PgPool;

const INTERVAL: Duration = Duration::from_secs(60);

pub async fn run(pool: PgPool, http: reqwest::Client, settings_key: [u8; 32]) {
    loop {
        if let Err(e) = app_cleanup::drain(&pool, &http, &settings_key).await {
            tracing::error!(error = %e, "app worker: working the deletions failed");
        }
        if let Err(e) = app_cleanup::close_abandoned_publishes(&pool).await {
            tracing::error!(error = %e, "app worker: closing cut-off publishes failed");
        }
        if let Err(e) = workspace_database::drop_orphans(&pool, &settings_key).await {
            tracing::error!(error = %e, "app worker: dropping deleted projects' development databases failed");
        }
        tokio::time::sleep(INTERVAL).await;
    }
}
