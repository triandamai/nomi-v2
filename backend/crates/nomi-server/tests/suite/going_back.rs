use axum::http::StatusCode;
use nomi_agent_coding::interactor::ProjectWorkspaceStore;
use nomi_agent_core::code_interactor::{CodeContext, FileWriteSpec};
use nomi_agent_core::reply::continuing_reply;
use nomi_storage::ProjectStore;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state, App, Person};

const HOME: &str = "src/routes/+page.svelte";
const STOCK: &str = "nomi/migrations/0002_stok.sql";

struct Shop {
    app: App,
    pool: PgPool,
    storage: ProjectStore,
    ana: Person,
    project: Uuid,
    session: Uuid,
    koda: ProjectWorkspaceStore,
}

async fn shop(pool: PgPool) -> Shop {
    let state = state(pool.clone());
    let storage = state.project_storage.clone();
    let app = App::with_state(pool.clone(), state);
    let ana = app.person(&format!("ana-{}@kopi.test", Uuid::new_v4())).await;
    sqlx::query("INSERT INTO user_profiles (user_id, display_name) VALUES ($1, 'Ana') ON CONFLICT (user_id) DO UPDATE SET display_name = 'Ana'").bind(ana.id).execute(&pool).await.unwrap();
    let (project, session) = app.build_first(&ana, "Kopi Teduh").await;
    let koda = ProjectWorkspaceStore::new(pool.clone(), storage.clone());
    Shop { app, pool, storage, ana, project, session, koda }
}

impl Shop {
    async fn asks(&self, text: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO messages (session_id, sender_channel_identity_id, content) \
             SELECT $1, (SELECT id FROM channel_identities WHERE user_id = $2 LIMIT 1), $3 RETURNING id",
        )
        .bind(self.session)
        .bind(self.ana.id)
        .bind(text)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    async fn koda_writes(&self, files: &[(&str, &str)]) -> (Uuid, i64) {
        let turn: Uuid = sqlx::query_scalar(
            "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, message_id) \
             SELECT session_id, sender_channel_identity_id, content, 'completed', id FROM messages \
             WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL ORDER BY created_at DESC LIMIT 1 RETURNING id",
        )
        .bind(self.session)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        let files = files.iter().map(|(path, content)| FileWriteSpec { path: path.to_string(), content: content.to_string() }).collect();
        continuing_reply(Some(turn), async { self.koda.write_files(CodeContext::new(self.project, self.ana.id), files).await.unwrap() }).await;
        let reply: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content, agent_display_name) VALUES ($1, 'Beres.', 'Koda') RETURNING id").bind(self.session).fetch_one(&self.pool).await.unwrap();
        let version = sqlx::query_scalar("UPDATE project_versions SET message_id = $2 WHERE reply_id = $1 RETURNING version").bind(turn).bind(reply).fetch_one(&self.pool).await.unwrap();
        (reply, version)
    }

    async fn back_to(&self, version: i64) -> (StatusCode, Value) {
        self.app.send("POST", &format!("/api/projects/{}/versions/{version}/restore", self.project), &self.ana, json!({})).await
    }

    async fn stored(&self, path: &str) -> Option<String> {
        let key = nomi_agent_coding::files::project_file_key(self.project, path);
        self.storage.get_bytes(&key).await.unwrap().map(|bytes| String::from_utf8(bytes).unwrap())
    }

    async fn lines(&self) -> Vec<(String, Value)> {
        sqlx::query_as("SELECT content, content_blocks->0 FROM messages WHERE session_id = $1 AND is_notice ORDER BY created_at").bind(self.session).fetch_all(&self.pool).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_chat_says_which_reply_made_which_version(pool: PgPool) {
    let shop = shop(pool).await;
    shop.asks("Bikin web kopi").await;
    let (first, made) = shop.koda_writes(&[(HOME, "<h1>Kopi</h1>")]).await;
    let ask = shop.asks("jam bukanya?").await;
    let (status, chat) = shop.app.get(&format!("/api/sessions/{}/messages", shop.session), &shop.ana).await;
    assert_eq!(status, StatusCode::OK, "{chat}");
    let said = |id: Uuid| chat["messages"].as_array().unwrap().iter().find(|m| m["id"] == json!(id)).unwrap().clone();
    assert_eq!(said(first)["project_version"], made);
    assert!(said(ask).get("project_version").is_none(), "a message that changed nothing");
}

#[sqlx::test(migrations = "../../migrations")]
async fn going_back_says_so_in_the_chat(pool: PgPool) {
    let shop = shop(pool).await;
    shop.asks("Bikin web kopi").await;
    let (_, first) = shop.koda_writes(&[(HOME, "<h1>Kopi</h1>")]).await;
    shop.asks("catat stoknya").await;
    let (_, second) = shop.koda_writes(&[(HOME, "<h1>Stok</h1>"), (STOCK, "CREATE TABLE stok (id int);")]).await;

    let (status, body) = shop.back_to(first).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(body, json!({ "version": second + 1, "restored_from": first, "before": second }));
    let lines = shop.lines().await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, format!("Ana took the app back to version {first}"));
    assert_eq!(
        lines[0].1,
        json!({ "kind": "went_back", "user_id": shop.ana.id, "name": "Ana", "version": second + 1, "restored_from": first, "before": second, "made_for": "Bikin web kopi", "database": [STOCK] })
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn going_back_can_be_undone(pool: PgPool) {
    let shop = shop(pool).await;
    shop.asks("Bikin web kopi").await;
    let (_, first) = shop.koda_writes(&[(HOME, "<h1>Kopi</h1>")]).await;
    let (_, second) = shop.koda_writes(&[(HOME, "<h1>Stok</h1>"), (STOCK, "CREATE TABLE stok (id int);")]).await;
    let (_, body) = shop.back_to(first).await;
    assert_eq!(shop.stored(HOME).await.as_deref(), Some("<h1>Kopi</h1>"));
    assert_eq!(shop.stored(STOCK).await, None);

    let (status, again) = shop.back_to(body["before"].as_i64().unwrap()).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{again}");
    assert_eq!(again["restored_from"], second);
    assert_eq!(shop.stored(HOME).await.as_deref(), Some("<h1>Stok</h1>"));
    assert!(shop.stored(STOCK).await.is_some());
    assert_eq!(shop.lines().await[1].1["database"], json!([]), "nothing in the database is ahead of this version");
}

#[sqlx::test(migrations = "../../migrations")]
async fn going_back_during_a_build_is_refused(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    shop.asks("Bikin web kopi").await;
    let (_, first) = shop.koda_writes(&[(HOME, "<h1>Kopi</h1>")]).await;
    shop.koda_writes(&[(HOME, "<h1>Stok</h1>")]).await;
    let ask = shop.asks("tambah laporan").await;
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, message_id) \
         SELECT $1, sender_channel_identity_id, content, 'processing', id FROM messages WHERE id = $2 RETURNING id",
    )
    .bind(shop.session)
    .bind(ask)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (status, body) = shop.back_to(first).await;
    assert_eq!((status, body), (StatusCode::CONFLICT, json!({ "error": "building" })));
    assert_eq!(shop.stored(HOME).await.as_deref(), Some("<h1>Stok</h1>"));
    assert!(shop.lines().await.is_empty());

    sqlx::query("UPDATE turn_jobs SET status = 'completed' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    assert_eq!(shop.back_to(first).await.0, StatusCode::ACCEPTED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_version_without_files_says_so(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    shop.asks("Bikin web kopi").await;
    shop.koda_writes(&[(HOME, "<h1>Kopi</h1>")]).await;
    sqlx::query("INSERT INTO project_versions (project_id, version) VALUES ($1, 100)").bind(shop.project).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_version_files (project_id, version, path, content_type, size_bytes) VALUES ($1, 100, 'x.html', 'text/html', 1)").bind(shop.project).execute(&pool).await.unwrap();
    assert_eq!(shop.back_to(100).await, (StatusCode::CONFLICT, json!({ "error": "no_files" })));
}
