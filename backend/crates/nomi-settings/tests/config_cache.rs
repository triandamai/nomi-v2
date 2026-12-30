//! The settings cache is one per process, so this is the only test here that reads through it.
use std::time::Duration;

use nomi_settings::config::{agent_on, forget, install};
use sqlx::PgPool;

#[sqlx::test(migrations = "../../migrations")]
async fn a_read_that_began_before_a_change_is_not_kept_after_it(pool: PgPool) {
    install(pool.clone());
    forget();
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE app_config IN ACCESS EXCLUSIVE MODE").execute(&mut *held).await.unwrap();
    let early = tokio::spawn(agent_on("design"));
    let waiting = async {
        while !sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM pg_locks WHERE relation = 'app_config'::regclass AND NOT granted)").fetch_one(&pool).await.unwrap() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), waiting).await.expect("the early read waits for the table");

    forget();
    held.rollback().await.unwrap();
    assert!(early.await.unwrap());

    sqlx::query("INSERT INTO app_config (section, field, value) SELECT 'crew', 'off', 'design'").execute(&pool).await.unwrap();
    assert!(!agent_on("design").await, "the next read sees the database, not what the early one found");
}
