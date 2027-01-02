//! The admin's image settings and key, as Admin → Tools saves them.

use std::collections::HashMap;

use nomi_tool::tools as tool_settings;
use nomi_tools_images::{is_ready, ready_makers, settings, with_first, ImageSettings, DEFAULT_MODEL, MUSE, NANO_BANANA, OPENROUTER_SECRET_NAME, SECRET_NAME, TOOL_NAME};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_saved_means_the_defaults(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let (saved, secrets) = settings(&mut conn).await;
    assert_eq!(saved, ImageSettings::default());
    assert!(secrets.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_admins_model_size_and_key_are_read_back(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let key = tool_settings::settings_key().expect("SETTINGS_ENCRYPTION_KEY is set for the tests");
    let secrets = tool_settings::encrypt_secrets_with(&key, &HashMap::from([(SECRET_NAME.to_string(), "saved-key".to_string())]));
    tool_settings::save_settings(&mut conn, TOOL_NAME, &json!({"model": "gemini-3-pro-image", "image_size": "2K"}), Some(secrets)).await.unwrap();

    let (saved, secrets) = settings(&mut conn).await;
    assert_eq!((saved.model.as_str(), saved.image_size.as_str()), ("gemini-3-pro-image", "2K"));
    assert_eq!(secrets.get(SECRET_NAME).map(String::as_str), Some("saved-key"));
    assert!(is_ready(&mut conn).await, "a saved key is enough");

    tool_settings::save_settings(&mut conn, TOOL_NAME, &json!({"model": "", "image_size": "8K"}), None).await.unwrap();
    let (fixed, _) = settings(&mut conn).await;
    assert_eq!((fixed.model.as_str(), fixed.image_size.as_str()), (DEFAULT_MODEL, "1K"), "nonsense falls back to the defaults");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_openrouter_key_alone_is_enough(pool: PgPool) {
    std::env::remove_var("OPENROUTER_API_KEY");
    std::env::remove_var("GEMINI_API_KEY");
    let mut conn = pool.acquire().await.unwrap();
    assert!(!is_ready(&mut conn).await);
    let key = tool_settings::settings_key().expect("SETTINGS_ENCRYPTION_KEY is set for the tests");
    let secrets = tool_settings::encrypt_secrets_with(&key, &HashMap::from([(OPENROUTER_SECRET_NAME.to_string(), "saved-key".to_string())]));
    tool_settings::save_settings(&mut conn, TOOL_NAME, &json!({}), Some(secrets)).await.unwrap();
    assert!(is_ready(&mut conn).await);
    let models: Vec<String> = ready_makers(&mut conn).await.into_iter().map(|maker| maker.model).collect();
    assert_eq!(models, [MUSE, NANO_BANANA]);

    let order = |makers: Vec<nomi_tools_images::Maker>| makers.into_iter().map(|maker| maker.model).collect::<Vec<_>>();
    let makers = ready_makers(&mut conn).await;
    assert_eq!(order(with_first(&mut conn, makers.clone(), Some(NANO_BANANA)).await), [NANO_BANANA, MUSE], "a plan's own comes first");
    assert_eq!(order(with_first(&mut conn, makers.clone(), None).await), [MUSE, NANO_BANANA]);
    assert_eq!(order(with_first(&mut conn, makers, Some("no-key-for-this")).await), [MUSE, NANO_BANANA], "without a key for it, everyone's");
    assert!(with_first(&mut conn, Vec::new(), Some(MUSE)).await.is_empty(), "no pictures at all stays that way");
}

#[test]
fn requests_go_to_google_unless_told_otherwise() {
    assert!(nomi_tools_images::base_url().starts_with("https://") || std::env::var(nomi_tools_images::ENV_BASE_URL).is_ok());
    assert_eq!(nomi_tools_images::BASE_URL, "https://generativelanguage.googleapis.com");
}
