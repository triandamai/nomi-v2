//! Admin → Observability: what happened in projects' sandboxes, crew turns, builds and deployments.

use crate::support;
use axum::http::StatusCode;
use chrono::Utc;
use nomi_server::sandbox_store::{self, State};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;
use uuid::Uuid;

const LOGS: [&str; 5] = ["/api/admin/logs/sandboxes/projects", "/api/admin/logs/sandboxes", "/api/admin/logs/turns", "/api/admin/logs/builds", "/api/admin/logs/deployments"];

async fn two_projects(app: &App) -> (support::Person, Uuid, Uuid, Uuid) {
    let admin = app.admin("admin@logs.test").await;
    let owner = app.person("budi@logs.test").await;
    let (bakery, chat) = app.project(&owner, "roti-pagi").await;
    let (cafe, _) = app.project(&owner, "warung-kopi").await;
    (admin, bakery, chat, cafe)
}

async fn entries(app: &App, path: &str, admin: &support::Person) -> Vec<Value> {
    let (status, body) = app.get(path, admin).await;
    assert_eq!(status, StatusCode::OK, "{path}: {body}");
    body["entries"].as_array().unwrap().clone()
}

async fn publish(pool: &PgPool, project: Uuid, status: &str, failure: Option<Value>) {
    sqlx::query(
        "INSERT INTO project_publishes (project_id, status, manifest, deploy_provider, build_runner, error, failure, created_at, finished_at) \
         VALUES ($1, $2, '{}', 'cloud_run', 'shipyard', $3, $4, now() - interval '90 seconds', CASE WHEN $2 = 'running' THEN NULL ELSE now() END)",
    )
    .bind(project)
    .bind(status)
    .bind(failure.as_ref().map(|f| f["message"].as_str().unwrap().to_string()))
    .bind(failure)
    .execute(pool)
    .await
    .unwrap();
}

fn failed_in(phase: &str) -> Value {
    json!({ "service": "web", "deployment_id": "d1", "step": "npm run build", "phase": phase, "message": format!("the {phase} stopped"),
            "tail": ["line one", "see https://files.test/a?sig=secret"], "runtime_logs": ["app: crashed"] })
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_logs_have_a_permission_of_their_own(pool: PgPool) {
    let app = App::new(pool.clone());
    let budi = app.person("budi@logs.test").await;
    let grant = "INSERT INTO user_permissions (user_id, scope_type, resource, actions) VALUES ($1, 'admin', $2, ARRAY['view'])";
    sqlx::query(grant).bind(budi.id).bind("projects").execute(&pool).await.unwrap();
    let budi = app.login("budi@logs.test").await;
    for path in LOGS {
        assert_eq!(app.get(path, &budi).await.0, StatusCode::FORBIDDEN, "{path}");
    }
    sqlx::query(grant).bind(budi.id).bind("observability").execute(&pool).await.unwrap();
    let budi = app.login("budi@logs.test").await;
    for path in LOGS {
        assert_eq!(app.get(path, &budi).await.0, StatusCode::OK, "{path}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_sandbox_that_gave_up_keeps_every_reason(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, bakery, _, cafe) = two_projects(&app).await;
    for project in [bakery, cafe] {
        sqlx::query("INSERT INTO project_sandboxes (project_id, provider) VALUES ($1, 'fly')").bind(project).execute(&pool).await.unwrap();
    }
    let mut conn = pool.acquire().await.unwrap();
    sandbox_store::set_state(&mut conn, bakery, State::Starting, None).await.unwrap();
    sandbox_store::record_attempt_failure(&mut conn, bakery, Utc::now(), "mkdir: Permission denied").await.unwrap();
    sandbox_store::record_attempt_failure(&mut conn, bakery, Utc::now(), "mkdir: Permission denied").await.unwrap();
    sandbox_store::enter_cooldown(&mut conn, bakery, Utc::now(), "mkdir: Permission denied").await.unwrap();
    sandbox_store::set_state(&mut conn, bakery, State::Running, None).await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET last_active_at = now()").execute(&pool).await.unwrap();

    let all = entries(&app, "/api/admin/logs/sandboxes?q=roti", &admin).await;
    let said: Vec<_> = all.iter().map(|e| (e["from_state"].as_str().unwrap(), e["state"].as_str().unwrap(), e["attempts"].as_i64().unwrap(), e["error"].as_str())).collect();
    let why = Some("mkdir: Permission denied");
    assert_eq!(said, [("error", "running", 0, None), ("starting", "error", 0, why), ("starting", "starting", 2, why), ("starting", "starting", 1, why), ("none", "starting", 0, None)]);
    assert_eq!((all[0]["project_name"].as_str(), all[0]["provider"].as_str()), (Some("roti-pagi"), Some("fly")));

    assert_eq!(entries(&app, "/api/admin/logs/sandboxes?problems=true", &admin).await.len(), 3, "only what went wrong");

    sandbox_store::set_state(&mut conn, cafe, State::Starting, None).await.unwrap();
    let projects = entries(&app, "/api/admin/logs/sandboxes/projects", &admin).await;
    let said: Vec<_> = projects.iter().map(|p| (p["project_name"].as_str().unwrap(), p["state"].as_str().unwrap(), p["entries"].as_i64().unwrap(), p["problems"].as_i64().unwrap())).collect();
    assert_eq!(said, [("warung-kopi", "starting", 1, 0), ("roti-pagi", "running", 5, 3)], "each project once, the latest first");
    assert_eq!(projects[1]["owner_email"], "budi@logs.test");
    let wrong = entries(&app, "/api/admin/logs/sandboxes/projects?problems=true", &admin).await;
    assert_eq!((wrong.len(), &wrong[0]["project_id"]), (1, &json!(bakery)));
    assert_eq!(entries(&app, &format!("/api/admin/logs/sandboxes?project={cafe}"), &admin).await.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_says_how_long_it_took_and_never_what_was_asked(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, _, chat, _) = two_projects(&app).await;
    let slow: Uuid = sqlx::query_scalar(
        "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, lane, status, attempts, error, created_at, claimed_at, completed_at) \
         VALUES ($1, gen_random_uuid(), 'my private wish', 'build', 'failed', 1, 'turn timed out', now() - interval '1810 seconds', now() - interval '1800 seconds', now()) RETURNING id",
    )
    .bind(chat)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text) VALUES ($1, gen_random_uuid(), 'another wish')").bind(chat).execute(&pool).await.unwrap();
    for _ in 0..2 {
        sqlx::query("INSERT INTO agent_steps (session_id, agent_session_id, agent_type, turn_job_id, messages) VALUES ($1, gen_random_uuid(), 'coding', $2, '[]')").bind(chat).bind(slow).execute(&pool).await.unwrap();
    }

    let all = entries(&app, "/api/admin/logs/turns", &admin).await;
    assert_eq!(all.len(), 2);
    assert_eq!((all[0]["status"].as_str(), all[0]["ran_seconds"].as_i64()), (Some("pending"), None));
    let failed = entries(&app, "/api/admin/logs/turns?problems=true&q=ROTI", &admin).await;
    assert_eq!(failed.len(), 1);
    assert_eq!((failed[0]["waited_seconds"].as_i64(), failed[0]["ran_seconds"].as_i64()), (Some(10), Some(1800)));
    assert_eq!((failed[0]["error"].as_str(), failed[0]["project_name"].as_str()), (Some("turn timed out"), Some("roti-pagi")));
    assert_eq!(failed[0]["crew"], json!(["coding"]));
    assert!(!json!(all).to_string().contains("wish"), "what people write stays theirs");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_that_only_apologised_is_a_problem_with_its_reason(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, _, chat, _) = two_projects(&app).await;
    let mut turns = vec![];
    for _ in 0..2 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text, status, claimed_at, completed_at) VALUES ($1, gen_random_uuid(), 'a wish', 'completed', now(), now()) RETURNING id",
        )
        .bind(chat)
        .fetch_one(&pool)
        .await
        .unwrap();
        turns.push(id);
    }
    for (turn, kind) in [(turns[0], "no_answer"), (turns[1], "retried")] {
        sqlx::query("INSERT INTO turn_problems (session_id, turn_job_id, agent_type, model, kind, detail) VALUES ($1, $2, 'coding', 'some-model', $3, 'stop reason error')").bind(chat).bind(turn).bind(kind).execute(&pool).await.unwrap();
    }
    let found = entries(&app, "/api/admin/logs/turns?problems=true", &admin).await;
    assert_eq!(found.len(), 1, "a retry that worked is only a note");
    assert_eq!(found[0]["id"], turns[0].to_string());
    assert_eq!(found[0]["status"], "completed");
    assert_eq!(found[0]["problems"], json!([{ "kind": "no_answer", "agent": "coding", "model": "some-model", "detail": "stop reason error" }]));
    let all = entries(&app, "/api/admin/logs/turns", &admin).await;
    assert!(all.iter().any(|e| e["problems"][0]["kind"] == "retried"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn work_handed_to_another_crew_member_is_a_turn_too(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, _, chat, _) = two_projects(&app).await;
    sqlx::query(
        "INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task, status, error, claimed_at, completed_at) \
         VALUES ($1, (SELECT user_id FROM web_credentials WHERE email = 'budi@logs.test'), 'planning', 'coding', 'a wish', 'failed', 'the model refused', now(), now())",
    )
    .bind(chat)
    .execute(&pool)
    .await
    .unwrap();
    let found = entries(&app, "/api/admin/logs/turns?problems=true&q=budi@logs", &admin).await;
    assert_eq!(found.len(), 1);
    assert_eq!((found[0]["lane"].as_str(), found[0]["error"].as_str(), found[0]["person_email"].as_str()), (Some("background"), Some("the model refused"), Some("budi@logs.test")));
    assert_eq!(found[0]["crew"], json!(["coding"]));
    assert!(!found[0].to_string().contains("wish"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn carrying_on_after_an_approval_is_a_turn_too(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, _, chat, _) = two_projects(&app).await;
    let message: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content) VALUES ($1, 'may I send a wish?') RETURNING id").bind(chat).fetch_one(&pool).await.unwrap();
    for (status, error) in [("failed", Some(format!("provider said no to key sk-ant-{}", "a1".repeat(12)))), ("completed", None)] {
        sqlx::query("INSERT INTO approval_resumes (message_id, decision, status, error, claimed_at, completed_at) VALUES ($1, 'approve', $2, $3, now() - interval '20 seconds', now() - interval '10 seconds')")
            .bind(message)
            .bind(status)
            .bind(error)
            .execute(&pool)
            .await
            .unwrap();
    }
    let found = entries(&app, "/api/admin/logs/turns?problems=true&q=roti", &admin).await;
    assert_eq!(found.len(), 1);
    assert_eq!((found[0]["lane"].as_str(), found[0]["ran_seconds"].as_i64()), (Some("approval"), Some(10)));
    let error = found[0]["error"].as_str().unwrap();
    assert!(error.starts_with("provider said no") && !error.contains("sk-ant"), "{error}");

    sqlx::query("DELETE FROM approval_resumes WHERE status = 'failed'").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO turn_problems (session_id, agent_type, kind, detail, created_at) VALUES ($1, 'coding', 'no_answer', 'nothing written', now() - interval '15 seconds'), ($1, 'coding', 'no_answer', 'another time', now() - interval '1 hour')")
        .bind(chat)
        .execute(&pool)
        .await
        .unwrap();
    let found = entries(&app, "/api/admin/logs/turns?problems=true", &admin).await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["problems"].as_array().unwrap().len(), 1, "only what happened while it ran");
    assert_eq!(found[0]["problems"][0]["detail"], "nothing written");
    assert!(!json!(found).to_string().contains("wish"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn builds_are_the_commands_run_and_the_build_step_of_a_publish(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, bakery, _, cafe) = two_projects(&app).await;
    sqlx::query(
        "INSERT INTO project_runs (project_id, command, args, status, exit_code, output, ran_in_sandbox, created_at, started_at, finished_at) \
         VALUES ($1, 'npm', '[\"run\", \"build\"]', 'failed', 1, $2, true, now() - interval '1 hour', now() - interval '70 seconds', now() - interval '10 seconds')",
    )
    .bind(bakery)
    .bind(format!("{}the end https://db.test/x?token=secret", "x".repeat(9000)))
    .execute(&pool)
    .await
    .unwrap();
    publish(&pool, bakery, "failed", Some(failed_in("build"))).await;
    publish(&pool, cafe, "failed", Some(failed_in("deploy"))).await;

    let all = entries(&app, "/api/admin/logs/builds", &admin).await;
    assert_eq!(all.len(), 3);
    let run = all.iter().find(|e| e["kind"] == "command").unwrap();
    assert_eq!((run["command"].as_str(), run["status"].as_str(), run["exit_code"].as_i64(), run["seconds"].as_i64()), (Some("npm run build"), Some("failed"), Some(1), Some(60)));
    assert_eq!(run["runner"], "sandbox");
    let output = run["output"].as_str().unwrap();
    assert!(output.contains("the end") && output.len() < 5000 && !output.contains("secret"), "the end of it, without secrets");

    let broken = all.iter().find(|e| e["kind"] == "publish" && e["project_name"] == "roti-pagi").unwrap();
    assert_eq!((broken["status"].as_str(), broken["runner"].as_str(), broken["error"].as_str()), (Some("failed"), Some("shipyard"), Some("the build stopped")));
    let output = broken["output"].as_str().unwrap();
    assert!(output.contains("line one") && !output.contains("secret"), "{output}");
    let built = all.iter().find(|e| e["project_name"] == "warung-kopi").unwrap();
    assert_eq!((built["status"].as_str(), built["error"].as_str(), built["output"].as_str()), (Some("done"), None, None), "it built; the deployment failed");

    assert_eq!(entries(&app, "/api/admin/logs/builds?problems=true", &admin).await.len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deployment_says_where_it_stopped(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, bakery, _, cafe) = two_projects(&app).await;
    publish(&pool, cafe, "succeeded", None).await;
    publish(&pool, bakery, "failed", Some(failed_in("deploy"))).await;

    let all = entries(&app, "/api/admin/logs/deployments", &admin).await;
    assert_eq!(all.len(), 2);
    let failed = entries(&app, "/api/admin/logs/deployments?problems=true", &admin).await;
    assert_eq!(failed.len(), 1);
    let one = &failed[0];
    assert_eq!((one["provider"].as_str(), one["environment"].as_str(), one["phase"].as_str(), one["step"].as_str()), (Some("cloud_run"), Some("production"), Some("deploy"), Some("npm run build")));
    assert_eq!((one["error"].as_str(), one["seconds"].as_i64(), one["rollback"].as_bool()), (Some("the deploy stopped"), Some(90), Some(false)));
    let output = one["output"].as_str().unwrap();
    assert!(output.contains("line one") && output.contains("app: crashed") && !output.contains("secret"), "{output}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn long_logs_come_a_page_at_a_time(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, bakery, _, _) = two_projects(&app).await;
    for _ in 0..26 {
        publish(&pool, bakery, "succeeded", None).await;
    }
    let (_, first) = app.get("/api/admin/logs/deployments", &admin).await;
    assert_eq!((first["entries"].as_array().unwrap().len(), first["page"].as_i64(), first["more"].as_bool()), (25, Some(1), Some(true)));
    let (_, second) = app.get("/api/admin/logs/deployments?page=2", &admin).await;
    assert_eq!((second["entries"].as_array().unwrap().len(), second["page"].as_i64(), second["more"].as_bool()), (1, Some(2), Some(false)));
    let (_, literal) = app.get("/api/admin/logs/deployments?q=%25", &admin).await;
    assert_eq!(literal["entries"].as_array().unwrap().len(), 0, "a percent sign is only a character");
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_log_can_show_one_project(pool: PgPool) {
    let app = App::new(pool.clone());
    let (admin, bakery, chat, cafe) = two_projects(&app).await;
    for project in [bakery, cafe] {
        sqlx::query("INSERT INTO project_sandboxes (project_id, provider) VALUES ($1, 'fly')").bind(project).execute(&pool).await.unwrap();
        let mut conn = pool.acquire().await.unwrap();
        sandbox_store::set_state(&mut conn, project, State::Starting, None).await.unwrap();
        sqlx::query("INSERT INTO project_runs (project_id, command, args, status) VALUES ($1, 'npm', '[]', 'done')").bind(project).execute(&pool).await.unwrap();
        publish(&pool, project, "succeeded", None).await;
    }
    let filed: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, channel, chat_id, in_project_id) SELECT org_id, channel, 'filed-chat', $2 FROM sessions WHERE id = $1 RETURNING id",
    )
    .bind(chat)
    .bind(bakery)
    .fetch_one(&pool)
    .await
    .unwrap();
    for session in [chat, filed] {
        sqlx::query("INSERT INTO turn_jobs (session_id, sender_channel_identity_id, text) VALUES ($1, gen_random_uuid(), 'hi')").bind(session).execute(&pool).await.unwrap();
    }

    for path in LOGS {
        let all = entries(&app, path, &admin).await;
        let only = entries(&app, &format!("{path}?project={bakery}"), &admin).await;
        assert!(!only.is_empty(), "{path}");
        assert!(only.iter().all(|e| e["project_id"] == json!(bakery) && e["project_name"] == "roti-pagi"), "{path}: {only:?}");
        assert!(only.len() < all.len() || path.ends_with("turns"), "{path}");
    }
    assert_eq!(entries(&app, &format!("/api/admin/logs/turns?project={bakery}"), &admin).await.len(), 2, "a chat filed in the project counts as the project's");
    assert!(entries(&app, &format!("/api/admin/logs/turns?project={cafe}"), &admin).await.is_empty());
    assert_eq!(app.get("/api/admin/logs/turns?project=nope", &admin).await.0, StatusCode::BAD_REQUEST);
}
