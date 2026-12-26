use std::time::Duration;

use nomi_agent_coding::pictures::{make_due, Maker};
use nomi_realtime::MqttPublisher;
use nomi_storage::ProjectStore;
use sqlx::PgPool;

const LOOK_EVERY: Duration = Duration::from_secs(1);
const LANES: usize = 4;

pub async fn run(pool: PgPool, projects: ProjectStore, mqtt: MqttPublisher) {
    tracing::info!("picture worker: started");
    let lane = || async {
        loop {
            match pass(&pool, &projects, &mqtt).await {
                Ok(0) => tokio::time::sleep(LOOK_EVERY).await,
                Ok(_) => {}
                Err(e) => {
                    tracing::error!(error = %e, "picture worker: pass failed");
                    tokio::time::sleep(LOOK_EVERY).await;
                }
            }
        }
    };
    futures_util::future::join_all((0..LANES).map(|_| lane())).await;
}

async fn pass(pool: &PgPool, projects: &ProjectStore, mqtt: &MqttPublisher) -> Result<usize, sqlx::Error> {
    let due: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_pictures WHERE state IN ('waiting', 'making'))").fetch_one(pool).await?;
    if !due {
        return Ok(0);
    }
    let (_, secrets) = nomi_tools_images::settings(&mut *pool.acquire().await?).await;
    let maker = Maker { base_url: nomi_tools_images::base_url(), key: nomi_tools_images::current_key(&secrets) };
    make_due(pool, projects, &maker, Some(mqtt)).await
}
