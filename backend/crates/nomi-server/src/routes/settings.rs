use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use nomi_auth::extractor::AuthClaims;
use nomi_settings as settings;
use settings::provider_connections::{self as connections, Scope};
use uuid::Uuid;

#[derive(Serialize)]
pub struct ProviderSettingsResponse {
    pub provider: String,
    pub model_id: String,
    pub base_url: Option<String>,
    pub api_key_masked: String,
    /// The connected provider it runs on, when it was set up from one.
    pub connection_id: Option<Uuid>,
    pub connection_label: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateProviderSettingsRequest {
    /// Not needed with `connection_id`: the connection says which provider it is.
    #[serde(default)]
    pub provider: String,
    pub model_id: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    /// Run on a provider connected under Models → Providers, with its key, instead of one typed here.
    pub connection_id: Option<Uuid>,
}

/// A connected provider embedding can run on: which embedding client it takes, its key, its address
/// and its name.
struct EmbeddingConnection {
    provider: &'static str,
    api_key: String,
    base_url: Option<String>,
    label: String,
}

async fn embedding_connection(state: &AppState, id: Uuid) -> Result<EmbeddingConnection, (StatusCode, &'static str)> {
    let connection = connections::get_connection(&state.pool, Scope::Admin, id)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load the provider"))?
        .ok_or((StatusCode::NOT_FOUND, "no such provider"))?;
    let provider = embedding_provider_for(&connection.kind).ok_or((StatusCode::BAD_REQUEST, "this provider can't make embeddings"))?;
    let api_key = match &connection.api_key_encrypted {
        Some(encrypted) => settings::crypto::decrypt(&state.settings_key, encrypted)
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to decrypt the provider's key"))?,
        None => String::new(),
    };
    Ok(EmbeddingConnection { provider, api_key, base_url: connection.base_url, label: connection.label })
}

/// The embedding client a connection of this kind takes; None when it has no embeddings Nomi reads.
pub fn embedding_provider_for(kind: &str) -> Option<&'static str> {
    match kind {
        "openai" => Some("openai"),
        "gemini" => Some("gemini"),
        "fake" => Some("fake"),
        _ => None,
    }
}

#[tracing::instrument(skip(state))]
async fn load_settings_response(
    state: &AppState,
    setting_type: &str,
) -> Result<Json<ProviderSettingsResponse>, (StatusCode, &'static str)> {
    let row = settings::get_settings(&state.pool, setting_type)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to load settings");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to load settings")
        })?
        .ok_or((StatusCode::NOT_FOUND, "settings not configured"))?;

    let api_key = settings::crypto::decrypt(&state.settings_key, &row.api_key_encrypted)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to decrypt stored api key"))?;

    let connection_label = match row.connection_id {
        Some(id) => connections::get_connection(&state.pool, Scope::Admin, id)
            .await
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load the provider"))?
            .map(|connection| connection.label),
        None => None,
    };
    tracing::debug!(provider = %row.provider, model_id = %row.model_id, "loaded provider settings");
    Ok(Json(ProviderSettingsResponse {
        provider: row.provider,
        model_id: row.model_id,
        base_url: row.base_url,
        api_key_masked: settings::mask_api_key(&api_key),
        connection_label: connection_label.clone(),
        connection_id: row.connection_id.filter(|_| connection_label.is_some()),
    }))
}

#[derive(Deserialize)]
pub struct FetchEmbeddingModelsRequest {
    #[serde(default)]
    pub provider: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    /// List what a connected provider offers, with its own key.
    pub connection_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct FetchedEmbeddingModel {
    pub id: String,
    pub label: Option<String>,
}

#[derive(Serialize)]
pub struct FetchEmbeddingModelsResponse {
    pub models: Vec<FetchedEmbeddingModel>,
}

#[tracing::instrument(skip(state, claims, req))]
pub async fn fetch_embedding_provider_models(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<FetchEmbeddingModelsRequest>,
) -> Result<Json<FetchEmbeddingModelsResponse>, (StatusCode, String)> {
    crate::routes::admin_access::require_admin(&claims, "models", "write").map_err(|(status, msg)| (status, msg.to_string()))?;

    let (provider, api_key, base_url) = match req.connection_id {
        Some(id) => {
            let connection = embedding_connection(&state, id).await.map_err(|(status, msg)| (status, msg.to_string()))?;
            (connection.provider.to_string(), connection.api_key, connection.base_url)
        }
        None => {
            if !["openai", "gemini", "cohere", "fake"].contains(&req.provider.as_str()) {
                return Err((StatusCode::BAD_REQUEST, "unknown provider (expected openai, gemini, cohere, or fake)".to_string()));
            }
            let api_key = resolve_api_key(&state, "embedding", req.api_key.as_deref(), req.provider == "fake")
                .await
                .map_err(|(status, msg)| (status, msg.to_string()))?;
            (req.provider.clone(), api_key, req.base_url.clone())
        }
    };

    let provider_kind = match provider.as_str() {
        "openai" => nomi_embedding::EmbeddingProviderKind::OpenAi,
        "gemini" => nomi_embedding::EmbeddingProviderKind::Gemini,
        "cohere" => nomi_embedding::EmbeddingProviderKind::Cohere,
        _ => nomi_embedding::EmbeddingProviderKind::Fake,
    };
    let config = nomi_embedding::EmbeddingConfig { provider: provider_kind, model_id: String::new(), api_key, base_url };
    let models = nomi_embedding::list_embedding_provider_models(config, state.http_client.clone())
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

    Ok(Json(FetchEmbeddingModelsResponse {
        models: models.into_iter().map(|m| FetchedEmbeddingModel { id: m.id, label: m.label }).collect(),
    }))
}

#[tracing::instrument(skip(state, claims))]
pub async fn get_embedding_settings(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<ProviderSettingsResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "models", "view")?;
    load_settings_response(&state, "embedding").await
}

async fn resolve_api_key(
    state: &AppState,
    setting_type: &str,
    submitted: Option<&str>,
    is_fake: bool,
) -> Result<String, (StatusCode, &'static str)> {
    if let Some(key) = submitted {
        if !key.is_empty() {
            return Ok(key.to_string());
        }
    }
    let existing = settings::get_settings(&state.pool, setting_type)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to load existing settings"))?;
    match existing {
        Some(row) => settings::crypto::decrypt(&state.settings_key, &row.api_key_encrypted)
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to decrypt stored api key")),
        None if is_fake => Ok(String::new()),
        None => Err((StatusCode::BAD_REQUEST, "api_key is required for a new non-fake provider configuration")),
    }
}

#[tracing::instrument(skip(state, claims, req))]
pub async fn put_embedding_settings(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Json(req): Json<UpdateProviderSettingsRequest>,
) -> Result<Json<ProviderSettingsResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "models", "write")?;
    tracing::info!(
        provider = %req.provider,
        model_id = %req.model_id,
        has_api_key = req.api_key.is_some(),
        updated_by = %claims.sub,
        "updating embedding provider settings"
    );

    let (provider, api_key, base_url, connection_label) = match req.connection_id {
        Some(id) => {
            let connection = embedding_connection(&state, id).await?;
            (connection.provider.to_string(), connection.api_key, connection.base_url, Some(connection.label))
        }
        None => {
            if !["openai", "gemini", "cohere", "fake"].contains(&req.provider.as_str()) {
                return Err((StatusCode::BAD_REQUEST, "unknown provider (expected openai, gemini, cohere, or fake)"));
            }
            let api_key = resolve_api_key(&state, "embedding", req.api_key.as_deref(), req.provider == "fake").await?;
            (req.provider.clone(), api_key, req.base_url.clone(), None)
        }
    };
    let is_fake = provider == "fake";
    if !is_fake && req.model_id.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "model_id is required for a non-fake provider"));
    }
    if !is_fake && api_key.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "api_key is required for a non-fake provider"));
    }

    settings::upsert_settings(
        &state.pool,
        settings::UpsertInput {
            setting_type: "embedding",
            provider: &provider,
            model_id: &req.model_id,
            api_key_encrypted: settings::crypto::encrypt(&state.settings_key, &api_key),
            base_url: base_url.as_deref(),
            connection_id: req.connection_id,
            updated_by: claims.sub,
        },
    )
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "failed to save settings"))?;

    Ok(Json(ProviderSettingsResponse {
        provider,
        model_id: req.model_id,
        base_url,
        api_key_masked: settings::mask_api_key(&api_key),
        connection_id: req.connection_id,
        connection_label,
    }))
}
