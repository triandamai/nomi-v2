//! Exports of what Sora made: a deck's PDF or PowerPoint, a video's MP4. Asking for one queues it;
//! the worker has the render service make it into the attachment store; the people who can open
//! the chat download it. The render service is reached with its token, and what it says when a
//! file can't be made is kept for the person to see.

mod support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use nomi_agent_core::design_artifact::{self, ArtifactFile, DesignArtifact, Kind, Manifest};
use nomi_server::design_exports;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The settings (Design on, where the render service is) are process-wide, so these tests take turns.
static GLOBALS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const TOKEN: &str = "render-test-token";

async fn setup(pool: &PgPool, admin: Uuid, render: Option<&str>) {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
    std::env::set_var("ATTACHMENTS_DIR", std::env::temp_dir().join("nomi-design-export-tests"));
    match render {
        Some(url) => {
            std::env::set_var("RENDER_URL", url);
            std::env::set_var("RENDER_TOKEN", TOKEN);
        }
        None => {
            std::env::remove_var("RENDER_URL");
            std::env::remove_var("RENDER_TOKEN");
        }
    }
    nomi_settings::config::install(pool.clone());
    nomi_settings::config::set_agent_on(pool, nomi_agent_core::crew::DESIGN_AGENT_TYPE, true, admin).await.unwrap();
    nomi_settings::config::forget();
}

async fn chat_of(pool: &PgPool, who: &Person) -> Uuid {
    sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) SELECT org_id, $1, 'web', $2 FROM memberships WHERE user_id = $1 LIMIT 1 RETURNING id")
        .bind(who.id)
        .bind(Uuid::new_v4().to_string())
        .fetch_one(pool)
        .await
        .unwrap()
}

fn artifact(kind: Kind, title: &str, files: &[(&str, &str)]) -> DesignArtifact {
    DesignArtifact {
        manifest: Manifest { direction_id: "main".to_string(), kind, title: title.to_string(), pages: vec![], elements: vec![] },
        files: files.iter().map(|(path, content)| ArtifactFile { path: path.to_string(), content: content.to_string() }).collect(),
    }
}

const DECK: &str = "<div class=\"deck\"><section class=\"slide\"><h1>Warung</h1></section></div>";

async fn save(pool: &PgPool, session_id: Uuid, who: &Person, made: &DesignArtifact) -> i32 {
    let mut conn = pool.acquire().await.unwrap();
    design_artifact::save(&mut conn, session_id, Uuid::new_v4(), who.id, None, made).await.unwrap()
}

async fn next(pool: &PgPool) -> Option<Uuid> {
    design_exports::process_next(pool, &nomi_storage::blob::attachment_store(), &reqwest::Client::new()).await.unwrap()
}

async fn download(app: &App, uri: &str, who: &Person) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    app.raw(Request::builder().uri(uri).header("authorization", format!("Bearer {}", who.token)).body(Body::empty()).unwrap()).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deck_is_exported_as_a_pdf_by_the_render_service_and_downloaded(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let render = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/render"))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(ResponseTemplate::new(200).insert_header("content-type", "application/pdf").set_body_bytes(b"%PDF-1.7 deck".to_vec()))
        .expect(1)
        .mount(&render)
        .await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    setup(&pool, ada.id, Some(&render.uri())).await;
    let session = chat_of(&pool, &ada).await;
    let version = save(&pool, session, &ada, &artifact(Kind::Deck, "Pitch for the bank", &[("index.html", DECK)])).await;

    let (status, asked) = app.send("POST", &format!("/api/sessions/{session}/design/exports"), &ada, json!({ "version": version, "format": "pdf" })).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{asked}");
    assert_eq!((asked["status"].as_str(), asked["format"].as_str(), asked["version"].as_i64()), (Some("pending"), Some("pdf"), Some(version as i64)));

    assert!(next(&pool).await.is_some());
    let sent: Value = serde_json::from_slice(&render.received_requests().await.unwrap()[0].body).unwrap();
    assert_eq!((sent["kind"].as_str(), sent["title"].as_str()), (Some("deck-pdf"), Some("Pitch for the bank")));
    let paths: Vec<&str> = sent["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert!(paths.contains(&"index.html") && paths.contains(&"_runtime/html-ppt/runtime.js"), "the deck goes with its runtime: {paths:?}");

    let (_, listed) = app.get(&format!("/api/sessions/{session}/design/exports"), &ada).await;
    let export = &listed["exports"][0];
    assert_eq!((export["status"].as_str(), export["size_bytes"].as_i64()), (Some("ready"), Some(13)));
    let (status, headers, bytes) = download(&app, &format!("/api/sessions/{session}/design/exports/{}/file", export["id"].as_str().unwrap()), &ada).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, b"%PDF-1.7 deck");
    assert_eq!(headers["content-type"], "application/pdf");
    assert_eq!(headers["content-disposition"], format!("attachment; filename=\"pitch-for-the-bank-v{version}.pdf\"").as_str());
}

#[sqlx::test(migrations = "../../migrations")]
async fn asking_again_gives_the_same_export_and_one_that_failed_starts_over(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let render = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/render"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({ "error": "the deck has no slides (.deck > section.slide)", "log": "" })))
        .mount(&render)
        .await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    setup(&pool, ada.id, Some(&render.uri())).await;
    let session = chat_of(&pool, &ada).await;
    let version = save(&pool, session, &ada, &artifact(Kind::Deck, "Pitch", &[("index.html", DECK)])).await;
    let uri = format!("/api/sessions/{session}/design/exports");

    let (_, first) = app.send("POST", &uri, &ada, json!({ "version": version, "format": "pptx" })).await;
    let (_, again) = app.send("POST", &uri, &ada, json!({ "version": version, "format": "pptx" })).await;
    assert_eq!(first["id"], again["id"], "one export per version and format");

    next(&pool).await;
    let (_, listed) = app.get(&uri, &ada).await;
    assert_eq!(listed["exports"][0]["status"], "failed", "the render service's refusal isn't tried again");
    assert_eq!(listed["exports"][0]["error"], "the deck has no slides (.deck > section.slide)");
    assert!(next(&pool).await.is_none());

    let (status, retried) = app.send("POST", &uri, &ada, json!({ "version": version, "format": "pptx" })).await;
    assert_eq!((status, retried["id"].clone(), retried["status"].as_str()), (StatusCode::ACCEPTED, first["id"].clone(), Some("pending")));
    assert!(retried["error"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_video_made_with_fframes_goes_to_the_render_service_as_its_own_crate(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let render = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/render"))
        .respond_with(ResponseTemplate::new(200).insert_header("content-type", "video/mp4").set_body_bytes(b"....ftypmp4".to_vec()))
        .mount(&render)
        .await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    setup(&pool, ada.id, Some(&render.uri())).await;
    let session = chat_of(&pool, &ada).await;
    let video = artifact(Kind::Video, "Pre-order promo", &[("src/lib.rs", "pub struct NomiVideoVideo;"), ("src/scenes.rs", "// scenes"), ("notes.md", "not part of the crate")]);
    let version = save(&pool, session, &ada, &video).await;

    let (status, asked) = app.send("POST", &format!("/api/sessions/{session}/design/exports"), &ada, json!({ "version": version, "format": "mp4" })).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{asked}");
    next(&pool).await;
    let sent: Value = serde_json::from_slice(&render.received_requests().await.unwrap()[0].body).unwrap();
    assert_eq!(sent["kind"], "video-mp4");
    let paths: Vec<&str> = sent["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!(paths, vec!["src/lib.rs", "src/scenes.rs"], "only the crate's own modules and media");
}

#[sqlx::test(migrations = "../../migrations")]
async fn what_can_be_exported_follows_what_it_is(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    setup(&pool, ada.id, Some("http://render.invalid")).await;
    let session = chat_of(&pool, &ada).await;
    let deck = save(&pool, session, &ada, &artifact(Kind::Deck, "Pitch", &[("index.html", DECK)])).await;
    let html_video = save(&pool, session, &ada, &artifact(Kind::Video, "Promo", &[("index.html", "<div data-composition-id=\"a\" data-duration=\"5\"></div>")])).await;
    let design = save(&pool, session, &ada, &artifact(Kind::Design, "Home", &[("index.html", "<h1 data-design-id=\"a\">Hi</h1>")])).await;
    let uri = format!("/api/sessions/{session}/design/exports");
    for (version, format) in [(deck, "mp4"), (html_video, "mp4"), (html_video, "pdf"), (design, "pdf"), (deck, "gif"), (99, "pdf")] {
        let (status, why) = app.send("POST", &uri, &ada, json!({ "version": version, "format": format })).await;
        assert!(matches!(status, StatusCode::UNPROCESSABLE_ENTITY | StatusCode::NOT_FOUND), "{version} as {format}: {status} {why}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn exports_wait_for_the_render_service_and_stay_with_the_chats_people(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    let bo = app.person("bo@other.test").await;
    setup(&pool, ada.id, None).await;
    let session = chat_of(&pool, &ada).await;
    let deck = save(&pool, session, &ada, &artifact(Kind::Deck, "Pitch", &[("index.html", DECK)])).await;
    let uri = format!("/api/sessions/{session}/design/exports");
    let (status, _) = app.send("POST", &uri, &ada, json!({ "version": deck, "format": "pdf" })).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "no render service, no exports");

    setup(&pool, ada.id, Some("http://render.invalid")).await;
    let (status, asked) = app.send("POST", &uri, &ada, json!({ "version": deck, "format": "pdf" })).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    for (method, path) in [("POST", uri.clone()), ("GET", uri.clone()), ("GET", format!("{uri}/{}/file", asked["id"].as_str().unwrap()))] {
        let (status, _) = app.call(method, &path, Some(&bo.token), Some(json!({ "version": deck, "format": "pdf" }))).await;
        assert!(status == StatusCode::NOT_FOUND || status == StatusCode::FORBIDDEN, "{method} {path}: {status}");
    }
    let (status, _, _) = download(&app, &format!("{uri}/{}/file", asked["id"].as_str().unwrap()), &ada).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nothing to download until it's made");
}

#[sqlx::test(migrations = "../../migrations")]
async fn exports_asked_for_before_the_render_service_was_turned_off_wait_for_it(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let render = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/render"))
        .respond_with(ResponseTemplate::new(200).insert_header("content-type", "application/pdf").set_body_bytes(b"%PDF-1.7".to_vec()))
        .mount(&render)
        .await;
    let app = App::new(pool.clone());
    let ada = app.admin("ada@acme.test").await;
    setup(&pool, ada.id, Some(&render.uri())).await;
    let session = chat_of(&pool, &ada).await;
    let deck = save(&pool, session, &ada, &artifact(Kind::Deck, "Pitch", &[("index.html", DECK)])).await;
    let (status, asked) = app.send("POST", &format!("/api/sessions/{session}/design/exports"), &ada, json!({ "version": deck, "format": "pdf" })).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let id: Uuid = asked["id"].as_str().unwrap().parse().unwrap();

    setup(&pool, ada.id, None).await;
    for _ in 0..5 {
        assert_eq!(next(&pool).await, None, "nothing is taken while there's no render service");
    }
    let (status, attempts): (String, i32) = sqlx::query_as("SELECT status, attempts FROM design_exports WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!((status.as_str(), attempts), ("pending", 0), "it keeps every try for when the service is back");

    setup(&pool, ada.id, Some(&render.uri())).await;
    assert_eq!(next(&pool).await, Some(id));
    let status: String = sqlx::query_scalar("SELECT status FROM design_exports WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!(status, "ready");
}
