//! The development database a project's workspace works on: one of its own, with a login of its
//! own, on the shared server. The test server stands in for the shared one.

use crate::support;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use nomi_sandbox::{CreateSpec, ExecOutput, FakeProvider, SandboxId, SandboxProvider, Size, Ttl};
use nomi_server::sandbox_devserver::DevServerTiming;
use nomi_server::sandbox_steps::ServerSteps;
use nomi_server::sandbox_store as store;
use nomi_server::workspace_database;
use nomi_settings::config;
use nomi_storage::ProjectStore;
use nomi_test_support::TEST_SETTINGS_KEY;
use serde_json::json;
use sqlx::{Connection, Executor, PgConnection, PgPool};
use support::{App, Person};
use uuid::Uuid;

const KEEPS_DATA: &str = r#"{ "dependencies": { "drizzle-orm": "^0.45.4", "postgres": "^3.4.9" } }"#;
const NOWHERE: &str = "postgres://admin:pw@127.0.0.1:1/shared";

fn shared_server() -> String {
    std::env::var("DATABASE_URL").unwrap()
}

async fn set_shared(pool: &PgPool, user: Uuid, pooler: &str, direct: &str) {
    let changes = BTreeMap::from([
        ("dev_transaction_pooler_url".to_string(), pooler.to_string()),
        ("dev_direct_url".to_string(), direct.to_string()),
    ]);
    config::save(pool, &TEST_SETTINGS_KEY, &config::SUMOPOD, &changes, user).await.unwrap();
}

async fn project_with(app: &App, owner: &Person, name: &str, package: &str) -> Uuid {
    let project = app.project(owner, name).await.0;
    sqlx::query("UPDATE projects SET stack = 'sveltekit', backend = 'drizzle' WHERE id = $1").bind(project).execute(&app.pool).await.unwrap();
    let (status, body) = app.send("PUT", &format!("/api/projects/{project}/files/package.json"), owner, json!({ "content": package })).await;
    assert!(status.is_success(), "{body}");
    project
}

fn app_with(pool: &PgPool) -> (App, ProjectStore) {
    let state = support::state(pool.clone());
    let storage = state.project_storage.clone();
    (App::with_state(pool.clone(), state), storage)
}

async fn assigned(pool: &PgPool, storage: &ProjectStore, project: Uuid) -> Result<Option<String>, String> {
    workspace_database::assign(pool, storage, &TEST_SETTINGS_KEY, project).await.map(|found| found.map(|d| d.url().to_string()))
}

/// Deletes the projects and what they had on the shared server, which outlives the test's database.
async fn clean_up(pool: &PgPool, projects: &[Uuid]) {
    sqlx::query("DELETE FROM projects WHERE id = ANY($1)").bind(projects).execute(pool).await.unwrap();
    workspace_database::drop_orphans(pool, &TEST_SETTINGS_KEY).await.unwrap();
}

fn database_of(url: &str) -> String {
    reqwest::Url::parse(url).unwrap().path().trim_start_matches('/').to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_app_works_on_a_database_only_it_can_open(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, &shared_server(), &shared_server()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let teh = project_with(&app, &owner, "Teh", KEEPS_DATA).await;

    let (first, again) = tokio::join!(assigned(&pool, &storage, kopi), assigned(&pool, &storage, kopi));
    let (first, again) = (first.unwrap().unwrap(), again.unwrap().unwrap());
    assert_eq!(first, again, "asked twice at once, it's made once");
    let other = assigned(&pool, &storage, teh).await.unwrap().unwrap();
    assert_ne!(database_of(&first), database_of(&other));
    assert!(!first.contains(&kopi.to_string()) && !first.contains(&kopi.simple().to_string()), "others on the server can list its name");

    let mut kopis = PgConnection::connect(&first).await.unwrap();
    kopis.execute("CREATE TABLE \"public\".\"user\" (id int PRIMARY KEY); CREATE TABLE orders (by int REFERENCES \"public\".\"user\"(id)); CREATE SCHEMA drizzle").await.unwrap();
    let powers: (bool, bool, bool) = sqlx::query_as("SELECT rolsuper, rolcreatedb, rolcreaterole FROM pg_roles WHERE rolname = current_user").fetch_one(&mut kopis).await.unwrap();
    assert_eq!(powers, (false, false, false));
    kopis.close().await.unwrap();

    let mut into_other = reqwest::Url::parse(&first).unwrap();
    into_other.set_path(&database_of(&other));
    let refused = PgConnection::connect(into_other.as_str()).await.unwrap_err().to_string();
    assert!(refused.contains("permission denied"), "{refused}");

    let kept: Vec<u8> = sqlx::query_scalar("SELECT url_encrypted FROM workspace_databases WHERE project_id = $1").bind(kopi).fetch_one(&pool).await.unwrap();
    assert!(!String::from_utf8_lossy(&kept).contains("postgres"), "it's encrypted where it's kept");
    clean_up(&pool, &[kopi, teh]).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_an_app_that_talks_to_postgres_itself_gets_one(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    assert_eq!(assigned(&pool, &storage, kopi).await, Ok(None), "no shared server is set");

    set_shared(&pool, owner.id, NOWHERE, NOWHERE).await;
    let page = project_with(&app, &owner, "Page", r#"{ "dependencies": { "@libsql/client": "^0.18.0" } }"#).await;
    assert_eq!(assigned(&pool, &storage, page).await, Ok(None));
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(kopi).execute(&pool).await.unwrap();
    assert_eq!(assigned(&pool, &storage, kopi).await, Ok(None), "a Relay app has its own backend");
    sqlx::query("UPDATE projects SET backend = 'drizzle' WHERE id = $1").bind(kopi).execute(&pool).await.unwrap();
    let why = assigned(&pool, &storage, kopi).await.unwrap_err();
    assert!(!why.contains("127.0.0.1") && !why.contains("pw"), "{why}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_pooler_that_doesnt_know_the_new_login_is_left_out(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, NOWHERE, &shared_server()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let url = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    PgConnection::connect(&url).await.unwrap().close().await.unwrap();
    clean_up(&pool, &[kopi]).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_administrator_who_isnt_a_superuser_is_enough(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    let admin = format!("devdb_admin_{}", Uuid::new_v4().simple());
    pool.execute(format!("CREATE ROLE {admin} LOGIN CREATEDB CREATEROLE PASSWORD 'pw'").as_str()).await.unwrap();
    let mut url = reqwest::Url::parse(&shared_server()).unwrap();
    url.set_username(&admin).unwrap();
    url.set_password(Some("pw")).unwrap();
    set_shared(&pool, owner.id, url.as_str(), url.as_str()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let made = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    let mut kopis = PgConnection::connect(&made).await.unwrap();
    kopis.execute("CREATE TABLE orders (id int)").await.unwrap();
    sqlx::query("DELETE FROM projects WHERE id = $1").bind(kopi).execute(&pool).await.unwrap();
    assert_eq!(workspace_database::drop_orphans(&pool, &TEST_SETTINGS_KEY).await.unwrap(), 1);
    pool.execute(format!("DROP ROLE {admin}").as_str()).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deleted_projects_database_and_login_go_with_it(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, &shared_server(), &shared_server()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let url = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    let open = PgConnection::connect(&url).await.unwrap();
    assert_eq!(workspace_database::drop_orphans(&pool, &TEST_SETTINGS_KEY).await.unwrap(), 0, "its project is still there");

    sqlx::query("DELETE FROM projects WHERE id = $1").bind(kopi).execute(&pool).await.unwrap();
    set_shared(&pool, owner.id, NOWHERE, NOWHERE).await;
    assert_eq!(workspace_database::drop_orphans(&pool, &TEST_SETTINGS_KEY).await.unwrap(), 0);
    let waiting: i64 = sqlx::query_scalar("SELECT count(*) FROM workspace_databases").fetch_one(&pool).await.unwrap();
    assert_eq!(waiting, 1, "a server that doesn't answer, or isn't the one it's on, is asked again later");

    set_shared(&pool, owner.id, &shared_server(), &shared_server()).await;
    assert_eq!(workspace_database::drop_orphans(&pool, &TEST_SETTINGS_KEY).await.unwrap(), 1, "even with someone still connected");
    drop(open);
    let name = database_of(&url);
    let left: i64 = sqlx::query_scalar("SELECT (SELECT count(*) FROM pg_database WHERE datname = $1) + (SELECT count(*) FROM pg_roles WHERE rolname = $1)")
        .bind(&name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(workspace_database::drop_orphans(&pool, &TEST_SETTINGS_KEY).await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_shared_server_gets_a_new_database(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, &shared_server(), &shared_server()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let before = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    sqlx::query("UPDATE workspace_databases SET server = 'the-old-one:5432'").execute(&pool).await.unwrap();
    let after = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    assert_ne!(before, after, "a new password on the server that's set now");
    PgConnection::connect(&after).await.unwrap().close().await.unwrap();
    clean_up(&pool, &[kopi]).await;
}

struct Workspace {
    provider: Arc<FakeProvider>,
    steps: ServerSteps,
    sandbox: SandboxId,
}

async fn workspace(pool: &PgPool, storage: &ProjectStore, project: Uuid, on_shared: bool) -> Workspace {
    let provider = Arc::new(FakeProvider::new());
    let spec = CreateSpec { size: Size::Small, ttl: Ttl::ProviderDefault, from_snapshot: None, idempotency_key: "k".into(), labels: Default::default() };
    let sandbox = provider.create(spec).await.unwrap().id;
    let mut conn = pool.acquire().await.unwrap();
    store::want_running(&mut conn, project, "fly").await.unwrap();
    sqlx::query("UPDATE project_sandboxes SET sandbox_id = $2, state = 'running', synced_version = 1000 WHERE project_id = $1").bind(project).bind(&sandbox.0).execute(&mut *conn).await.unwrap();
    provider.on_exec("curl", ExecOutput { exit_code: Some(0), stdout: "200".into(), stderr: String::new() });
    let steps = ServerSteps::new(pool.clone(), storage.clone(), provider.clone())
        .with_devserver_timing(DevServerTiming { ready_timeout: Duration::from_secs(5), poll_interval: Duration::from_millis(10) })
        .with_relay_access(Some(TEST_SETTINGS_KEY), reqwest::Client::new())
        .with_development_databases(on_shared);
    Workspace { provider, steps, sandbox }
}

impl Workspace {
    fn started(&self) -> String {
        self.provider.calls().into_iter().filter(|c| c.starts_with("exec_detached")).last().unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_running_app_gets_the_address_and_kodas_commands_dont(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, &shared_server(), &shared_server()).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let url = assigned(&pool, &storage, kopi).await.unwrap().unwrap();
    let password = reqwest::Url::parse(&url).unwrap().password().unwrap().to_string();

    let elsewhere = workspace(&pool, &storage, kopi, false).await;
    elsewhere.steps.ensure_dev_server(kopi, &elsewhere.sandbox).await.unwrap();
    assert!(!elsewhere.started().contains("DATABASE_URL"), "only private workspaces get one");

    let w = workspace(&pool, &storage, kopi, true).await;
    w.provider.set_process_logs(&format!("connected to {url}\n"), &format!("login {password}\n"));
    w.steps.ensure_dev_server(kopi, &w.sandbox).await.unwrap();
    assert!(w.started().contains(&format!("DATABASE_URL='{url}'")));
    let log: String = sqlx::query_scalar("SELECT log_tail FROM project_sandboxes WHERE project_id = $1").bind(kopi).fetch_one(&pool).await.unwrap();
    assert!(log.contains("connected to") && !log.contains(&password), "{log}");

    let run: Uuid = sqlx::query_scalar("INSERT INTO project_runs (project_id, command, args) VALUES ($1, 'node', '[\"seek.js\"]') RETURNING id").bind(kopi).fetch_one(&pool).await.unwrap();
    w.provider.on_exec("seek.js", ExecOutput { exit_code: Some(0), stdout: format!("found {url} and {password}"), stderr: String::new() });
    w.steps.execute_pending(kopi, &w.sandbox).await;
    let output: String = sqlx::query_scalar("SELECT output FROM project_runs WHERE id = $1").bind(run).fetch_one(&pool).await.unwrap();
    assert!(output.starts_with("found ") && !output.contains(&password), "{output}");
    assert!(w.provider.calls().iter().filter(|c| c.contains("seek.js")).all(|c| !c.contains("DATABASE_URL")));
    clean_up(&pool, &[kopi]).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_shared_server_that_doesnt_answer_doesnt_stop_the_preview(pool: PgPool) {
    let (app, storage) = app_with(&pool);
    let owner = app.person("ana@devdb.test").await;
    set_shared(&pool, owner.id, NOWHERE, NOWHERE).await;
    let kopi = project_with(&app, &owner, "Kopi", KEEPS_DATA).await;
    let w = workspace(&pool, &storage, kopi, true).await;
    w.steps.ensure_dev_server(kopi, &w.sandbox).await.unwrap();
    assert!(!w.started().contains("DATABASE_URL"));
    let log: String = sqlx::query_scalar("SELECT log_tail FROM project_sandboxes WHERE project_id = $1").bind(kopi).fetch_one(&pool).await.unwrap();
    assert!(log.contains("development database"), "Koda and the person can see why the data is temporary: {log}");
}
