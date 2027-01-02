use std::env::var;
use std::sync::Arc;

use sqlx::PgPool;

use nomi_embedding::{build_embedding_provider, EmbeddingConfig, EmbeddingProvider, EmbeddingProviderKind};
use nomi_llm::file_notes::FileNotes;
use nomi_llm::media::{MediaRouter, MediaSupport};
use nomi_llm::{build_provider, LlmProvider, ModelConfig, ProviderKind};
use nomi_settings as settings;
use nomi_settings::llm_models::ModelRole;
use nomi_usage::{MeteredEmbeddingProvider, MeteredProvider, ModelTag};

/// None for a name this build doesn't know (written by a newer version): callers fall back
/// rather than fail the person's turn.
fn llm_provider_kind_from_str(s: &str) -> Option<ProviderKind> {
    let kind = ProviderKind::parse(s);
    if kind.is_none() {
        tracing::error!(provider = s, "unknown LLM provider; falling back");
    }
    kind
}

fn embedding_provider_kind_from_str(s: &str) -> Result<EmbeddingProviderKind, String> {
    match s {
        "openai" => Ok(EmbeddingProviderKind::OpenAi),
        "gemini" => Ok(EmbeddingProviderKind::Gemini),
        "cohere" => Ok(EmbeddingProviderKind::Cohere),
        "fake" => Ok(EmbeddingProviderKind::Fake),
        other => Err(format!("unknown embedding provider: {other} (expected openai, gemini, cohere, or fake)")),
    }
}

/// What a model is wanted for: most work runs on the person's chat model; Koda builds projects
/// with the coding model (theirs, or the one an admin picked).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelPurpose {
    Chat,
    Coding,
    Design,
    /// Memory's background work: one of Nomi's models, never a key or provider of the person's own.
    Memory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    OneCall,
    New,
    AlreadyStarted,
    Free,
}

impl Work {
    fn starts_past_the_allowance(self) -> bool {
        matches!(self, Work::AlreadyStarted | Work::Free)
    }

    fn may_finish(self) -> bool {
        matches!(self, Work::New | Work::AlreadyStarted)
    }

    fn of_the_crew(self) -> Self {
        match self {
            Work::New => Work::AlreadyStarted,
            same => same,
        }
    }
}

struct UsedUp;

/// The purpose an agent's runs are for.
pub fn purpose_for_agent(agent_type: &str) -> ModelPurpose {
    if agent_type == nomi_agent_coding::CODING_AGENT_TYPE {
        ModelPurpose::Coding
    } else if agent_type == nomi_agent_core::crew::DESIGN_AGENT_TYPE {
        ModelPurpose::Design
    } else {
        ModelPurpose::Chat
    }
}

pub async fn build_llm_provider_for_user(
    pool: &PgPool,
    user_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
) -> Arc<dyn LlmProvider> {
    build_llm_provider_for(pool, user_id, settings_key, http_client, ModelPurpose::Chat).await
}

/// What the memory worker thinks with for this person: the one of Nomi's models they picked, else
/// the default. It counts toward their allowance, and waits once that is used up.
pub async fn build_llm_provider_for_memory(
    pool: &PgPool,
    user_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
) -> Arc<dyn LlmProvider> {
    build_llm_provider_for(pool, user_id, settings_key, http_client, ModelPurpose::Memory).await
}

pub async fn build_llm_provider_for_admin_model(
    pool: &PgPool,
    user_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    admin_model_id: uuid::Uuid,
) -> Option<(ModelConfig, Arc<dyn LlmProvider>)> {
    let model = settings::llm_models::get_admin_llm_model(pool, admin_model_id).await.ok()??;
    if !model.enabled {
        return None;
    }
    let (id, label, connection) = (model.id, model.label.clone(), admin_connection(&model));
    let config = admin_model_config(pool, settings_key, model).await?;
    let tag = tag_for(&config, Some(id), false, label, connection);
    let provider: Arc<dyn LlmProvider> = Arc::from(build_provider(config.clone(), http_client));
    let metered: Arc<dyn LlmProvider> = Arc::new(MeteredProvider::new(provider, pool.clone(), user_id, tag));
    Some((config, metered))
}

pub async fn build_llm_provider_for(
    pool: &PgPool,
    user_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    purpose: ModelPurpose,
) -> Arc<dyn LlmProvider> {
    build_llm_provider(pool, user_id, None, settings_key, http_client, purpose, Work::OneCall).await.unwrap_or_else(|UsedUp| crate::quota::blocked())
}

/// [`build_llm_provider_for`] for a turn in `session_id`: it runs on the model picked for that
/// chat, when there is one it can use.
pub async fn build_llm_provider_in_session(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    purpose: ModelPurpose,
) -> Arc<dyn LlmProvider> {
    build_llm_provider(pool, user_id, Some(session_id), settings_key, http_client, purpose, Work::OneCall).await.unwrap_or_else(|UsedUp| crate::quota::blocked())
}

pub async fn build_llm_provider_to_finish(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    purpose: ModelPurpose,
) -> Arc<dyn LlmProvider> {
    build_llm_provider(pool, user_id, Some(session_id), settings_key, http_client, purpose, Work::AlreadyStarted).await.unwrap_or_else(|UsedUp| crate::quota::blocked())
}

async fn build_llm_provider(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: Option<uuid::Uuid>,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    purpose: ModelPurpose,
    work: Work,
) -> Result<Arc<dyn LlmProvider>, UsedUp> {
    let billing_user_id = match session_id {
        Some(sid) => nomi_usage::billing_user_for_session(pool, sid, user_id).await,
        None => user_id,
    };
    if let Some((config, tag, support)) = playground_model(pool, billing_user_id, settings_key).await {
        let provider: Arc<dyn LlmProvider> = Arc::from(build_provider(config, http_client));
        let metered: Arc<dyn LlmProvider> = Arc::new(
            MeteredProvider::new(provider, pool.clone(), billing_user_id, tag)
                .in_session(session_id)
                .for_actor(user_id),
        );
        return Ok(Arc::new(MediaRouter::new(metered, support, None)));
    }
    let (mut model_config, mut tag, mut support) =
        resolve_regular_with_billing(pool, user_id, billing_user_id, session_id, settings_key, purpose).await;

    // Nomi's own models count toward the billed account's monthly allowance (for project chats,
    // the project's org owner). Past it, the caller's saved key answers instead; with none, nothing does.
    let mut over_quota = false;
    if !tag.own_key {
        match crate::quota::usage(pool, billing_user_id).await {
            Ok(usage) => {
                let own = if usage.standing() == crate::quota::Standing::UsedUp && purpose != ModelPurpose::Memory {
                    saved_own_key(pool, user_id, settings_key).await
                } else {
                    None
                };
                crate::quota::alert(pool, billing_user_id, &usage, own.as_ref().map(|(_, tag, _)| tag.label.as_str())).await;
                if usage.standing() == crate::quota::Standing::UsedUp {
                    match own {
                        Some(own) => {
                            (model_config, tag, support) = own;
                            over_quota = true;
                        }
                        None if work.starts_past_the_allowance() => {}
                        None => return Err(UsedUp),
                    }
                }
            }
            // A failed check never stops anyone.
            Err(e) => tracing::warn!(error = %e, %billing_user_id, "failed to check the token quota"),
        }
    }
    if let Some(session_id) = session_id {
        nomi_llm::catalog::keep_session(&mut model_config.extra_headers, &session_id.to_string());
    }
    let primary_admin_id = tag.admin_model_id;
    let meter_user = if tag.own_key { user_id } else { billing_user_id };
    let provider: Arc<dyn LlmProvider> = Arc::from(build_provider(model_config, http_client.clone()));
    // Every call made in a project counts toward the project's org owner credit (keeping actor attribution).
    let primary: Arc<dyn LlmProvider> = Arc::new(
        MeteredProvider::new(provider, pool.clone(), meter_user, tag)
            .in_session(session_id)
            .for_actor(user_id)
            .may_finish(work.may_finish()),
    );

    // Files their own model can't open (an image for a text-only model, a video for Claude) go
    // to the files model an admin picked, also counted toward the billed account's usage.
    // Past the allowance, Nomi's files model doesn't step in either.
    if over_quota {
        return Ok(Arc::new(MediaRouter::new(primary, support, None)));
    }
    let reader_for = |role: ModelRole| {
        let http_client = http_client.clone();
        async move {
            let model = model_for_job(pool, billing_user_id, role)
                .await
                .filter(|model| Some(model.id) != primary_admin_id)?;
            let support = media_support_for(&model.provider, &model.model_id, model.media_inputs.as_deref());
            let (id, label, connection) = (model.id, model.label.clone(), admin_connection(&model));
            let config = admin_model_config(pool, settings_key, model).await?;
            let tag = tag_for(&config, Some(id), false, label, connection);
            let provider: Arc<dyn LlmProvider> = Arc::from(build_provider(config, http_client));
            let metered: Arc<dyn LlmProvider> = Arc::new(
                MeteredProvider::new(provider, pool.clone(), billing_user_id, tag)
                    .in_session(session_id)
                    .for_actor(user_id)
                    .may_finish(work.may_finish()),
            );
            Some((metered, support))
        }
    };
    if purpose == ModelPurpose::Design {
        let (pictures, files) = tokio::join!(reader_for(ModelRole::DesignPictures), reader_for(ModelRole::Files));
        return Ok(Arc::new(FileNotes::new(primary, support, pictures.into_iter().chain(files).collect())));
    }
    Ok(Arc::new(MediaRouter::new(primary, support, reader_for(ModelRole::Files).await)))
}

pub async fn build_llm_provider_for_turn(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    work: Work,
) -> Arc<dyn LlmProvider> {
    let (chat, work_of_the_crew) = match build_llm_provider(pool, user_id, Some(session_id), settings_key, http_client.clone(), ModelPurpose::Chat, work).await {
        Ok(chat) => (chat, work.of_the_crew()),
        Err(UsedUp) => (crate::quota::blocked(), Work::OneCall),
    };
    Arc::new(TurnProvider { chat, work_of_the_crew, pool: pool.clone(), user_id, session_id, settings_key: *settings_key, http_client })
}

struct TurnProvider {
    chat: Arc<dyn LlmProvider>,
    work_of_the_crew: Work,
    pool: PgPool,
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
}

impl TurnProvider {
    async fn builds_first(&self) -> bool {
        match self.pool.acquire().await {
            Ok(mut conn) => nomi_agent_core::build_flow::build_first_project(&mut conn, self.session_id).await.is_some(),
            Err(_) => false,
        }
    }
}

#[async_trait::async_trait]
impl LlmProvider for TurnProvider {
    async fn complete_stream(&self, request: nomi_llm::LlmRequest) -> Result<nomi_llm::LlmEventStream, nomi_llm::LlmError> {
        self.chat.complete_stream(request).await
    }

    fn model_label(&self) -> Option<String> {
        self.chat.model_label()
    }

    async fn for_agent(&self, agent_type: &str) -> Option<Arc<dyn LlmProvider>> {
        let purpose = purpose_for_agent(agent_type);
        let has_its_own = match purpose {
            ModelPurpose::Design => true,
            ModelPurpose::Coding => self.builds_first().await,
            ModelPurpose::Chat | ModelPurpose::Memory => false,
        };
        if !has_its_own {
            return None;
        }
        let provider = build_llm_provider(&self.pool, self.user_id, Some(self.session_id), &self.settings_key, self.http_client.clone(), purpose, self.work_of_the_crew).await;
        Some(provider.unwrap_or_else(|UsedUp| crate::quota::blocked()))
    }
}

/// Whether `media_type` files can be opened for this person: by their own model, or by the
/// files model an admin picked.
pub async fn can_open_for_user(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32], media_type: &str) -> bool {
    let (_, _, support) = resolve_llm_model_with_media(pool, user_id, settings_key).await;
    if support.allows(media_type) {
        return true;
    }
    match model_for_job(pool, user_id, ModelRole::Files).await {
        Some(model) => media_support_for(&model.provider, &model.model_id, model.media_inputs.as_deref()).allows(media_type),
        None => false,
    }
}

/// The API key the person saved (Models → Your own key), even while they use one of Nomi's
/// models: what Nomi falls back to when their allowance runs out.
async fn saved_own_key(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32]) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    let row = settings::llm_models::get_user_llm_selection(pool, user_id).await.ok()??;
    own_model(pool, user_id, settings_key, row).await
}

/// The person's own model: a key saved the old way (Models → Your own key), else a model from
/// one of their connected providers. Never billed to their plan.
async fn own_model(
    pool: &PgPool,
    user_id: uuid::Uuid,
    settings_key: &[u8; 32],
    row: settings::llm_models::UserLlmSelectionRow,
) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    let model_id = row.custom_model_id?;
    let config = match (&row.custom_api_key_encrypted, row.custom_connection_id) {
        (Some(encrypted), _) => {
            let api_key = settings::crypto::decrypt(settings_key, encrypted)
                .map_err(|e| tracing::error!(%user_id, error = %e, "failed to decrypt custom llm api key; falling back"))
                .ok()?;
            ModelConfig { provider: llm_provider_kind_from_str(row.custom_provider.as_deref()?)?, model_id, api_key, base_url: row.custom_base_url, extra_headers: vec![] }
        }
        (None, Some(connection_id)) => connection_model_config(pool, settings_key, settings::provider_connections::Scope::User(user_id), connection_id, model_id).await?,
        (None, None) => return None,
    };
    let connection = if row.custom_api_key_encrypted.is_some() { None } else { row.custom_connection_id };
    let tag = tag_for(&config, None, true, row.custom_label.unwrap_or_else(|| config.model_id.clone()), connection);
    let support = MediaSupport::infer(&config.provider, &config.model_id);
    Some((config, tag, support))
}

/// What a model takes besides text: what an admin listed, or a guess from its id.
pub fn media_support_for(provider: &str, model_id: &str, listed: Option<&[String]>) -> MediaSupport {
    let Some(kind) = llm_provider_kind_from_str(provider) else { return MediaSupport::NONE };
    match listed {
        Some(kinds) => MediaSupport::from_list(&kind, kinds),
        None => MediaSupport::infer(&kind, model_id),
    }
}

fn provider_name(kind: &ProviderKind) -> &'static str {
    kind.as_str()
}

fn tag_for(config: &ModelConfig, admin_model_id: Option<uuid::Uuid>, own_key: bool, label: String, connection_id: Option<uuid::Uuid>) -> ModelTag {
    ModelTag { admin_model_id, own_key, label, provider: provider_name(&config.provider).to_string(), model_id: config.model_id.clone(), connection_id }
}

/// The connection an admin model's calls go through: its connection, unless it still has a key
/// of its own (saved before providers were connected).
fn admin_connection(model: &settings::llm_models::AdminLlmModel) -> Option<uuid::Uuid> {
    if model.api_key_encrypted.is_some() {
        None
    } else {
        model.connection_id
    }
}

/// A custom endpoint's extra header, as stored (encrypted JSON) on its connection.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct StoredHeader {
    pub name: String,
    pub value: String,
}

/// What runs `model_id` through a connection in `scope`: its kind, key, base URL and headers.
/// None (logged) when the connection isn't in that scope or its secrets can't be read.
pub(crate) async fn connection_model_config(
    pool: &PgPool,
    settings_key: &[u8; 32],
    scope: settings::provider_connections::Scope,
    connection_id: uuid::Uuid,
    model_id: String,
) -> Option<ModelConfig> {
    let connection = settings::provider_connections::get_connection(pool, scope, connection_id)
        .await
        .map_err(|e| tracing::error!(%connection_id, error = %e, "failed to load a provider connection"))
        .ok()??;
    let decrypt = |encrypted: &Vec<u8>| {
        settings::crypto::decrypt(settings_key, encrypted)
            .map_err(|e| tracing::error!(%connection_id, error = %e, "failed to decrypt a provider connection; falling back"))
            .ok()
    };
    let api_key = match &connection.api_key_encrypted {
        Some(encrypted) => decrypt(encrypted)?,
        None => String::new(),
    };
    let mut extra_headers: Vec<(String, String)> = match &connection.headers_encrypted {
        Some(encrypted) => serde_json::from_str::<Vec<StoredHeader>>(&decrypt(encrypted)?)
            .map_err(|e| tracing::error!(%connection_id, error = %e, "unreadable provider connection headers"))
            .ok()?
            .into_iter()
            .map(|h| (h.name, h.value))
            .collect(),
        None => Vec::new(),
    };
    if let Some(header) = nomi_llm::catalog::session_header(&connection.provider_id) {
        extra_headers.push((header.to_string(), uuid::Uuid::new_v4().to_string()));
    }
    // A catalog provider's address comes from the catalog unless it was changed when connecting.
    let base_url = connection.base_url.or_else(|| nomi_llm::catalog::provider(&connection.provider_id).and_then(|p| p.default_base_url.clone()));
    Some(ModelConfig { provider: llm_provider_kind_from_str(&connection.kind)?, model_id, api_key, base_url, extra_headers })
}

/// How to run an admin model: its own key when it still has one (saved before providers were
/// connected), else its connection's.
pub(crate) async fn admin_model_config(pool: &PgPool, settings_key: &[u8; 32], model: settings::llm_models::AdminLlmModel) -> Option<ModelConfig> {
    match (&model.api_key_encrypted, model.connection_id) {
        (Some(encrypted), _) => match settings::crypto::decrypt(settings_key, encrypted) {
            Ok(api_key) => Some(ModelConfig {
                provider: llm_provider_kind_from_str(&model.provider)?,
                model_id: model.model_id,
                api_key,
                base_url: model.base_url,
                extra_headers: vec![],
            }),
            Err(e) => {
                tracing::error!(model_id = %model.id, error = %e, "failed to decrypt admin llm model api key; falling back");
                None
            }
        },
        (None, Some(connection_id)) => connection_model_config(pool, settings_key, settings::provider_connections::Scope::Admin, connection_id, model.model_id).await,
        (None, None) => None,
    }
}

/// The models the plan of `payer` runs each kind of work on. None of its own when it can't be read.
async fn plan_models(pool: &PgPool, payer: uuid::Uuid) -> nomi_usage::plans::PlanModels {
    match nomi_usage::plans::subscription_for(pool, payer).await {
        Ok(subscription) => subscription.plan.models,
        Err(e) => {
            tracing::error!(%payer, error = %e, "failed to load the plan's models");
            Default::default()
        }
    }
}

async fn switched_on(pool: &PgPool, id: Option<uuid::Uuid>) -> Option<settings::llm_models::AdminLlmModel> {
    settings::llm_models::get_admin_llm_model(pool, id?)
        .await
        .map_err(|e| tracing::error!(error = %e, "failed to load a plan's model"))
        .ok()
        .flatten()
        .filter(|model| model.enabled)
}

/// What chats run on for someone who picked nothing: their plan's model, else everyone's default.
pub(crate) async fn default_model_for(pool: &PgPool, payer: uuid::Uuid) -> Result<Option<settings::llm_models::AdminLlmModel>, sqlx::Error> {
    match switched_on(pool, plan_models(pool, payer).await.chat).await {
        Some(model) => Ok(Some(model)),
        None => settings::llm_models::get_default_admin_llm_model(pool).await,
    }
}

/// The model that does this job for work `payer` pays for: their plan's, else everyone's.
pub(crate) async fn model_for_job(pool: &PgPool, payer: uuid::Uuid, role: ModelRole) -> Option<settings::llm_models::AdminLlmModel> {
    let plan = plan_models(pool, payer).await;
    let own = match role {
        ModelRole::Files => plan.files,
        ModelRole::Coding => plan.coding,
        ModelRole::Design => plan.design,
        ModelRole::DesignPictures => plan.design_pictures,
    };
    match switched_on(pool, own).await {
        Some(model) => Some(model),
        None => settings::llm_models::get_admin_model_for_role(pool, role)
            .await
            .map_err(|e| tracing::error!(error = %e, ?role, "failed to load the model for a role"))
            .ok()
            .flatten(),
    }
}

/// Whether the person's plan includes this one of Nomi's models. A lookup that fails locks
/// nothing, so a database hiccup never takes a model away.
async fn plan_allows(pool: &PgPool, user_id: uuid::Uuid, model_id: uuid::Uuid) -> bool {
    match nomi_usage::entitlements::for_user(pool, user_id).await {
        Ok(plan) => nomi_usage::entitlements::model_allowed(&plan, model_id),
        Err(e) => {
            tracing::error!(%user_id, error = %e, "failed to load the plan's entitlements");
            true
        }
    }
}

async fn playground_model(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32]) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    if !nomi_usage::playground::is_visitor(pool, user_id).await.ok()? {
        return None;
    }
    let demo = nomi_usage::playground::Settings::saved(pool).await.ok()?;
    let id = nomi_usage::playground::model(pool, &demo).await.ok()??;
    let model = settings::llm_models::get_admin_llm_model(pool, id).await.ok()??;
    let (label, connection) = (model.label.clone(), admin_connection(&model));
    let config = admin_model_config(pool, settings_key, model).await?;
    let tag = tag_for(&config, Some(id), false, label, connection);
    Some((config, tag, MediaSupport::NONE))
}

async fn resolve_for_purpose(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: Option<uuid::Uuid>,
    settings_key: &[u8; 32],
    purpose: ModelPurpose,
) -> (ModelConfig, ModelTag, MediaSupport) {
    match playground_model(pool, user_id, settings_key).await {
        Some(resolved) => resolved,
        None => resolve_regular(pool, user_id, session_id, settings_key, purpose).await,
    }
}

async fn resolve_regular(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: Option<uuid::Uuid>,
    settings_key: &[u8; 32],
    purpose: ModelPurpose,
) -> (ModelConfig, ModelTag, MediaSupport) {
    let billing_user_id = match session_id {
        Some(sid) => nomi_usage::billing_user_for_session(pool, sid, user_id).await,
        None => user_id,
    };
    resolve_regular_with_billing(pool, user_id, billing_user_id, session_id, settings_key, purpose).await
}

async fn resolve_regular_with_billing(
    pool: &PgPool,
    user_id: uuid::Uuid,
    billing_user_id: uuid::Uuid,
    session_id: Option<uuid::Uuid>,
    settings_key: &[u8; 32],
    purpose: ModelPurpose,
) -> (ModelConfig, ModelTag, MediaSupport) {
    // A model picked in the chat is what everything in that chat runs on, Koda's building included.
    if let Some(session_id) = session_id {
        if let Some(resolved) = session_model(pool, user_id, billing_user_id, session_id, settings_key).await {
            return resolved;
        }
    }
    if purpose == ModelPurpose::Coding {
        if let Some(resolved) = resolve_coding_model(pool, user_id, billing_user_id, settings_key).await {
            return resolved;
        }
    }
    if purpose == ModelPurpose::Design {
        if let Some(resolved) = resolve_design_model(pool, user_id, billing_user_id, settings_key).await {
            return resolved;
        }
    }
    if purpose == ModelPurpose::Memory {
        return resolve_model(pool, user_id, billing_user_id, settings_key, false).await;
    }
    resolve_model(pool, user_id, billing_user_id, settings_key, true).await
}

/// The model a person's work for `purpose` runs on.
pub async fn resolve_llm_model_config_for(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32], purpose: ModelPurpose) -> ModelConfig {
    resolve_for_purpose(pool, user_id, None, settings_key, purpose).await.0
}

/// The model this person's work for `purpose` in `session_id` runs on.
pub async fn resolve_llm_model_config_in_session_for(
    pool: &PgPool,
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: &[u8; 32],
    purpose: ModelPurpose,
) -> ModelConfig {
    resolve_for_purpose(pool, user_id, Some(session_id), settings_key, purpose).await.0
}

/// The model this person's chat turn in `session_id` runs on, and how its usage is recorded.
pub async fn resolve_llm_model_in_session(pool: &PgPool, user_id: uuid::Uuid, session_id: uuid::Uuid, settings_key: &[u8; 32]) -> (ModelConfig, ModelTag) {
    let (config, tag, _) = resolve_for_purpose(pool, user_id, Some(session_id), settings_key, ModelPurpose::Chat).await;
    (config, tag)
}

/// The model picked for the chat in the chat itself, when it can run this person's turn: one of
/// Nomi's models that's still switched on, or a model from the picker's own provider — which
/// only ever runs the picker's own turns, never a collaborator's in a shared chat.
async fn session_model(
    pool: &PgPool,
    user_id: uuid::Uuid,
    billing_user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    settings_key: &[u8; 32],
) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    use settings::model_choices::ModelKey;
    let picked = settings::model_choices::get_session_model(pool, session_id)
        .await
        .map_err(|e| tracing::error!(%session_id, error = %e, "failed to load the chat's model"))
        .ok()??;
    match picked.key {
        ModelKey::Admin(id) => {
            let model = settings::llm_models::get_admin_llm_model(pool, id).await.ok().flatten().filter(|m| m.enabled)?;
            // Not in the billed account's plan (any more): the chat runs on their default instead.
            if !plan_allows(pool, billing_user_id, id).await {
                return None;
            }
            let label = model.label.clone();
            let connection = admin_connection(&model);
            let support = media_support_for(&model.provider, &model.model_id, model.media_inputs.as_deref());
            let config = admin_model_config(pool, settings_key, model).await?;
            let tag = tag_for(&config, Some(id), false, label, connection);
            Some((config, tag, support))
        }
        ModelKey::Connection { connection_id, model_id } => {
            if picked.set_by != Some(user_id) {
                return None;
            }
            let config = connection_model_config(pool, settings_key, settings::provider_connections::Scope::User(user_id), connection_id, model_id).await?;
            let tag = tag_for(&config, None, true, picked.label.unwrap_or_else(|| config.model_id.clone()), Some(connection_id));
            let support = MediaSupport::infer(&config.provider, &config.model_id);
            Some((config, tag, support))
        }
    }
}

pub async fn resolve_llm_model_config(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32]) -> ModelConfig {
    resolve_llm_model(pool, user_id, settings_key).await.0
}

/// The person's model, and how its usage is recorded.
pub async fn resolve_llm_model(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32]) -> (ModelConfig, ModelTag) {
    let (config, tag, _) = resolve_llm_model_with_media(pool, user_id, settings_key).await;
    (config, tag)
}

/// The model Koda builds with for this person, when it isn't simply their chat model: the one
/// of Nomi's models they picked for coding, else the coding model an admin picked. `None` means
/// use their chat model.
async fn resolve_coding_model(pool: &PgPool, user_id: uuid::Uuid, payer: uuid::Uuid, settings_key: &[u8; 32]) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    use settings::llm_models::CodingChoice;
    let choice = settings::llm_models::get_user_coding_choice(pool, user_id).await.unwrap_or_else(|e| {
        tracing::error!(error = %e, %user_id, "failed to load the coding model choice");
        CodingChoice::Default
    });
    let picked = match choice {
        CodingChoice::SameAsChat => return None,
        CodingChoice::Admin(id) => match settings::llm_models::get_admin_llm_model(pool, id).await.ok().flatten().filter(|m| m.enabled) {
            // Not in their plan: the admin's coding model, as when their pick is gone.
            Some(model) if plan_allows(pool, user_id, model.id).await => Some(model),
            _ => None,
        },
        CodingChoice::Default => None,
    };
    // Their pick was deleted, or they left it to Nomi: the admin's coding model.
    let model = match picked {
        Some(model) => model,
        None => model_for_job(pool, payer, ModelRole::Coding).await?,
    };
    resolved_admin_model(pool, settings_key, model).await
}

async fn resolved_admin_model(
    pool: &PgPool,
    settings_key: &[u8; 32],
    model: settings::llm_models::AdminLlmModel,
) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    let (id, label, connection) = (model.id, model.label.clone(), admin_connection(&model));
    let support = media_support_for(&model.provider, &model.model_id, model.media_inputs.as_deref());
    let config = admin_model_config(pool, settings_key, model).await?;
    let tag = tag_for(&config, Some(id), false, label, connection);
    Some((config, tag, support))
}

async fn resolve_design_model(pool: &PgPool, user_id: uuid::Uuid, payer: uuid::Uuid, settings_key: &[u8; 32]) -> Option<(ModelConfig, ModelTag, MediaSupport)> {
    use nomi_llm::catalog::{sora_model_tier, sora_routing_priority, SoraModelTier};

    let (current, current_tag, _) = resolve_model(pool, user_id, payer, settings_key, true).await;
    if current_tag.own_key {
        return None;
    }
    if let Some(model) = model_for_job(pool, payer, ModelRole::Design).await {
        if let Some(resolved) = resolved_admin_model(pool, settings_key, model).await {
            return Some(resolved);
        }
    }

    let models = settings::llm_models::list_admin_llm_models(pool).await.ok()?;
    let mut allowed = Vec::new();
    for model in models.into_iter().filter(|m| m.enabled) {
        if plan_allows(pool, user_id, model.id).await {
            allowed.push(model);
        }
    }

    if let Ok(pinned) = var("NOMI_DESIGN_MODEL_ID") {
        let pinned = pinned.trim();
        if !pinned.is_empty() {
            if let Some(model) = allowed.iter().find(|m| m.model_id.eq_ignore_ascii_case(pinned)).cloned() {
                return resolved_admin_model(pool, settings_key, model).await;
            }
        }
    }

    if sora_model_tier(&current.model_id) != SoraModelTier::Avoid {
        return None;
    }

    let best = allowed
        .into_iter()
        .filter(|m| matches!(sora_model_tier(&m.model_id), SoraModelTier::Standard | SoraModelTier::Premium))
        .max_by_key(|m| sora_routing_priority(&m.model_id))?;

    resolved_admin_model(pool, settings_key, best).await
}

/// [`resolve_llm_model`], plus what that model can open besides text.
async fn resolve_llm_model_with_media(pool: &PgPool, user_id: uuid::Uuid, settings_key: &[u8; 32]) -> (ModelConfig, ModelTag, MediaSupport) {
    resolve_model(pool, user_id, user_id, settings_key, true).await
}

/// The person's model, on the plan of whoever pays for the work; with `own_allowed` off, always one
/// of Nomi's.
async fn resolve_model(pool: &PgPool, user_id: uuid::Uuid, payer: uuid::Uuid, settings_key: &[u8; 32], own_allowed: bool) -> (ModelConfig, ModelTag, MediaSupport) {
    let selection = settings::llm_models::get_user_llm_selection(pool, user_id)
        .await
        .expect("failed to query user_llm_selections");

    if let Some(row) = selection {
        if let Some(admin_model_id) = row.admin_model_id {
            // A model an admin switched off, or that their plan doesn't include, falls back to the default.
            let listed = settings::llm_models::get_admin_llm_model(pool, admin_model_id)
                .await
                .expect("failed to query admin_llm_models")
                .filter(|m| m.enabled);
            if let Some(admin_model) = listed {
                if plan_allows(pool, user_id, admin_model.id).await {
                    let (id, label, connection) = (admin_model.id, admin_model.label.clone(), admin_connection(&admin_model));
                    let support = media_support_for(&admin_model.provider, &admin_model.model_id, admin_model.media_inputs.as_deref());
                    if let Some(config) = admin_model_config(pool, settings_key, admin_model).await {
                        let tag = tag_for(&config, Some(id), false, label, connection);
                        return (config, tag, support);
                    }
                    // Decryption failed (e.g. a rotated/mismatched SETTINGS_ENCRYPTION_KEY) —
                    // fall through to the admin default below.
                }
            }
            // Referenced admin model no longer exists — fall through to the default below.
        } else if own_allowed {
            if let Some(resolved) = own_model(pool, user_id, settings_key, row).await {
                return resolved;
            }
        }
        // Their own key couldn't be used (unreadable, or the connection is gone): the default below.
    }

    if let Some(default_model) = default_model_for(pool, payer)
        .await
        .expect("failed to query admin_llm_models")
    {
        let (id, label, connection) = (default_model.id, default_model.label.clone(), admin_connection(&default_model));
        let support = media_support_for(&default_model.provider, &default_model.model_id, default_model.media_inputs.as_deref());
        if let Some(config) = admin_model_config(pool, settings_key, default_model).await {
            let tag = tag_for(&config, Some(id), false, label, connection);
            return (config, tag, support);
        }
        // Decryption failed — fall through to the env-var fallback below.
    }

    // No admin models configured at all yet (fresh install), or the default model's key
    // couldn't be decrypted — same env-var fallback the function this replaced always used.
    let provider = llm_provider_kind_from_str(&var("LLM_PROVIDER").expect("LLM_PROVIDER must be set")).expect("LLM_PROVIDER must name a known provider");
    let (model_id, api_key) = match provider {
        ProviderKind::Fake => (String::new(), String::new()),
        _ => (
            var("LLM_MODEL_ID").expect("LLM_MODEL_ID must be set"),
            var("LLM_API_KEY").expect("LLM_API_KEY must be set"),
        ),
    };
    let config = ModelConfig { provider, model_id, api_key, base_url: var("LLM_BASE_URL").ok(), extra_headers: vec![] };
    let tag = tag_for(&config, None, false, if config.model_id.is_empty() { provider_name(&config.provider).to_string() } else { config.model_id.clone() }, None);
    let support = MediaSupport::infer(&config.provider, &config.model_id);
    (config, tag, support)
}

/// The embedding model saved under Models → Embedding, if one is. One set up from a connected
/// provider uses that provider's key and address as they are now; once the provider is removed, the
/// ones copied from it.
pub async fn stored_embedding_config(pool: &PgPool, settings_key: &[u8; 32]) -> Option<EmbeddingConfig> {
    let row = settings::get_settings(pool, "embedding").await.expect("failed to query provider_settings")?;
    let provider = match embedding_provider_kind_from_str(&row.provider) {
        Ok(provider) => provider,
        Err(e) => {
            tracing::error!(error = %e, "stored embedding provider settings are invalid; falling back to env vars");
            return None;
        }
    };
    let connection = match row.connection_id {
        Some(id) => settings::provider_connections::get_connection(pool, settings::provider_connections::Scope::Admin, id)
            .await
            .map_err(|e| tracing::error!(%id, error = %e, "failed to load the embedding provider connection; using the saved key"))
            .ok()
            .flatten(),
        None => None,
    };
    let (encrypted, base_url) = match &connection {
        Some(connection) => (connection.api_key_encrypted.clone().unwrap_or_default(), connection.base_url.clone()),
        None => (row.api_key_encrypted.clone(), row.base_url.clone()),
    };
    let api_key = if encrypted.is_empty() {
        String::new()
    } else {
        match settings::crypto::decrypt(settings_key, &encrypted) {
            Ok(key) => key,
            Err(e) => {
                tracing::error!(error = %e, "failed to decrypt stored embedding api key; falling back to env vars");
                return None;
            }
        }
    };
    Some(EmbeddingConfig { provider, model_id: row.model_id, api_key, base_url })
}

/// The embedding model Nomi uses, metered for `user_id` (Admin → Usage).
pub async fn build_embedding_provider_from_settings_or_env(
    pool: &PgPool,
    settings_key: &[u8; 32],
    http_client: reqwest::Client,
    user_id: Option<uuid::Uuid>,
) -> Arc<dyn EmbeddingProvider> {
    let from_row = stored_embedding_config(pool, settings_key).await;

    let embedding_config = match from_row {
        Some(config) => config,
        None => {
            let provider_name = std::env::var("EMBEDDING_PROVIDER").unwrap_or_else(|_| "openai".to_string());
            let provider = embedding_provider_kind_from_str(&provider_name).unwrap_or(EmbeddingProviderKind::Fake);
            let (provider, model_id, api_key) = match provider {
                EmbeddingProviderKind::Fake => (EmbeddingProviderKind::Fake, String::new(), String::new()),
                p => {
                    let model_id = std::env::var("EMBEDDING_MODEL_ID").ok().filter(|s| !s.trim().is_empty());
                    let api_key = std::env::var("EMBEDDING_API_KEY").ok().filter(|s| !s.trim().is_empty());
                    match (model_id, api_key) {
                        (Some(m), Some(k)) => (p, m, k),
                        _ => {
                            tracing::warn!("EMBEDDING_MODEL_ID or EMBEDDING_API_KEY not set; falling back to fake embedding provider");
                            (EmbeddingProviderKind::Fake, String::new(), String::new())
                        }
                    }
                }
            };
            EmbeddingConfig { provider, model_id, api_key, base_url: std::env::var("EMBEDDING_BASE_URL").ok() }
        }
    };

    let provider: Arc<dyn EmbeddingProvider> = Arc::from(build_embedding_provider(embedding_config, http_client));
    Arc::new(MeteredEmbeddingProvider::new(provider, pool.clone(), user_id))
}

/// The embedding provider and model Nomi uses now: Admin → Embeddings, else the environment.
pub async fn current_embedding_model(pool: &PgPool) -> Option<(String, String)> {
    match settings::get_settings(pool, "embedding").await {
        Ok(Some(row)) => Some((row.provider, row.model_id)),
        _ => {
            let provider = std::env::var("EMBEDDING_PROVIDER").unwrap_or_else(|_| "openai".to_string());
            let model_id = if provider == "fake" { String::new() } else { std::env::var("EMBEDDING_MODEL_ID").ok()? };
            Some((provider, model_id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedding_provider_kind_from_str_accepts_all_known_providers() {
        assert_eq!(embedding_provider_kind_from_str("openai"), Ok(EmbeddingProviderKind::OpenAi));
        assert_eq!(embedding_provider_kind_from_str("gemini"), Ok(EmbeddingProviderKind::Gemini));
        assert_eq!(embedding_provider_kind_from_str("cohere"), Ok(EmbeddingProviderKind::Cohere));
        assert_eq!(embedding_provider_kind_from_str("fake"), Ok(EmbeddingProviderKind::Fake));
    }

    #[test]
    fn embedding_provider_kind_from_str_rejects_unknown_providers() {
        assert!(embedding_provider_kind_from_str("not-a-real-provider").is_err());
    }
}
