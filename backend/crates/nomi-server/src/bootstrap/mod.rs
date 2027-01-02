pub mod providers;

pub(crate) use providers::{admin_model_config, default_model_for, model_for_job};
pub use providers::{build_llm_provider_for_turn, build_embedding_provider_from_settings_or_env, current_embedding_model, stored_embedding_config, build_llm_provider_for, build_llm_provider_for_admin_model, build_llm_provider_for_user, build_llm_provider_for_memory, purpose_for_agent, ModelPurpose, can_open_for_user, media_support_for, resolve_llm_model, resolve_llm_model_config, resolve_llm_model_config_for, resolve_llm_model_in_session, resolve_llm_model_config_in_session_for, build_llm_provider_in_session, build_llm_provider_to_finish, StoredHeader, Work};
pub(crate) use providers::connection_model_config;
