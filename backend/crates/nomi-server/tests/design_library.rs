use std::time::Duration;

use base64::Engine;
use nomi_agent_core::design_library::DesignLibrary;
use nomi_server::design_library::KeptDesignLibrary;
use nomi_server::mcp_ops::ReferenceSite;
use serde_json::{json, Value};
use sqlx::PgPool;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "library-key-for-tests";

fn design(id: &str) -> Value {
    json!({
        "id": id, "title": "Till", "kind": "app", "subject": "food", "character": "calm", "styles": ["dark"],
        "uses": ["take-orders"], "readable": "yes", "note": "Layout: The order is on the left.", "skip": "", "palette": ["#0a7d4f"]
    })
}

async fn library_answers(server: &MockServer, answer: ResponseTemplate) {
    server.reset().await;
    Mock::given(method("GET")).and(path("/api/notes")).and(header("authorization", format!("Bearer {KEY}").as_str())).respond_with(answer).mount(server).await;
}

fn sends(ids: &[&str], etag: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).insert_header("etag", etag).set_body_json(json!({ "designs": ids.iter().map(|id| design(id)).collect::<Vec<_>>() }))
}

fn nomi(pool: &PgPool, server: &MockServer) -> KeptDesignLibrary {
    let site = ReferenceSite::from_settings(Some(server.uri()), Some(KEY.to_string())).map(|site| ReferenceSite { answers_within: Duration::from_millis(400), ..site });
    KeptDesignLibrary::new(pool.clone(), site)
}

async fn ids(library: &KeptDesignLibrary) -> Vec<String> {
    library.designs().await.iter().map(|design| design.id.clone()).collect()
}

async fn an_hour_passes(pool: &PgPool) {
    sqlx::query("UPDATE design_library SET next_look_at = now() - interval '1 second'").execute(pool).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn nomi_keeps_working_with_the_library_switched_off(pool: PgPool) {
    let server = MockServer::start().await;
    library_answers(&server, sends(&["0001", "0002"], "\"one\"")).await;
    assert_eq!(ids(&nomi(&pool, &server)).await, ["0001", "0002"]);

    drop(server);
    an_hour_passes(&pool).await;
    let after_a_restart = KeptDesignLibrary::new(pool.clone(), None);
    assert_eq!(ids(&after_a_restart).await, ["0001", "0002"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_library_is_asked_once_an_hour_however_many_apps_start(pool: PgPool) {
    let server = MockServer::start().await;
    library_answers(&server, sends(&["0001"], "\"one\"")).await;
    let (one, other) = (nomi(&pool, &server), nomi(&pool, &server));
    for _ in 0..5 {
        ids(&one).await;
        ids(&other).await;
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_changed_library_replaces_the_copy_and_an_unchanged_one_sends_nothing(pool: PgPool) {
    let server = MockServer::start().await;
    library_answers(&server, sends(&["0001"], "\"one\"")).await;
    let library = nomi(&pool, &server);
    ids(&library).await;

    library_answers(&server, ResponseTemplate::new(304)).await;
    an_hour_passes(&pool).await;
    library.look_again().await.unwrap();
    let asked = server.received_requests().await.unwrap();
    assert_eq!(asked[0].headers.get("if-none-match").unwrap(), "\"one\"");
    assert_eq!(ids(&library).await, ["0001"]);

    library_answers(&server, sends(&["0001", "0003"], "\"two\"")).await;
    an_hour_passes(&pool).await;
    library.look_again().await.unwrap();
    assert_eq!(ids(&library).await, ["0001", "0003"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_wrong_answer_never_replaces_the_copy_and_nomi_tries_again_soon(pool: PgPool) {
    let server = MockServer::start().await;
    library_answers(&server, sends(&["0001"], "\"one\"")).await;
    let library = nomi(&pool, &server);
    ids(&library).await;

    let wrong = [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_string("<html>"),
        ResponseTemplate::new(200).set_body_json(json!({ "designs": [] })),
        sends(&["0002"], "\"two\"").set_delay(Duration::from_secs(3)),
    ];
    for answer in wrong {
        library_answers(&server, answer).await;
        an_hour_passes(&pool).await;
        let problem = library.look_again().await.unwrap_err();
        assert!(!problem.contains(KEY) && !problem.contains("127.0.0.1"), "{problem}");
        assert_eq!(ids(&library).await, ["0001"]);
        let tries_again_soon: bool = sqlx::query_scalar("SELECT next_look_at < now() + interval '10 minutes' FROM design_library").fetch_one(&pool).await.unwrap();
        assert!(tries_again_soon);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_the_library_there_are_still_the_built_in_cards_and_fonts(pool: PgPool) {
    let library = KeptDesignLibrary::new(pool.clone(), None);
    assert!(library.designs().await.is_empty());
    let card = library.closest_card("Kasir warung kopi", &[]).unwrap();
    assert_ne!(library.closest_card("Kasir warung kopi", std::slice::from_ref(&card.name)).unwrap().name, card.name);
    assert_eq!(library.fonts().len(), 40);
}

async fn has_a_picture(server: &MockServer, id: &str, answer: ResponseTemplate) {
    Mock::given(method("GET")).and(path(format!("/api/pictures/{id}"))).and(header("authorization", format!("Bearer {KEY}").as_str())).respond_with(answer).mount(server).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_design_comes_as_a_picture_every_model_can_open(pool: PgPool) {
    let mut webp = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2000, 1000).write_to(&mut webp, image::ImageFormat::WebP).unwrap();
    let server = MockServer::start().await;
    has_a_picture(&server, "0001", ResponseTemplate::new(200).set_body_bytes(webp.into_inner())).await;
    has_a_picture(&server, "0002", ResponseTemplate::new(200).set_body_string("<html>")).await;
    has_a_picture(&server, "0003", ResponseTemplate::new(404)).await;
    let library = nomi(&pool, &server);

    let picture = library.picture("0001", "design A".into()).await.unwrap();
    assert_eq!((picture.media_type.as_str(), picture.name.as_str()), ("image/jpeg", "design A"));
    let jpeg = image::load_from_memory(&base64::engine::general_purpose::STANDARD.decode(picture.data).unwrap()).unwrap();
    assert_eq!((jpeg.width(), jpeg.height()), (1024, 512));

    for id in ["0002", "0003", "gone", "../notes"] {
        assert_eq!(library.picture(id, "design B".into()).await, None, "{id}");
    }
    assert_eq!(KeptDesignLibrary::new(pool.clone(), None).picture("0001", "design C".into()).await, None);
}
