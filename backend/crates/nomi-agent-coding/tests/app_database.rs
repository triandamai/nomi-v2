use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::{project_file_key, scaffolds::seed_project, write_files, CodingAgent};
use nomi_agent_core::relay_ops::{ProjectFile, RelayEnv, RelayOps, APPLY_MIGRATIONS_TOOL_NAME, RELAY_TOOL_NAMES};
use nomi_agent_core::SubAgent;
use nomi_storage::ProjectStore;
use nomi_test_support::test_project_storage;

#[derive(Default)]
struct FakeRelay {
    missing: bool,
    fails: bool,
    made: Mutex<Vec<Uuid>>,
}

#[async_trait]
impl RelayOps for FakeRelay {
    async fn is_available(&self) -> bool {
        !self.missing
    }
    async fn ensure_backend(&self, _: Uuid, project_id: Uuid) -> Result<Uuid, String> {
        if self.fails {
            return Err("Relay couldn't be reached".into());
        }
        self.made.lock().unwrap().push(project_id);
        Ok(Uuid::new_v4())
    }
    async fn apply_migrations(&self, _: Uuid, _: Uuid, _: RelayEnv, _: &[ProjectFile]) -> Result<String, String> {
        unimplemented!()
    }
    async fn describe_backend(&self, _: Uuid, _: Uuid, _: RelayEnv) -> Result<String, String> {
        unimplemented!()
    }
    async fn deploy_functions(&self, _: Uuid, _: Uuid, _: RelayEnv, _: &[ProjectFile], _: &Value) -> Result<String, String> {
        unimplemented!()
    }
    async fn types(&self, _: Uuid, _: Uuid, _: RelayEnv) -> Result<String, String> {
        unimplemented!()
    }
}

struct App {
    pool: PgPool,
    koda: CodingAgent,
    relay: Arc<FakeRelay>,
    storage: ProjectStore,
    user: Uuid,
    session: Uuid,
    project: Uuid,
}

impl App {
    async fn new(pool: &PgPool, relay: FakeRelay) -> App {
        Self::ordered(pool, relay, "build_first").await
    }

    async fn ordered(pool: &PgPool, relay: FakeRelay, order: &str) -> App {
        let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
        let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Warung Budi') RETURNING id").fetch_one(pool).await.unwrap();
        let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', gen_random_uuid()::text) RETURNING id")
            .bind(org)
            .bind(user)
            .fetch_one(pool)
            .await
            .unwrap();
        let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, build_order) VALUES ($1, $2, $3, 'Bikin web kasir', $4) RETURNING id")
            .bind(user)
            .bind(session)
            .bind(org)
            .bind(order)
            .fetch_one(pool)
            .await
            .unwrap();
        let storage = test_project_storage();
        seed_project(&mut pool.acquire().await.unwrap(), &storage, project, "sveltekit").await.unwrap();
        let relay = Arc::new(relay);
        let koda = CodingAgent::new(storage.clone()).with_relay_ops(relay.clone());
        App { pool: pool.clone(), koda, relay, storage, user, session, project }
    }

    async fn uses(&self, name: &str, input: Value) -> String {
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.execute_tool(&mut conn, self.session, Uuid::new_v4(), self.user, name, input).await.unwrap().display_text
    }

    async fn named(&self, needs_database: bool) -> String {
        self.uses("rename_project", json!({ "name": "Kasir Warung", "needs_database": needs_database })).await
    }

    async fn writes(&self, path: &str, content: &str) {
        let mut conn = self.pool.acquire().await.unwrap();
        write_files(&mut conn, &self.storage, self.user, json!({ "project_id": self.project, "files": [{ "path": path, "content": content }] })).await.unwrap();
    }

    async fn reads(&self, path: &str) -> Option<String> {
        self.storage.get_object(&project_file_key(self.project, path)).await.unwrap()
    }

    async fn backend(&self) -> (String, Option<String>, i64) {
        sqlx::query_as("SELECT backend, template, files_version FROM projects WHERE id = $1").bind(self.project).fetch_one(&self.pool).await.unwrap()
    }

    async fn offered(&self) -> Vec<String> {
        let mut conn = self.pool.acquire().await.unwrap();
        self.koda.chat_tools(&mut conn, self.session, self.user, &[]).await.into_iter().map(|t| t.name).collect()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_saves_data_gets_its_database_when_it_is_named(pool: PgPool) {
    let app = App::new(&pool, FakeRelay::default()).await;
    let before = app.backend().await;

    let said = app.named(true).await;

    let after = app.backend().await;
    assert_eq!((after.0.as_str(), after.1.as_deref()), ("relay", Some("sveltekit-relay")));
    assert!(after.2 > before.2, "a preview that is already open picks the new files up");
    assert_eq!(*app.relay.made.lock().unwrap(), [app.project]);
    assert!(app.reads("src/lib/nomi.ts").await.is_some() && app.reads("nomi/backend.json").await.is_some());
    assert!(app.reads("package.json").await.unwrap().contains("\"nomi-relay\""));
    assert!(app.reads("src/env.ts").await.unwrap().contains("PUBLIC_NOMI_URL"));
    assert!(said.contains("Kasir Warung") && said.contains("relay guide"), "{said}");
    let name: String = sqlx::query_scalar("SELECT name FROM projects WHERE id = $1").bind(app.project).fetch_one(&pool).await.unwrap();
    assert_eq!(name, "Kasir Warung");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_site_that_saves_nothing_gets_no_database(pool: PgPool) {
    let app = App::new(&pool, FakeRelay::default()).await;
    app.named(false).await;
    app.uses("rename_project", json!({ "name": "Kedai Budi" })).await;
    assert_eq!(app.backend().await.0, "drizzle");
    assert!(app.relay.made.lock().unwrap().is_empty());
    assert!(app.reads("src/lib/nomi.ts").await.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn adding_the_database_later_keeps_what_koda_already_wrote(pool: PgPool) {
    let app = App::new(&pool, FakeRelay::default()).await;
    let package = app.reads("package.json").await.unwrap().replace("\"private\": true", "\"private\": true,\n\t\"description\": \"Kasir\"");
    app.writes("package.json", &package).await;
    app.writes("src/env.ts", "export const variables = {};\n").await;
    app.writes("src/routes/+page.svelte", "<h1>Kasir Warung Budi</h1>").await;

    let said = app.named(true).await;

    assert_eq!(app.reads("src/routes/+page.svelte").await.unwrap(), "<h1>Kasir Warung Budi</h1>");
    let package: Value = serde_json::from_str(&app.reads("package.json").await.unwrap()).unwrap();
    assert_eq!((package["description"].as_str(), package["dependencies"]["nomi-relay"].is_string()), (Some("Kasir"), true));
    assert_eq!(app.reads("src/env.ts").await.unwrap(), "export const variables = {};\n");
    assert!(said.contains("src/env.ts") && said.contains("PUBLIC_NOMI_URL"), "he is told what is left to add: {said}");
    assert_eq!(app.backend().await.0, "relay");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_with_its_own_database_code_keeps_it(pool: PgPool) {
    let app = App::new(&pool, FakeRelay::default()).await;
    app.writes("drizzle.config.ts", "export default {};").await;
    let said = app.named(true).await;
    assert_eq!(app.backend().await.0, "drizzle");
    assert!(app.relay.made.lock().unwrap().is_empty());
    assert!(said.contains("keeps"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_database_here_koda_builds_on_without_asking(pool: PgPool) {
    for relay in [FakeRelay { missing: true, ..Default::default() }, FakeRelay { fails: true, ..Default::default() }] {
        let app = App::new(&pool, relay).await;
        let said = app.named(true).await;
        assert_eq!(app.backend().await.0, "drizzle");
        assert!(app.reads("src/lib/nomi.ts").await.is_none());
        assert!(said.contains("database guide"), "{said}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_a_build_first_app_can_switch_its_database_on(pool: PgPool) {
    let app = App::ordered(&pool, FakeRelay::default(), "relay").await;
    app.named(true).await;
    assert_eq!(app.backend().await.0, "drizzle");
    assert!(!app.offered().await.contains(&APPLY_MIGRATIONS_TOOL_NAME.to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_database_tools_are_there_from_the_first_step(pool: PgPool) {
    let ready = App::new(&pool, FakeRelay::default()).await;
    let offered = ready.offered().await;
    assert!(RELAY_TOOL_NAMES.iter().all(|name| offered.contains(&name.to_string())), "{offered:?}");
    ready.named(true).await;
    let still = ready.offered().await;
    assert_eq!(still.iter().filter(|name| *name == APPLY_MIGRATIONS_TOOL_NAME).count(), 1, "{still:?}");

    let without = App::new(&pool, FakeRelay { missing: true, ..Default::default() }).await;
    assert!(!without.offered().await.contains(&APPLY_MIGRATIONS_TOOL_NAME.to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_database_guide_points_at_the_one_that_is_ready(pool: PgPool) {
    let ready = App::new(&pool, FakeRelay::default()).await;
    let guide = ready.uses("read_guide", json!({ "topic": "database" })).await;
    assert!(guide.starts_with("This Nomi has a database ready") && guide.contains("needs_database"), "{}", &guide[..200]);
    assert!(!ready.uses("read_guide", json!({ "topic": "components" })).await.contains("needs_database"));

    let without = App::new(&pool, FakeRelay { missing: true, ..Default::default() }).await;
    assert!(!without.uses("read_guide", json!({ "topic": "database" })).await.contains("needs_database"));
}
