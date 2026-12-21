use axum::{routing::{delete, get, patch, post, put}, Router};
use sqlx::PgPool;
use axum::http::HeaderName;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

use nomi_auth::extractor::AuthClaims;
use crate::routes::admin_dashboard as admin_dashboard_routes;
use crate::routes::admin_users as admin_users_routes;
use crate::routes::attachments as attachments_routes;
use crate::routes::auth as auth_routes;
use crate::routes::dynamic_agents as dynamic_agents_routes;
use crate::routes::llm_models as llm_models_routes;
use crate::routes::provider_connections as provider_connections_routes;
use crate::routes::agents as agents_routes;
use crate::routes::home as home_routes;
use crate::routes::money as money_routes;
use crate::routes::notifications as notifications_routes;
use crate::routes::usage as usage_routes;
use crate::routes::connections as connections_routes;
use crate::routes::google_auth as google_auth_routes;
use crate::routes::reminders as reminders_routes;
use crate::routes::memory as memory_routes;
use crate::routes::personality as personality_routes;
use crate::routes::admin_billing as admin_billing_routes;
use crate::routes::billing as billing_routes;
use crate::routes::plans as plans_routes;
use crate::routes::projects as projects_routes;
use crate::routes::profile as profile_routes;
use crate::routes::sessions as sessions_routes;
use crate::routes::settings as settings_routes;
use crate::routes::tools as tools_routes;
use nomi_storage::{ProjectStore, S3Config};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt_secret: String,
    pub http_client: reqwest::Client,
    pub settings_key: [u8; 32],
    pub mqtt_broker_host: String,
    pub mqtt_broker_port: u16,
    /// Avatars (attachments and project code share the bucket through their own stores).
    pub s3: Option<S3Config>,
    pub project_storage: ProjectStore,
    pub tool_catalog: std::sync::Arc<nomi_agent_core::ToolCatalog>,
    /// Whether password sign-in waits for an emailed code, and the mailer that sends it.
    pub email_codes: crate::sign_in_codes::EmailCodes,
    /// Where projects are published; None when Shipyard isn't set up.
    pub shipyard: Option<nomi_shipyard::ShipyardConfig>,
    /// Pushes to phones (FCM, APNs), or `NoopPush` when neither is set up.
    pub push: std::sync::Arc<dyn crate::push::PushSender>,
}

impl nomi_auth::extractor::HasJwtSecret for AppState {
    fn jwt_secret(&self) -> &str {
        &self.jwt_secret
    }
}


pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/auth/register", post(auth_routes::register))
        .route("/api/auth/login", post(auth_routes::login_handler))
        .route("/api/auth/refresh", post(auth_routes::refresh_handler))
        .route("/api/auth/logout", post(auth_routes::logout_handler))
        .route("/api/auth/verify", post(auth_routes::verify_handler))
        .route("/api/auth/start", post(auth_routes::start_handler))
        .route("/api/auth/password", put(auth_routes::change_password_handler))
        .route("/api/auth/active-org", put(auth_routes::active_org_handler))
        .route("/api/account", delete(crate::routes::account::delete_account))
        .route("/api/account/delete/code", post(crate::routes::account::start_delete))
        .route("/api/account/email", post(crate::routes::account::start_email_change))
        .route("/api/account/email/verify", post(crate::routes::account::verify_email_change))
        .route("/api/auth/resend", post(auth_routes::resend_handler))
        .route("/api/auth/challenge/:id", get(auth_routes::challenge_handler))
        .route("/api/auth/forgot", post(auth_routes::forgot_handler))
        .route("/api/auth/reset", post(auth_routes::reset_handler))
        .route("/api/auth/reset/:token", get(auth_routes::reset_check_handler))
        .route("/api/auth/google", get(google_auth_routes::get_methods).delete(google_auth_routes::unlink))
        .route("/api/auth/google/available", get(google_auth_routes::available))
        .route("/api/auth/google/start", post(google_auth_routes::start))
        .route("/api/auth/google/link", post(google_auth_routes::start_link))
        .route("/api/auth/google/callback", post(google_auth_routes::callback))
        .route("/api/auth/google/id-token", post(google_auth_routes::id_token))
        .route(
            "/api/whoami",
            get(|AuthClaims(claims): AuthClaims| async move { axum::Json(claims) }),
        )
        .route("/api/orgs", get(crate::routes::orgs::list_orgs).post(crate::routes::orgs::create_org))
        .route(
            "/api/orgs/:org_id",
            get(crate::routes::orgs::get_org).patch(crate::routes::orgs::rename_org).delete(crate::routes::orgs::delete_org),
        )
        .route("/api/orgs/:org_id/invites", post(crate::routes::orgs::create_invite))
        .route("/api/orgs/:org_id/invite-links", post(crate::routes::orgs::create_invite_link))
        .route("/api/orgs/:org_id/invites/:code", delete(crate::routes::orgs::revoke_invite))
        .route("/api/orgs/:org_id/invites/:code/resend", post(crate::routes::orgs::resend_invite))
        .route(
            "/api/orgs/:org_id/members/:user_id",
            delete(crate::routes::orgs::remove_member).patch(crate::routes::orgs::set_member_role),
        )
        .route(
            "/api/orgs/:org_id/support/keys",
            get(crate::routes::support::list_org_keys).post(crate::routes::support::create_org_key),
        )
        .route(
            "/api/orgs/:org_id/support/keys/:key_id",
            patch(crate::routes::support::update_org_key).delete(crate::routes::support::revoke_org_key),
        )
        .merge(crate::routes::brand_kits::routes())
        .route("/api/invites", get(crate::routes::orgs::list_my_invites))
        .route("/api/invites/:code", get(crate::routes::orgs::get_invite))
        .route("/api/invites/:code/accept", post(crate::routes::orgs::accept_invite))
        .route("/api/invites/:code/decline", post(crate::routes::orgs::decline_invite))
        .route("/api/preferences/project-org", put(crate::routes::orgs::set_project_org))
        .route("/api/preferences/open-org", put(crate::routes::orgs::set_open_org))
        .route(
            "/api/sessions",
            post(sessions_routes::create_session).get(sessions_routes::list_sessions),
        )
        .route(
            "/api/sessions/:id",
            get(sessions_routes::get_session).delete(sessions_routes::delete_session).patch(sessions_routes::rename_session),
        )
        .route("/api/sessions/:id/sub-sessions", get(sessions_routes::list_sub_sessions))
        .route(
            "/api/sessions/:id/messages",
            get(sessions_routes::list_messages).post(sessions_routes::send_message),
        )
        .route(
            "/api/sessions/:id/messages/:message_id",
            get(sessions_routes::get_message)
                .delete(crate::routes::message_delete::delete_message)
                .patch(crate::routes::message_rerun::edit),
        )
        .route("/api/sessions/:id/messages/:message_id/delete", get(crate::routes::message_delete::preview_delete))
        .route("/api/sessions/:id/messages/:message_id/retry", post(crate::routes::message_retry::retry_failed_run))
        .route("/api/sessions/:id/summarize", post(crate::routes::session_summarize::summarize))
        .route("/api/sessions/:id/messages/:message_id/regenerate", post(crate::routes::message_rerun::regenerate))
        .route("/api/sessions/:id/messages/:message_id/versions", get(crate::routes::message_rerun::versions))
        .route(
            "/api/sessions/:id/agent-plans/:agent_session_id",
            get(sessions_routes::list_agent_plans),
        )
        .route("/api/sessions/:id/design", get(crate::routes::design_studio::list))
        .route("/api/sessions/:id/design/feedback", post(crate::routes::design_studio::add_feedback))
        .route("/api/sessions/:id/design/approval", post(crate::routes::design_studio::approve))
        .route("/api/sessions/:id/design/select-and-build", post(crate::routes::design_studio::select_and_build))
        .route("/api/sessions/:id/design/swap-palette", post(crate::routes::design_studio::swap_palette))
        .route("/api/sessions/:id/design/publish", post(crate::routes::design_studio::publish))
        .route("/api/sessions/:id/design/versions/:version/export", get(crate::routes::design_studio::export))
        .route("/api/sessions/:id/design/images/:file", get(crate::routes::design_studio::image))
        .route("/api/design/preview/:token", get(crate::routes::design_studio::preview_index))
        .route("/api/design/preview/:token/", get(crate::routes::design_studio::preview_index))
        .route("/api/design/preview/:token/*path", get(crate::routes::design_studio::preview_file))
        .route(
            "/api/sessions/:id/agent-plans/:agent_session_id/:plan_id/items/:index",
            put(sessions_routes::set_agent_plan_item),
        )
        .route("/api/sessions/:id/ws", get(sessions_routes::session_stream))
        .route("/api/realtime/ws", get(crate::routes::realtime::realtime_stream))
        .route("/api/devices", post(crate::routes::devices::register).get(crate::routes::devices::list))
        .route("/api/devices/web-push", post(crate::routes::devices::subscribe_web_push))
        .route("/api/devices/web-push/key", get(crate::routes::devices::web_push_key))
        .route("/api/devices/:id", delete(crate::routes::devices::remove))
        .route("/api/me/activity/ws", get(sessions_routes::user_activity_stream))
        .route("/api/sessions/:id/agent-activity", get(sessions_routes::list_agent_activity))
        .route("/api/sessions/:id/agent-status", get(sessions_routes::get_agent_status))
        .route(
            "/api/sessions/:id/thinking",
            get(sessions_routes::get_thinking_level).put(sessions_routes::set_thinking_level),
        )
        .route(
            "/api/sessions/:id/messages/:message_id/feedback",
            put(sessions_routes::put_message_feedback).delete(sessions_routes::delete_message_feedback),
        )
        .route("/api/sessions/:id/messages/:message_id/memories", get(sessions_routes::list_message_memories))
        .route(
            "/api/sessions/:id/messages/:message_id/approval",
            put(sessions_routes::resolve_approval),
        )
        .route("/api/sessions/:id/agent-plans/:agent_session_id/run", post(crate::routes::plan_run::run_plan))
        .route("/api/sessions/:id/messages/:message_id/approval/undo", post(crate::routes::approval_actions::undo_deny))
        .route("/api/sessions/:id/stopped/:message_id/discard", post(crate::routes::approval_actions::discard_stopped))
        .route(
            "/api/admin/settings/llm/models",
            get(llm_models_routes::list_admin_models).post(llm_models_routes::create_admin_model),
        )
        .route(
            "/api/admin/settings/llm/models/:id",
            put(llm_models_routes::update_admin_model).delete(llm_models_routes::delete_admin_model),
        )
        .route(
            "/api/admin/settings/llm/models/:id/enabled",
            put(llm_models_routes::set_admin_model_enabled),
        )
        .route(
            "/api/admin/settings/llm/models/:id/default",
            put(llm_models_routes::set_default_admin_model),
        )
        .route("/api/admin/settings/llm/files-model", put(llm_models_routes::set_files_admin_model))
        .route("/api/admin/settings/llm/coding-model", put(llm_models_routes::set_coding_admin_model))
        .route(
            "/api/admin/settings/llm/models/fetch-models",
            post(llm_models_routes::fetch_provider_models),
        )
        .route("/api/llm/models", get(llm_models_routes::get_user_models))
        .route("/api/llm/selection", put(llm_models_routes::put_user_selection))
        .route("/api/llm/coding-selection", put(llm_models_routes::put_user_coding_selection))
        .route("/api/llm/fetch-models", post(llm_models_routes::fetch_user_models))
        .route("/api/llm/model-options", get(crate::routes::model_options::list_options).put(crate::routes::model_options::set_visibility))
        .route("/api/sessions/:id/model", get(crate::routes::model_options::get_chat_model).put(crate::routes::model_options::set_chat_model))
        .route("/api/llm/default-model", put(crate::routes::model_options::set_default_model))
        .route("/api/llm/providers", get(provider_connections_routes::list_providers))
        .route("/api/llm/providers/:id/models", get(provider_connections_routes::list_provider_catalog_models))
        .route("/api/llm/connections", get(provider_connections_routes::list_own).post(provider_connections_routes::connect_own))
        .route(
            "/api/llm/connections/:id",
            put(provider_connections_routes::update_own).delete(provider_connections_routes::disconnect_own),
        )
        .route("/api/llm/connections/:id/models", post(provider_connections_routes::own_models))
        .route(
            "/api/admin/settings/llm/connections",
            get(provider_connections_routes::list_shared).post(provider_connections_routes::connect_shared),
        )
        .route(
            "/api/admin/settings/llm/connections/:id",
            put(provider_connections_routes::update_shared).delete(provider_connections_routes::disconnect_shared),
        )
        .route("/api/admin/settings/llm/connections/:id/models", post(provider_connections_routes::shared_models))
        .route("/api/agents", get(agents_routes::list_crew).post(crate::routes::crew_settings::create_member))
        .route("/api/agents/templates", get(crate::routes::crew_settings::templates))
        .route("/api/tools/catalog", get(crate::routes::tool_catalog::catalog))
        .route(
            "/api/agents/:type",
            put(crate::routes::crew_settings::update_member).delete(crate::routes::crew_settings::delete_member),
        )
        .route(
            "/api/agents/:type/permissions",
            get(crate::routes::crew_settings::get_permissions).put(crate::routes::crew_settings::set_permissions),
        )
        .route("/api/agents/:type/soul", get(crate::routes::crew_settings::get_soul).put(crate::routes::crew_settings::set_soul))
        .route("/api/agents/:type/soul/versions", get(crate::routes::crew_settings::soul_versions))
        .route("/api/agents/:type/soul/rollback", post(crate::routes::crew_settings::rollback_soul))
        .route("/api/agents/:type/activity", get(crate::routes::crew_settings::activity))
        .route("/api/agents/:type/skills", get(crate::routes::crew_skills::list).post(crate::routes::crew_skills::create))
        .route(
            "/api/agents/:type/skills/upload",
            post(crate::routes::crew_skills::upload).layer(axum::extract::DefaultBodyLimit::max(nomi_tools_skills::import::MAX_ZIP_BYTES as usize)),
        )
        .route("/api/agents/:type/skills/import", post(crate::routes::crew_skills::import_link))
        .route(
            "/api/agents/:type/skills/:id",
            get(crate::routes::crew_skills::get_one).put(crate::routes::crew_skills::update).delete(crate::routes::crew_skills::delete),
        )
        .route("/api/agents/:type/skills/:id/refresh", post(crate::routes::crew_skills::refresh))
        .route("/api/home", get(home_routes::home_summary))
        .route("/api/home/updates", get(home_routes::updates_page))
        .route("/api/home/today", get(home_routes::today_page))
        .route("/api/home/plans", get(home_routes::plans_page))
        .route("/api/usage", get(usage_routes::usage_month))
        .route("/api/usage/brief", get(usage_routes::usage_brief))
        .route("/api/money", get(money_routes::money_summary))
        .route("/api/money/transactions", post(money_routes::add_transaction))
        .route("/api/money/budgets", put(money_routes::set_budget))
        .route("/api/money/period", put(money_routes::set_period))
        .route("/api/money/budgets/:category", delete(money_routes::delete_budget))
        .route("/api/connections", get(connections_routes::overview))
        .route("/api/connections/catalog", get(crate::routes::connections_catalog::get_catalog))
        .route("/api/connections/mcp", get(crate::routes::connections_catalog::list_mcp).post(crate::routes::connections_catalog::add_mcp))
        .route("/api/connections/mcp/oauth/start", post(crate::routes::mcp_oauth::start_mcp_oauth))
        .route("/api/connections/mcp/oauth/callback", post(crate::routes::mcp_oauth::callback_mcp_oauth))
        .route("/api/connections/mcp/:id", delete(crate::routes::connections_catalog::delete_mcp))
        .route("/api/connections/hevy", get(connections_routes::get_hevy).put(connections_routes::connect_hevy).delete(connections_routes::disconnect_hevy))
        .route("/api/connections/google", get(connections_routes::get_google).delete(connections_routes::disconnect_google))
        .route("/api/connections/google/start", post(connections_routes::start_google))
        .route("/api/connections/github", get(crate::routes::github::get).put(crate::routes::github::connect_token).delete(crate::routes::github::disconnect))
        .route("/api/connections/github/repos", get(crate::routes::github::repos))
        .route("/api/connections/github/start", post(crate::routes::github::start))
        .route("/api/connections/github/callback", post(crate::routes::github::callback))
        .route("/api/connections/google/callback", post(connections_routes::complete_google))
        .route("/api/reminders", get(reminders_routes::list_reminders).post(reminders_routes::create_reminder))
        .route("/api/reminders/:id", post(reminders_routes::reminder_action))
        .route("/api/scheduled-tasks/:id/cancel", post(reminders_routes::cancel_scheduled_task))
        .route("/api/memory", get(memory_routes::list_my_memories))
        .route("/api/memory/settings", get(memory_routes::get_memory_settings).put(memory_routes::put_memory_settings))
        .route("/api/memory/profile", get(memory_routes::get_memory_profile).put(memory_routes::put_memory_profile))
        .route("/api/memory/:memory_id", delete(memory_routes::delete_my_memory).put(memory_routes::edit_my_memory))
        .route("/api/memory/:memory_id/confirm", post(memory_routes::confirm_my_memory))
        .route(
            "/api/gen-ui-sources",
            get(crate::routes::gen_ui_sources::list).post(crate::routes::gen_ui_sources::create),
        )
        .route(
            "/api/gen-ui-sources/selected",
            put(crate::routes::gen_ui_sources::select),
        )
        .route(
            "/api/gen-ui-sources/:id",
            get(crate::routes::gen_ui_sources::get_one)
                .put(crate::routes::gen_ui_sources::update)
                .delete(crate::routes::gen_ui_sources::delete),
        )
        .route(
            "/api/gen-ui-sources/:id/refresh",
            post(crate::routes::gen_ui_sources::refresh),
        )
        .route(
            "/api/personality/history",
            get(personality_routes::get_personality_history),
        )
        .route("/api/personality/rollback", post(personality_routes::rollback_personality))
        .route(
            "/api/sessions/:id/personality",
            get(personality_routes::get_chat_personality)
                .put(personality_routes::put_chat_personality)
                .delete(personality_routes::reset_chat_personality),
        )
        .route("/api/admin/dashboard", get(admin_dashboard_routes::get_dashboard))
        .route("/api/admin/usage", get(crate::routes::admin_usage::get_usage))
        .route("/api/analytics/events", post(crate::routes::product_analytics::ingest_events))
        .route("/api/admin/analytics/overview", get(crate::routes::product_analytics::get_overview))
        .route("/api/admin/analytics/home", get(crate::routes::product_analytics::get_home))
        .route("/api/admin/analytics/chat", get(crate::routes::product_analytics::get_chat))
        .route("/api/admin/analytics/export", get(crate::routes::product_analytics::export_csv))
        .route("/api/maintenance", get(crate::routes::maintenance::get))
        .route("/api/showcase", get(crate::routes::showcase::list))
        .route("/api/showcase/:id/remix", post(crate::routes::project_edit::remix))
        .route("/api/sessions/:id/shares", post(crate::routes::shares::create))
        .route("/api/sessions/:id/shares/:share_id", put(crate::routes::shares::update).delete(crate::routes::shares::revoke))
        .route("/api/shared/:token", get(crate::routes::shares::read))
        .route("/api/shared/:token/report", post(crate::routes::shares::report))
        .route("/api/shared/:token/files/:file_id", get(crate::routes::shares::open_file))
        .route("/api/admin/shared-reports", get(crate::routes::shares::admin_list))
        .route("/api/shares", get(crate::routes::shares::list))
        .route("/api/admin/maintenance", get(crate::routes::maintenance::admin_get).put(crate::routes::maintenance::put))
        .route("/api/waitlist", post(crate::routes::waitlist::join))
        .route("/api/waitlist/verify", post(crate::routes::waitlist::verify))
        .route("/api/waitlist/leaderboard", get(crate::routes::waitlist::leaderboard))
        .route("/api/waitlist/referrer/:code", get(crate::routes::waitlist::referrer))
        .route("/api/waitlist/profile", patch(crate::routes::waitlist::update_profile))
        .route("/api/waitlist/status", get(crate::routes::waitlist::status))
        .route("/api/waitlist/events", post(crate::routes::waitlist::event))
        .route("/api/platform/access", get(crate::routes::waitlist::access))
        .route("/api/playground/session", post(crate::routes::playground::start))
        .route("/api/playground/status", get(crate::routes::playground::status))
        .route("/api/admin/waitlist/summary", get(crate::routes::admin_waitlist::summary))
        .route("/api/admin/waitlist/entries", get(crate::routes::admin_waitlist::entries))
        .route("/api/admin/waitlist/entries.csv", get(crate::routes::admin_waitlist::entries_csv))
        .route("/api/admin/waitlist/referrals", get(crate::routes::admin_waitlist::referrals))
        .route("/api/admin/waitlist/referrals.csv", get(crate::routes::admin_waitlist::referrals_csv))
        .route("/api/admin/waitlist/referrals/:id/eligibility", patch(crate::routes::admin_waitlist::set_referral_eligibility))
        .route("/api/admin/waitlist/settings", put(crate::routes::admin_waitlist::save_settings))
        .route("/api/admin/waitlist/campaigns", get(crate::routes::admin_waitlist::campaigns).post(crate::routes::admin_waitlist::create_campaign))
        .route("/api/admin/waitlist/campaigns/:id/test", post(crate::routes::admin_waitlist::test_campaign))
        .route("/api/admin/waitlist/campaigns/:id/send", post(crate::routes::admin_waitlist::send_campaign))
        .route("/api/admin/platform/beta", get(crate::routes::admin_waitlist::beta).put(crate::routes::admin_waitlist::set_beta))
        .route("/api/support/v1/ask", post(crate::routes::support::ask))
        .route("/api/support/v1/llm/models", get(crate::routes::llm_gateway::models))
        .route("/api/support/v1/llm/turn", post(crate::routes::llm_gateway::turn))
        .route("/api/admin/support/articles", get(crate::routes::support::list_articles).post(crate::routes::support::create_article))
        .route(
            "/api/admin/support/articles/:id",
            put(crate::routes::support::update_article).delete(crate::routes::support::delete_article),
        )
        .route("/api/admin/support/drafts", get(crate::routes::support::list_drafts))
        .route("/api/admin/support/drafts/:id/publish", post(crate::routes::support::publish_draft))
        .route("/api/admin/support/drafts/:id/dismiss", post(crate::routes::support::dismiss_draft))
        .route("/api/admin/support/keys", get(crate::routes::support::list_keys).post(crate::routes::support::create_key))
        .route("/api/admin/support/keys/:id", delete(crate::routes::support::revoke_key))
        .route("/api/admin/support/questions", get(crate::routes::support::list_questions))
        .route("/api/admin/configuration", get(crate::routes::admin_configuration::get))
        .route("/api/admin/configuration/storage/test", post(crate::routes::admin_configuration::test_storage))
        .route("/api/admin/configuration/hosting/test", post(crate::routes::admin_configuration::test_hosting))
        .route("/api/admin/configuration/build_runner/shipyard", get(crate::routes::admin_configuration::get_shipyard_builder))
        .route("/api/admin/configuration/build_runner/shipyard/provision", post(crate::routes::admin_configuration::provision_shipyard_builder))
        .route("/api/admin/configuration/relay/dev", get(crate::routes::admin_configuration::get_shared_dev_relay))
        .route("/api/admin/configuration/relay/dev/provision", post(crate::routes::admin_configuration::provision_shared_dev_relay))
        .route("/api/admin/configuration/:section", axum::routing::put(crate::routes::admin_configuration::save))
        .route(
            "/api/admin/payment/xendit",
            get(crate::routes::admin_payment::get_xendit).put(crate::routes::admin_payment::save_xendit),
        )
        .route("/api/admin/payment", get(crate::routes::admin_payment::get_overview).put(crate::routes::admin_payment::choose_provider))
        .route("/api/admin/payment/xendit/test", post(crate::routes::admin_payment::test_xendit))
        .route(
            "/api/admin/payment/doku",
            get(crate::routes::admin_payment::get_doku).put(crate::routes::admin_payment::save_doku),
        )
        .route("/api/admin/payment/doku/test", post(crate::routes::admin_payment::test_doku))
        .route("/api/admin/shipyard", get(crate::routes::deploy::admin_get))
        .route("/api/admin/shipyard/apps", get(crate::routes::admin_shipyard::list_apps))
        .route("/api/admin/shipyard/apps/link", post(crate::routes::admin_shipyard::link_app))
        .route("/api/admin/shipyard/webhooks", get(crate::routes::admin_shipyard::list_webhooks).post(crate::routes::admin_shipyard::create_webhook))
        .route(
            "/api/admin/shipyard/webhooks/:id",
            patch(crate::routes::admin_shipyard::update_webhook).delete(crate::routes::admin_shipyard::delete_webhook),
        )
        .route("/api/admin/shipyard/webhooks/:id/rotate", post(crate::routes::admin_shipyard::rotate_webhook))
        .route("/api/admin/shipyard/webhooks/:id/test", post(crate::routes::admin_shipyard::test_webhook))
        .route("/api/admin/shipyard/webhooks/:id/deliveries", get(crate::routes::admin_shipyard::webhook_deliveries))
        .route("/api/admin/shipyard/deliveries/:id/redeliver", post(crate::routes::admin_shipyard::redeliver))
        .route("/api/admin/shipyard/orgs", get(crate::routes::admin_shipyard::list_orgs))
        .route("/api/admin/shipyard/orgs/:id", delete(crate::routes::admin_shipyard::remove_org))
        .route("/api/admin/shipyard/orgs/:id/sync", post(crate::routes::admin_shipyard::sync_org))
        .route(
            "/api/admin/shipyard/orgs/:org/apps/:app",
            get(crate::routes::admin_shipyard::get_app).delete(crate::routes::admin_shipyard::delete_app),
        )
        .route("/api/admin/shipyard/orgs/:org/apps/:app/envs/:env", delete(crate::routes::admin_shipyard::delete_env))
        .route("/api/admin/shipyard/orgs/:org/apps/:app/envs/:env/duplicate", post(crate::routes::admin_shipyard::duplicate_env))
        .route("/api/admin/shipyard/orgs/:org/apps/:app/secrets", get(crate::routes::admin_shipyard::list_secrets))
        .route(
            "/api/admin/shipyard/orgs/:org/apps/:app/secrets/:name",
            put(crate::routes::admin_shipyard::set_secret).delete(crate::routes::admin_shipyard::delete_secret),
        )
        .route("/api/admin/shipyard/events", get(crate::routes::admin_shipyard::list_events))
        .route("/api/admin/shipyard/events/catch-up", post(crate::routes::admin_shipyard::catch_up))
        .route("/api/admin/shipyard/webhook", post(crate::routes::deploy::admin_register_webhook))
        .route("/api/admin/crew", get(crate::routes::admin_crew::list))
        .route("/api/admin/souls", get(crate::routes::admin_souls::list))
        .route("/api/admin/souls/sync", post(crate::routes::admin_souls::sync))
        .route(
            "/api/admin/souls/:group/:slug",
            get(crate::routes::admin_souls::get_one).put(crate::routes::admin_souls::save),
        )
        .route("/api/admin/souls/:group/:slug/reset", post(crate::routes::admin_souls::reset))
        .route("/api/admin/souls/:group/:slug/rollback", post(crate::routes::admin_souls::rollback))
        .route("/api/admin/scaffolds", get(crate::routes::admin_scaffolds::list))
        .route(
            "/api/admin/scaffolds/:stack",
            get(crate::routes::admin_scaffolds::get).put(crate::routes::admin_scaffolds::update),
        )
        .route("/api/admin/scaffolds/:stack/reset", post(crate::routes::admin_scaffolds::reset))
        .route("/api/admin/projects", get(crate::routes::admin_projects::list))
        .route(
            "/api/admin/projects/:id",
            patch(crate::routes::admin_projects::update).delete(crate::routes::admin_projects::delete),
        )
        .route("/api/admin/projects/:id/issues", get(crate::routes::admin_projects::issues))
        .route("/api/admin/sandboxes", get(crate::routes::admin_projects::sandboxes))
        .route("/api/admin/crew/:agent_type", put(crate::routes::admin_crew::set_enabled))
        .route("/api/admin/agents", get(admin_dashboard_routes::get_agents))
        .route("/api/admin/agents/ws", get(admin_dashboard_routes::admin_agents_stream))
        .route("/api/admin/agent-events", get(admin_dashboard_routes::list_agent_events))
        .route(
            "/api/admin/dynamic-agents",
            get(dynamic_agents_routes::list_dynamic_agents).post(dynamic_agents_routes::create_dynamic_agent),
        )
        .route("/api/admin/dynamic-agents/:id", put(dynamic_agents_routes::update_dynamic_agent))
        .route("/api/admin/dynamic-agents/:id/toggle-active", post(dynamic_agents_routes::toggle_active_dynamic_agent))
        .route(
            "/api/admin/users",
            get(admin_users_routes::list_users),
        )
        .route(
            "/api/admin/users/:id",
            get(admin_users_routes::get_user_detail),
        )
        .route(
            "/api/admin/users/:id/projects",
            get(crate::routes::admin_projects::list_for_user),
        )
        .route(
            "/api/admin/users/:id/storage",
            get(crate::routes::admin_storage::list_user_storage),
        )
        .route(
            "/api/admin/users/:id/storage/file",
            get(crate::routes::admin_storage::get_user_storage_file)
                .delete(crate::routes::admin_storage::delete_user_storage_file),
        )
        .route(
            "/api/admin/storage/public",
            get(crate::routes::admin_storage::list_public_storage)
                .post(crate::routes::admin_storage::upload_public_storage_file)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::admin_storage::MAX_PUBLIC_ASSET_BYTES)),
        )
        .route(
            "/api/admin/storage/public/multipart/init",
            post(crate::routes::admin_storage::init_public_storage_multipart),
        )
        .route(
            "/api/admin/storage/public/multipart/part",
            post(crate::routes::admin_storage::upload_public_storage_multipart_part)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::admin_storage::MAX_PUBLIC_ASSET_PART_BYTES)),
        )
        .route(
            "/api/admin/storage/public/multipart/complete",
            post(crate::routes::admin_storage::complete_public_storage_multipart),
        )
        .route(
            "/api/admin/storage/public/multipart/abort",
            post(crate::routes::admin_storage::abort_public_storage_multipart),
        )
        .route(
            "/api/admin/storage/public/file",
            get(crate::routes::admin_storage::get_public_storage_file)
                .delete(crate::routes::admin_storage::delete_public_storage_file),
        )
        .route(
            "/api/admin/storage/migration/status",
            get(crate::routes::admin_storage_migration::get_status),
        )
        .route(
            "/api/admin/storage/migration/test",
            post(crate::routes::admin_storage_migration::test_endpoint),
        )
        .route(
            "/api/admin/storage/migration/scan",
            post(crate::routes::admin_storage_migration::scan),
        )
        .route(
            "/api/admin/storage/migration/start",
            post(crate::routes::admin_storage_migration::start),
        )
        .route(
            "/api/admin/storage/migration/cancel",
            post(crate::routes::admin_storage_migration::cancel),
        )
        .route(
            "/api/admin/storage/migration/clear",
            post(crate::routes::admin_storage_migration::clear),
        )
        .route(
            "/api/public/assets/*path",
            get(crate::routes::admin_storage::serve_public_asset),
        )
        .route(
            "/api/admin/users/:id/profile",
            put(admin_users_routes::update_user_profile),
        )
        .route(
            "/api/admin/users/:id/permissions",
            post(admin_users_routes::grant_user_permission),
        )
        .route("/api/admin/users/:id/admin-access", put(admin_users_routes::put_admin_access))
        .route("/api/admin/permissions/catalog", get(crate::routes::admin_access::catalog))
        .route(
            "/api/admin/users/:id/permissions/:permission_id",
            delete(admin_users_routes::revoke_user_permission),
        )
        .route(
            "/api/admin/users/:id/memberships",
            post(admin_users_routes::assign_user_to_org),
        )
        .route(
            "/api/admin/users/:id/memberships/:org_id",
            delete(admin_users_routes::remove_user_from_org),
        )
        .route("/api/admin/tools", get(tools_routes::list_tools))
        .route("/api/admin/tools/web_search/test", post(tools_routes::test_web_search))
        .route("/api/admin/tools/speak/voices", get(tools_routes::voice_options))
        .route("/api/admin/tools/speak/test", post(tools_routes::test_voice))
        .route("/api/voice/:user_id/:file", get(crate::routes::voice::get_recording))
        .route("/api/legal/versions", get(crate::routes::legal::versions))
        .route("/api/legal/status", get(crate::routes::legal::status))
        .route("/api/legal/accept", post(crate::routes::legal::accept))
        .route("/api/legal/documents", get(crate::routes::legal::list_documents))
        .route("/api/legal/documents/:slug", get(crate::routes::legal::get_document))
        .route("/api/legal/documents/:slug/versions/:version", get(crate::routes::legal::get_document_version))
        .route("/api/admin/legal/documents", get(crate::routes::admin_legal::list).post(crate::routes::admin_legal::create))
        .route("/api/admin/legal/documents/:slug", get(crate::routes::admin_legal::get).patch(crate::routes::admin_legal::update).delete(crate::routes::admin_legal::delete))
        .route("/api/admin/legal/documents/:slug/versions", post(crate::routes::admin_legal::create_version))
        .route("/api/admin/legal/documents/:slug/versions/:version", put(crate::routes::admin_legal::update_version).delete(crate::routes::admin_legal::delete_version))
        .route("/api/admin/legal/documents/:slug/versions/:version/publish", post(crate::routes::admin_legal::publish_version))
        .route("/api/admin/tools/:name", put(tools_routes::set_tool_enabled))
        .route("/api/admin/tools/:name/settings", put(tools_routes::save_tool_settings))
        .route("/api/admin/orgs", get(admin_users_routes::list_orgs))
        .route(
            "/api/admin/settings/embedding",
            get(settings_routes::get_embedding_settings).put(settings_routes::put_embedding_settings),
        )
        .route(
            "/api/admin/settings/embedding/fetch-models",
            post(settings_routes::fetch_embedding_provider_models),
        )
        .route(
            "/api/profile",
            get(profile_routes::get_profile).put(profile_routes::put_profile),
        )
        .route("/api/profile/check-username", get(profile_routes::check_username))
        .route("/api/onboarding", get(crate::routes::onboarding::get).put(crate::routes::onboarding::put))
        .route("/api/onboarding/complete", post(crate::routes::onboarding::complete))
        .route("/api/public/profile/:username", get(profile_routes::get_public_profile))
        .route(
            "/api/attachments",
            // Uploads are streamed and limited by the handler itself (nomi_attachments::Limits).
            post(attachments_routes::upload).layer(axum::extract::DefaultBodyLimit::disable()),
        )
        .route("/api/attachments/limits", get(attachments_routes::limits))
        .route("/api/attachments/uploads", post(crate::routes::attachment_uploads::create))
        .route(
            "/api/attachments/uploads/:upload_id",
            // Pieces are streamed to disk and checked against their Content-Range by the handler.
            patch(crate::routes::attachment_uploads::append)
                .head(crate::routes::attachment_uploads::offset)
                .layer(axum::extract::DefaultBodyLimit::disable()),
        )
        .route("/api/attachments/estimate", post(crate::routes::attachment_estimate::estimate))
        .route("/api/attachments/:id", get(attachments_routes::get_attachment).delete(attachments_routes::delete_attachment))
        .route("/api/attachments/:id/content", get(attachments_routes::get_content))
        .route("/api/attachments/:id/preview", get(attachments_routes::get_preview))
        .route("/api/attachments/:id/pages/:n", get(attachments_routes::get_page))
        .route("/api/sessions/:id/files/:file_id", delete(crate::routes::session_files::delete))
        .route("/api/sessions/:id/files/:file_id/content", get(crate::routes::session_files::content))
        .route("/api/sessions/:id/files/:file_id/preview", get(crate::routes::session_files::preview))
        .route("/api/sessions/:id/files/:file_id/remake", post(crate::routes::session_files::remake))
        .route("/api/me/plan", get(crate::routes::me_plan::get))
        .route("/api/plans", get(plans_routes::list_for_user))
        .route("/api/entitlements", get(plans_routes::entitlements_for_user))
        .route("/api/plans/:id/checkout", post(crate::routes::plan_checkout::checkout))
        .route("/api/plans/:id/waitlist", post(crate::routes::plan_checkout::join_waitlist))
        .route("/api/admin/plans", get(plans_routes::admin_list).post(plans_routes::admin_create))
        .route("/api/admin/plans/:id", put(plans_routes::admin_update).delete(plans_routes::admin_delete))
        .route("/api/admin/plans/:id/default", put(plans_routes::admin_set_default))
        .route("/api/billing/terms", get(billing_routes::terms))
        .route("/api/billing/quote", post(billing_routes::quote))
        .route("/api/billing/checkout", post(billing_routes::checkout))
        .route("/api/billing/payments", get(billing_routes::list_payments))
        .route("/api/billing/payments/:id", get(billing_routes::get_payment))
        .route("/api/billing/payments/:id/cancel", post(billing_routes::cancel_payment))
        .route("/api/billing/subscription", get(billing_routes::subscription))
        .route("/api/billing/auto-renew", put(billing_routes::set_auto_renew))
        .route("/api/billing/referral", get(billing_routes::referral))
        // Xendit calls this without a sign-in; it is trusted by its callback token.
        .route("/api/payments/xendit/webhook", post(billing_routes::xendit_webhook))
        // DOKU calls this without a sign-in; it is trusted by its signature.
        .route(nomi_payment::doku::DEFAULT_NOTIFICATION_PATH, post(billing_routes::doku_webhook))
        .route("/api/admin/billing/terms", get(admin_billing_routes::list_terms).post(admin_billing_routes::create_term))
        .route("/api/admin/billing/terms/:id", put(admin_billing_routes::update_term).delete(admin_billing_routes::delete_term))
        .route("/api/admin/coupons", get(admin_billing_routes::list_coupons).post(admin_billing_routes::create_coupon))
        .route("/api/admin/coupons/:id", put(admin_billing_routes::update_coupon).delete(admin_billing_routes::delete_coupon))
        .route("/api/admin/payments", get(admin_billing_routes::list_payments))
        .route("/api/admin/users/:id/subscription", get(plans_routes::admin_get_subscription).put(plans_routes::admin_put_subscription))
        .route("/api/notifications", get(notifications_routes::list))
        .route("/api/notifications/unread", get(notifications_routes::unread))
        .route("/api/notifications/read-all", post(notifications_routes::mark_all_read))
        .route("/api/email/unsubscribe", post(crate::unsubscribe::unsubscribe_route))
        .route("/api/account/export", get(crate::data_export::status_route).post(crate::data_export::request_route))
        .route("/api/account/export/download", get(crate::data_export::download_route))
        .route("/api/notifications/preferences", get(notifications_routes::get_preferences).put(notifications_routes::put_preferences))
        .route("/api/notifications/settings", get(notifications_routes::get_settings).put(notifications_routes::put_settings))
        .route(
            "/api/notifications/reminder-preferences",
            get(notifications_routes::get_reminder_preferences).put(notifications_routes::put_reminder_preferences),
        )
        .route("/api/notifications/:id/read", post(notifications_routes::mark_read))
        .route("/api/admin/notifications/broadcast", post(notifications_routes::broadcast))
        .route("/api/admin/notifications/broadcasts", get(notifications_routes::list_broadcasts))
        .route("/api/profile/avatar/upload-url", post(profile_routes::request_avatar_upload_url))
        .route("/api/avatars/:user_id/:file", get(profile_routes::get_avatar))
        .route("/api/public/avatars/:user_id/:file", get(profile_routes::public_get_avatar))
        .route(
            "/api/profile/avatar",
            post(profile_routes::upload_avatar)
                .layer(axum::extract::DefaultBodyLimit::max(profile_routes::MAX_AVATAR_BYTES + 1024)),
        )
        .route(
            "/api/preferences",
            get(profile_routes::get_preferences).put(profile_routes::put_preferences),
        )
        .route(
            "/api/projects",
            get(projects_routes::list_projects).post(projects_routes::create_project_session),
        )
        .route("/api/projects/by-session/:sessionId", get(projects_routes::get_project_by_session))
        .route(
            "/api/projects/:id",
            get(projects_routes::get_project).patch(crate::routes::project_edit::rename).delete(crate::routes::deploy::delete_project),
        )
        .route("/api/projects/:id/duplicate", post(crate::routes::project_edit::duplicate))
        .route("/api/projects/:id/versions", get(crate::routes::project_versions::list))
        .route("/api/projects/:id/versions/:version/restore", post(crate::routes::project_versions::restore))
        .route("/api/search", get(crate::routes::search::search))
        .route("/api/projects/:id/transfer/orgs", get(projects_routes::search_transfer_orgs))
        .route("/api/projects/:id/transfer", post(projects_routes::transfer_project))
        .route("/api/projects/:id/transfer/requests", get(crate::routes::project_transfers::for_project))
        .route("/api/projects/:id/transfer/requests/:request_id", delete(crate::routes::project_transfers::cancel))
        .route("/api/transfer-requests", get(crate::routes::project_transfers::mine))
        .route("/api/transfer-requests/:request_id/approve", post(crate::routes::project_transfers::approve))
        .route("/api/transfer-requests/:request_id/decline", post(crate::routes::project_transfers::decline))
        .route(
            "/api/projects/:id/agent-permissions",
            get(crate::routes::agent_permissions::list).put(crate::routes::agent_permissions::set),
        )
        .route("/api/projects/:id/agent-permissions/:permission_id", delete(crate::routes::agent_permissions::remove))
        .route("/api/projects/:id/deploy", get(crate::routes::deploy::overview))
        .route("/api/projects/:id/showcase", get(crate::routes::showcase::get).put(crate::routes::showcase::put))
        .route("/api/projects/:id/deploy/publish", post(crate::routes::deploy::publish))
        .route("/api/projects/:id/deploy/requests", get(crate::routes::publish_requests::list).post(crate::routes::publish_requests::ask))
        .route("/api/projects/:id/deploy/requests/:request_id", post(crate::routes::publish_requests::resolve))
        .route("/api/projects/:id/ws", get(crate::routes::deploy::project_stream))
        .route("/api/projects/:id/domain", get(crate::routes::domain::get).put(crate::routes::domain::change))
        .route("/api/projects/:id/domain/check", get(crate::routes::domain::check))
        .route("/api/projects/:id/domains", get(crate::routes::custom_domains::list).post(crate::routes::custom_domains::add))
        .route("/api/projects/:id/domains/:hostname", delete(crate::routes::custom_domains::remove))
        .route("/api/projects/:id/domains/:hostname/check", post(crate::routes::custom_domains::check))
        .route("/api/projects/:id/domains/:hostname/primary", put(crate::routes::custom_domains::make_primary))
        .route("/api/projects/:id/deploy/publishes/:publish_id", get(crate::routes::deploy::get_publish).delete(crate::routes::deploy::cancel_publish))
        .route("/api/projects/:id/deploy/publishes/:publish_id/rollback", post(crate::routes::deploy::rollback))
        .route("/api/projects/:id/deploy/deployments/:deployment_id", get(crate::routes::deploy::get_deployment))
        .route("/api/projects/:id/deploy/logs", get(crate::routes::deploy::runtime_logs))
        .route("/api/projects/:id/deploy/usage", get(crate::routes::deploy::usage))
        .route("/api/projects/:id/usage", get(crate::routes::project_usage::get))
        .route("/api/projects/:id/deploy/metrics", get(crate::routes::deploy::metrics))
        .route("/api/projects/:id/deploy/events", get(crate::routes::deploy::events))
        .route("/api/projects/:id/deploy/environments/:env", delete(crate::routes::deploy::take_offline))
        .route(
            "/api/projects/:id/import",
            post(crate::routes::project_import::import_archive)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::project_import::MAX_ARCHIVE_BYTES)),
        )
        .route("/api/projects/:id/import/github", post(crate::routes::project_import::import_github))
        .route("/api/projects/:id/import/url", post(crate::routes::project_import::import_url))
        .route("/api/projects/:id/import/review", get(crate::routes::project_import::review))
        .route("/api/projects/:id/export/github", post(crate::routes::github::export))
        .route("/api/projects/:id/export", get(crate::routes::project_export::summary))
        .route("/api/projects/:id/export/zip", get(crate::routes::project_export::download))
        .route(
            "/api/projects/:id/import/files",
            post(crate::routes::project_import::import_batch).layer(axum::extract::DefaultBodyLimit::max(8 * 1024 * 1024)),
        )
        .route("/api/projects/:id/members", get(crate::routes::project_members::list))
        .route("/api/projects/:id/invites", post(crate::routes::project_members::invite))
        .route(
            "/api/projects/:id/presence",
            get(crate::routes::project_presence::list)
                .post(crate::routes::project_presence::heartbeat)
                .delete(crate::routes::project_presence::leave),
        )
        .route("/api/projects/:id/typing", post(crate::routes::project_presence::typing))
        .route("/api/projects/:id/cursor", post(crate::routes::project_presence::cursor))
        .route("/api/sessions/:id/queue", get(crate::routes::turn_queue::list))
        .route("/api/sessions/:id/queue/:job_id", delete(crate::routes::turn_queue::remove))
        .route("/api/sessions/:id/queue/:job_id/first", post(crate::routes::turn_queue::move_first))
        .route("/api/projects/:id/activity", get(crate::routes::project_activity::list))
        .route("/api/projects/:id/access", put(crate::routes::project_members::set_access))
        .route(
            "/api/projects/:id/members/:user_id",
            put(crate::routes::project_members::put_member).delete(crate::routes::project_members::remove_member),
        )
        .route("/api/projects/:id/database", get(crate::routes::project_database::info))
        .route("/api/projects/:id/database/credentials", post(crate::routes::project_database::credentials))
        .route("/api/projects/:id/database/tables", get(crate::routes::project_database::tables))
        .route("/api/projects/:id/database/query", post(crate::routes::project_database::run_query))
        .route("/api/projects/:id/database/dump", get(crate::routes::project_database_edit::dump))
        .route("/api/projects/:id/database/tables/:schema/:table/rows", patch(crate::routes::project_database_edit::update_row))
        .route("/api/projects/:id/relay/preview", get(crate::routes::project_relay::preview))
        .route("/api/projects/:id/relay", get(crate::routes::project_relay::overview))
        .route("/api/projects/:id/relay/query", post(crate::routes::project_relay::run_query))
        .route("/api/projects/:id/relay/retry", post(crate::routes::project_relay::retry))
        .route("/api/projects/:id/relay/autoconfig", post(crate::routes::project_relay::autoconfig))
        .route("/api/projects/:id/secrets", get(crate::routes::project_secrets::list))
        .route(
            "/api/projects/:id/secrets/:name",
            put(crate::routes::project_secrets::set).delete(crate::routes::project_secrets::remove),
        )
        .route("/api/hooks/shipyard", post(crate::routes::deploy::webhook))
        .route(
            "/api/deploy/fly-artifacts/:project_id/:publish_id",
            get(crate::fly_deploy::serve_fly_artifact),
        )
        .route("/api/hooks/sites/:id", post(crate::routes::site_visits::report))
        .route("/api/hooks/sites/:id/og-image/:file", get(crate::routes::project_seo::public_banner))
        .route("/api/hooks/sites/:id/favicon/:file", get(crate::routes::project_seo::public_icon))
        .route("/api/hooks/sites/:id/media/:media_id/:file", get(crate::routes::project_media::public_media))
        .route("/api/hooks/sites/:id/showcase/:file", get(crate::routes::showcase::public_screenshot))
        .route(
            "/api/projects/:id/seo",
            get(crate::routes::project_seo::get).put(crate::routes::project_seo::put),
        )
        .route(
            "/api/projects/:id/seo/audit",
            get(crate::routes::project_seo_audit::get_overview),
        )
        .route(
            "/api/projects/:id/seo/audit/run",
            post(crate::routes::project_seo_audit::run_audit),
        )
        .route(
            "/api/projects/:id/seo/audit/autopilot",
            put(crate::routes::project_seo_audit::update_autopilot),
        )
        .route(
            "/api/projects/:id/seo/banner",
            post(crate::routes::project_seo::upload_banner)
                .delete(crate::routes::project_seo::delete_banner)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::project_seo::MAX_BANNER_BYTES + 1024)),
        )
        .route(
            "/api/projects/:id/branding",
            get(crate::routes::project_seo::get_branding).put(crate::routes::project_seo::put_branding),
        )
        .route(
            "/api/projects/:id/branding/icon",
            post(crate::routes::project_seo::upload_icon)
                .delete(crate::routes::project_seo::delete_icon)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::project_seo::MAX_ICON_BYTES + 1024)),
        )
        .route(
            "/api/projects/:id/media",
            get(crate::routes::project_media::list_media),
        )
        .route(
            "/api/projects/:id/media/folders",
            post(crate::routes::project_media::create_folder),
        )
        .route(
            "/api/projects/:id/media/upload",
            post(crate::routes::project_media::upload_media)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::project_media::MAX_MEDIA_BYTES + 1024)),
        )
        .route(
            "/api/projects/:id/media/bulk-delete",
            post(crate::routes::project_media::bulk_delete_media),
        )
        .route(
            "/api/projects/:id/media/:media_id",
            delete(crate::routes::project_media::delete_media),
        )
        .route(
            "/api/projects/:id/email",
            get(crate::routes::project_email::get_overview),
        )
        .route(
            "/api/projects/:id/email/identities",
            post(crate::routes::project_email::add_identity),
        )
        .route(
            "/api/projects/:id/email/identities/:identity_id",
            delete(crate::routes::project_email::delete_identity),
        )
        .route(
            "/api/projects/:id/email/identities/:identity_id/verify",
            post(crate::routes::project_email::verify_identity),
        )
        .route(
            "/api/projects/:id/email/send",
            post(crate::routes::project_email::send_email),
        )
        .route(
            "/api/projects/:id/email/suppressions",
            post(crate::routes::project_email::add_suppression),
        )
        .route(
            "/api/projects/:id/email/suppressions/import",
            post(crate::routes::project_email::import_suppressions),
        )
        .route(
            "/api/projects/:id/email/suppressions/export",
            get(crate::routes::project_email::export_suppressions),
        )
        .route(
            "/api/projects/:id/email/suppressions/:suppression_id",
            delete(crate::routes::project_email::delete_suppression),
        )
        .route(
            "/api/projects/:id/showcase/screenshots",
            post(crate::routes::showcase::upload_screenshot)
                .layer(axum::extract::DefaultBodyLimit::max(crate::routes::showcase::MAX_SCREENSHOT_BYTES + 1024)),
        )
        .route(
            "/api/projects/:id/showcase/screenshots/:shot_id",
            delete(crate::routes::showcase::delete_screenshot),
        )
        .route(
            "/api/projects/:id/analytics",
            get(crate::routes::project_analytics::get_analytics),
        )
        .route(
            "/api/projects/:id/roadmap",
            get(crate::routes::project_roadmap::get_roadmap),
        )
        .route(
            "/api/projects/:id/roadmap/initiatives",
            post(crate::routes::project_roadmap::create_initiative),
        )
        .route(
            "/api/projects/:id/roadmap/initiatives/:init_id",
            patch(crate::routes::project_roadmap::update_initiative)
                .delete(crate::routes::project_roadmap::delete_initiative),
        )
        .route(
            "/api/projects/:id/roadmap/initiatives/:init_id/milestones",
            post(crate::routes::project_roadmap::create_milestone),
        )
        .route(
            "/api/projects/:id/roadmap/milestones/:ms_id",
            patch(crate::routes::project_roadmap::update_milestone)
                .delete(crate::routes::project_roadmap::delete_milestone),
        )
        .route(
            "/api/projects/:id/personalize",
            get(crate::routes::project_crew_context::get_personalize)
                .put(crate::routes::project_crew_context::save_personalize),
        )
        .route(
            "/api/projects/:id/memory/docs",
            get(crate::routes::project_crew_context::list_memory_docs)
                .post(crate::routes::project_crew_context::create_memory_doc),
        )
        .route(
            "/api/projects/:id/memory/docs/:doc_id",
            put(crate::routes::project_crew_context::update_memory_doc)
                .delete(crate::routes::project_crew_context::delete_memory_doc),
        )
        .route(
            "/api/projects/:id/memory/docs/:doc_id/history",
            get(crate::routes::project_crew_context::memory_doc_history),
        )
        .route(
            "/api/projects/:id/memory/docs/:doc_id/restore/:rev_id",
            post(crate::routes::project_crew_context::restore_memory_doc),
        )
        .route(
            "/api/projects/:id/skills",
            get(crate::routes::project_skills::list_skills)
                .post(crate::routes::project_skills::create_skill),
        )
        .route(
            "/api/projects/:id/skills/:skill_id",
            patch(crate::routes::project_skills::update_skill)
                .delete(crate::routes::project_skills::delete_skill),
        )
        .route(
            "/api/projects/:id/settings",
            get(crate::routes::project_settings::get_settings)
                .put(crate::routes::project_settings::update_settings),
        )
        .route(
            "/api/projects/:id/issues",
            get(crate::routes::project_issues::list_issues).post(crate::routes::project_issues::create_issue),
        )
        .route(
            "/api/projects/:id/issues/:number",
            get(crate::routes::project_issues::get_issue)
                .patch(crate::routes::project_issues::update_issue)
                .delete(crate::routes::project_issues::delete_issue),
        )
        .route("/api/projects/:id/issues/:number/move", post(crate::routes::project_issues::move_issue))
        .route("/api/projects/:id/issues/:number/retry", post(crate::routes::project_issues::retry_issue))
        .route("/api/projects/:id/issues/:number/done", post(crate::routes::project_issues::mark_done))
        .route("/api/projects/:id/board", get(crate::routes::project_issues::get_board))
        .route("/api/projects/:id/board/columns", post(crate::routes::project_issues::add_column))
        .route(
            "/api/projects/:id/board/columns/:column",
            patch(crate::routes::project_issues::update_column).delete(crate::routes::project_issues::delete_column),
        )
        .route(
            "/api/projects/:id/files/*path",
            get(projects_routes::get_project_file).put(projects_routes::put_project_file).delete(projects_routes::delete_project_file),
        )
        .route("/api/projects/:id/runtime", get(crate::routes::project_runtime::check_in))
        .route("/api/projects/:id/runtime/runs/:run_id", post(crate::routes::project_runtime::finish_run))
        .route("/api/projects/:id/runtime/check", post(crate::routes::project_runtime::record_check))
        .route("/api/projects/:id/sandbox", get(crate::routes::project_sandbox::get_sandbox))
        .route("/api/projects/:id/sandbox/start", post(crate::routes::project_sandbox::start_sandbox))
        .route("/api/projects/:id/sandbox/stop", post(crate::routes::project_sandbox::stop_sandbox))
        .route("/api/projects/:id/sandbox/logs", get(crate::routes::project_sandbox::sandbox_logs))
        .route("/api/projects/:id/manifest", get(crate::routes::project_runtime::manifest))
        .route("/api/projects/:id/snapshot", get(crate::routes::project_runtime::snapshot))
        .route("/api/projects/:id/preview", get(projects_routes::preview_project_index))
        .route("/api/projects/:id/preview/*path", get(projects_routes::preview_project_file))
        .route(
            "/api/projects/:id/comments",
            get(crate::routes::project_comments::list_comments).post(crate::routes::project_comments::create_comment),
        )
        .route(
            "/api/projects/:id/comments/:comment_id",
            patch(crate::routes::project_comments::update_comment).delete(crate::routes::project_comments::delete_comment),
        )
        .route("/api/projects/:id/preview-screenshot", post(crate::routes::project_comments::preview_screenshot))
        // Outermost last: every request gets an id (kept when the caller sent one), every
        // response carries it back, and errors become problem details for clients that ask
        // (see crate::problem).
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::DEBUG))
                .on_request(tower_http::trace::DefaultOnRequest::new().level(tracing::Level::TRACE))
                .on_response(
                    tower_http::trace::DefaultOnResponse::new()
                        .level(tracing::Level::DEBUG)
                        .latency_unit(tower_http::LatencyUnit::Millis),
                )
                .on_failure(tower_http::trace::DefaultOnFailure::new().level(tracing::Level::ERROR)),
        )
        .layer(PropagateRequestIdLayer::new(HeaderName::from_static(crate::problem::REQUEST_ID_HEADER)))
        .layer(SetRequestIdLayer::new(HeaderName::from_static(crate::problem::REQUEST_ID_HEADER), MakeRequestUuid))
        .layer(axum::middleware::from_fn(crate::problem::problem_details))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn build_router_registers_all_routes_without_conflicts() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://localhost/unused")
            .expect("lazy pool");
        let state = AppState {
            pool,
            jwt_secret: "test-secret".to_string(),
            http_client: reqwest::Client::new(),
            settings_key: [0u8; 32],
            mqtt_broker_host: "localhost".to_string(),
            mqtt_broker_port: 1883,
            s3: None,
            project_storage: nomi_storage::ProjectStore::at(std::env::temp_dir().join("nomi-router-test")),
            tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
            email_codes: crate::sign_in_codes::EmailCodes::Off,
            shipyard: None,
            push: std::sync::Arc::new(crate::push::NoopPush),
        };
        let _router = build_router(state);
    }
}
