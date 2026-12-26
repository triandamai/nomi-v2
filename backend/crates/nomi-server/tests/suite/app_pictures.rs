use std::collections::HashMap;

use axum::http::StatusCode;
use nomi_agent_coding::files::save_bytes;
use nomi_agent_core::tools;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::{state, App, Person};

struct Cafe {
    app: App,
    ana: Person,
    project: Uuid,
}

fn wide_photo() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(320, 182).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

async fn cafe(pool: &PgPool) -> Cafe {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
    let mut conn = pool.acquire().await.unwrap();
    let secrets = tools::encrypt_secrets_with(&nomi_test_support::TEST_SETTINGS_KEY, &HashMap::from([(nomi_tools_images::SECRET_NAME.to_string(), "test-key".to_string())]));
    tools::save_settings(&mut conn, nomi_tools_images::TOOL_NAME, &json!({}), Some(secrets)).await.unwrap();
    let state = state(pool.clone());
    let storage = state.project_storage.clone();
    let app = App::with_state(pool.clone(), state);
    let ana = app.person(&format!("ana-{}@kopi.test", Uuid::new_v4())).await;
    let (project, _) = app.project(&ana, "Kopi Teduh").await;
    save_bytes(&mut conn, &storage, project, "static/images/toko.jpg", &wide_photo()).await.unwrap();
    Cafe { app, ana, project }
}

impl Cafe {
    fn path(&self) -> String {
        format!("/api/projects/{}/pictures", self.project)
    }

    async fn ask(&self, who: &Person, body: Value) -> (StatusCode, Value) {
        self.app.send("POST", &self.path(), who, body).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_asks_for_a_new_picture_in_their_own_words(pool: PgPool) {
    let cafe = cafe(&pool).await;
    let (status, first) = cafe.ask(&cafe.ana, json!({ "shows": "Meja kayu di teras, pagi hari" })).await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!((&first["path"], &first["alt"], &first["state"]), (&json!("static/images/meja-kayu-di-teras-pagi-hari.jpg"), &json!("Meja kayu di teras, pagi hari"), &json!("waiting")));
    let (_, second) = cafe.ask(&cafe.ana, json!({ "shows": "Meja kayu di teras, pagi hari" })).await;
    assert_eq!(second["path"], "static/images/meja-kayu-di-teras-pagi-hari-2.jpg", "nothing is painted over");
    let (_, shelf) = cafe.app.get(&cafe.path(), &cafe.ana).await;
    assert_eq!((&shelf["available"], &shelf["limit"], &shelf["left"]), (&json!(true), &json!(10), &json!(8)));
    assert_eq!(shelf["pictures"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_picture_can_start_from_one_that_is_in_the_app(pool: PgPool) {
    let cafe = cafe(&pool).await;
    let (status, changed) = cafe.ask(&cafe.ana, json!({ "shows": "Toko yang sama di malam hari", "like": "/images/toko.jpg?v=2", "change": true })).await;
    assert_eq!(status, StatusCode::CREATED, "{changed}");
    assert_eq!(changed["shape"], "16:9", "it keeps the shape of the place it stands in");
    let (_, new) = cafe.ask(&cafe.ana, json!({ "shows": "Teras toko", "like": "/images/toko.jpg" })).await;
    assert_eq!(new["shape"], "16:9");
    let from: Vec<Option<String>> = sqlx::query_scalar("SELECT source_path FROM app_pictures ORDER BY created_at").fetch_all(&pool).await.unwrap();
    assert_eq!(from, [Some("static/images/toko.jpg".to_string()), None]);
    let (status, _) = cafe.ask(&cafe.ana, json!({ "shows": "Lebih terang", "like": "https://example.com/toko.jpg", "change": true })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_months_pictures_can_run_out(pool: PgPool) {
    let cafe = cafe(&pool).await;
    sqlx::query("UPDATE plans SET monthly_pictures = 1").execute(&pool).await.unwrap();
    assert_eq!(cafe.ask(&cafe.ana, json!({ "shows": "Kopi susu" })).await.0, StatusCode::CREATED);
    let (status, answer) = cafe.ask(&cafe.ana, json!({ "shows": "Teh tarik" })).await;
    assert_eq!((status, &answer["error"]), (StatusCode::PAYMENT_REQUIRED, &json!("pictures_used_up")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn someone_elses_app_stays_closed(pool: PgPool) {
    let cafe = cafe(&pool).await;
    let budi = cafe.app.person("budi@lain.test").await;
    assert!(cafe.ask(&budi, json!({ "shows": "Kopi susu" })).await.0.is_client_error());
    assert!(cafe.app.get(&cafe.path(), &budi).await.0.is_client_error());
    assert_eq!(cafe.ask(&cafe.ana, json!({ "shows": "  " })).await.0, StatusCode::BAD_REQUEST);
}
