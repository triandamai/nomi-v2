use axum::http::StatusCode;
use nomi_agent_core::build::PageStatus;
use nomi_agent_core::plan_parts::{mark_pages, Mark};
use nomi_agent_core::Locale;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state, App, Person};

struct Planned {
    app: App,
    budi: Person,
    project: Uuid,
    session: Uuid,
}

fn parts() -> Value {
    json!({
        "purpose": "Mencatat pesanan", "pages": [{ "id": "p1", "name": "Menu" }, { "id": "p2", "name": "Laporan" }],
        "data": "Hanya kamu yang bisa melihat", "not_included": ["Stok bahan"], "assumed": ["Bayar tunai"]
    })
}

impl Planned {
    async fn open(pool: &PgPool) -> Planned {
        let app = App::with_state(pool.clone(), state(pool.clone()));
        let budi = app.person("budi@kasir.test").await;
        let (project, session) = app.build_first(&budi, "Proyek baru").await;
        sqlx::query("UPDATE projects SET chat_mode = 'plan' WHERE id = $1").bind(project).execute(pool).await.unwrap();
        let written = json!({ "purpose": "Mencatat pesanan", "pages": [{ "id": "p1", "name": "Menu", "detail": null, "status": "todo", "why": null }, { "id": "p2", "name": "Laporan", "detail": null, "status": "todo", "why": null }],
            "data": "Hanya kamu yang bisa melihat", "look": null, "not_included": ["Stok bahan"], "assumed": ["Bayar tunai"], "technical": "", "existing": null });
        let plan: Uuid = sqlx::query_scalar("INSERT INTO agent_plans (session_id, agent_session_id, user_id, title, content, version, parts) VALUES ($1, $2, $3, 'Kasir Teduh', '-', 1, $4) RETURNING id")
            .bind(session)
            .bind(Uuid::new_v4())
            .bind(budi.id)
            .bind(&written)
            .fetch_one(pool)
            .await
            .unwrap();
        let card = json!([{ "kind": "plan", "plan_id": plan, "agent_session_id": Uuid::new_v4(), "title": "Kasir Teduh", "version": 1, "parts": written }]);
        sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, '-', $2, 'Rena')").bind(session).bind(card).execute(pool).await.unwrap();
        Planned { app, budi, project, session }
    }

    async fn edit(&self, version: i32, parts: Value) -> (StatusCode, Value) {
        self.app.send("PATCH", &format!("/api/sessions/{}/plan", self.session), &self.budi, json!({ "version": version, "title": "Kasir Teduh", "parts": parts })).await
    }

    async fn build(&self, version: i32) -> (StatusCode, Value) {
        self.app.send("POST", &format!("/api/sessions/{}/plan/build", self.session), &self.budi, json!({ "version": version })).await
    }

    async fn jobs(&self) -> Vec<(String, String, String)> {
        sqlx::query_as("SELECT text, mode, delivery FROM turn_jobs WHERE session_id = $1").bind(self.session).fetch_all(&self.app.pool).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_edited_line_keeps_the_others_as_they_were(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    let done = Mark { page_id: "p1".into(), status: PageStatus::Done, why: None };
    mark_pages(&mut pool.acquire().await.unwrap(), None, planned.session, &[done], Locale::Id).await.unwrap();
    let mut changed = parts();
    changed["pages"][1]["name"] = json!("Laporan harian");
    let (status, message) = planned.edit(1, changed).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let card = &message["content_blocks"][0];
    assert_eq!((&card["version"], &card["title"]), (&json!(2), &json!("Kasir Teduh")));
    assert_eq!(card["parts"]["pages"], json!([
        { "id": "p1", "name": "Menu", "detail": null, "status": "done", "why": null },
        { "id": "p2", "name": "Laporan harian", "detail": null, "status": "todo", "why": null }
    ]));
    assert_eq!((&card["parts"]["assumed"], &card["parts"]["data"]), (&json!(["Bayar tunai"]), &json!("Hanya kamu yang bisa melihat")));
    let cards: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1").bind(planned.session).fetch_one(&pool).await.unwrap();
    assert_eq!(cards, 1, "the card changes in place");
    assert_eq!(planned.edit(2, json!({ "pages": [] })).await.0, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn yes_to_an_old_version_is_refused_with_409(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    assert_eq!(planned.edit(1, parts()).await.0, StatusCode::OK);
    assert_eq!(planned.edit(1, parts()).await.0, StatusCode::CONFLICT);
    assert_eq!(planned.build(1).await.0, StatusCode::CONFLICT);
    assert!(planned.jobs().await.is_empty(), "nothing is built");
    let sari = planned.app.person("sari@kasir.test").await;
    let path = format!("/api/sessions/{}/plan/build", planned.session);
    assert_eq!(planned.app.send("POST", &path, &sari, json!({ "version": 2 })).await.0, StatusCode::NOT_FOUND);
    planned.app.joins(&sari, planned.project, "viewer").await;
    assert_eq!(planned.app.send("POST", &path, &sari, json!({ "version": 2 })).await.0, StatusCode::FORBIDDEN);
    let (_, empty) = planned.app.build_first(&planned.budi, "Tanpa rencana").await;
    assert_eq!(planned.app.send("POST", &format!("/api/sessions/{empty}/plan/build"), &planned.budi, json!({ "version": 1 })).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn yes_goes_straight_to_koda_without_a_design_step(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    let (status, started) = planned.build(1).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{started}");
    assert_eq!(planned.build(1).await.1, started, "pressing twice builds once");
    let jobs = planned.jobs().await;
    assert_eq!(jobs.len(), 1);
    assert_eq!((jobs[0].1.as_str(), jobs[0].2.as_str()), ("build", "after"), "a turn of his own, so he gets the whole plan");
    let (name, mode): (String, String) = sqlx::query_as("SELECT name, chat_mode FROM projects WHERE id = $1").bind(planned.project).fetch_one(&pool).await.unwrap();
    assert_eq!((name.as_str(), mode.as_str()), ("Kasir Teduh", "build"));
    let said: String = sqlx::query_scalar("SELECT content FROM messages WHERE id = $1").bind(started["user_message_id"].as_str().unwrap().parse::<Uuid>().unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!((said.as_str(), jobs[0].0.as_str()), ("Build it as planned", "Build it as planned"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_page_says_it_was_started_until_the_yes_is_taken_back(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    let started = || async { sqlx::query_scalar::<_, Option<bool>>("SELECT (content_blocks->0->>'started')::bool FROM messages WHERE session_id = $1 AND content_blocks->0->>'kind' = 'plan'").bind(planned.session).fetch_one(&pool).await.unwrap() };
    let (_, yes) = planned.build(1).await;
    assert_eq!(started().await, Some(true), "so nobody presses it a second time");
    let path = format!("/api/sessions/{}/queue/{}", planned.session, yes["turn_job_id"].as_str().unwrap());
    assert_eq!(planned.app.send("DELETE", &path, &planned.budi, Value::Null).await.0, StatusCode::OK);
    assert_eq!(started().await, None);
    assert_eq!(planned.build(1).await.0, StatusCode::ACCEPTED);
    assert_eq!(planned.jobs().await.len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_exists_keeps_its_name(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    sqlx::query("UPDATE projects SET name = 'Kopi Teduh', version = 3 WHERE id = $1").bind(planned.project).execute(&pool).await.unwrap();
    assert_eq!(planned.build(1).await.0, StatusCode::ACCEPTED);
    let name: String = sqlx::query_scalar("SELECT name FROM projects WHERE id = $1").bind(planned.project).fetch_one(&pool).await.unwrap();
    assert_eq!(name, "Kopi Teduh");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_plan_is_in_the_export(pool: PgPool) {
    let planned = Planned::open(&pool).await;
    assert_eq!(planned.build(1).await.0, StatusCode::ACCEPTED);
    let request = axum::http::Request::builder()
        .uri(format!("/api/projects/{}/export/zip", planned.project))
        .header("authorization", format!("Bearer {}", planned.budi.token))
        .body(axum::body::Body::empty())
        .unwrap();
    let (status, _, zip) = planned.app.raw(request).await;
    assert_eq!(status, StatusCode::OK);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let names: Vec<String> = zip.file_names().map(str::to_string).collect();
    let inside = names.iter().find(|name| name.ends_with("nomi/plan.md")).unwrap_or_else(|| panic!("{names:?}")).clone();
    assert!(names.iter().any(|name| name.ends_with("package.json")), "beside the starter files");
    let plan = std::io::read_to_string(zip.by_name(&inside).unwrap()).unwrap();
    assert!(plan.contains("Kasir Teduh") && plan.contains("- [ ] Laporan") && plan.contains("Stok bahan"), "{plan}");
}
