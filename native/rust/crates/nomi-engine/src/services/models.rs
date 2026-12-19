use reqwest::Method;
use serde::{Deserialize, Serialize};

use super::{Services, NO_BODY};
use crate::error::NomiError;

const LLM: &str = "llm";
const MODEL_OPTIONS: &str = "model-options";
const DEFAULT_MODEL: &str = "default-model";
const MODELS: &str = "models";
const CODING_SELECTION: &str = "coding-selection";
const PROVIDERS: &str = "providers";
const CONNECTIONS: &str = "connections";
const SESSIONS: &str = "sessions";
const MODEL: &str = "model";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct ModelOption {
    pub key: String,
    pub label: String,
    pub model_id: String,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct ModelGroup {
    pub id: String,
    pub source: String,
    pub provider_id: String,
    #[serde(default)]
    pub has_logo: bool,
    pub label: String,
    pub connection_id: Option<String>,
    pub error: Option<String>,
    #[serde(default)]
    pub models: Vec<ModelOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct ModelChoice {
    pub key: String,
    pub label: String,
    pub model_id: String,
    pub provider_id: String,
    pub provider_label: String,
    #[serde(default)]
    pub has_logo: bool,
    #[serde(default)]
    pub chat_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct ModelOptions {
    #[serde(default)]
    pub groups: Vec<ModelGroup>,
    pub current: Option<ModelChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelVisibilityChange {
    pub key: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct UserModelOption {
    pub id: String,
    pub label: String,
    pub provider: String,
    pub provider_label: String,
    pub model_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WireCodingSelection {
    Default,
    SameAsChat,
    Admin { admin_model_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UserModelsOverview {
    pub admin_models: Vec<UserModelOption>,
    pub coding_kind: String,
    pub coding_admin_model_id: Option<String>,
    pub default_coding_model_id: Option<String>,
}

#[derive(Deserialize, serde::Serialize)]
struct WireUserModelsResponse {
    #[serde(default)]
    admin_models: Vec<UserModelOption>,
    coding: WireCodingSelection,
    default_coding_model_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct LlmProvider {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub recommended: bool,
    pub auth_type: String,
    pub kind: String,
    pub default_base_url: Option<String>,
    #[serde(default)]
    pub model_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct LlmConnection {
    pub id: String,
    pub provider_id: String,
    pub label: String,
    pub auth_type: String,
    pub kind: String,
    pub base_url: Option<String>,
    pub api_key_masked: Option<String>,
}

#[derive(Deserialize, serde::Serialize)]
struct ModelChoiceEnvelope {
    model: Option<ModelChoice>,
}

#[derive(Serialize)]
struct KeyBody<'a> {
    key: &'a str,
}

#[derive(Serialize)]
struct VisibilityBody<'a> {
    changes: &'a [ModelVisibilityChange],
}

#[derive(Serialize)]
struct CodingSelectionBody<'a> {
    kind: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    admin_model_id: Option<&'a str>,
}

#[derive(Deserialize, serde::Serialize)]
struct ProvidersEnvelope {
    #[serde(default)]
    providers: Vec<LlmProvider>,
}

#[derive(Deserialize, serde::Serialize)]
struct ConnectionsEnvelope {
    #[serde(default)]
    connections: Vec<LlmConnection>,
}

#[derive(Serialize)]
struct ConnectProviderBody<'a> {
    provider_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    api_key: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    base_url: Option<&'a str>,
}

impl Services {
    pub async fn model_options(&self) -> Result<ModelOptions, NomiError> {
        self.get(&[LLM, MODEL_OPTIONS], &[]).await
    }

    pub async fn set_model_visibility(
        &self,
        changes: Vec<ModelVisibilityChange>,
    ) -> Result<(), NomiError> {
        let body = VisibilityBody { changes: &changes };
        self.call(Method::PUT, &[LLM, MODEL_OPTIONS], Some(&body))
            .await
    }

    pub async fn chat_model(&self, session_id: &str) -> Result<Option<ModelChoice>, NomiError> {
        Ok(self
            .get::<ModelChoiceEnvelope>(&[SESSIONS, session_id, MODEL], &[])
            .await?
            .model)
    }

    pub async fn set_chat_model(
        &self,
        session_id: &str,
        key: &str,
    ) -> Result<Option<ModelChoice>, NomiError> {
        let body = KeyBody { key };
        Ok(self
            .call_for::<ModelChoiceEnvelope>(
                Method::PUT,
                &[SESSIONS, session_id, MODEL],
                Some(&body),
            )
            .await?
            .model)
    }

    pub async fn set_default_model(&self, key: &str) -> Result<Option<ModelChoice>, NomiError> {
        let body = KeyBody { key };
        Ok(self
            .call_for::<ModelChoiceEnvelope>(Method::PUT, &[LLM, DEFAULT_MODEL], Some(&body))
            .await?
            .model)
    }

    pub async fn user_models(&self) -> Result<UserModelsOverview, NomiError> {
        let wire: WireUserModelsResponse = self.get(&[LLM, MODELS], &[]).await?;
        let (coding_kind, coding_admin_model_id) = match wire.coding {
            WireCodingSelection::Default => ("default".to_owned(), None),
            WireCodingSelection::SameAsChat => ("same_as_chat".to_owned(), None),
            WireCodingSelection::Admin { admin_model_id } => {
                ("admin".to_owned(), Some(admin_model_id))
            }
        };
        Ok(UserModelsOverview {
            admin_models: wire.admin_models,
            coding_kind,
            coding_admin_model_id,
            default_coding_model_id: wire.default_coding_model_id,
        })
    }

    pub async fn set_coding_selection(
        &self,
        kind: &str,
        admin_model_id: Option<&str>,
    ) -> Result<(), NomiError> {
        let body = CodingSelectionBody {
            kind,
            admin_model_id,
        };
        self.call(Method::PUT, &[LLM, CODING_SELECTION], Some(&body))
            .await
    }

    pub async fn llm_providers(&self) -> Result<Vec<LlmProvider>, NomiError> {
        Ok(self
            .get::<ProvidersEnvelope>(&[LLM, PROVIDERS], &[])
            .await?
            .providers)
    }

    pub async fn llm_connections(&self) -> Result<Vec<LlmConnection>, NomiError> {
        Ok(self
            .get::<ConnectionsEnvelope>(&[LLM, CONNECTIONS], &[])
            .await?
            .connections)
    }

    pub async fn connect_llm_provider(
        &self,
        provider_id: &str,
        api_key: Option<&str>,
        base_url: Option<&str>,
    ) -> Result<LlmConnection, NomiError> {
        let body = ConnectProviderBody {
            provider_id,
            api_key,
            base_url,
        };
        self.call_for(Method::POST, &[LLM, CONNECTIONS], Some(&body))
            .await
    }

    pub async fn disconnect_llm_provider(&self, id: &str) -> Result<(), NomiError> {
        self.call(Method::DELETE, &[LLM, CONNECTIONS, id], NO_BODY)
            .await
    }
}
