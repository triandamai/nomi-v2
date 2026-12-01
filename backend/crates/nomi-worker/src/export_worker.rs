//! Builds the "Download my data" exports people ask for (`nomi_server::data_export`), one at a
//! time, into the attachment store, and removes them once they've run out (7 days).

use std::time::Duration;

use nomi_storage::ProjectStore;
use sqlx::PgPool;

/// How often the worker looks for a waiting export.
const INTERVAL: Duration = Duration::from_secs(30);
/// How many looks between sweeps for expired exports (about an hour).
const EXPIRE_EVERY: u32 = 120;

pub async fn run(pool: PgPool, projects: ProjectStore) {
    tracing::info!("export worker: started");
    let mut looks: u32 = 0;
    loop {
        let blobs = nomi_storage::blob::attachment_store();
        loop {
            match nomi_server::data_export::process_next(&pool, &blobs, &projects).await {
                Ok(Some(id)) => tracing::info!(export = %id, "export worker: export done"),
                Ok(None) => break,
                Err(e) => {
                    tracing::error!(error = %e, "export worker: pass failed");
                    break;
                }
            }
        }
        if looks % EXPIRE_EVERY == 0 {
            match nomi_server::data_export::expire(&pool, &blobs).await {
                Ok(0) => {}
                Ok(removed) => tracing::info!(removed, "export worker: expired exports removed"),
                Err(e) => tracing::error!(error = %e, "export worker: expiring failed"),
            }
        }
        looks = looks.wrapping_add(1);
        tokio::time::sleep(INTERVAL).await;
    }
}
