use std::io::Write;
use std::sync::{Arc, Mutex};

use nomi_agent_coding::CodingAgent;
use nomi_agent_core::SubAgent;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, line: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(line);
        Ok(line.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_save_says_where_its_time_went(pool: PgPool) {
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Toko') RETURNING id").fetch_one(&pool).await.unwrap();
    let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'web', 'toko') RETURNING id").bind(org).fetch_one(&pool).await.unwrap();
    let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Toko') RETURNING id").bind(user).bind(session).fetch_one(&pool).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let log = Log::default();
    let writer = log.clone();
    let _logging = tracing::subscriber::set_default(tracing_subscriber::fmt().with_ansi(false).with_writer(move || writer.clone()).finish());

    let input = json!({"project_id": project, "path": "index.html", "content": "<h1>Baru</h1>"});
    CodingAgent::new(nomi_test_support::test_project_storage()).execute_tool(&mut conn, Uuid::new_v4(), Uuid::new_v4(), user, "write_file", input).await.unwrap();

    let said = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let line = said.lines().find(|line| line.contains("saved project files")).unwrap_or_else(|| panic!("{said}"));
    for part in ["lock_ms=", "read_ms=", "upload_ms=", "record_ms=", "files=1", "changes=1"] {
        assert!(line.contains(part), "{part} is missing from {line}");
    }
    assert!(!line.contains("Baru"), "never what is in the file");
}
