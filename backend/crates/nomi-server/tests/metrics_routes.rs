mod support;

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;

const PATH: &str = "/api/admin/metrics";

#[sqlx::test(migrations = "../../migrations")]
async fn only_the_people_who_run_nomi_see_how_busy_it_is(pool: PgPool) {
    let app = App::new(pool);
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    assert_eq!(app.get(PATH, &ana).await.0, StatusCode::FORBIDDEN);
    let (status, now) = app.get(PATH, &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(now["first_word_seconds"], json!({ "half": null, "slowest": null }));
    assert_eq!(now["refused"], json!([]));
    assert_eq!(now["sandboxes"], json!({ "free": 0, "in_use": 0, "waiting": 0 }));
    let lanes: Vec<&str> = now["waiting"].as_array().unwrap().iter().map(|one| one["lane"].as_str().unwrap()).collect();
    assert_eq!(lanes, ["chat", "build", "background"]);
    assert!(now["connections"]["in_use"].as_i64().unwrap() >= 1);
    assert!(now["connections"]["most"].as_i64().unwrap() >= now["connections"]["in_use"].as_i64().unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_numbers_follow_what_happens(pool: PgPool) {
    let app = App::new(pool.clone());
    let admin = app.admin("admin@nomi.test").await;
    let ana = app.person("ana@acme.test").await;
    for seconds in [2, 4, 12] {
        let (project, _) = app.project(&ana, "Kasir").await;
        sqlx::query("INSERT INTO build_journeys (project_id, prompted_at, first_word_at) VALUES ($1, now() - interval '5 minutes', now() - interval '5 minutes' + make_interval(secs => $2)) ON CONFLICT (project_id) DO UPDATE SET prompted_at = excluded.prompted_at, first_word_at = excluded.first_word_at")
            .bind(project)
            .bind(f64::from(seconds))
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query("INSERT INTO provider_refusals (provider, minute, refused) VALUES ('anthropic', now(), 3), ('anthropic', now() - interval '2 minutes', 2), ('openai', now() - interval '20 minutes', 9)")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO warm_sandboxes (provider, sandbox_id, starter_hash, state) VALUES ('boat', 's1', 'h', 'ready'), ('boat', NULL, 'h', 'making')").execute(&pool).await.unwrap();

    let (_, now): (_, Value) = app.get(PATH, &admin).await;

    assert_eq!(now["first_word_seconds"]["half"], json!(4.0));
    assert!(now["first_word_seconds"]["slowest"].as_f64().unwrap() > 10.0);
    assert_eq!(now["refused"], json!([{ "provider": "anthropic", "refused": 5 }]));
    assert_eq!(now["sandboxes"]["free"], json!(1));
}
