use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nomi_agent_coding::interactor::WebContainerInteractor;
use nomi_agent_coding::CodingAgent;
use nomi_agent_core::{resolve_tool_batch, AgentRegistry, Db, SubAgent, ToolBatchOutcome, ToolOutcome};
use nomi_llm::{ContentBlock, ToolDefinition};
use nomi_storage::ProjectStore;
use serde_json::{json, Value};
use sqlx::{pool::PoolConnection, PgPool, Postgres};
use uuid::Uuid;
use wiremock::{matchers::any, Mock, MockServer, Request, ResponseTemplate};

const PAGE: &str = "src/routes/+page.svelte";
const UPLOAD_TAKES: Duration = Duration::from_millis(600);

#[derive(Clone, Default)]
struct Bucket {
    objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    asked: Arc<Mutex<Vec<(String, String, Instant)>>>,
    refuses: Arc<Mutex<Option<String>>>,
}

impl Bucket {
    async fn open(upload_takes: Duration) -> (Self, MockServer, ProjectStore) {
        let bucket = Self::default();
        let server = MockServer::start().await;
        let answering = bucket.clone();
        Mock::given(any()).respond_with(move |request: &Request| answering.answer(request, upload_takes)).mount(&server).await;
        let endpoint = server.uri();
        let s3 = nomi_storage::build_from(|field| match field {
            "bucket" => Some("nomi".to_string()),
            "access_key_id" | "secret_access_key" => Some("test".to_string()),
            "endpoint_url" => Some(endpoint.clone()),
            _ => None,
        })
        .await;
        (bucket, server, nomi_storage::build_project_store(s3))
    }

    fn answer(&self, request: &Request, upload_takes: Duration) -> ResponseTemplate {
        let (method, key) = (request.method.to_string(), request.url.path().to_string());
        self.asked.lock().unwrap().push((method.clone(), key.clone(), Instant::now()));
        if method == "PUT" {
            if self.refuses.lock().unwrap().as_ref().is_some_and(|name| key.ends_with(name.as_str())) {
                return ResponseTemplate::new(403);
            }
            self.objects.lock().unwrap().insert(key, request.body.clone());
            return ResponseTemplate::new(200).set_delay(upload_takes);
        }
        match self.objects.lock().unwrap().get(&key) {
            Some(body) => ResponseTemplate::new(200).set_body_bytes(body.clone()),
            None => ResponseTemplate::new(404).set_body_string("<Error><Code>NoSuchKey</Code></Error>"),
        }
    }

    fn forget_requests(&self) {
        self.asked.lock().unwrap().clear();
    }

    fn times(&self, method: &str) -> Vec<Instant> {
        self.asked.lock().unwrap().iter().filter(|(asked, ..)| asked == method).map(|(.., at)| *at).collect()
    }

    fn count(&self, method: &str) -> usize {
        self.times(method).len()
    }
}

struct Nomi;

#[async_trait::async_trait]
impl SubAgent for Nomi {
    fn agent_type(&self) -> Cow<'static, str> {
        "nomi".into()
    }
    fn system_prompt(&self) -> Cow<'static, str> {
        "".into()
    }
    fn tools(&self) -> Vec<ToolDefinition> {
        Vec::new()
    }
    async fn execute_tool(&self, _: &mut PoolConnection<Postgres>, _: Uuid, _: Uuid, _: Uuid, _: &str, _: Value) -> Result<ToolOutcome, String> {
        Err("Nomi changes no files".to_string())
    }
    fn intent_label(&self) -> Cow<'static, str> {
        "nomi".into()
    }
    fn intent_description(&self) -> Cow<'static, str> {
        "".into()
    }
    fn is_default(&self) -> bool {
        true
    }
}

struct App {
    pool: PgPool,
    storage: ProjectStore,
    user: Uuid,
    session: Uuid,
    project: Uuid,
}

impl App {
    async fn new(pool: &PgPool, storage: ProjectStore) -> Self {
        let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
        let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Toko') RETURNING id").fetch_one(pool).await.unwrap();
        let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id")
            .bind(org)
            .bind(user)
            .bind(Uuid::new_v4().to_string())
            .fetch_one(pool)
            .await
            .unwrap();
        let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Toko') RETURNING id")
            .bind(user)
            .bind(session)
            .fetch_one(pool)
            .await
            .unwrap();
        for tool in ["write_file", "edit_file"] {
            sqlx::query("INSERT INTO tool_permission_rules (user_id, tool_name, decision) VALUES ($1, $2, 'allow')").bind(user).bind(tool).execute(pool).await.unwrap();
        }
        Self { pool: pool.clone(), storage, user, session, project }
    }

    fn koda(&self) -> CodingAgent {
        CodingAgent::new(self.storage.clone()).with_code_interactor(Arc::new(WebContainerInteractor::new(self.pool.clone(), self.storage.clone())))
    }

    async fn write(&self, path: &str, content: &str) {
        let mut conn = self.pool.acquire().await.unwrap();
        let input = json!({"project_id": self.project, "path": path, "content": content});
        CodingAgent::new(self.storage.clone()).execute_tool(&mut conn, self.session, Uuid::new_v4(), self.user, "write_file", input).await.unwrap();
    }

    async fn batch(&self, calls: &[(&str, Value)]) -> Vec<(String, bool)> {
        let blocks: Vec<ContentBlock> = calls
            .iter()
            .enumerate()
            .map(|(n, (name, input))| {
                let mut input = input.clone();
                input["project_id"] = json!(self.project);
                ContentBlock::ToolUse { id: format!("t{n}"), name: name.to_string(), input, thought_signature: None }
            })
            .collect();
        let registry = AgentRegistry::new(vec![Box::new(Nomi), Box::new(self.koda())]);
        let outcome = resolve_tool_batch(&mut Db::new(&self.pool), None, None, None, None, &registry, &self.koda(), self.session, self.session, self.user, &blocks, &[], &[])
            .await
            .unwrap();
        let ToolBatchOutcome::Resolved(results) = outcome else { panic!("the calls run") };
        results
            .into_iter()
            .enumerate()
            .map(|(n, block)| match block {
                ContentBlock::ToolResult { tool_use_id, content, is_error } => {
                    assert_eq!(tool_use_id, format!("t{n}"), "each call gets its own answer, in order");
                    (content, is_error)
                }
                other => panic!("{other:?}"),
            })
            .collect()
    }

    async fn stored(&self, path: &str) -> Option<String> {
        self.storage.get_bytes(&nomi_agent_coding::project_file_key(self.project, path)).await.unwrap().map(|bytes| String::from_utf8(bytes).unwrap())
    }

    async fn files_version(&self) -> i64 {
        sqlx::query_scalar("SELECT files_version FROM projects WHERE id = $1").bind(self.project).fetch_one(&self.pool).await.unwrap()
    }
}

fn edit(path: &str, old: &str, new: &str) -> (&'static str, Value) {
    ("edit_file", json!({"path": path, "old_string": old, "new_string": new}))
}

fn write(path: &str, content: &str) -> (&'static str, Value) {
    ("write_file", json!({"path": path, "content": content}))
}

#[sqlx::test(migrations = "../../migrations")]
async fn replacing_a_file_reads_the_old_one_once(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write(PAGE, "<h1>Lama</h1>").await;
    bucket.forget_requests();

    app.write(PAGE, "<h1>Baru</h1>").await;

    assert_eq!((bucket.count("GET"), bucket.count("PUT")), (1, 2));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_file_is_saved_without_looking_for_an_old_one(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;

    app.write(PAGE, "<h1>Baru</h1>").await;

    assert_eq!(bucket.count("GET"), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn both_copies_of_a_file_upload_at_the_same_time(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(UPLOAD_TAKES).await;
    let app = App::new(&pool, storage).await;

    app.write(PAGE, "<h1>Baru</h1>").await;

    let uploads = bucket.times("PUT");
    assert_eq!(uploads.len(), 2);
    assert!(uploads[1] - uploads[0] < UPLOAD_TAKES / 2, "the second waited {:?}", uploads[1] - uploads[0]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn several_edits_to_one_file_are_one_save(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write(PAGE, "satu dua tiga").await;
    let before = app.files_version().await;
    bucket.forget_requests();

    let said = app.batch(&[edit(PAGE, "satu", "1"), edit(PAGE, "dua", "2"), edit(PAGE, "tiga", "3")]).await;

    assert!(said.iter().all(|(text, failed)| !failed && text.contains(PAGE)), "{said:?}");
    assert_eq!((bucket.count("GET"), bucket.count("PUT")), (1, 2));
    assert_eq!(app.stored(PAGE).await.as_deref(), Some("1 2 3"));
    assert_eq!(app.files_version().await, before + 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn several_new_files_upload_at_the_same_time(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(UPLOAD_TAKES).await;
    let app = App::new(&pool, storage).await;

    let said = app.batch(&[write("src/a.ts", "a"), write("src/b.ts", "b"), write("src/c.ts", "c")]).await;

    assert!(said.iter().all(|(_, failed)| !failed), "{said:?}");
    let uploads = bucket.times("PUT");
    assert_eq!(uploads.len(), 6);
    assert!(*uploads.last().unwrap() - uploads[0] < UPLOAD_TAKES / 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_change_in_a_group_shows_its_own_before_and_after(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write(PAGE, "satu dua").await;

    app.batch(&[edit(PAGE, "satu", "1"), edit(PAGE, "dua", "2")]).await;

    let cards: Vec<Value> = sqlx::query_scalar("SELECT content_blocks FROM messages WHERE session_id = $1 AND content_blocks IS NOT NULL ORDER BY created_at").bind(app.session).fetch_all(&pool).await.unwrap();
    let shown: Vec<(&str, &str)> = cards.iter().map(|card| (card[0]["previous_content"].as_str().unwrap(), card[0]["content"].as_str().unwrap())).collect();
    assert_eq!(shown, [("satu dua", "1 dua"), ("1 dua", "1 2")]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_edit_that_does_not_fit_leaves_the_others_saved(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write(PAGE, "satu dua").await;

    let said = app.batch(&[edit(PAGE, "satu", "1"), edit(PAGE, "tidak ada", "x"), edit(PAGE, "dua", "2")]).await;

    assert_eq!(said.iter().map(|(_, failed)| *failed).collect::<Vec<_>>(), [false, true, false], "{said:?}");
    assert!(said[1].0.contains("old_string isn't in"), "{said:?}");
    assert_eq!(app.stored(PAGE).await.as_deref(), Some("1 2"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_file_the_storage_refuses_fails_alone(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    *bucket.refuses.lock().unwrap() = Some("src/b.ts".to_string());

    let said = app.batch(&[write("src/a.ts", "a"), write("src/b.ts", "b"), write("src/c.ts", "c")]).await;

    assert_eq!(said.iter().map(|(_, failed)| *failed).collect::<Vec<_>>(), [false, true, false], "{said:?}");
    let listed: Vec<String> = sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 ORDER BY path").bind(app.project).fetch_all(&pool).await.unwrap();
    assert_eq!(listed, ["src/a.ts", "src/c.ts"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_change_the_person_denied_is_never_part_of_a_group(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    sqlx::query("UPDATE tool_permission_rules SET decision = 'deny' WHERE tool_name = 'edit_file'").execute(&pool).await.unwrap();

    let said = app.batch(&[write("src/a.ts", "a"), edit("src/a.ts", "a", "diubah"), write("src/b.ts", "b")]).await;

    assert_eq!(said.iter().map(|(_, failed)| *failed).collect::<Vec<_>>(), [false, true, false], "{said:?}");
    assert_eq!(app.stored("src/a.ts").await.as_deref(), Some("a"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_full_plan_keeps_what_fits_and_refuses_the_rest(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    sqlx::query("UPDATE plans SET max_storage_mb = 1").execute(&pool).await.unwrap();
    let big = "x".repeat(500 * 1024);

    let said = app.batch(&[write("a.txt", &big), write("b.txt", &big), write("c.txt", &big)]).await;

    assert_eq!(said.iter().map(|(_, failed)| *failed).collect::<Vec<_>>(), [false, false, true], "{said:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_read_between_two_saves_sees_only_the_first(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;

    let said = app.batch(&[write("src/a.ts", "pertama"), ("read_file", json!({"path": "src/a.ts"})), edit("src/a.ts", "pertama", "kedua")]).await;

    assert_eq!(said[1], ("pertama".to_string(), false));
    assert_eq!(app.stored("src/a.ts").await.as_deref(), Some("kedua"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn replacing_several_files_reads_each_old_one_once(pool: PgPool) {
    let (bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write("src/a.ts", "a").await;
    app.write("src/b.ts", "b").await;
    bucket.forget_requests();

    let mut conn = pool.acquire().await.unwrap();
    let input = json!({"project_id": app.project, "files": [{"path": "src/a.ts", "content": "a2"}, {"path": "src/b.ts", "content": "b2"}]});
    CodingAgent::new(app.storage.clone()).execute_tool(&mut conn, app.session, Uuid::new_v4(), app.user, "write_files", input).await.unwrap();

    assert_eq!((bucket.count("GET"), bucket.count("PUT")), (2, 4));
}

#[sqlx::test(migrations = "../../migrations")]
async fn calls_that_share_an_id_are_each_made_once(pool: PgPool) {
    let (_bucket, _server, storage) = Bucket::open(Duration::ZERO).await;
    let app = App::new(&pool, storage).await;
    app.write(PAGE, "a").await;
    let twice = |old: &str, new: &str| ContentBlock::ToolUse {
        id: "same".to_string(),
        name: "edit_file".to_string(),
        input: json!({"project_id": app.project, "path": PAGE, "old_string": old, "new_string": new}),
        thought_signature: None,
    };
    let registry = AgentRegistry::new(vec![Box::new(Nomi), Box::new(app.koda())]);

    let outcome = resolve_tool_batch(&mut Db::new(&pool), None, None, None, None, &registry, &app.koda(), app.session, app.session, app.user, &[twice("a", "ab"), twice("ab", "abc")], &[], &[])
        .await
        .unwrap();

    let ToolBatchOutcome::Resolved(results) = outcome else { panic!("the calls run") };
    assert!(results.iter().all(|result| matches!(result, ContentBlock::ToolResult { is_error: false, .. })), "{results:?}");
    assert_eq!(app.stored(PAGE).await.as_deref(), Some("abc"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_of_the_backend_are_saved_on_their_own(pool: PgPool) {
    let koda = App::new(&pool, nomi_test_support::test_project_storage()).await.koda();

    assert!(koda.goes_together("write_file", &json!({"path": PAGE})));
    for path in ["nomi/functions/bayar.ts", "nomi/backend.json", "nomi/migrations/0001_awal.sql"] {
        assert!(!koda.goes_together("write_file", &json!({"path": path})), "{path} is applied as it's saved");
    }
    assert!(!koda.goes_together("run_command", &json!({"command": "npm test"})));
}
