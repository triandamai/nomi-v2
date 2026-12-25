use std::sync::Arc;

use axum::http::StatusCode;
use nomi_agent_coding::files::{content_sha, MAX_FILE_BYTES};
use nomi_agent_coding::interactor::ProjectWorkspaceStore;
use nomi_agent_core::code_interactor::{CodeContext, FileEditRequest, FileWriteSpec};
use serde_json::{json, Value};
use nomi_storage::ProjectStore;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state, App, Person};

const MENU: &str = "src/routes/menu/+page.svelte";
const HOME: &str = "src/routes/+page.svelte";
const NEW_STYLES: &str = "src/app.css";
const MENU_CODE: &str = "<h1>Menu</h1>\n<button>Bayar</button>\n";

struct Shop {
    app: App,
    storage: ProjectStore,
    ana: Person,
    project: Uuid,
    session: Uuid,
    koda: ProjectWorkspaceStore,
    ctx: CodeContext,
}

async fn shop(pool: PgPool) -> Shop {
    let state = state(pool.clone());
    let storage = state.project_storage.clone();
    let app = App::with_state(pool.clone(), state);
    let ana = app.person(&format!("ana-{}@kopi.test", Uuid::new_v4())).await;
    let (project, session) = app.project(&ana, "Kopi Teduh").await;
    let koda = ProjectWorkspaceStore::new(pool, storage.clone());
    let ctx = CodeContext::new(project, ana.id);
    koda.write_files(ctx, vec![spec(MENU, MENU_CODE), spec(HOME, "<h1>Kopi Teduh</h1>\n")]).await.unwrap();
    Shop { app, storage, ana, project, session, koda, ctx }
}

fn spec(path: &str, content: &str) -> FileWriteSpec {
    FileWriteSpec { path: path.into(), content: content.into() }
}

fn file(path: &str, before: &str, after: &str, what: &str) -> Value {
    json!({ "path": path, "content": after, "expected": content_sha(before.as_bytes()), "what": [what] })
}

impl Shop {
    async fn save(&self, who: &Person, files: Vec<Value>) -> (StatusCode, Value) {
        self.app.send("POST", &format!("/api/projects/{}/edits", self.project), who, json!({ "page": "/menu", "files": files })).await
    }

    async fn now(&self, path: &str) -> String {
        self.koda.read_file(self.ctx, path).await.unwrap().format_for_agent(path)
    }

    async fn stored(&self, path: &str) -> String {
        let key = nomi_agent_coding::files::project_file_key(self.project, path);
        String::from_utf8(self.storage.get_bytes(&key).await.unwrap().unwrap()).unwrap()
    }

    async fn versions(&self) -> Value {
        self.app.get(&format!("/api/projects/{}/versions", self.project), &self.ana).await.1
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_old_fingerprint_changes_nothing(pool: PgPool) {
    let shop = shop(pool).await;
    let before = shop.versions().await["current"].clone();
    let (status, body) = shop
        .save(
            &shop.ana,
            vec![
                file(HOME, "<h1>Kopi Teduh</h1>\n", "<h1>Kopi Teduh Bandung</h1>\n", "title"),
                file(MENU, "<h1>Older menu</h1>\n", "<h1>Mine</h1>\n", "title"),
            ],
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body, json!({ "error": "changed", "paths": [MENU] }));
    assert_eq!(shop.stored(HOME).await, "<h1>Kopi Teduh</h1>\n");
    assert_eq!(shop.stored(MENU).await, MENU_CODE);
    assert_eq!(shop.versions().await["current"], before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_save_that_fails_halfway_leaves_every_file_as_it_was(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    let before = shop.versions().await["current"].clone();
    let too_big = "a".repeat(MAX_FILE_BYTES + 1);
    let (status, body) = shop
        .save(
            &shop.ana,
            vec![
                json!({ "path": NEW_STYLES, "content": ":root {}\n", "expected": null, "what": ["the main colour"] }),
                file(MENU, MENU_CODE, "<h1>Daftar</h1>\n", "the title"),
                file(HOME, "<h1>Kopi Teduh</h1>\n", &too_big, "the title"),
            ],
        )
        .await;
    assert!(status.is_client_error() || status.is_server_error(), "{status} {body}");
    assert_eq!(shop.stored(MENU).await, MENU_CODE);
    assert_eq!(shop.stored(HOME).await, "<h1>Kopi Teduh</h1>\n");
    let styles = nomi_agent_coding::files::project_file_key(shop.project, NEW_STYLES);
    assert_eq!(shop.storage.get_bytes(&styles).await.unwrap(), None);
    assert_eq!(shop.versions().await["current"], before);
    let notes: i64 = sqlx::query_scalar("SELECT count(*) FROM project_hand_edits").fetch_one(&pool).await.unwrap();
    assert_eq!(notes, 0, "Koda is told of no change");
}

#[sqlx::test(migrations = "../../migrations")]
async fn three_files_are_one_version(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    let before = shop.versions().await["current"].as_i64().unwrap();
    let (status, body) = shop
        .save(
            &shop.ana,
            vec![
                file(MENU, MENU_CODE, "<h1>Menu</h1>\n<button>Bayar sekarang</button>\n", "the button text on /menu"),
                file(HOME, "<h1>Kopi Teduh</h1>\n", "<h1>Kopi Teduh Bandung</h1>\n", "the title on /"),
                json!({ "path": "src/app.css", "content": ":root {}\n", "expected": null, "what": ["the main colour"] }),
            ],
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({ "version": before + 1, "before": before }));
    let versions = shop.versions().await;
    assert_eq!(versions["current"], before + 1);
    assert!(versions["versions"][0]["by"]["agent"].is_null());
    assert_eq!(shop.stored(MENU).await, "<h1>Menu</h1>\n<button>Bayar sekarang</button>\n");

    let lines: Vec<(bool, Value)> = sqlx::query_as("SELECT is_notice, content_blocks FROM messages WHERE session_id = $1").bind(shop.session).fetch_all(&pool).await.unwrap();
    assert_eq!(lines.len(), 1, "one line in the chat");
    assert!(lines[0].0);
    assert_eq!(
        lines[0].1,
        json!([{ "kind": "hand_edit", "user_id": shop.ana.id, "name": lines[0].1[0]["name"], "page": "/menu", "count": 3, "version": before + 1, "before": before }])
    );

    let (status, _) = shop.app.send("POST", &format!("/api/projects/{}/versions/{before}/restore", shop.project), &shop.ana, json!({})).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(shop.stored(MENU).await, MENU_CODE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_change_can_be_undone_too(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    for table in ["project_version_files", "project_versions"] {
        sqlx::query(&format!("DELETE FROM {table} WHERE project_id = $1")).bind(shop.project).execute(&pool).await.unwrap();
    }
    let (status, body) = shop.save(&shop.ana, vec![file(MENU, MENU_CODE, "<h1>Daftar</h1>\n", "the title")]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = shop.app.send("POST", &format!("/api/projects/{}/versions/{}/restore", shop.project, body["before"]), &shop.ana, json!({})).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(shop.stored(MENU).await, MENU_CODE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_viewer_cannot_save(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    let ben = shop.app.person("ben@kopi.test").await;
    let change = || vec![file(MENU, MENU_CODE, "<h1>Punya Ben</h1>\n", "the title")];
    assert_eq!(shop.save(&ben, change()).await.0, StatusCode::NOT_FOUND, "a stranger");
    sqlx::query("INSERT INTO memberships (user_id, org_id, role) SELECT $1, org_id, 'member' FROM projects WHERE id = $2").bind(ben.id).bind(shop.project).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_members (project_id, user_id, role) VALUES ($1, $2, 'viewer')").bind(shop.project).bind(ben.id).execute(&pool).await.unwrap();
    assert_eq!(shop.save(&ben, change()).await.0, StatusCode::FORBIDDEN, "a viewer");
    assert_eq!(shop.stored(MENU).await, MENU_CODE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_path_outside_the_project_is_refused(pool: PgPool) {
    let shop = shop(pool).await;
    for path in ["../other/secrets.ts", "/etc/passwd", ""] {
        assert_eq!(shop.save(&shop.ana, vec![file(path, "", "x", "x")]).await.0, StatusCode::BAD_REQUEST, "{path}");
    }
    assert_eq!(shop.save(&shop.ana, vec![]).await.0, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_never_overwrites_a_change_he_has_not_seen(pool: PgPool) {
    let shop = shop(pool.clone()).await;
    sqlx::query("INSERT INTO user_profiles (user_id, display_name) VALUES ($1, 'Budi') ON CONFLICT (user_id) DO UPDATE SET display_name = 'Budi'").bind(shop.ana.id).execute(&pool).await.unwrap();
    let mine = "<h1>Menu</h1>\n<button>Bayar sekarang</button>\n";
    assert_eq!(shop.save(&shop.ana, vec![file(MENU, MENU_CODE, mine, "the button text on /menu")]).await.0, StatusCode::OK);

    let whole = shop.koda.write_file(shop.ctx, MENU, "<h1>Menu baru</h1>\n").await.unwrap_err();
    assert!(whole.contains("Budi") && whole.contains("the button text on /menu") && whole.contains("read_file"), "{whole}");
    let many = shop.koda.write_files(shop.ctx, vec![spec(HOME, "<h1>Baru</h1>\n"), spec(MENU, "<h1>Menu baru</h1>\n")]).await.unwrap_err();
    assert!(many.contains(MENU), "{many}");
    assert!(shop.koda.delete_file(shop.ctx, MENU).await.is_err());
    assert_eq!(shop.stored(MENU).await, mine);
    assert_eq!(shop.stored(HOME).await, "<h1>Kopi Teduh</h1>\n", "none of the batch is written");

    let small = FileEditRequest { path: MENU.into(), old_string: "<h1>Menu</h1>".into(), new_string: "<h1>Daftar menu</h1>".into(), replace_all: false };
    shop.koda.edit_file(shop.ctx, small).await.unwrap();
    assert_eq!(shop.stored(MENU).await, "<h1>Daftar menu</h1>\n<button>Bayar sekarang</button>\n", "a small change keeps the person's text");

    shop.now(MENU).await;
    shop.koda.write_file(shop.ctx, MENU, "<h1>Menu</h1>\n<button>Bayar sekarang</button>\n<p>QRIS</p>\n").await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_file_saved_in_the_code_editor_counts_too(pool: PgPool) {
    let shop = shop(pool).await;
    let (status, _) = shop.app.send("PUT", &format!("/api/projects/{}/files/{MENU}", shop.project), &shop.ana, json!({ "content": "<h1>Dari editor</h1>\n" })).await;
    assert_eq!(status, StatusCode::OK);
    assert!(shop.koda.write_file(shop.ctx, MENU, "<h1>Koda</h1>\n").await.is_err());
    assert_eq!(shop.stored(MENU).await, "<h1>Dari editor</h1>\n");
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_people_change_two_texts_in_one_file(pool: PgPool) {
    let shop = shop(pool).await;
    let titled = "<h1>Daftar menu</h1>\n<button>Bayar</button>\n";
    let both = "<h1>Daftar menu</h1>\n<button>Bayar sekarang</button>\n";
    assert_eq!(shop.save(&shop.ana, vec![file(MENU, MENU_CODE, titled, "the title")]).await.0, StatusCode::OK);
    let (status, _) = shop.save(&shop.ana, vec![file(MENU, MENU_CODE, "<h1>Menu</h1>\n<button>Bayar sekarang</button>\n", "the button text")]).await;
    assert_eq!(status, StatusCode::CONFLICT, "the second one is told to look again");
    assert_eq!(shop.save(&shop.ana, vec![file(MENU, titled, both, "the button text")]).await.0, StatusCode::OK);
    assert_eq!(shop.stored(MENU).await, both);
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_and_a_person_at_the_same_moment_both_keep_their_change(pool: PgPool) {
    let shop = Arc::new(shop(pool).await);
    let names: Vec<String> = (0..6).map(|n| format!("<li>item {n}</li>\n")).collect();
    let start = format!("{MENU_CODE}{}", names.concat());
    shop.koda.write_file(shop.ctx, MENU, &start).await.unwrap();
    let koda = {
        let shop = shop.clone();
        tokio::spawn(async move {
            for n in 0..6 {
                let change = FileEditRequest { path: MENU.into(), old_string: format!("item {n}<"), new_string: format!("kopi {n}<"), replace_all: false };
                shop.koda.edit_file(shop.ctx, change).await.unwrap();
            }
        })
    };
    let mut saved = false;
    while !saved {
        let now = shop.stored(MENU).await;
        let mine = now.replace("Bayar<", "Bayar sekarang<");
        saved = shop.save(&shop.ana, vec![file(MENU, &now, &mine, "the button text")]).await.0 == StatusCode::OK;
    }
    koda.await.unwrap();
    let end = shop.stored(MENU).await;
    assert!(end.contains("Bayar sekarang") && (0..6).all(|n| end.contains(&format!("kopi {n}<"))), "{end}");
}
