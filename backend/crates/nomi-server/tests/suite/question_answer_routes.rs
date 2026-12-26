use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{App, Person};

struct Asked {
    app: App,
    budi: Person,
    project: Uuid,
    session: Uuid,
    card: Uuid,
}

impl Asked {
    async fn open(pool: PgPool) -> Asked {
        let app = App::new(pool.clone());
        let budi = app.person("budi@nomi.test").await;
        let (project, session) = app.build_first(&budi, "Kasir").await;
        let block = json!([{ "kind": "questions", "intro": null, "blocking": false, "questions": [
            { "id": "q1", "question": "Bayar pakai apa?", "options": [{ "label": "Tunai + QRIS", "recommended": true }, { "label": "Tunai saja" }] },
            { "id": "q2", "question": "Siapa yang boleh lihat laporan?", "options": [{ "label": "Cuma aku", "recommended": true }, { "label": "Semua kasir" }] }
        ] }]);
        let card = sqlx::query_scalar("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'Bayar pakai apa?', $2, 'Koda') RETURNING id")
            .bind(session)
            .bind(block)
            .fetch_one(&pool)
            .await
            .unwrap();
        Asked { app, budi, project, session, card }
    }

    async fn answers(&self, who: &Person, question: &str, value: &str) -> (StatusCode, Value) {
        let uri = format!("/api/sessions/{}/messages/{}/answers", self.session, self.card);
        self.app.send("POST", &uri, who, json!({ "answers": [{ "question_id": question, "values": [value] }] })).await
    }

    async fn told(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT text FROM turn_jobs WHERE session_id = $1 AND origin = 'answer' AND delivery = 'next' AND mode = 'build' ORDER BY created_at")
            .bind(self.session)
            .fetch_all(&self.app.pool)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_different_answer_reaches_koda_and_the_same_one_does_not(pool: PgPool) {
    let asked = Asked::open(pool).await;
    let (status, same) = asked.answers(&asked.budi, "q1", "Tunai + QRIS").await;
    assert_eq!((status, &same["content_blocks"][0]["questions"][0]["answer"]), (StatusCode::OK, &json!(["Tunai + QRIS"])));
    assert!(asked.told().await.is_empty(), "he already went on with that");

    let (_, other) = asked.answers(&asked.budi, "q2", "Semua kasir").await;
    assert_eq!(other["content_blocks"][0]["questions"][1]["answer"], json!(["Semua kasir"]));
    let told = asked.told().await;
    assert_eq!(told.len(), 1);
    assert!(told[0].contains("Siapa yang boleh lihat laporan? Semua kasir (you picked Cuma aku)"), "{}", told[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn answering_twice_keeps_the_last_answer(pool: PgPool) {
    let asked = Asked::open(pool).await;
    asked.answers(&asked.budi, "q1", "Tunai saja").await;
    let (_, card) = asked.answers(&asked.budi, "q1", "Transfer bank").await;
    assert_eq!(card["content_blocks"][0]["questions"][0]["answer"], json!(["Transfer bank"]));
    assert!(card["content"].as_str().unwrap().contains("✓ Transfer bank"), "{}", card["content"]);
    let told = asked.told().await;
    assert_eq!(told.len(), 1, "he hears one thing, not two");
    assert!(told[0].contains("Transfer bank") && !told[0].contains("Tunai saja"), "{}", told[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_viewer_cannot_answer(pool: PgPool) {
    let asked = Asked::open(pool.clone()).await;
    let sari = asked.app.person("sari@nomi.test").await;
    asked.app.joins(&sari, asked.project, "viewer").await;
    assert_eq!(asked.answers(&sari, "q1", "Tunai saja").await.0, StatusCode::FORBIDDEN);
    asked.app.joins(&sari, asked.project, "member").await;
    assert_eq!(asked.answers(&sari, "q1", "Tunai saja").await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_a_real_answer_to_a_question_on_the_card_counts(pool: PgPool) {
    let asked = Asked::open(pool.clone()).await;
    assert_eq!(asked.answers(&asked.budi, "q9", "Tunai saja").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(asked.answers(&asked.budi, "q1", "  ").await.0, StatusCode::BAD_REQUEST);
    sqlx::query("UPDATE messages SET content_blocks = jsonb_set(content_blocks, '{0,blocking}', 'true') WHERE id = $1").bind(asked.card).execute(&pool).await.unwrap();
    assert_eq!(asked.answers(&asked.budi, "q1", "Tunai saja").await.0, StatusCode::CONFLICT, "an old card is still answered with a message");
}

#[sqlx::test(migrations = "../../migrations")]
async fn sending_says_whether_koda_takes_it_now_next_or_after(pool: PgPool) {
    let asked = Asked::open(pool.clone()).await;
    let uri = format!("/api/sessions/{}/messages", asked.session);
    let send = |body: Value| {
        let (app, budi, uri) = (&asked.app, &asked.budi, uri.clone());
        async move { app.send("POST", &uri, budi, body).await.1["taken"].clone() }
    };
    assert_eq!(send(json!({ "text": "Bikin kasir" })).await, "now");
    sqlx::query("UPDATE turn_jobs SET status = 'processing' WHERE session_id = $1").bind(asked.session).execute(&pool).await.unwrap();
    assert_eq!(send(json!({ "text": "tombolnya lebih besar" })).await, "next");
    assert_eq!(send(json!({ "text": "tambah laporan", "when": "after" })).await, "after");
    assert_eq!(send(json!({ "text": "@Sora kasih tampilan lain" })).await, "after", "that one isn't for Koda");
    assert_eq!(send(json!({ "text": "rencanakan stok", "mode": "plan" })).await, "after");
}
