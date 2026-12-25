use serde_json::json;
use sqlx::PgPool;

use crate::support::App;

#[sqlx::test(migrations = "../../migrations")]
async fn the_eleventh_fix_of_the_day_counts(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@nomi.test").await;
    let (project, session) = app.build_first(&budi, "Kasir").await;
    sqlx::query("UPDATE projects SET status = 'ready' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    for round in 1..=11 {
        sqlx::query("UPDATE projects SET files_version = $2 WHERE id = $1").bind(project).bind(round).execute(&pool).await.unwrap();
        let failed = json!({ "files_version": round, "ok": false, "output": "Cannot find module 'zod'" });
        let (_, answer) = app.send("POST", &format!("/api/projects/{project}/runtime/check"), &budi, failed).await;
        assert_eq!(answer["handed_to_koda"], true, "round {round}: {answer}");
        let (free, origin): (bool, String) = sqlx::query_as("SELECT free, origin FROM turn_jobs WHERE session_id = $1 ORDER BY created_at DESC LIMIT 1").bind(session).fetch_one(&pool).await.unwrap();
        assert_eq!((free, origin.as_str()), (round <= 10, "self_fix"), "round {round}");
        let (_, line) = app.get(&format!("/api/sessions/{session}/queue"), &budi).await;
        assert_eq!((&line["fixing"], &line["asks"]), (&json!({ "free": round <= 10 }), &json!([])), "the chat says it, nobody asked for it");
        let said: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1").bind(session).fetch_all(&pool).await.unwrap();
        assert_eq!(said.len(), usize::from(round == 11), "told once, before the first one that counts: {said:?}");
        sqlx::query("UPDATE turn_jobs SET status = 'completed' WHERE session_id = $1").bind(session).execute(&pool).await.unwrap();
    }
    let (_, line) = app.get(&format!("/api/sessions/{session}/queue"), &budi).await;
    assert_eq!(line["fixing"], json!(null));
}
