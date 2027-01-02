mod picture_maker;

use std::time::Duration;

use base64::Engine;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_string_contains, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

use nomi_agent_coding::pictures;
use nomi_agent_coding::CodingAgent;
use nomi_agent_core::{ContentBlock, SubAgent, ToolOutcome};
use nomi_storage::ProjectStore;
use nomi_tools_images::{Maker, GOOGLE_MODEL, MUSE};

struct App {
    pool: PgPool,
    koda: CodingAgent,
    storage: ProjectStore,
    google: MockServer,
    user: Uuid,
    session: Uuid,
    project: Uuid,
    seat: Uuid,
}

fn picture(width: u32, height: u32) -> Vec<u8> {
    let noise = image::RgbImage::from_fn(width, height, |x, y| image::Rgb([(x * 7 % 251) as u8, (y * 13 % 241) as u8, ((x * y) % 239) as u8]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(noise).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn made() -> ResponseTemplate {
    let data = base64::engine::general_purpose::STANDARD.encode(picture(2400, 1350));
    ResponseTemplate::new(200).set_body_json(json!({ "output_image": { "mime_type": "image/png", "data": data } }))
}

fn refused(status: u16) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "error": { "message": "no" } }))
}

impl App {
    async fn new(pool: &PgPool) -> App {
        let storage = ProjectStore::at(std::env::temp_dir().join(format!("nomi-pictures-{}", Uuid::new_v4())));
        let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
        let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Teduh') RETURNING id").fetch_one(pool).await.unwrap();
        let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id")
            .bind(org)
            .bind(user)
            .bind(Uuid::new_v4().to_string())
            .fetch_one(pool)
            .await
            .unwrap();
        let project: Uuid = sqlx::query_scalar("INSERT INTO projects (user_id, session_id, org_id, name, build_order, stack) VALUES ($1, $2, $3, 'Kopi Teduh', 'build_first', 'sveltekit') RETURNING id")
            .bind(user)
            .bind(session)
            .bind(org)
            .fetch_one(pool)
            .await
            .unwrap();
        let seat: Uuid = sqlx::query_scalar(
            "WITH who AS (INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($2, 'web', gen_random_uuid()::text) RETURNING id) \
             INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status) SELECT $1, id, 'coding', 'active' FROM who RETURNING id",
        )
        .bind(session)
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO build_journeys (project_id) VALUES ($1)").bind(project).execute(pool).await.unwrap();
        App { pool: pool.clone(), koda: CodingAgent::new(storage.clone()), storage, google: MockServer::start().await, user, session, project, seat }
    }

    fn google(&self) -> Maker {
        Maker { model: GOOGLE_MODEL.into(), base_url: self.google.uri(), key: "test-key".into() }
    }

    async fn asks_for(&self, pictures: Value) -> Result<ToolOutcome, String> {
        let mut conn = self.pool.acquire().await.unwrap();
        let input = json!({ "project_id": self.project, "style": "Soft morning light, warm brown and cream", "pictures": pictures });
        self.koda.execute_tool(&mut conn, self.session, self.seat, self.user, "make_pictures", input).await
    }

    async fn answers(&self, answer: ResponseTemplate) {
        Mock::given(method("POST")).respond_with(answer).mount(&self.google).await;
    }

    async fn makes_all(&self) {
        self.makes_all_with(&[self.google()]).await;
    }

    async fn makes_all_with(&self, makers: &[Maker]) {
        for _ in 0..6 {
            pictures::make_due(&self.pool, &self.storage, makers, None).await.unwrap();
        }
    }

    async fn bills(&self) -> Vec<(String, String, f64)> {
        sqlx::query_as("SELECT provider, model_id, cost_usd::float8 FROM llm_usage ORDER BY created_at").fetch_all(&self.pool).await.unwrap()
    }

    async fn states(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT state FROM app_pictures WHERE project_id = $1 ORDER BY created_at, path").bind(self.project).fetch_all(&self.pool).await.unwrap()
    }

    async fn limit(&self, monthly: i32) {
        sqlx::query("UPDATE plans SET monthly_pictures = $1 WHERE slug = 'free'").bind(monthly).execute(&self.pool).await.unwrap();
    }

    async fn asked_google(&self) -> Vec<Value> {
        self.google.received_requests().await.unwrap().iter().map(|request| request.body_json().unwrap()).collect()
    }
}

fn hero() -> Value {
    json!({ "name": "halaman-depan", "shows": "The counter of a small coffee shop", "alt": "Meja bar Kopi Teduh", "shape": "16:9", "large": true })
}

fn cup(name: &str) -> Value {
    json!({ "name": name, "shows": "A glass of iced palm sugar coffee", "alt": "Es kopi susu gula aren", "shape": "4:5" })
}

fn on_green() -> ResponseTemplate {
    let bike = image::RgbImage::from_fn(1200, 900, |x, y| if (300..900).contains(&x) && (200..700).contains(&y) { image::Rgb([40, 40, 44]) } else { image::Rgb([0, 250, 20]) });
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(bike).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let data = base64::engine::general_purpose::STANDARD.encode(bytes.into_inner());
    ResponseTemplate::new(200).set_body_json(json!({ "output_image": { "mime_type": "image/png", "data": data } }))
}

fn bike() -> Value {
    json!({ "name": "motor", "shows": "A small electric motorbike from the side", "alt": "Motor listrik", "shape": "4:3", "cut_out": true })
}

fn states_in(posted: &ToolOutcome) -> Vec<(String, String)> {
    match &posted.block {
        Some(ContentBlock::AppPictures { pictures, .. }) => pictures.iter().map(|picture| (picture.path.clone(), format!("{:?}", picture.state))).collect(),
        other => panic!("{other:?}"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn koda_goes_on_writing_while_his_pictures_are_made(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    let asked = app.asks_for(json!([hero(), cup("es-kopi-susu")])).await.unwrap();
    assert!(app.asked_google().await.is_empty(), "he waits for nothing");
    assert_eq!(states_in(&asked), [("static/images/halaman-depan.jpg".into(), "Waiting".into()), ("static/images/es-kopi-susu.jpg".into(), "Waiting".into())]);
    assert!(asked.display_text.contains("<Picture src=\"/images/halaman-depan.jpg\" alt=\"Meja bar Kopi Teduh\" shape=\"16/9\" />"), "{}", asked.display_text);
    assert!(app.storage.get_bytes(&format!("{}/src/lib/components/ui/picture/picture.svelte", app.project)).await.unwrap().is_some(), "an app from before has the component too");

    app.makes_all().await;
    assert_eq!(app.states().await, ["made", "made"]);
    let kept = app.storage.get_bytes(&format!("{}/static/images/halaman-depan.jpg", app.project)).await.unwrap().unwrap();
    let seen = image::load_from_memory(&kept).unwrap();
    assert!(seen.width() <= 1600 && kept.len() <= 250 * 1024, "{} px, {} KB", seen.width(), kept.len() / 1024);
    let asked = app.asked_google().await;
    let large = asked.iter().find(|body| body["input"].as_str().unwrap().contains("coffee shop")).unwrap();
    assert_eq!((&large["response_format"]["image_size"], &large["response_format"]["aspect_ratio"]), (&json!("2K"), &json!("16:9")));
    assert!(asked.iter().all(|body| body["input"].as_str().unwrap().contains("Soft morning light")), "they share one style");
}

#[sqlx::test(migrations = "../../migrations")]
async fn his_pictures_are_in_files_and_media_and_never_replace_a_file_of_the_person(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    sqlx::query("INSERT INTO project_media_files (project_id, name, content_type, category, size_bytes, storage_key) VALUES ($1, 'es-kopi-susu.jpg', 'image/jpeg', 'image', 5, 'theirs')").bind(app.project).execute(&pool).await.unwrap();
    app.asks_for(json!([hero(), cup("es-kopi-susu")])).await.unwrap();
    app.makes_all().await;
    assert_eq!(app.states().await, ["made", "made"]);
    let kept: Vec<(String, String, String)> = sqlx::query_as("SELECT name, storage_key, category FROM project_media_files WHERE project_id = $1 ORDER BY name").bind(app.project).fetch_all(&pool).await.unwrap();
    assert_eq!(kept.iter().map(|(name, _, kind)| (name.as_str(), kind.as_str())).collect::<Vec<_>>(), [("es-kopi-susu.jpg", "image"), ("halaman-depan.jpg", "image")]);
    assert_eq!(kept[0].1, "theirs");
    let bytes = nomi_storage::blob::attachment_store().get_bytes(&kept[1].1).await.unwrap();
    assert!(bytes.is_some_and(|bytes| bytes.starts_with(&[0xff, 0xd8])), "it can be opened there");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_card_in_the_chat_follows_each_picture(pool: PgPool) {
    let app = App::new(&pool).await;
    Mock::given(method("POST")).and(body_string_contains("coffee shop")).respond_with(made()).mount(&app.google).await;
    app.answers(refused(400)).await;
    let asked = app.asks_for(json!([hero(), cup("es-kopi-susu")])).await.unwrap();
    sqlx::query("INSERT INTO messages (session_id, content, content_blocks, agent_display_name) VALUES ($1, 'x', $2, 'Koda')").bind(app.session).bind(json!([asked.block])).execute(&pool).await.unwrap();
    app.makes_all().await;
    let shown: Vec<String> = sqlx::query_scalar("SELECT jsonb_array_elements(content_blocks->0->'pictures')->>'state' FROM messages WHERE session_id = $1").bind(app.session).fetch_all(&pool).await.unwrap();
    assert_eq!(shown, ["made", "failed"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_product_can_stand_on_the_page_without_its_background(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(on_green()).await;
    let asked = app.asks_for(json!([bike()])).await.unwrap();
    assert!(asked.display_text.contains("<Picture src=\"/images/motor.webp\" alt=\"Motor listrik\" shape=\"4/3\" class=\"bg-transparent\" />"), "{}", asked.display_text);
    app.makes_all().await;
    assert_eq!(app.states().await, ["made"]);
    let sent = app.asked_google().await.remove(0);
    assert!(sent["input"].as_str().unwrap().contains("#00FF00") && sent["response_format"]["mime_type"] == "image/png", "{sent}");
    let kept = app.storage.get_bytes(&format!("{}/static/images/motor.webp", app.project)).await.unwrap().unwrap();
    let seen = image::load_from_memory(&kept).unwrap().to_rgba8();
    assert!((seen.width() as f32 / seen.height() as f32 - 4.0 / 3.0).abs() < 0.01, "{:?}", seen.dimensions());
    assert_eq!((seen.get_pixel(0, 0)[3], seen.get_pixel(seen.width() / 2, seen.height() / 2)[3]), (0, 255));
    let kind: String = sqlx::query_scalar("SELECT content_type FROM project_media_files WHERE project_id = $1 AND name = 'motor.webp'").bind(app.project).fetch_one(&pool).await.unwrap();
    assert_eq!(kind, "image/webp");

    picture_maker::is_set_up(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let again = pictures::ByHand { shows: "The same motorbike in red".into(), like: Some("/images/motor.webp".into()), change: true };
    let by_hand = pictures::ask_by_hand(&mut conn, &app.storage, app.project, app.user, again).await;
    let by_hand = by_hand.unwrap();
    assert!(by_hand.path.ends_with(".webp") && by_hand.shape == "4:3", "{} {}", by_hand.path, by_hand.shape);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_cut_out_that_kept_its_background_never_lands_on_the_page(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    app.asks_for(json!([bike()])).await.unwrap();
    app.makes_all().await;
    assert_eq!(app.states().await, ["failed"]);
    let asked = app.asked_google().await;
    assert!(asked.len() == 2 && asked.iter().all(|body| body["input"].as_str().unwrap().contains("#00FF00")), "both tries ask for a plain ground");
    assert!(app.storage.get_bytes(&format!("{}/static/images/motor.webp", app.project)).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_picture_that_fails_is_tried_once_more_in_simpler_words_and_costs_nothing(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(refused(400)).await;
    app.asks_for(json!([hero()])).await.unwrap();
    app.makes_all().await;
    assert_eq!(app.states().await, ["failed"]);
    let asked = app.asked_google().await;
    assert_eq!(asked.len(), 2);
    assert!(asked[1]["input"].as_str().unwrap().contains("Meja bar Kopi Teduh") && !asked[1]["input"].as_str().unwrap().contains("The counter"));
    let paid: i64 = sqlx::query_scalar("SELECT count(*) FROM llm_usage").fetch_one(&pool).await.unwrap();
    assert_eq!(paid, 0);
}

async fn muse(answer: ResponseTemplate) -> (MockServer, Maker) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(answer).mount(&server).await;
    let maker = Maker { model: MUSE.into(), base_url: server.uri(), key: "test-key".into() };
    (server, maker)
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_bill_names_the_model_that_made_the_picture(pool: PgPool) {
    let app = App::new(&pool).await;
    let data = base64::engine::general_purpose::STANDARD.encode(picture(1600, 900));
    let (_server, muse) = muse(ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "b64_json": data, "media_type": "image/png" }], "usage": { "cost": 0.01 } }))).await;
    app.asks_for(json!([hero()])).await.unwrap();
    app.makes_all_with(&[muse, app.google()]).await;
    assert_eq!(app.states().await, ["made"]);
    assert_eq!(app.bills().await, [("openrouter".into(), MUSE.into(), 0.01)]);
    assert!(app.asked_google().await.is_empty(), "the spare isn't asked when it isn't needed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn when_the_chosen_model_is_down_the_spare_makes_the_same_picture(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    let (_server, muse) = muse(refused(502)).await;
    app.asks_for(json!([hero()])).await.unwrap();
    app.makes_all_with(&[muse, app.google()]).await;
    assert_eq!(app.states().await, ["made"]);
    assert_eq!(app.bills().await, [("google".into(), GOOGLE_MODEL.into(), 0.0504)]);
    assert!(app.asked_google().await[0]["input"].as_str().unwrap().contains("The counter"), "in the words Koda chose, not the simpler ones");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_picture_a_stopped_server_left_behind_is_made_after_all(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    app.asks_for(json!([hero()])).await.unwrap();
    sqlx::query("UPDATE app_pictures SET state = 'making', tries = 1, started_at = now() - interval '1 minute'").execute(&pool).await.unwrap();
    app.makes_all().await;
    assert_eq!(app.states().await, ["making"], "another server may still be making it");
    sqlx::query("UPDATE app_pictures SET started_at = now() - interval '6 minutes'").execute(&pool).await.unwrap();
    app.makes_all().await;
    assert_eq!(app.states().await, ["made"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_month_has_so_many_pictures_and_no_tokens_go_to_them(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    app.limit(3).await;
    app.asks_for(json!([hero(), cup("a")])).await.unwrap();
    let some = app.asks_for(json!([cup("b"), cup("c")])).await.unwrap();
    assert_eq!(states_in(&some).len(), 1, "what is still being made counts already");
    assert!(some.display_text.contains("static/images/c.jpg"), "Koda hears which one isn't made: {}", some.display_text);
    app.makes_all().await;
    assert!(app.asks_for(json!([cup("d")])).await.unwrap_err().contains("this month"));

    let mut conn = pool.acquire().await.unwrap();
    let month = nomi_usage::pictures::this_month(&mut conn, app.user).await.unwrap();
    assert_eq!((month.limit, month.used, month.left()), (3, 3, 0));
    assert_eq!(nomi_usage::month(&pool, app.user, None).await.unwrap().tokens_used, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_version_has_at_most_eight_pictures(pool: PgPool) {
    let app = App::new(&pool).await;
    app.limit(100).await;
    assert!(app.asks_for(json!((0..9).map(|n| cup(&format!("kopi-{n}"))).collect::<Vec<_>>())).await.is_err());
    app.asks_for(json!((0..8).map(|n| cup(&format!("kopi-{n}"))).collect::<Vec<_>>())).await.unwrap();
    assert!(app.asks_for(json!([cup("satu-lagi")])).await.unwrap_err().contains("first version"));
    sqlx::query("UPDATE build_journeys SET first_version_at = now()").execute(&pool).await.unwrap();
    assert!(app.asks_for(json!([cup("satu-lagi")])).await.is_ok(), "more when the person asks for it later");
}

#[test]
fn koda_hears_how_many_pictures_there_are_and_that_each_shows_its_own_product() {
    let told = pictures::make_pictures_tool_definition();
    let most = told.input_schema["properties"]["pictures"]["maxItems"].to_string();
    assert_eq!(most, "8");
    for says in [&format!("up to {most} at once"), "each picture shows exactly that product"] {
        assert!(told.description.contains(says), "{says}: {}", told.description);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_picture_of_the_person_is_never_painted_over(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    let mut conn = pool.acquire().await.unwrap();
    nomi_agent_coding::files::save_bytes(&mut conn, &app.storage, app.project, "static/images/toko.jpg", b"their own photo").await.unwrap();
    assert!(app.asks_for(json!([cup("toko")])).await.unwrap_err().contains("static/images/toko.jpg"));

    let change = json!({ "name": "toko-malam", "shows": "The same shop at night", "alt": "Toko di malam hari", "shape": "16:9", "change": "static/images/toko.jpg" });
    app.asks_for(json!([change])).await.unwrap();
    app.makes_all().await;
    let sent = app.asked_google().await.remove(0);
    assert_eq!(sent["input"][1]["data"], base64::engine::general_purpose::STANDARD.encode(b"their own photo"));
    assert_eq!(app.storage.get_bytes(&format!("{}/static/images/toko.jpg", app.project)).await.unwrap().unwrap(), b"their own photo");
}

#[sqlx::test(migrations = "../../migrations")]
async fn pictures_that_arrive_later_join_the_version_the_app_is_at(pool: PgPool) {
    let app = App::new(&pool).await;
    app.answers(made()).await;
    app.asks_for(json!([hero(), cup("a")])).await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let by_hand = nomi_agent_coding::files::bump_files_version_by(&mut conn, app.project, app.user).await.unwrap();
    sqlx::query("UPDATE projects SET checked_version = files_version WHERE id = $1").bind(app.project).execute(&pool).await.unwrap();
    app.makes_all().await;
    let (version, checked): (i64, bool) = sqlx::query_as("SELECT version, checked_version = files_version FROM projects WHERE id = $1").bind(app.project).fetch_one(&pool).await.unwrap();
    assert_eq!(version, by_hand, "no version of their own");
    assert!(checked, "a picture doesn't undo the check of the code");
    let kept: Vec<String> = sqlx::query_scalar("SELECT path FROM project_version_files WHERE project_id = $1 AND version = $2 AND path LIKE 'static/images/%' ORDER BY path").bind(app.project).bind(version).fetch_all(&pool).await.unwrap();
    assert_eq!(kept, ["static/images/a.jpg", "static/images/halaman-depan.jpg"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_last_check_waits_for_the_pictures_but_not_forever(pool: PgPool) {
    let app = App::new(&pool).await;
    app.asks_for(json!([hero()])).await.unwrap();
    let mut db = nomi_agent_core::Db::new(&pool);
    let began = std::time::Instant::now();
    pictures::wait_for(&mut db, app.project, Duration::from_millis(600)).await;
    assert!(began.elapsed() >= Duration::from_millis(600));
    sqlx::query("UPDATE app_pictures SET state = 'made'").execute(&pool).await.unwrap();
    let began = std::time::Instant::now();
    pictures::wait_for(&mut db, app.project, Duration::from_secs(30)).await;
    assert!(began.elapsed() < Duration::from_secs(2));
}
