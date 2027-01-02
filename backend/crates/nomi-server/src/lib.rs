pub mod account_notices;
pub mod configuration;
pub mod data_export;
pub mod app;
pub mod app_check;
mod code_check;
pub mod app_cleanup;
pub mod app_database;
pub mod ask_built;
pub mod billing;
pub mod bootstrap;
pub mod build_runner;
pub mod chat_events;
pub mod cloud_build;
pub mod cloud_run_deploy;
pub mod cloudflare_deploy;
pub mod code_interactor;
pub mod deploy_interactor;
pub mod design_library;
pub mod design_project_source;
pub mod direction_worker;
pub mod disposable_email;
pub mod dns;
pub mod fly_deploy;
pub mod github;
pub mod google_databases;
pub mod google_readiness;
pub mod google_setup;
pub mod import_review;
pub mod routes;
pub mod notification_settings;
pub mod notifications;
pub mod picture_test;
pub mod presence;
pub mod project_events;
pub mod project_line;
pub mod problem;
pub mod mcp_ops;
pub mod project_ops;
pub mod public_url;
pub mod publish_check;
mod publish_data;
pub mod publish_start;
pub mod project_relays;
pub mod relay_backend;
pub mod relay_connection;
pub mod relay_ops;
pub mod shared_dev_relay;
pub mod shared_production_relay;
pub mod push;
pub mod quota;
mod sandbox_canvas;
pub mod sandbox_check;
pub mod sandbox_devserver;
pub mod sandbox_manager;
pub mod sandbox_ops;
pub mod sandbox_runs;
pub mod sandbox_steps;
pub mod sandbox_store;
pub mod sandbox_sync;
pub mod sandbox_usage;
pub mod share_door;
pub mod shipyard;
pub mod shipyard_builder;
pub mod source_snapshot;
pub mod oci_build;
pub mod oci_image;
pub mod static_publisher;
pub mod sign_in_codes;
pub mod turnstile;
pub mod unsubscribe;
pub mod waitlist;
pub mod warm_sandboxes;
pub mod workspace_database;
pub mod user_events;

/// The one place a new agent gets wired in. Adding an agent: implement `SubAgent` in its
/// own crate (see nomi-agent-money or nomi-agent-chitchat for the shape), add it as a
/// dependency of this crate's Cargo.toml, and add one line here.
/// Every built-in agent. Rena and Koda publish projects, and Iris inspects them, through
/// `project_ops::ServerProjectOps`; Rena makes Relay backends, and Koda works on them, through
/// `relay_ops::ServerRelayOps`.
/// The registry shares the tool catalog (built once by `build_tool_catalog`, in `AppState.tool_catalog`), for `find_tools` and `create_agent`.
pub fn build_agent_registry(pool: &sqlx::PgPool, project_storage: nomi_storage::ProjectStore, catalog: std::sync::Arc<nomi_agent_core::ToolCatalog>) -> nomi_agent_core::AgentRegistry {
    build_agent_registry_inner(pool, project_storage, catalog, None, None)
}

/// Same as `build_agent_registry`, plus wires Sora's parallel 3-direction worker with the live
/// server LLM runtime (`settings_key` + `http_client`) for worker processes.
pub fn build_agent_registry_with_runtime(
    pool: &sqlx::PgPool,
    project_storage: nomi_storage::ProjectStore,
    catalog: std::sync::Arc<nomi_agent_core::ToolCatalog>,
    settings_key: [u8; 32],
    http_client: reqwest::Client,
) -> nomi_agent_core::AgentRegistry {
    let worker = direction_worker::ServerDirectionWorker::shared(pool.clone(), settings_key, http_client);
    build_agent_registry_inner(pool, project_storage, catalog, Some(worker), Some(settings_key))
}

fn build_agent_registry_inner(
    pool: &sqlx::PgPool,
    project_storage: nomi_storage::ProjectStore,
    catalog: std::sync::Arc<nomi_agent_core::ToolCatalog>,
    direction_worker: Option<nomi_agent_design::directions_engine::SharedDirectionWorker>,
    settings_key: Option<[u8; 32]>,
) -> nomi_agent_core::AgentRegistry {
    let project_ops = project_ops::ServerProjectOps::shared(pool.clone(), project_storage.clone());
    let relay_ops = relay_ops::ServerRelayOps::shared(pool.clone(), project_storage.clone());
    let project_source = design_project_source::StoreProjectSource::shared(pool.clone(), project_storage.clone());
    let code_interactor = code_interactor::RoutingCodeInteractor::shared(pool.clone(), project_storage.clone());
    let mcp_ops = match settings_key {
        Some(key) => mcp_ops::ServerMcpOps::shared_for_sora_with_key(pool.clone(), key),
        None => mcp_ops::ServerMcpOps::shared_for_sora(pool.clone()),
    };
    let mut sora = nomi_agent_design::DesignAgent::new()
        .with_mcp_ops(mcp_ops.clone())
        .with_static_publisher(static_publisher::ShipyardStaticPublisher::shared(pool.clone()))
        .with_project_source(project_source);
    if let Some(worker) = direction_worker {
        sora = sora.with_direction_worker(worker);
    }
    nomi_agent_core::AgentRegistry::new(vec![
        Box::new(nomi_agent_chitchat::ChitchatAgent),
        Box::new(nomi_agent_money::MoneyAgent),
        Box::new(nomi_agent_reminders::RemindersAgent),
        Box::new(nomi_agent_files::FilesAgent),
        Box::new(nomi_agent_workspace::WorkspaceAgent::from_env()),
        Box::new(nomi_agent_health::HealthAgent::from_env()),
        Box::new(nomi_agent_personality::PersonalityAgent),
        Box::new(nomi_agent_supervisor::SupervisorAgent),
        Box::new(nomi_agent_planning::PlanningAgent::new().with_project_ops(project_ops.clone()).with_relay_ops(relay_ops.clone())),
        Box::new(
            nomi_agent_coding::CodingAgent::new(project_storage)
                .with_project_ops(project_ops.clone())
                .with_relay_ops(relay_ops)
                .with_code_interactor(code_interactor.clone())
                .with_design_library(design_library::KeptDesignLibrary::shared(pool.clone()))
                .with_mcp_ops(mcp_ops),
        ),
        Box::new(nomi_agent_inspector::InspectorAgent::new().with_project_ops(project_ops).with_code_interactor(code_interactor)),
        // Sora: off for everyone until Admin → Configuration → Design rolls her out.
        Box::new(sora),
    ])
    .with_tool_catalog(catalog)
}

/// Writes the tool catalog into `tool_catalog_entries` (a failure is logged, never fatal), then
/// embeds the rows that need it in the background, so startup never waits on the embedding
/// provider.
pub async fn sync_tool_catalog(pool: &sqlx::PgPool, catalog: &nomi_agent_core::ToolCatalog, settings_key: [u8; 32], http_client: reqwest::Client) {
    let synced = match pool.acquire().await {
        Ok(mut conn) => nomi_agent_core::tool_finder::sync_catalog_table(&mut conn, catalog).await,
        Err(e) => Err(e),
    };
    if let Err(e) = synced {
        tracing::warn!(error = %e, "tool catalog: couldn't sync the catalog table; find_tools matches by words alone");
        return;
    }
    let pool = pool.clone();
    tokio::spawn(async move {
        let provider = bootstrap::build_embedding_provider_from_settings_or_env(&pool, &settings_key, http_client, None).await;
        let embedded = nomi_agent_core::tool_finder::embed_catalog_entries(&pool, provider.as_ref()).await;
        tracing::info!(embedded, "tool catalog: embeddings up to date");
    });
}

/// The one place a crate's grantable tools get wired into `ToolCatalog`: implement
/// `nomi_agent_core::Tool` for the tool in its own agent crate, list it in that crate's
/// `catalog_tools`, and (for a new crate) add its `catalog_tools` here. Two tools with one name
/// stop the server at startup.
pub fn build_tool_catalog(project_storage: nomi_storage::ProjectStore) -> std::sync::Arc<nomi_agent_core::ToolCatalog> {
    let tools = [
        nomi_agent_money::catalog_tools(),
        nomi_agent_personality::catalog_tools(),
        nomi_agent_planning::catalog_tools(),
        nomi_agent_supervisor::catalog_tools(),
        nomi_agent_reminders::catalog_tools(),
        nomi_agent_coding::catalog_tools(project_storage),
        nomi_agent_health::catalog_tools(&nomi_agent_health::HealthAgent::from_env()),
        nomi_agent_workspace::catalog_tools(&nomi_agent_workspace::WorkspaceAgent::from_env()),
        nomi_agent_core::engine::engine_catalog_tools(),
    ];
    std::sync::Arc::new(nomi_agent_core::ToolCatalog::from_tools(tools.into_iter().flatten().collect()))
}

/// The HTTP client for model, embedding and other provider calls. No overall timeout (a long
/// answer streams for minutes), but a provider that never connects, or stops sending
/// mid-stream, fails the call instead of hanging the turn.
pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .read_timeout(std::time::Duration::from_secs(180))
        .build()
        .expect("failed to build the HTTP client")
}
