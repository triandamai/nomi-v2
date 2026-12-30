use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::runtime::{self, NOT_OPEN};
use nomi_agent_coding::{execute, CODING_AGENT_TYPE};
use nomi_storage::ProjectStore;

fn storage() -> ProjectStore {
    ProjectStore::at(std::env::temp_dir().join(format!("nomi-koda-test-{}", Uuid::new_v4())))
}

/// (user, session, project)
async fn seed(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', $2) RETURNING id")
        .bind(org_id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    let project_id: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, name) VALUES ($1, $2, 'Tasks') RETURNING id")
        .bind(user_id)
        .bind(session_id)
        .fetch_one(pool)
        .await
        .unwrap();
    (user_id, session_id, project_id)
}

async fn files_version(pool: &PgPool, project_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT files_version FROM projects WHERE id = $1").bind(project_id).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn new_projects_default_to_sveltekit_and_koda_sees_the_stack(pool: PgPool) {
    let (user_id, _, project_id) = seed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let out = execute(&mut conn, &storage(), user_id, "list_files", json!({ "project_id": project_id.to_string() })).await.unwrap();
    assert!(out.display_text.starts_with("Stack: sveltekit"), "{}", out.display_text);
}

#[sqlx::test(migrations = "../../migrations")]
async fn writing_many_files_then_editing_one_bumps_the_version_each_time(pool: PgPool) {
    let (user_id, _, project_id) = seed(&pool).await;
    let store = storage();
    let mut conn = pool.acquire().await.unwrap();
    let pid = project_id.to_string();

    let out = execute(
        &mut conn,
        &store,
        user_id,
        "write_files",
        json!({ "project_id": pid, "files": [
            { "path": "package.json", "content": "{\"name\":\"app\"}" },
            { "path": "src/routes/+page.svelte", "content": "<h1>Hello</h1>\n<p>Hello again</p>\n" }
        ]}),
    )
    .await
    .unwrap();
    assert!(out.display_text.contains("Wrote 2 files"));
    assert_eq!(files_version(&pool, project_id).await, 1);

    // Ambiguous, then unique.
    let err = execute(&mut conn, &store, user_id, "edit_file", json!({ "project_id": pid, "path": "src/routes/+page.svelte", "old_string": "Hello", "new_string": "Hi" }))
        .await
        .unwrap_err();
    assert!(err.contains("2 times"), "{err}");
    execute(&mut conn, &store, user_id, "edit_file", json!({ "project_id": pid, "path": "src/routes/+page.svelte", "old_string": "<h1>Hello</h1>", "new_string": "<h1>Tasks</h1>" }))
        .await
        .unwrap();
    let content = execute(&mut conn, &store, user_id, "read_file", json!({ "project_id": pid, "path": "src/routes/+page.svelte" })).await.unwrap();
    assert_eq!(content.display_text, "<h1>Tasks</h1>\n<p>Hello again</p>\n");
    assert_eq!(files_version(&pool, project_id).await, 2);

    let found = execute(&mut conn, &store, user_id, "search_files", json!({ "project_id": pid, "query": "hello AGAIN" })).await.unwrap();
    assert_eq!(found.display_text, "src/routes/+page.svelte:2: <p>Hello again</p>");

    let guide = execute(&mut conn, &store, user_id, "read_guide", json!({ "topic": "database" })).await.unwrap();
    assert!(guide.display_text.contains("PGlite"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_batch_with_a_bad_path_writes_nothing(pool: PgPool) {
    let (user_id, _, project_id) = seed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let err = execute(
        &mut conn,
        &storage(),
        user_id,
        "write_files",
        json!({ "project_id": project_id.to_string(), "files": [
            { "path": "ok.ts", "content": "" },
            { "path": "../escape.ts", "content": "" }
        ]}),
    )
    .await
    .unwrap_err();
    assert!(err.contains("../escape.ts"), "{err}");
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM project_files").fetch_one(&pool).await.unwrap();
    assert_eq!(count, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn commands_wait_for_an_open_project_page(pool: PgPool) {
    let (user_id, _, project_id) = seed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let input = json!({ "project_id": project_id.to_string(), "command": "npm run check" });

    // Nobody has the project open.
    let out = runtime::run_command(&mut conn, user_id, input.clone()).await.unwrap();
    assert_eq!(out, NOT_OPEN);

    // The page checks in, then answers whatever Koda asks it to run.
    let mut page = pool.acquire().await.unwrap();
    runtime::check_in(&mut page, project_id).await.unwrap();
    let page_pool = pool.clone();
    let page_task = tokio::spawn(async move {
        let mut page = page_pool.acquire().await.unwrap();
        loop {
            let (_, runs) = runtime::check_in(&mut page, project_id).await.unwrap();
            if let Some(run) = runs.first() {
                assert_eq!((run.command.as_str(), run.args.as_slice()), ("npm", &["run".to_string(), "check".to_string()][..]));
                runtime::finish_run(&mut page, project_id, run.id, Some(1), "src/routes/+page.svelte:3 Type error").await.unwrap();
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    });
    let out = runtime::run_command(&mut conn, user_id, input).await.unwrap();
    page_task.await.unwrap();
    assert_eq!(out, "$ npm run check\nexit code 1\nsrc/routes/+page.svelte:3 Type error");
    // The run remembers which files it checked.
    let checked: Option<i64> = sqlx::query_scalar("SELECT files_version FROM project_runs WHERE project_id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(checked, Some(files_version(&pool, project_id).await));
}

/// Longer than a skipped heartbeat takes, far shorter than waiting on the lock would.
const HEARTBEAT_MAX: std::time::Duration = std::time::Duration::from_secs(2);

#[sqlx::test(migrations = "../../migrations")]
async fn the_page_heartbeat_never_waits_on_a_busy_project_row(pool: PgPool) {
    let (_, _, project_id) = seed(&pool).await;
    let mut busy = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM projects WHERE id = $1 FOR UPDATE").bind(project_id).execute(&mut *busy).await.unwrap();

    let mut page = pool.acquire().await.unwrap();
    let touched = tokio::time::timeout(HEARTBEAT_MAX, runtime::touch_runner(&mut page, project_id)).await;
    assert!(touched.expect("the heartbeat waited on the row lock").is_ok());
    assert!(!runtime::runner_online(&mut page, project_id).await.unwrap(), "a busy row skips the write");

    busy.rollback().await.unwrap();
    runtime::touch_runner(&mut page, project_id).await.unwrap();
    assert!(runtime::runner_online(&mut page, project_id).await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_check_goes_to_koda_once_per_version(pool: PgPool) {
    let (_, session_id, project_id) = seed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    // Passing checks and failures of files that changed since aren't handed over.
    assert_eq!(runtime::record_check(&mut conn, project_id, 0, true, "ok").await.unwrap(), None);
    sqlx::query("UPDATE projects SET files_version = 3 WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    assert_eq!(runtime::record_check(&mut conn, project_id, 2, false, "old error").await.unwrap(), None);

    let fix = runtime::record_check(&mut conn, project_id, 3, false, "Cannot find module 'zod'").await.unwrap().unwrap();
    assert_eq!(fix.session_id, session_id);
    assert!(fix.task.starts_with(&format!("Project {project_id}:")) && fix.task.contains("Cannot find module 'zod'"));
    // Again for the same version: already handed over.
    assert_eq!(runtime::record_check(&mut conn, project_id, 3, false, "Cannot find module 'zod'").await.unwrap(), None);

    // Koda already on it: not handed over again.
    sqlx::query("UPDATE projects SET files_version = 4 WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task, status) VALUES ($1, $2, 'planning', $3, 'Project x: build', 'processing')")
        .bind(session_id)
        .bind(user_id)
        .bind(CODING_AGENT_TYPE)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(runtime::record_check(&mut conn, project_id, 4, false, "still broken").await.unwrap(), None);
}

/// The first bytes of a PNG: not UTF-8, so a binary file.
const PNG_HEADER: [u8; 10] = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00];

#[sqlx::test(migrations = "../../migrations")]
async fn binary_files_are_kept_byte_for_byte_and_never_handled_as_text(pool: PgPool) {
    use nomi_agent_coding::files::{read_body, save_bytes, FileBody, MAX_BINARY_FILE_BYTES};

    let (user_id, _, project_id) = seed(&pool).await;
    let store = storage();
    let mut conn = pool.acquire().await.unwrap();
    let pid = project_id.to_string();

    assert_eq!(save_bytes(&mut conn, &store, project_id, "static/logo.png", &PNG_HEADER).await.unwrap(), None);
    match read_body(&store, project_id, "static/logo.png").await.unwrap() {
        Some(FileBody::Binary(bytes)) => assert_eq!(bytes, PNG_HEADER),
        _ => panic!("a PNG reads back as its bytes"),
    }
    assert!(read_body(&store, project_id, "static/missing.png").await.unwrap().is_none());

    let read = execute(&mut conn, &store, user_id, "read_file", json!({ "project_id": pid, "path": "static/logo.png" })).await.unwrap();
    assert!(read.display_text.contains("binary file") && read.display_text.contains("image/png"), "{}", read.display_text);
    let err = execute(&mut conn, &store, user_id, "edit_file", json!({ "project_id": pid, "path": "static/logo.png", "old_string": "PNG", "new_string": "GIF" }))
        .await
        .unwrap_err();
    assert!(err.contains("binary file"), "{err}");

    // Search skips it rather than matching inside its bytes.
    execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": "src/app.css", "content": "/* PNG logo */" })).await.unwrap();
    let found = execute(&mut conn, &store, user_id, "search_files", json!({ "project_id": pid, "query": "PNG" })).await.unwrap();
    assert_eq!(found.display_text, "src/app.css:1: /* PNG logo */");

    // Replacing a text file with bytes hands back the text it replaced.
    let previous = save_bytes(&mut conn, &store, project_id, "src/app.css", b"body{}").await.unwrap();
    assert_eq!(previous.as_deref(), Some("/* PNG logo */"));

    let too_big = vec![0u8; MAX_BINARY_FILE_BYTES + 1];
    let err = save_bytes(&mut conn, &store, project_id, "static/huge.bin", &too_big).await.unwrap_err();
    assert!(err.contains("at most 10 MB"), "{err}");
    let err = save_bytes(&mut conn, &store, project_id, "../escape.png", &PNG_HEADER).await.unwrap_err();
    assert!(err.contains("invalid path"), "{err}");
}

async fn version(pool: &PgPool, project_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT version FROM projects WHERE id = $1").bind(project_id).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_reply_that_changes_many_files_is_one_version(pool: PgPool) {
    use nomi_agent_core::reply::within_reply;

    let (user_id, _, project_id) = seed(&pool).await;
    let store = storage();
    let mut conn = pool.acquire().await.unwrap();
    let pid = project_id.to_string();

    // The first reply writes the app: version 1.
    within_reply(async {
        execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": "src/a.ts", "content": "a" })).await.unwrap();
    })
    .await;
    assert_eq!(version(&pool, project_id).await, 1);

    // The next reply changes five files: version 2, though the preview saw five changes.
    within_reply(async {
        for name in ["b", "c", "d"] {
            execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": format!("src/{name}.ts"), "content": name }))
                .await
                .unwrap();
        }
        execute(&mut conn, &store, user_id, "edit_file", json!({ "project_id": pid, "path": "src/a.ts", "old_string": "a", "new_string": "A" }))
            .await
            .unwrap();
        execute(&mut conn, &store, user_id, "delete_file", json!({ "project_id": pid, "path": "src/b.ts" })).await.unwrap();
    })
    .await;
    assert_eq!(version(&pool, project_id).await, 2);
    assert_eq!(files_version(&pool, project_id).await, 6);

    // A change outside a reply (the code editor) is a version of its own.
    execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": "src/e.ts", "content": "e" })).await.unwrap();
    assert_eq!(version(&pool, project_id).await, 3);
}

async fn with_files(pool: &PgPool, files: serde_json::Value) -> (Uuid, String, ProjectStore) {
    let (user_id, _, project_id) = seed(pool).await;
    let store = storage();
    let pid = project_id.to_string();
    let mut conn = pool.acquire().await.unwrap();
    execute(&mut conn, &store, user_id, "write_files", json!({ "project_id": pid, "files": files })).await.unwrap();
    (user_id, pid, store)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_search_finds_several_words_at_once(pool: PgPool) {
    let (user_id, pid, store) = with_files(
        &pool,
        json!([
            { "path": "src/kasir.svelte", "content": "import { cart } from './cart';\nlet Receipt = $state(null);\n{#if open}<p>items[0]</p>{/if}\n" },
            { "path": "src/env.ts", "content": "import { env } from '$app/env/private';\nexport const a = fail(400);\n" }
        ]),
    )
    .await;
    let mut conn = pool.acquire().await.unwrap();
    for (query, lines) in [
        ("cart|receipt|payment", &["src/kasir.svelte:1", "src/kasir.svelte:2"][..]),
        (r"\$app/env/private", &["src/env.ts:1"]),
        ("$app/env/private", &["src/env.ts:1"]),
        ("{#if|{#each|{/each", &["src/kasir.svelte:3"]),
        ("fail(", &["src/env.ts:2"]),
        ("items[0]", &["src/kasir.svelte:3"]),
        (r"let \w+ = \$state", &["src/kasir.svelte:2"]),
        ("cart | receipt", &["src/kasir.svelte:1", "src/kasir.svelte:2"]),
    ] {
        let found = execute(&mut conn, &store, user_id, "search_files", json!({ "project_id": pid, "query": query })).await.unwrap().display_text;
        let found: Vec<String> = found.lines().map(|line| line.splitn(3, ':').take(2).collect::<Vec<_>>().join(":")).collect();
        assert_eq!(found, lines, "{query}");
    }
    let none = execute(&mut conn, &store, user_id, "search_files", json!({ "project_id": pid, "query": "diskon|promo" })).await.unwrap();
    assert_eq!(none.display_text, "no matches");
    for blank in ["", "  ", "|", " | "] {
        assert!(execute(&mut conn, &store, user_id, "search_files", json!({ "project_id": pid, "query": blank })).await.is_err(), "{blank:?} would match every line");
    }
}

fn menu_page(rows: std::ops::Range<usize>, price: usize) -> String {
    rows.map(|i| format!("<li class=\"p-4\">Menu {i} Rp {price}</li>\n")).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_page_that_stays_mostly_the_same_is_changed_with_small_edits(pool: PgPool) {
    let page = menu_page(0..100, 18_000);
    let (user_id, pid, store) = with_files(&pool, json!([{ "path": "src/menu.svelte", "content": page }, { "path": "src/small.ts", "content": menu_page(0..20, 1) }])).await;
    let mut conn = pool.acquire().await.unwrap();
    let nearly = format!("{}{}", menu_page(0..90, 18_000), menu_page(90..100, 20_000));

    let refused = execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": "src/menu.svelte", "content": nearly })).await.unwrap_err();
    assert!(refused.contains("src/menu.svelte") && refused.contains("90 of its 100 lines") && refused.contains("edit_file"), "{refused}");
    let refused = execute(&mut conn, &store, user_id, "write_files", json!({ "project_id": pid, "files": [{ "path": "src/new.ts", "content": "1" }, { "path": "src/menu.svelte", "content": nearly }] })).await.unwrap_err();
    assert!(refused.contains("src/menu.svelte") && refused.contains("edit_file"), "{refused}");
    let still = execute(&mut conn, &store, user_id, "read_file", json!({ "project_id": pid, "path": "src/menu.svelte" })).await.unwrap();
    assert_eq!(still.display_text, page);
    assert!(execute(&mut conn, &store, user_id, "read_file", json!({ "project_id": pid, "path": "src/new.ts" })).await.unwrap().display_text.contains("not found"), "a refused batch saves nothing");

    for (path, content) in [("src/menu.svelte", menu_page(60..160, 20_000)), ("src/small.ts", menu_page(0..19, 1)), ("src/laporan.svelte", nearly.clone())] {
        execute(&mut conn, &store, user_id, "write_file", json!({ "project_id": pid, "path": path, "content": content })).await.unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_project_media_lists_filters_checks_access_and_works_with_interactor(pool: PgPool) {
    let (user_id, session_id, project_id) = seed(&pool).await;
    let stranger_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let vid_id = Uuid::new_v4();
    let banner_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO project_media_files (id, project_id, folder, name, is_folder, content_type, category, size_bytes, storage_key, public_url, uploaded_by) \
         VALUES ($1, $2, '', 'xxx.mp4', false, 'video/mp4', 'media', 204800, $3, $4, $5)",
    )
    .bind(vid_id)
    .bind(project_id)
    .bind(format!("media/{project_id}/{vid_id}/xxx.mp4"))
    .bind(format!("/hooks/sites/{project_id}/media/{vid_id}/xxx.mp4"))
    .bind(user_id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO project_media_files (id, project_id, folder, name, is_folder, content_type, category, size_bytes, storage_key, public_url, uploaded_by) \
         VALUES ($1, $2, 'banners', 'hero.png', false, 'image/png', 'image', 4096, $3, $4, $5)",
    )
    .bind(banner_id)
    .bind(project_id)
    .bind(format!("media/{project_id}/{banner_id}/hero.png"))
    .bind(format!("/hooks/sites/{project_id}/media/{banner_id}/hero.png"))
    .bind(user_id)
    .execute(&pool)
    .await
    .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    let store = storage();
    let pid = project_id.to_string();

    let all = execute(&mut conn, &store, user_id, "list_project_media", json!({ "project_id": pid })).await.unwrap();
    assert!(all.display_text.contains("xxx.mp4"), "{}", all.display_text);
    assert!(all.display_text.contains("banners/hero.png"), "{}", all.display_text);
    assert!(all.display_text.contains(&format!("/hooks/sites/{project_id}/media/{vid_id}/xxx.mp4")), "{}", all.display_text);

    let queried = execute(&mut conn, &store, user_id, "list_project_media", json!({ "project_id": pid, "query": "xxx.mp4" })).await.unwrap();
    assert!(queried.display_text.contains("xxx.mp4"), "{}", queried.display_text);
    assert!(!queried.display_text.contains("hero.png"), "{}", queried.display_text);

    let foldered = execute(&mut conn, &store, user_id, "list_project_media", json!({ "project_id": pid, "folder": "banners" })).await.unwrap();
    assert!(foldered.display_text.contains("banners/hero.png"), "{}", foldered.display_text);
    assert!(!foldered.display_text.contains("xxx.mp4"), "{}", foldered.display_text);

    assert!(execute(&mut conn, &store, stranger_id, "list_project_media", json!({ "project_id": pid })).await.is_err());

    let interactor = nomi_agent_coding::WebContainerInteractor::shared(pool.clone(), store.clone());
    let agent = nomi_agent_coding::CodingAgent::new(store).with_code_interactor(interactor);
    let mut db = nomi_agent_core::Db::new(&pool);
    let ctx = nomi_agent_core::ToolContext::new(session_id, Uuid::new_v4(), user_id, CODING_AGENT_TYPE, "Koda");
    let fallthrough = nomi_agent_core::SubAgent::execute_long_tool(&agent, &mut db, &ctx, "list_project_media", &json!({ "project_id": pid })).await;
    assert!(fallthrough.is_none(), "list_project_media must fall through execute_long_tool to execute_tool");
}

