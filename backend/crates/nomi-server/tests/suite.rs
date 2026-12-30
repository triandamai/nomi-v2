//! Consolidated integration test binary for nomi-server (reduces link time and disk use).
//! Tests that mutate process-wide environment variables remain in their own top-level files.

mod support;

#[path = "suite/admin_agent_events_routes.rs"]
mod admin_agent_events_routes;
#[path = "suite/admin_agents_stream_ws.rs"]
mod admin_agents_stream_ws;
#[path = "suite/admin_dashboard_routes.rs"]
mod admin_dashboard_routes;
#[path = "suite/admin_llm_models_routes.rs"]
mod admin_llm_models_routes;
#[path = "suite/admin_logs_routes.rs"]
mod admin_logs_routes;
#[path = "suite/admin_orgs_routes.rs"]
mod admin_orgs_routes;
#[path = "suite/admin_projects_routes.rs"]
mod admin_projects_routes;
#[path = "suite/admin_users_routes.rs"]
mod admin_users_routes;
#[path = "suite/agent_activity_routes.rs"]
mod agent_activity_routes;
#[path = "suite/agent_sessions.rs"]
mod agent_sessions;
#[path = "suite/approval_routes.rs"]
mod approval_routes;
#[path = "suite/auth_account_routes.rs"]
mod auth_account_routes;
#[path = "suite/auth_routes.rs"]
mod auth_routes;
#[path = "suite/chat_privacy.rs"]
mod chat_privacy;
#[path = "suite/connection_health_routes.rs"]
mod connection_health_routes;
#[path = "suite/coverage_admin_shipyard.rs"]
mod coverage_admin_shipyard;
#[path = "suite/coverage_project_database.rs"]
mod coverage_project_database;
#[path = "suite/coverage_projects.rs"]
mod coverage_projects;
#[path = "suite/coverage_small_routes.rs"]
mod coverage_small_routes;
#[path = "suite/code_interactor.rs"]
mod code_interactor;
#[path = "suite/coverage_tool_catalog.rs"]
mod coverage_tool_catalog;
#[path = "suite/crew_settings_routes.rs"]
mod crew_settings_routes;
#[path = "suite/crew_skills_routes.rs"]
mod crew_skills_routes;
#[path = "suite/custom_domains_routes.rs"]
mod custom_domains_routes;
#[path = "suite/deploy_routes.rs"]
mod deploy_routes;
#[path = "suite/design_project_source.rs"]
mod design_project_source;
#[path = "suite/device_list.rs"]
mod device_list;
#[path = "suite/devices_routes.rs"]
mod devices_routes;
#[path = "suite/domain_routes.rs"]
mod domain_routes;
#[path = "suite/dynamic_agents_routes.rs"]
mod dynamic_agents_routes;
#[path = "suite/email_unsubscribe_routes.rs"]
mod email_unsubscribe_routes;
#[path = "suite/extensions.rs"]
mod extensions;
#[path = "suite/free_fixes.rs"]
mod free_fixes;
#[path = "suite/app_pictures.rs"]
mod app_pictures;
#[path = "suite/hand_edits.rs"]
mod hand_edits;
#[path = "suite/going_back.rs"]
mod going_back;
#[path = "suite/identity.rs"]
mod identity;
#[path = "suite/inbox_requests_routes.rs"]
mod inbox_requests_routes;
#[path = "suite/issue_board_routes.rs"]
mod issue_board_routes;
#[path = "suite/legal_routes.rs"]
mod legal_routes;
#[path = "suite/memory_and_events.rs"]
mod memory_and_events;
#[path = "suite/memory_routes.rs"]
mod memory_routes;
#[path = "suite/memory_settings_routes.rs"]
mod memory_settings_routes;
#[path = "suite/message_delete_routes.rs"]
mod message_delete_routes;
#[path = "suite/message_rerun_routes.rs"]
mod message_rerun_routes;
#[path = "suite/message_steps.rs"]
mod message_steps;
#[path = "suite/multi_device.rs"]
mod multi_device;
#[path = "suite/onboarding_routes.rs"]
mod onboarding_routes;
#[path = "suite/organizations.rs"]
mod organizations;
#[path = "suite/orgs_routes.rs"]
mod orgs_routes;
#[path = "suite/overview_routes.rs"]
mod overview_routes;
#[path = "suite/personality_routes.rs"]
mod personality_routes;
#[path = "suite/plan_routes.rs"]
mod plan_routes;
#[path = "suite/playground_routes.rs"]
mod playground_routes;
#[path = "suite/plan_run_routes.rs"]
mod plan_run_routes;
#[path = "suite/preview_from_the_start.rs"]
mod preview_from_the_start;
#[path = "suite/project_activity_routes.rs"]
mod project_activity_routes;
#[path = "suite/project_builder_routes.rs"]
mod project_builder_routes;
#[path = "suite/project_database_edit_routes.rs"]
mod project_database_edit_routes;
#[path = "suite/project_presence_routes.rs"]
mod project_presence_routes;
#[path = "suite/project_relays.rs"]
mod project_relays;
#[path = "suite/project_runtime_routes.rs"]
mod project_runtime_routes;
#[path = "suite/project_together_routes.rs"]
mod project_together_routes;
#[path = "suite/project_versions_routes.rs"]
mod project_versions_routes;
#[path = "suite/projects_routes.rs"]
mod projects_routes;
#[path = "suite/message_taken_back.rs"]
mod message_taken_back;
#[path = "suite/question_answer_routes.rs"]
mod question_answer_routes;
#[path = "suite/relay_backend.rs"]
mod relay_backend;
#[path = "suite/relay_connection.rs"]
mod relay_connection;
#[path = "suite/relay_data.rs"]
mod relay_data;
#[path = "suite/relay_ops.rs"]
mod relay_ops;
#[path = "suite/sandbox_devserver.rs"]
mod sandbox_devserver;
#[path = "suite/sandbox_instances.rs"]
mod sandbox_instances;
#[path = "suite/sandbox_manager.rs"]
mod sandbox_manager;
#[path = "suite/sandbox_runs.rs"]
mod sandbox_runs;
#[path = "suite/sandbox_store.rs"]
mod sandbox_store;
#[path = "suite/sandbox_sync.rs"]
mod sandbox_sync;
#[path = "suite/session_list_agents_routes.rs"]
mod session_list_agents_routes;
#[path = "suite/session_summarize_routes.rs"]
mod session_summarize_routes;
#[path = "suite/session_ws.rs"]
mod session_ws;
#[path = "suite/sessions.rs"]
mod sessions;
#[path = "suite/sessions_routes.rs"]
mod sessions_routes;
#[path = "suite/settings_routes.rs"]
mod settings_routes;
#[path = "suite/shares_routes.rs"]
mod shares_routes;
#[path = "suite/shared_dev_relay.rs"]
mod shared_dev_relay;
#[path = "suite/shipyard_quota.rs"]
mod shipyard_quota;
#[path = "suite/showcase_routes.rs"]
mod showcase_routes;
#[path = "suite/sign_in_codes_routes.rs"]
mod sign_in_codes_routes;
#[path = "suite/site_visits_routes.rs"]
mod site_visits_routes;
#[path = "suite/static_publisher.rs"]
mod static_publisher;
#[path = "suite/tool_catalog_routes.rs"]
mod tool_catalog_routes;
#[path = "suite/tool_crate_deps.rs"]
mod tool_crate_deps;
#[path = "suite/tool_offer_snapshot.rs"]
mod tool_offer_snapshot;
#[path = "suite/transfer_routes.rs"]
mod transfer_routes;
#[path = "suite/usage_routes.rs"]
mod usage_routes;
#[path = "suite/user_events.rs"]
mod user_events;
#[path = "suite/user_llm_selection_routes.rs"]
mod user_llm_selection_routes;
#[path = "suite/workspace_database.rs"]
mod workspace_database;
#[path = "suite/workspaces_routes.rs"]
mod workspaces_routes;
#[path = "suite/waitlist_routes.rs"]
mod waitlist_routes;
#[path = "suite/routines_routes.rs"]
mod routines_routes;
