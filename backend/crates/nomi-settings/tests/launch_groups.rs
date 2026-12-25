use nomi_settings::config::{build_first_is_on, forget, new_project_build_order};
use sqlx::PgPool;
use uuid::Uuid;

async fn person(pool: &PgPool, email: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO web_credentials (user_id, email, password_hash) VALUES ($1, $2, 'x')").bind(id).bind(email).execute(pool).await.unwrap();
    id
}

fn choose(order: &str, group: &str) {
    std::env::set_var("NEW_PROJECT_BUILD_ORDER", order);
    std::env::set_var("BUILD_FIRST_FOR", group);
    forget();
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_new_build_order_opens_group_by_group(pool: PgPool) {
    let staff = person(&pool, "rani@nomi.build").await;
    let visitor: Uuid = sqlx::query_scalar("INSERT INTO users (is_playground) VALUES (true) RETURNING id").fetch_one(&pool).await.unwrap();
    let invited = person(&pool, "Sari@Contoh.id").await;
    sqlx::query("INSERT INTO waitlist_entries (email, invited_at) VALUES ('sari@contoh.id', now())").execute(&pool).await.unwrap();
    let anyone = person(&pool, "budi@contoh.id").await;
    sqlx::query("INSERT INTO waitlist_entries (email) VALUES ('budi@contoh.id')").execute(&pool).await.unwrap();

    for (group, expected) in [
        ("staff", [true, false, false, false]),
        ("playground", [true, true, false, false]),
        ("waitlist", [true, true, true, false]),
        ("everyone", [true, true, true, true]),
        ("", [true, true, true, true]),
    ] {
        choose("build_first", group);
        for (who, new) in [staff, visitor, invited, anyone].into_iter().zip(expected) {
            let order = new_project_build_order(&pool, who).await.unwrap();
            assert_eq!(order == "build_first", new, "{group}: {who}");
        }
        assert!(build_first_is_on().await);
    }

    choose("relay", "everyone");
    assert_eq!(new_project_build_order(&pool, staff).await.unwrap(), "relay");
    assert!(!build_first_is_on().await);
}
