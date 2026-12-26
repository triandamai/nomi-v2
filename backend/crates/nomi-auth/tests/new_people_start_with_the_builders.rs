use sqlx::PgPool;

use nomi_auth::onboarding::Attribution;

async fn switched_off(pool: &PgPool, email: &str) -> Vec<String> {
    let mut conn = pool.acquire().await.unwrap();
    let person = nomi_auth::registration::create_from_code(&mut conn, email, None, &Attribution::default()).await.unwrap();
    sqlx::query_scalar("SELECT agent_type FROM user_agent_settings WHERE user_id = $1 AND NOT enabled ORDER BY agent_type").bind(person).fetch_all(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_personal_helpers_rest_until_a_new_person_switches_them_on(pool: PgPool) {
    std::env::remove_var("NEW_PROJECT_BUILD_ORDER");
    assert!(switched_off(&pool, "ana@nomi.test").await.is_empty(), "nothing changes until the new order is on");
    std::env::set_var("NEW_PROJECT_BUILD_ORDER", "build_first");
    nomi_settings::config::forget();
    assert_eq!(switched_off(&pool, "budi@nomi.test").await, ["files", "health", "money", "reminders", "workspace"]);
}
