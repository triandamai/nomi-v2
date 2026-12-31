pub mod config;
pub mod crypto;
pub mod database;
pub mod llm_models;
pub mod model_choices;
pub mod provider_connections;

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProviderSettingsRow {
    pub setting_type: String,
    pub provider: String,
    pub model_id: String,
    pub api_key_encrypted: Vec<u8>,
    pub base_url: Option<String>,
    /// The provider connection it runs on, when it was set up from one.
    pub connection_id: Option<Uuid>,
}

pub async fn get_settings(pool: &PgPool, setting_type: &str) -> Result<Option<ProviderSettingsRow>, sqlx::Error> {
    sqlx::query_as::<_, ProviderSettingsRow>(
        "SELECT setting_type, provider, model_id, api_key_encrypted, base_url, connection_id \
         FROM provider_settings WHERE setting_type = $1",
    )
    .bind(setting_type)
    .fetch_optional(pool)
    .await
}

pub struct UpsertInput<'a> {
    pub setting_type: &'a str,
    pub provider: &'a str,
    pub model_id: &'a str,
    pub api_key_encrypted: Vec<u8>,
    pub base_url: Option<&'a str>,
    pub connection_id: Option<Uuid>,
    pub updated_by: Uuid,
}

pub async fn upsert_settings(pool: &PgPool, input: UpsertInput<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO provider_settings (setting_type, provider, model_id, api_key_encrypted, base_url, updated_by, connection_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (setting_type) DO UPDATE SET \
         provider = $2, model_id = $3, api_key_encrypted = $4, base_url = $5, updated_by = $6, connection_id = $7, updated_at = now()",
    )
    .bind(input.setting_type)
    .bind(input.provider)
    .bind(input.model_id)
    .bind(input.api_key_encrypted)
    .bind(input.base_url)
    .bind(input.updated_by)
    .bind(input.connection_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub fn mask_api_key(key: &str) -> String {
    if key.is_empty() {
        return String::new();
    }
    let tail: String = key.chars().rev().take(4).collect::<Vec<char>>().into_iter().rev().collect();
    format!("...{tail}")
}
