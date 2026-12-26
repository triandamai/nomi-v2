use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state, App, Person};

struct Building {
    app: App,
    budi: Person,
    project: Uuid,
    session: Uuid,
}

impl Building {
    async fn open(pool: &PgPool) -> Building {
        let app = App::with_state(pool.clone(), state(pool.clone()));
        let budi = app.person("budi@kasir.test").await;
        let (project, session) = app.build_first(&budi, "Kasir").await;
        sqlx::query("UPDATE projects SET template = NULL, version = 0 WHERE id = $1").bind(project).execute(pool).await.unwrap();
        sqlx::query("DELETE FROM project_files WHERE project_id = $1").bind(project).execute(pool).await.unwrap();
        Building { app, budi, project, session }
    }

    async fn sandbox(&self) -> Value {
        self.app.get(&format!("/api/projects/{}/sandbox", self.project), &self.budi).await.1
    }

    async fn check_fails(&self) -> bool {
        let version: i64 = sqlx::query_scalar("UPDATE projects SET files_version = files_version + 1 WHERE id = $1 RETURNING files_version")
            .bind(self.project)
            .fetch_one(&self.app.pool)
            .await
            .unwrap();
        let body = json!({ "files_version": version, "ok": false, "output": "Unexpected token" });
        let (status, answer) = self.app.send("POST", &format!("/api/projects/{}/runtime/check", self.project), &self.budi, body).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        answer["handed_to_koda"].as_bool().unwrap()
    }

    async fn fixes(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM turn_jobs WHERE session_id = $1 AND origin = 'self_fix'").bind(self.session).fetch_one(&self.app.pool).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_project_previews_before_koda_has_written_anything(pool: PgPool) {
    let building = Building::open(&pool).await;
    assert_eq!(building.sandbox().await["preview_ready"], json!(true));
    let (status, files) = building.app.get(&format!("/api/projects/{}/snapshot", building.project), &building.budi).await;
    assert_eq!(status, StatusCode::OK);
    let has = |name: &str| files["files"].as_array().unwrap().iter().any(|file| file["path"] == json!(name));
    assert!(has("package.json") && has("src/routes/+page.svelte"), "the browser's own preview has something to run");
    assert_eq!(building.sandbox().await["starter"], json!(true));

    sqlx::query("UPDATE projects SET build_order = 'relay' WHERE id = $1").bind(building.project).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version) VALUES ($1, $2, $3, 'Kasir', '-', 1)")
        .bind(building.session)
        .bind(Uuid::new_v4())
        .bind(building.budi.id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(building.sandbox().await["preview_ready"], json!(false), "the old order still waits for the first build");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_broken_moment_during_a_build_starts_no_second_koda(pool: PgPool) {
    let building = Building::open(&pool).await;
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, mode) SELECT $1, id, 'Bikin kasir', 'processing', 'build' FROM channel_identities WHERE user_id = $2 RETURNING id",
    )
    .bind(building.session)
    .bind(building.budi.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!building.check_fails().await);
    assert_eq!(building.fixes().await, 0);
    let (ok, output): (Option<bool>, Option<String>) = sqlx::query_as("SELECT check_ok, check_output FROM projects WHERE id = $1").bind(building.project).fetch_one(&pool).await.unwrap();
    assert_eq!((ok, output.as_deref()), (Some(false), Some("Unexpected token")), "the result is still kept");

    sqlx::query("UPDATE turn_jobs SET status = 'completed' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    assert!(building.check_fails().await, "nobody is building now, so he looks at it");
    assert_eq!(building.fixes().await, 1);
}
