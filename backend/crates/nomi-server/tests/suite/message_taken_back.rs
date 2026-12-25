use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{App, Person};

async fn waiting(app: &App, budi: &Person, session: Uuid, text: &str) -> (Uuid, Uuid) {
    let (status, sent) = app.send("POST", &format!("/api/sessions/{session}/messages"), budi, json!({ "text": text })).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{sent}");
    let message: Uuid = sent["user_message"]["id"].as_str().unwrap().parse().unwrap();
    let job = sqlx::query_scalar("SELECT id FROM turn_jobs WHERE message_id = $1").bind(message).fetch_one(&app.pool).await.unwrap();
    (message, job)
}

async fn left(pool: &PgPool, session: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 ORDER BY created_at").bind(session).fetch_all(pool).await.unwrap()
}

async fn take_back(app: &App, budi: &Person, session: Uuid, job: Uuid) -> (StatusCode, Value) {
    app.send("DELETE", &format!("/api/sessions/{session}/queue/{job}"), budi, Value::Null).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_message_taken_back_leaves_the_chat_so_koda_never_reads_it(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@nomi.test").await;
    let (_, session) = app.build_first(&budi, "Kasir").await;
    waiting(&app, &budi, session, "Buat kasir").await;
    let (_, job) = waiting(&app, &budi, session, "Tombolnya merah").await;
    sqlx::query("INSERT INTO messages (session_id, content, agent_display_name) VALUES ($1, 'Aku mulai', 'Koda')").bind(session).execute(&pool).await.unwrap();

    let (status, line) = take_back(&app, &budi, session, job).await;
    assert_eq!((status, line["asks"].as_array().unwrap().len()), (StatusCode::OK, 1), "{line}");
    assert_eq!(left(&pool, session).await, ["Buat kasir", "Aku mulai"], "what came after it stays");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_line_says_which_messages_wait_for_his_next_step(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@nomi.test").await;
    let (_, session) = app.build_first(&budi, "Kasir").await;
    let (_, first) = waiting(&app, &budi, session, "Buat kasir").await;
    sqlx::query("UPDATE turn_jobs SET status = 'processing' WHERE id = $1").bind(first).execute(&pool).await.unwrap();
    for (text, how) in [("Tombolnya merah", json!({})), ("Tambah laporan", json!({ "when": "after" })), ("@Dana cek uangku", json!({})), ("Rencanakan stok", json!({ "mode": "plan" }))] {
        let mut body = how;
        body["text"] = json!(text);
        assert_eq!(app.send("POST", &format!("/api/sessions/{session}/messages"), &budi, body).await.0, StatusCode::ACCEPTED);
    }
    let (_, line) = app.get(&format!("/api/sessions/{session}/queue"), &budi).await;
    let when: Vec<_> = line["asks"].as_array().unwrap().iter().skip(1).map(|ask| (ask["text"].as_str().unwrap(), ask["when"].as_str().unwrap())).collect();
    assert_eq!(when, [("Tombolnya merah", "next"), ("Tambah laporan", "after"), ("@Dana cek uangku", "after"), ("Rencanakan stok", "after")]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_that_koda_already_took_stays(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@nomi.test").await;
    let (_, session) = app.build_first(&budi, "Kasir").await;
    let (_, job) = waiting(&app, &budi, session, "Buat kasir").await;
    sqlx::query("UPDATE turn_jobs SET status = 'processing' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    assert_eq!(take_back(&app, &budi, session, job).await.0, StatusCode::CONFLICT);
    assert_eq!(left(&pool, session).await, ["Buat kasir"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_in_the_old_order_keeps_the_message(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@nomi.test").await;
    let (project, session) = app.build_first(&budi, "Kasir").await;
    sqlx::query("UPDATE projects SET build_order = 'relay' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    let (_, job) = waiting(&app, &budi, session, "Buat kasir").await;
    assert_eq!(take_back(&app, &budi, session, job).await.0, StatusCode::OK);
    assert_eq!(left(&pool, session).await, ["Buat kasir"]);
}
