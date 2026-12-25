use std::time::Duration;

use nomi_auth::onboarding::Attribution;
use nomi_settings::config::{forget, install};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

#[sqlx::test(migrations = "../../migrations")]
async fn signing_up_needs_no_second_connection(_: PgPoolOptions, connect: PgConnectOptions) {
    let pool = PgPoolOptions::new().max_connections(1).acquire_timeout(Duration::from_secs(5)).connect_with(connect).await.unwrap();
    sqlx::query("INSERT INTO app_config (section, field, value) VALUES ('agent_loop', 'build_order', 'build_first')").execute(&pool).await.unwrap();
    install(pool.clone());
    forget();
    let mut conn = pool.acquire().await.unwrap();
    let from = Attribution::default();
    let signing_up = nomi_auth::registration::create_from_code(&mut conn, "ana@nomi.test", None, &from);
    let person = tokio::time::timeout(Duration::from_secs(3), signing_up).await.expect("sign-up waited for a second connection").unwrap();
    let resting: i64 = sqlx::query_scalar("SELECT count(*) FROM user_agent_settings WHERE user_id = $1 AND NOT enabled").bind(person).fetch_one(&mut *conn).await.unwrap();
    assert_eq!(resting, 5, "the saved setting still counts");
}
