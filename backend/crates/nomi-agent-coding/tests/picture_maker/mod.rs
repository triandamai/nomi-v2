use std::collections::HashMap;

use nomi_agent_core::tools;
use nomi_test_support::TEST_SETTINGS_KEY;
use nomi_tools_images::{SECRET_NAME, TOOL_NAME};
use serde_json::json;
use sqlx::PgPool;

pub async fn is_set_up(pool: &PgPool) {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(TEST_SETTINGS_KEY));
    let secrets = tools::encrypt_secrets_with(&TEST_SETTINGS_KEY, &HashMap::from([(SECRET_NAME.to_string(), "test-key".to_string())]));
    tools::save_settings(&mut pool.acquire().await.unwrap(), TOOL_NAME, &json!({}), Some(secrets)).await.unwrap();
}
