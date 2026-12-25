use std::time::Duration;

use nomi_settings::config::{current, forget, install, AGENT_LOOP, CACHE_SECONDS};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

#[sqlx::test(migrations = "../../migrations")]
async fn a_full_pool_leaves_everyone_with_the_last_value(_: PgPoolOptions, connect: PgConnectOptions) {
    let pool = PgPoolOptions::new().max_connections(1).acquire_timeout(Duration::from_millis(500)).connect_with(connect).await.unwrap();
    sqlx::query("INSERT INTO app_config (section, field, value) VALUES ('agent_loop', 'build_order', 'build_first')").execute(&pool).await.unwrap();
    install(pool.clone());
    forget();
    let build_order = || async { current(&AGENT_LOOP).await.get("build_order") };
    assert_eq!(build_order().await.as_deref(), Some("build_first"));

    let _held = pool.acquire().await.unwrap();
    tokio::time::sleep(Duration::from_secs(CACHE_SECONDS) + Duration::from_millis(100)).await;
    let refreshing = tokio::spawn(build_order());
    tokio::task::yield_now().await;

    let meanwhile = tokio::time::timeout(Duration::from_millis(100), build_order()).await.expect("nobody waits while one reader refreshes");
    assert_eq!(meanwhile.as_deref(), Some("build_first"));
    assert_eq!(refreshing.await.unwrap().as_deref(), Some("build_first"), "a refresh that fails keeps the last value");
}
