use std::env::var;

use nomi_settings as settings;
use nomi_worker::shutdown;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,worker=info,nomi_server=info,nomi_turn=info,nomi_agent_core=info,tower_http=info".into()),
        )
        .init();

    let database_url = var("DATABASE_URL").expect("DATABASE_URL must be set");
    let settings_key = settings::crypto::parse_key(
        &var("SETTINGS_ENCRYPTION_KEY").expect("SETTINGS_ENCRYPTION_KEY must be set"),
    )
    .expect("SETTINGS_ENCRYPTION_KEY must be 64 hex characters (32 bytes)");
    let mqtt_broker_host = var("MQTT_BROKER_HOST").unwrap_or_else(|_| "localhost".to_string());
    let mqtt_broker_port: u16 = var("MQTT_BROKER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(1883);

    let pool = settings::database::connect(&database_url).await.expect("failed to connect to database");
    tracing::info!("connected to database");
    sqlx::migrate!("../../migrations").run(&pool).await.expect("failed to run migrations");
    tracing::info!("migrations up to date");
    nomi_agent_core::approved_lessons::sync_shipped(&pool).await;

    let http_client = nomi_server::http_client();

    // Admin → Configuration is read from here on; the environment fills what isn't saved there.
    nomi_settings::config::install(pool.clone());
    let s3 = nomi_server::configuration::storage().await;
    let project_storage = nomi_storage::build_project_store(s3.clone());
    // Turns open attached files from the same place the server stores them.
    nomi_storage::blob::init_attachment_store(s3.clone());
    // System souls: sync from S3 / seed local .md files so worker turns use live Admin edits.
    let soul_report = nomi_soul::init(s3.clone()).await;
    tracing::info!(
        pulled_from_s3 = soul_report.pulled_from_s3,
        loaded_from_disk = soul_report.loaded_from_disk,
        seeded_defaults = soul_report.seeded_defaults,
        updated_defaults = soul_report.updated_defaults,
        errors = soul_report.errors,
        "worker system souls ready"
    );
    nomi_soul::spawn_sync_loop(std::time::Duration::from_secs(30));
    // Quota notices from turns are emailed through the same SMTP settings as the server's.
    nomi_server::notifications::init_mailer(nomi_mail::configured());
    nomi_server::project_events::init(&mqtt_broker_host, mqtt_broker_port);
    nomi_server::user_events::init(&mqtt_broker_host, mqtt_broker_port);
    // Chat replies and quota notices reach phones through the same push setup as the server's.
    nomi_server::push::init(nomi_server::push::from_env(http_client.clone()));
    nomi_server::public_url::warn_if_unknown();

    // Every loop, as the server runs them inline. When one ends (a crash, a lost LISTEN), the
    // process exits so its supervisor starts a fresh one.
    let running = nomi_worker::spawn::first_to_end(nomi_worker::spawn::loops(nomi_worker::spawn::WorkerContext {
        pool,
        mqtt_host: mqtt_broker_host,
        mqtt_port: mqtt_broker_port,
        client_id_prefix: "nomi-worker",
        s3,
        settings_key,
        http_client,
        database_url,
        project_storage,
    }));
    let ended = tokio::select! {
        ended = running => ended,
        _ = shutdown::asked_to_stop() => return shutdown::wind_down(std::future::ready(())).await,
    };
    tracing::error!(worker_loop = ended, "worker: a loop stopped; exiting so the worker restarts");
    std::process::exit(1);
}
