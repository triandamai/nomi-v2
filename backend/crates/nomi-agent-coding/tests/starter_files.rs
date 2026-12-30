use nomi_agent_coding::{project_file_key, scaffolds::{ensure_seeded, seed_project_with_options}, CodingAgent};
use nomi_agent_core::SubAgent;
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};
use nomi_storage::ProjectStore;
use nomi_test_support::test_project_storage;
use sqlx::PgPool;
use std::time::{Duration, Instant};
use uuid::Uuid;
use wiremock::{matchers::method, Mock, MockServer, ResponseTemplate};

struct Seeded {
    user_id: Uuid,
    session_id: Uuid,
    project_id: Uuid,
}

async fn project(pool: &PgPool, stack: &str, kind: &str) -> Seeded {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Warung Ibu Sri') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id")
        .bind(org_id)
        .bind(user_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name, stack, kind) VALUES ($1, $2, 'Kasir', $3, $4) RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .bind(stack)
        .bind(kind)
        .fetch_one(pool)
        .await
        .unwrap();
    Seeded { user_id, session_id, project_id }
}

async fn paths(pool: &PgPool, project_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT path FROM project_files WHERE project_id = $1 ORDER BY path").bind(project_id).fetch_all(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn seeding_twice_changes_nothing(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let storage = test_project_storage();
    let mut conn = pool.acquire().await.unwrap();

    assert_eq!(ensure_seeded(&mut conn, &storage, seeded.project_id).await, Ok(true));
    let first = paths(&pool, seeded.project_id).await;
    assert!(first.contains(&"package.json".to_string()) && first.contains(&"src/routes/+page.svelte".to_string()), "{first:?}");
    let before: (i64, i64, Option<String>) = sqlx::query_as("SELECT version, files_version, template FROM projects WHERE id = $1").bind(seeded.project_id).fetch_one(&pool).await.unwrap();
    assert_eq!((before.0, before.2.as_deref()), (0, Some("sveltekit")), "starter files are not a version of the app");
    assert!(before.1 > 0, "a preview that already looked picks them up");

    assert_eq!(ensure_seeded(&mut conn, &storage, seeded.project_id).await, Ok(false));
    let after: (i64, i64, Option<String>) = sqlx::query_as("SELECT version, files_version, template FROM projects WHERE id = $1").bind(seeded.project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(after, before);
    assert_eq!(paths(&pool, seeded.project_id).await, first);
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_koda_wrote_are_never_overwritten(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let storage = test_project_storage();
    let mut conn = pool.acquire().await.unwrap();
    let agent = CodingAgent::new(storage.clone());
    let page = serde_json::json!({"project_id": seeded.project_id, "path": "src/routes/+page.svelte", "content": "<h1>Kasir Ibu Sri</h1>"});
    agent.execute_tool(&mut conn, seeded.session_id, Uuid::new_v4(), seeded.user_id, "write_file", page).await.unwrap();

    assert_eq!(ensure_seeded(&mut conn, &storage, seeded.project_id).await, Ok(false));
    assert_eq!(paths(&pool, seeded.project_id).await, ["src/routes/+page.svelte"]);
    let kept = storage.get_bytes(&project_file_key(seeded.project_id, "src/routes/+page.svelte")).await.unwrap().unwrap();
    assert_eq!(kept, b"<h1>Kasir Ibu Sri</h1>");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_starter_fits_what_the_project_is_built_with(pool: PgPool) {
    let storage = test_project_storage();
    let mut conn = pool.acquire().await.unwrap();

    let relay = project(&pool, "sveltekit", "web").await;
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(relay.project_id).execute(&pool).await.unwrap();
    assert_eq!(ensure_seeded(&mut conn, &storage, relay.project_id).await, Ok(true));
    assert!(paths(&pool, relay.project_id).await.contains(&"src/lib/nomi.ts".to_string()));

    let demo = project(&pool, "static", "web").await;
    assert_eq!(ensure_seeded(&mut conn, &storage, demo.project_id).await, Ok(true));
    let files = paths(&pool, demo.project_id).await;
    assert!(files.contains(&"index.html".to_string()), "{files:?}");
    assert!(!files.contains(&"package.json".to_string()), "a demo is plain files, nothing to install");

    let deck = project(&pool, "sveltekit", "presentation").await;
    assert_eq!(ensure_seeded(&mut conn, &storage, deck.project_id).await, Ok(false), "Sora's decks have no starter");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_started_in_a_chat_has_starter_files_before_kodas_first_step(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let agent = CodingAgent::new(test_project_storage());
    let mut conn = pool.acquire().await.unwrap();
    let said = vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "bikinin aplikasi kasir".into() }] }];

    let brief = agent.domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &said).await.unwrap();

    assert!(paths(&pool, seeded.project_id).await.contains(&"package.json".to_string()));
    assert!(brief.contains("already pre-scaffolded"), "he is told they are there");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_app_starts_with_ready_components_under_its_own_name(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let storage = test_project_storage();
    let mut conn = pool.acquire().await.unwrap();

    seed_project_with_options(&mut conn, &storage, seeded.project_id, "sveltekit", true).await.unwrap();

    let files = paths(&pool, seeded.project_id).await;
    for ready in ["button", "input", "dialog", "table", "sheet"] {
        assert!(files.contains(&format!("src/lib/components/ui/{ready}/index.ts")), "{ready} is missing from {files:?}");
    }
    assert!(files.contains(&"src/routes/admin/+page.svelte".to_string()), "{files:?}");
    for path in files {
        let content = String::from_utf8(storage.get_bytes(&project_file_key(seeded.project_id, &path)).await.unwrap().unwrap()).unwrap();
        assert!(!content.contains("{{PROJECT_"), "{path} still has a blank to fill in");
        if path.ends_with("ui/input/input.svelte") || path.ends_with("ui/textarea/textarea.svelte") {
            assert!(content.contains("export const focus") && content.contains("export const select"), "{path} can't be reached with bind:this");
        }
        if path == "src/app.html" {
            assert!(content.contains("<title>Kasir</title>"), "{content}");
        }
    }
    let kept: (i64, Option<String>, bool) = sqlx::query_as("SELECT version, template, include_admin FROM projects WHERE id = $1").bind(seeded.project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(kept, (0, Some("sveltekit".to_string()), true));
}

async fn storage_that_takes(per_file: Duration) -> (MockServer, ProjectStore) {
    let bucket = MockServer::start().await;
    Mock::given(method("PUT")).respond_with(ResponseTemplate::new(200).set_delay(per_file)).mount(&bucket).await;
    let endpoint = bucket.uri();
    let s3 = nomi_storage::build_from(|field| match field {
        "bucket" => Some("nomi".to_string()),
        "access_key_id" | "secret_access_key" => Some("test".to_string()),
        "endpoint_url" => Some(endpoint.clone()),
        _ => None,
    })
    .await;
    (bucket, nomi_storage::build_project_store(s3))
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_project_is_ready_in_seconds_when_the_storage_is_far_away(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let (bucket, storage) = storage_that_takes(Duration::from_millis(100)).await;
    let mut conn = pool.acquire().await.unwrap();

    let asked = Instant::now();
    seed_project_with_options(&mut conn, &storage, seeded.project_id, "sveltekit", true).await.unwrap();
    let waited = asked.elapsed();

    let files = paths(&pool, seeded.project_id).await.len();
    let uploads = bucket.received_requests().await.unwrap().len();
    assert!(files > 80 && uploads >= files, "{files} files, {uploads} uploads");
    assert!(waited < Duration::from_secs(5), "{files} files took {waited:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_starter_the_plan_has_no_room_for_leaves_nothing_behind(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    sqlx::query("UPDATE plans SET max_storage_mb = 0").execute(&pool).await.unwrap();
    let storage = test_project_storage();
    let mut conn = pool.acquire().await.unwrap();

    assert!(seed_project_with_options(&mut conn, &storage, seeded.project_id, "sveltekit", false).await.is_err());

    assert!(paths(&pool, seeded.project_id).await.is_empty());
    assert_eq!(storage.get_bytes(&project_file_key(seeded.project_id, "package.json")).await.unwrap(), None);
}

async fn first_message(pool: &PgPool, seeded: &Seeded) -> String {
    let asks = LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "Bikin web kasir".to_string() }] };
    let mut conn = pool.acquire().await.unwrap();
    CodingAgent::new(test_project_storage()).domain_context(&mut conn, None, seeded.session_id, seeded.user_id, &[asks]).await.expect("a brief")
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_gets_the_starters_parts_with_his_first_message(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    ensure_seeded(&mut pool.acquire().await.unwrap(), &test_project_storage(), seeded.project_id).await.unwrap();

    let said = first_message(&pool, &seeded).await;
    assert!(said.contains("\n- button: Button [") && said.contains("lg (h-10 rounded-md px-6)"), "{said}");
    assert!(said.contains("use them from this list without opening their files"), "{said}");
    assert!(!said.contains("not as the starter has it"), "{said}");

    sqlx::query("UPDATE project_files SET size_bytes = size_bytes + 40 WHERE project_id = $1 AND path = 'src/lib/components/ui/card/card.svelte'").bind(seeded.project_id).execute(&pool).await.unwrap();
    let later = first_message(&pool, &seeded).await;
    assert!(later.contains("\n- card: not as the starter has it"), "{later}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_starter_without_parts_mentions_none(pool: PgPool) {
    let seeded = project(&pool, "vue", "web").await;
    ensure_seeded(&mut pool.acquire().await.unwrap(), &test_project_storage(), seeded.project_id).await.unwrap();

    let said = first_message(&pool, &seeded).await;
    assert!(said.contains("## Starter scaffold") && !said.contains("without opening their files"), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn seeding_does_not_hold_a_row_lock_during_storage_uploads(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let (_bucket, storage) = storage_that_takes(Duration::from_secs(2)).await;

    let pool_bg = pool.clone();
    let project_id = seeded.project_id;
    let handle = tokio::spawn(async move {
        let mut conn = pool_bg.acquire().await.unwrap();
        ensure_seeded(&mut conn, &storage, project_id).await
    });

    tokio::time::sleep(Duration::from_millis(120)).await;
    let started = Instant::now();
    let updated = tokio::time::timeout(
        Duration::from_millis(400),
        sqlx::query("UPDATE projects SET updated_at = now() WHERE id = $1").bind(seeded.project_id).execute(&pool),
    )
    .await;
    let elapsed = started.elapsed();
    handle.abort();

    assert!(updated.is_ok(), "project row was locked for {elapsed:?} while starter files uploaded");
    updated.unwrap().unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_and_the_background_copy_together_leave_one_starter(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let (_bucket, storage) = storage_that_takes(Duration::from_millis(40)).await;

    let mut conn_a = pool.acquire().await.unwrap();
    let mut conn_b = pool.acquire().await.unwrap();
    let (a, b) = tokio::join!(
        ensure_seeded(&mut conn_a, &storage, seeded.project_id),
        ensure_seeded(&mut conn_b, &storage, seeded.project_id),
    );
    let results = [a.unwrap(), b.unwrap()];
    assert_eq!(results.iter().filter(|&&won| won).count(), 1, "{results:?}");

    let expected = nomi_agent_coding::scaffolds::default_scaffold("sveltekit").unwrap().files.len();
    assert_eq!(paths(&pool, seeded.project_id).await.len(), expected);
    let state: (i64, i64, Option<String>) = sqlx::query_as("SELECT version, files_version, template FROM projects WHERE id = $1")
        .bind(seeded.project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(state, (0, 1, Some("sveltekit".to_string())));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_copy_that_stopped_halfway_is_done_again_when_koda_starts(pool: PgPool) {
    let seeded = project(&pool, "sveltekit", "web").await;
    let broken_bucket = MockServer::start().await;
    Mock::given(method("PUT")).respond_with(ResponseTemplate::new(200)).up_to_n_times(5).mount(&broken_bucket).await;
    Mock::given(method("PUT")).respond_with(ResponseTemplate::new(500)).mount(&broken_bucket).await;
    let endpoint = broken_bucket.uri();
    let broken_s3 = nomi_storage::build_from(|field| match field {
        "bucket" => Some("nomi".to_string()),
        "access_key_id" | "secret_access_key" => Some("test".to_string()),
        "endpoint_url" => Some(endpoint.clone()),
        _ => None,
    })
    .await;
    let broken_storage = nomi_storage::build_project_store(broken_s3);

    let mut conn = pool.acquire().await.unwrap();
    assert!(ensure_seeded(&mut conn, &broken_storage, seeded.project_id).await.is_err());
    assert!(paths(&pool, seeded.project_id).await.is_empty());
    let after_fail: (Option<String>, i64) = sqlx::query_as("SELECT template, files_version FROM projects WHERE id = $1")
        .bind(seeded.project_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(after_fail, (None, 0));

    let working_storage = test_project_storage();
    assert_eq!(ensure_seeded(&mut conn, &working_storage, seeded.project_id).await, Ok(true));
    assert!(paths(&pool, seeded.project_id).await.contains(&"package.json".to_string()));
}
