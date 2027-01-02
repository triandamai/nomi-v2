//! The production database an operator registers for an app, and the app's own migrations run on
//! it before a publish. The database of each test stands in for the app's.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use nomi_server::app_database::{self, MigrationError};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";

fn state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: JWT_SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: nomi_test_support::test_project_storage(),
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

/// The address of `database` on the test server, with a query to look for in answers.
fn address(database: &str) -> String {
    let mut url = reqwest::Url::parse(&std::env::var("DATABASE_URL").unwrap()).unwrap();
    url.set_path(database);
    url.set_query(Some("application_name=hunter2"));
    url.to_string()
}

async fn this_database(pool: &PgPool) -> String {
    let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await.unwrap();
    address(&name)
}

async fn call(router: &axum::Router, verb: &str, uri: &str, token: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json");
    let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
    let answer = router.clone().oneshot(request.body(body).unwrap()).await.unwrap();
    let status = answer.status();
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_else(|_| json!(String::from_utf8_lossy(&bytes))))
}

async fn sign_in(router: &axum::Router, pool: &PgPool, email: &str, operator: bool) -> (String, Uuid) {
    let account = json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": "Kopi" } });
    call(router, "POST", "/api/auth/register", "", Some(account)).await;
    let user: Uuid = sqlx::query_scalar(
        "UPDATE users SET is_platform_admin = $2 WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1) RETURNING id",
    )
    .bind(email)
    .bind(operator)
    .fetch_one(pool)
    .await
    .unwrap();
    let (_, body) = call(router, "POST", "/api/auth/login", "", Some(json!({ "email": email, "password": "correct-password" }))).await;
    (body["access_token"].as_str().unwrap().to_string(), user)
}

async fn project(pool: &PgPool, user: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar(
        "WITH s AS (INSERT INTO sessions (org_id, user_id, channel, chat_id) \
                    SELECT org_id, user_id, 'web', gen_random_uuid()::text FROM memberships WHERE user_id = $1 LIMIT 1 RETURNING id, org_id) \
         INSERT INTO projects (user_id, org_id, session_id, name, stack) SELECT $1, org_id, id, $2, 'sveltekit' FROM s RETURNING id",
    )
    .bind(user)
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_operator_registers_one_database_per_app_and_nobody_reads_it_back(pool: PgPool) {
    let state = state(pool.clone());
    let router = build_router(state.clone());
    let (token, user) = sign_in(&router, &pool, "operator@nomi.test", true).await;
    let (member, _) = sign_in(&router, &pool, "member@nomi.test", false).await;
    let (kopi, teh) = (project(&pool, user, "Kopi").await, project(&pool, user, "Teh").await);
    let ours = this_database(&pool).await;
    let at = |project: Uuid| format!("/api/admin/projects/{project}/databases/production");
    let body = json!({ "resource": "sumopod-db-42", "pooler_url": ours, "direct_url": ours });

    let (status, _) = call(&router, "PUT", &at(kopi), &member, Some(body.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(&router, "PUT", &at(Uuid::new_v4()), &token, Some(body.clone())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, saved) = call(&router, "PUT", &at(kopi), &token, Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["resource"], "sumopod-db-42");
    assert_eq!(saved["project_name"], "Kopi");
    let (status, list) = call(&router, "GET", "/api/admin/databases", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["databases"].as_array().unwrap().len(), 1);
    for answer in [&saved, &list] {
        assert!(!answer.to_string().contains("hunter2") && !answer.to_string().contains("postgres://"), "{answer}");
    }
    let kept: Vec<u8> = sqlx::query_scalar("SELECT direct_url_encrypted FROM project_databases").fetch_one(&pool).await.unwrap();
    assert!(!String::from_utf8_lossy(&kept).contains("hunter2"), "it's encrypted where it's kept");

    let (status, why) = call(&router, "PUT", &at(teh), &token, Some(body.clone())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{why}");
    let (status, _) = call(&router, "PUT", &at(kopi), &token, Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK, "the same app may save it again, after a password change");

    let found = app_database::connection(&pool, &state.settings_key, kopi, "production").await.unwrap().unwrap();
    assert_eq!((found.pooler_url.as_str(), found.direct_url.as_str()), (ours.as_str(), ours.as_str()));
    assert!(!format!("{found:?}").contains("hunter2"));
    let staging = app_database::connection(&pool, &state.settings_key, kopi, "staging").await.unwrap();
    assert!(staging.is_none(), "production's is for production only");

    let (status, _) = call(&router, "DELETE", &at(kopi), &token, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&router, "PUT", &at(teh), &token, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "free for another app once it's removed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_database_that_cant_be_an_apps_own_is_refused(pool: PgPool) {
    let state = state(pool.clone());
    let router = build_router(state.clone());
    let (token, user) = sign_in(&router, &pool, "operator@nomi.test", true).await;
    let at = format!("/api/admin/projects/{}/databases/production", project(&pool, user, "Kopi").await);
    let ours = this_database(&pool).await;
    let put = |pooler: String, direct: String| {
        let (router, token, at) = (router.clone(), token.clone(), at.clone());
        async move {
            let body = json!({ "resource": "db", "pooler_url": pooler, "direct_url": direct });
            call(&router, "PUT", &at, &token, Some(body)).await
        }
    };

    for bad in ["", "mysql://u:p@h/db", "postgres://h", "postgres://u:p@h/", "not a url"] {
        let (status, _) = put(ours.clone(), bad.to_string()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    let (status, why) = put(ours.clone(), address("postgres")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "two different databases: {why}");
    let workspaces = address("nomi_dev_0123456789abcdef01234567");
    let (status, why) = put(workspaces.clone(), workspaces).await;
    assert_eq!(status, StatusCode::CONFLICT, "a workspace's development database is nobody's production: {why}");
    let nowhere = "postgres://u:hunter2@127.0.0.1:1/db".to_string();
    let (status, why) = put(nowhere.clone(), nowhere).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!why.to_string().contains("hunter2") && !why.to_string().contains("127.0.0.1"), "{why}");

    let shared = json!({ "values": { "dev_direct_url": ours } });
    let (status, _) = call(&router, "PUT", "/api/admin/configuration/sumopod", &token, Some(shared)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, why) = put(ours.clone(), ours).await;
    assert_eq!(status, StatusCode::CONFLICT, "the shared development database is nobody's production: {why}");

    let prod = address("postgres");
    let (status, _) = call(&router, "PUT", "/api/admin/configuration/sumopod", &token, Some(json!({ "values": { "prod_direct_url": prod } }))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, why) = put(prod.clone(), prod).await;
    assert_eq!(status, StatusCode::CONFLICT, "nor is the administrator's database in production one app's: {why}");
}

fn migrations(names: &[(&str, i64, &str)]) -> Vec<(String, Vec<u8>)> {
    let entries: Vec<Value> = names
        .iter()
        .enumerate()
        .map(|(idx, (tag, when, _))| json!({ "idx": idx, "version": "7", "when": when, "tag": tag, "breakpoints": true }))
        .collect();
    let journal = json!({ "version": "7", "dialect": "postgresql", "entries": entries });
    let mut files = vec![("drizzle/meta/_journal.json".to_string(), journal.to_string().into_bytes())];
    files.extend(names.iter().map(|(tag, _, sql)| (format!("drizzle/{tag}.sql"), sql.as_bytes().to_vec())));
    files
}

const FIRST: (&str, i64, &str) =
    ("0000_orders", 1000, "CREATE TABLE orders (id int);\n--> statement-breakpoint\nINSERT INTO orders VALUES (1);");
const SECOND: (&str, i64, &str) = ("0001_paid", 2000, "ALTER TABLE orders ADD COLUMN paid boolean DEFAULT false;");

#[sqlx::test]
async fn new_migrations_run_once_and_are_recorded_the_way_drizzle_does(pool: PgPool) {
    let url = this_database(&pool).await;
    assert_eq!(app_database::migrate(&url, &migrations(&[FIRST])).await.unwrap(), 1);
    assert_eq!(app_database::migrate(&url, &migrations(&[FIRST])).await.unwrap(), 0);
    assert_eq!(app_database::migrate(&url, &migrations(&[FIRST, SECOND])).await.unwrap(), 1);
    let orders: i64 = sqlx::query_scalar("SELECT count(*) FROM orders WHERE NOT paid").fetch_one(&pool).await.unwrap();
    assert_eq!(orders, 1);
    let recorded: Vec<(String, i64)> = sqlx::query_as("SELECT hash, created_at FROM drizzle.__drizzle_migrations ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(recorded.iter().map(|(_, when)| *when).collect::<Vec<_>>(), [1000, 2000]);
    assert_eq!(recorded[0].0.len(), 64, "the SHA-256 of the file, as Drizzle's own migrator writes it");
    let none = [("package.json".to_string(), b"{}".to_vec())];
    assert_eq!(app_database::migrate(&url, &none).await.unwrap(), 0, "an app without migrations");
}

#[sqlx::test]
async fn publishes_at_the_same_time_run_a_migration_once(pool: PgPool) {
    let url = this_database(&pool).await;
    let files = migrations(&[FIRST]);
    let (a, b) = tokio::join!(app_database::migrate(&url, &files), app_database::migrate(&url, &files));
    assert_eq!(a.unwrap() + b.unwrap(), 1);
}

#[sqlx::test]
async fn a_migration_that_fails_leaves_the_database_as_it_was(pool: PgPool) {
    let url = this_database(&pool).await;
    let broken =
        ("0001_broken", 2000, "CREATE TABLE half (id int);\n--> statement-breakpoint\nALTER TABLE nowhere ADD COLUMN x int;");
    let failed = app_database::migrate(&url, &migrations(&[FIRST, broken])).await.unwrap_err();
    assert!(matches!(&failed, MigrationError::Failed { file, .. } if file == "drizzle/0001_broken.sql"), "{failed:?}");
    assert!(failed.to_string().contains("nowhere") && !failed.to_string().contains("hunter2"));
    let tables: i64 =
        sqlx::query_scalar("SELECT count(*) FROM information_schema.tables WHERE table_name IN ('orders', 'half')")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(tables, 0);
}

#[sqlx::test]
async fn migrations_that_dont_add_up_are_refused_before_anything_runs(pool: PgPool) {
    let url = this_database(&pool).await;
    let mut missing = migrations(&[FIRST, SECOND]);
    missing.pop();
    let mut unlisted = migrations(&[FIRST]);
    unlisted.push(("drizzle/0009_by_hand.sql".into(), b"DROP TABLE orders;".to_vec()));
    let no_journal = vec![("drizzle/0000_orders.sql".to_string(), b"CREATE TABLE orders (id int);".to_vec())];
    for files in [missing, unlisted, no_journal] {
        let refused = app_database::migrate(&url, &files).await.unwrap_err();
        assert!(matches!(refused, MigrationError::Files(_)), "{refused:?}");
    }
    let tables: i64 = sqlx::query_scalar("SELECT count(*) FROM information_schema.tables WHERE table_name = 'orders'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(tables, 0);
}
