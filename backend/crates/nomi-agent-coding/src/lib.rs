//! Koda, the coding agent: builds projects with Nomi's stack (Vite, TypeScript, Tailwind;
//! SvelteKit first) from his guides, writes the code into the project's storage, and runs
//! commands in the project's live preview in the user's browser.

pub mod badge;
pub mod brief;
pub mod change_size;
mod design_line;
pub mod designs;
pub mod files;
mod first_look;
pub mod guides;
pub mod hand_edits;
pub mod interactor;
pub mod pictures;
pub mod ready;
pub mod relay;
pub mod report;
pub mod runtime;
pub mod scaffolds;
mod saves;
pub mod seat;
pub mod second_look;
pub mod starter_parts;
mod web_imports;
mod wide_parts;

use nomi_agent_core::ToolContext;
use std::borrow::Cow;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::Postgres;
use uuid::Uuid;

use nomi_agent_core::code_interactor::{CodeInteractorSandboxOps, SharedCodeInteractor};
use nomi_agent_core::context::TURN_BUDGET_CHARS;
use nomi_agent_core::design_library::{NoDesignLibrary, SharedDesignLibrary};
use nomi_agent_core::design_system::{self, SAVE_DESIGN_SYSTEM_TOOL_NAME};
use nomi_agent_core::session_feedback::{self, SAVE_DESIGN_FEEDBACK_TOOL_NAME};
use nomi_agent_core::mcp_ops::{NoMcpOps, SharedMcpOps, CARRY_ON, SORA_REFS};
use nomi_agent_core::only_looking::OnlyLooking;
use nomi_agent_core::project_name::{name_new_app_tool_definition, NEEDS_DATABASE, RENAME_PROJECT_TOOL_NAME};
use nomi_agent_core::project_ops::{publish_from_tool, publish_tool_definition, NoProjectOps, SharedProjectOps, PUBLISH_TOOL_NAME};
use nomi_agent_core::relay_ops::{NoRelayOps, SharedRelayOps, APPLY_MIGRATIONS_TOOL_NAME, DEPLOY_FUNCTIONS_TOOL_NAME, RELAY_TOOL_NAMES};
use nomi_agent_core::sandbox_ops::{NoSandboxOps, SharedSandboxOps};
use nomi_agent_core::taste_analysis::{self, SAVE_TASTE_ANALYSIS_TOOL_NAME};
#[cfg(test)]
use nomi_agent_core::prompts::CODING_SYSTEM_PROMPT;
use nomi_agent_core::{Db, SubAgent, Tool, ToolMedia, ToolOutcome};
use nomi_llm::ToolDefinition;
use nomi_storage::ProjectStore;
use pictures::MAKE_PICTURES_TOOL_NAME;

use nomi_agent_core::app_check::{open_app_page, open_app_page_tool_definition, NOT_OPENED_HERE, OPEN_APP_PAGE_TOOL_NAME};
use ready::{build_ready_tool_definition, Gate, BUILD_READY_TOOL_NAME};
use seat::Writer;

pub use files::{
    add_attachment, add_attachment_tool_definition, delete_file, delete_file_tool_definition, edit_file, edit_file_tool_definition, guess_content_type, list_files,
    list_files_tool_definition, list_project_media, list_project_media_tool_definition, project_file_key, read_file, read_file_tool_definition, search_files, search_files_tool_definition,
    validate_path, write_file, write_file_tool_definition, write_files, write_files_tool_definition, LIST_PROJECT_MEDIA_TOOL_NAME,
};
pub use interactor::{
    create_workspace_checkpoint_tool_definition, ensure_dev_mode_tool_definition, get_preview_url_tool_definition,
    restore_workspace_checkpoint_tool_definition, ProjectWorkspaceStore, WebContainerInteractor,
    CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME, ENSURE_DEV_MODE_TOOL_NAME, GET_PREVIEW_URL_TOOL_NAME,
    RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME,
};

pub const CODING_AGENT_TYPE: &str = "coding";
pub const USE_CONNECTED_TOOL_NAME: &str = "use_connected_tool";
const OWN_PROJECT_TOOL_NAMES: [&str; 8] = [
    RENAME_PROJECT_TOOL_NAME,
    BUILD_READY_TOOL_NAME,
    OPEN_APP_PAGE_TOOL_NAME,
    MAKE_PICTURES_TOOL_NAME,
    SAVE_TASTE_ANALYSIS_TOOL_NAME,
    SAVE_DESIGN_SYSTEM_TOOL_NAME,
    SAVE_DESIGN_FEEDBACK_TOOL_NAME,
    USE_CONNECTED_TOOL_NAME,
];

const ROOM_FOR_AN_APP_CHARS: usize = 3 * TURN_BUDGET_CHARS;
const ONLY_LOOKING: OnlyLooking = OnlyLooking {
    moves: &[
        "write_files",
        MAKE_PICTURES_TOOL_NAME,
        "write_file",
        "edit_file",
        "delete_file",
        "add_attachment",
        APPLY_MIGRATIONS_TOOL_NAME,
        DEPLOY_FUNCTIONS_TOOL_NAME,
        RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME,
        BUILD_READY_TOOL_NAME,
    ],
    after_steps: 6,
    reminder: nomi_agent_core::prompts::ONLY_LOOKING,
    big_moves: &["write_files", "write_file", APPLY_MIGRATIONS_TOOL_NAME, DEPLOY_FUNCTIONS_TOOL_NAME, RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME, BUILD_READY_TOOL_NAME],
    after_small_steps: 10,
    small_reminder: nomi_agent_core::prompts::ONLY_SMALL_CHANGES,
};

/// Every tool Koda has, by name (also used by the tool catalog for custom agents).
pub const TOOL_NAMES: &[&str] = &[
    "read_guide",
    "list_files",
    LIST_PROJECT_MEDIA_TOOL_NAME,
    "read_file",
    "search_files",
    "write_files",
    "write_file",
    "add_attachment",
    "edit_file",
    "delete_file",
    "run_command",
    ENSURE_DEV_MODE_TOOL_NAME,
    GET_PREVIEW_URL_TOOL_NAME,
    CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME,
    RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME,
];

pub fn tool_definition(name: &str) -> Option<ToolDefinition> {
    Some(match name {
        "read_guide" => guides::read_guide_tool_definition(),
        "list_files" => list_files_tool_definition(),
        LIST_PROJECT_MEDIA_TOOL_NAME => list_project_media_tool_definition(),
        "read_file" => read_file_tool_definition(),
        "search_files" => search_files_tool_definition(),
        "write_files" => write_files_tool_definition(),
        "write_file" => write_file_tool_definition(),
        "add_attachment" => add_attachment_tool_definition(),
        "edit_file" => edit_file_tool_definition(),
        "delete_file" => delete_file_tool_definition(),
        "run_command" => runtime::run_command_tool_definition(),
        ENSURE_DEV_MODE_TOOL_NAME => ensure_dev_mode_tool_definition(),
        GET_PREVIEW_URL_TOOL_NAME => get_preview_url_tool_definition(),
        CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME => create_workspace_checkpoint_tool_definition(),
        RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME => restore_workspace_checkpoint_tool_definition(),
        _ => return None,
    })
}

/// Runs one of Koda's tools.
pub async fn execute(conn: &mut PoolConnection<Postgres>, storage: &ProjectStore, user_id: Uuid, name: &str, input: Value) -> Result<ToolOutcome, String> {
    match name {
        "read_guide" => guides::read_guide(&input).map(ToolOutcome::text),
        "list_files" => list_files(conn, user_id, input).await.map(ToolOutcome::text),
        LIST_PROJECT_MEDIA_TOOL_NAME => list_project_media(conn, user_id, input).await.map(ToolOutcome::text),
        "read_file" => read_file(conn, storage, user_id, input).await.map(ToolOutcome::text),
        "search_files" => search_files(conn, storage, user_id, input).await.map(ToolOutcome::text),
        "write_files" => write_files(conn, storage, user_id, input).await,
        "write_file" => write_file(conn, storage, user_id, input).await,
        "add_attachment" => add_attachment(conn, storage, user_id, input).await,
        "edit_file" => edit_file(conn, storage, user_id, input).await,
        "delete_file" => delete_file(conn, storage, user_id, input).await,
        "run_command" => runtime::run_command(conn, user_id, input).await.map(ToolOutcome::text),
        ENSURE_DEV_MODE_TOOL_NAME => interactor::ensure_dev_mode_with_conn(&mut **conn, &NoSandboxOps, user_id, input).await.map(ToolOutcome::text),
        GET_PREVIEW_URL_TOOL_NAME => interactor::get_preview_url_with_conn(&mut **conn, &NoSandboxOps, user_id, input).await.map(ToolOutcome::text),
        CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME | RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME => {
            Err("workspace checkpoints are only available through the Fly Sprites workspace".to_string())
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

/// Extra search words for each of Koda's tools.
fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "read_guide" => &["docs", "stack", "how to", "reference"],
        "list_files" => &["project", "tree", "directory", "code"],
        LIST_PROJECT_MEDIA_TOOL_NAME => &["media", "upload", "video", "image", "mp4", "asset", "url", "files"],
        "read_file" => &["open", "view", "source", "code"],
        "search_files" => &["grep", "find", "code", "text"],
        "write_files" => &["create", "save", "code", "many"],
        "write_file" => &["create", "save", "code"],
        "add_attachment" => &["upload", "image", "asset", "copy"],
        "edit_file" => &["change", "replace", "patch", "code"],
        "delete_file" => &["remove", "erase", "code"],
        "run_command" => &["terminal", "shell", "npm", "build", "preview"],
        ENSURE_DEV_MODE_TOOL_NAME => &["dev", "server", "sandbox", "wake", "start", "runtime"],
        GET_PREVIEW_URL_TOOL_NAME => &["preview", "url", "link", "live", "sandbox", "status"],
        CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME => &["workspace", "checkpoint", "snapshot", "save"],
        RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME => &["workspace", "checkpoint", "restore", "snapshot"],
        _ => &[],
    }
}

/// One of Koda's tools (see `TOOL_NAMES`), on the project files in `storage`.
pub struct CodingTool {
    definition: ToolDefinition,
    storage: ProjectStore,
}

#[async_trait]
impl Tool for CodingTool {
    fn definition(&self) -> ToolDefinition {
        self.definition.clone()
    }
    fn group(&self) -> &'static str {
        CODING_AGENT_TYPE
    }
    fn keywords(&self) -> &'static [&'static str] {
        keywords_for(&self.definition.name)
    }
    async fn execute(&self, conn: &mut PoolConnection<Postgres>, ctx: &ToolContext<'_>, input: Value) -> Result<ToolOutcome, String> {
        let writer = Writer { session_id: ctx.session_id, agent_session_id: ctx.agent_session_id, agent_type: ctx.agent_type };
        seat::may_use(&mut **conn, &writer, &self.definition.name, &input).await?;
        execute(conn, &self.storage, ctx.user_id, &self.definition.name, input).await
    }
}

/// Every tool in `TOOL_NAMES`, in order, all of which run for any agent. Publishing and the Relay
/// tools stay Koda's own: publishing goes out under the calling agent's name, and the Relay tools
/// need the project's Relay backend and the chat's project.
pub fn catalog_tools(storage: ProjectStore) -> Vec<Box<dyn Tool>> {
    TOOL_NAMES
        .iter()
        .filter_map(|name| tool_definition(name))
        .map(|definition| Box::new(CodingTool { definition, storage: storage.clone() }) as Box<dyn Tool>)
        .collect()
}

/// Checks whether `task` starts with the "Project <uuid>: ..." prefix CODING_SYSTEM_PROMPT
/// requires — used by validate_delegation_task to reject a delegation before it's created,
/// rather than let this agent hallucinate a project_id when the planning agent skipped
/// create_project/write_plan and delegated without ever making a project (a real failure mode:
/// the model doesn't always follow the create-then-delegate sequence its own prompt asks for).
fn has_project_prefix(task: &str) -> bool {
    task.strip_prefix("Project ")
        .and_then(|rest| rest.split_once(':'))
        .map(|(id, _)| id.trim().parse::<Uuid>().is_ok())
        .unwrap_or(false)
}

pub struct CodingAgent {
    storage: ProjectStore,
    project_ops: SharedProjectOps,
    relay_ops: SharedRelayOps,
    sandbox_ops: SharedSandboxOps,
    code_interactor: Option<SharedCodeInteractor>,
    design_library: SharedDesignLibrary,
    mcp: SharedMcpOps,
}

impl CodingAgent {
    pub fn new(storage: ProjectStore) -> Self {
        Self {
            storage,
            project_ops: std::sync::Arc::new(NoProjectOps),
            relay_ops: std::sync::Arc::new(NoRelayOps),
            sandbox_ops: std::sync::Arc::new(NoSandboxOps),
            code_interactor: None,
            design_library: std::sync::Arc::new(NoDesignLibrary),
            mcp: std::sync::Arc::new(NoMcpOps),
        }
    }

    /// Migrations and the backend's schema for projects on Relay (see `relay`).
    pub fn with_relay_ops(mut self, relay_ops: SharedRelayOps) -> Self {
        self.relay_ops = relay_ops;
        self
    }

    /// Commands for projects that run in a server sandbox (see `runtime::run_command_with`).
    pub fn with_sandbox_ops(mut self, sandbox_ops: SharedSandboxOps) -> Self {
        self.sandbox_ops = sandbox_ops;
        self
    }

    /// Unified workspace & runtime interactor (WebContainer, Boat, Fly, or a router).
    /// Also bridges `sandbox_ops` automatically so brief generation and runtime stay aligned.
    pub fn with_code_interactor(mut self, interactor: SharedCodeInteractor) -> Self {
        self.sandbox_ops = std::sync::Arc::new(CodeInteractorSandboxOps::new(interactor.clone()));
        self.code_interactor = Some(interactor);
        self
    }

    pub fn with_design_library(mut self, design_library: SharedDesignLibrary) -> Self {
        self.design_library = design_library;
        self
    }

    pub fn with_mcp_ops(mut self, mcp: SharedMcpOps) -> Self {
        self.mcp = mcp;
        self
    }

    async fn name_project(&self, conn: &mut PoolConnection<Postgres>, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<(String, Option<designs::Given>), String> {
        let renamed = nomi_agent_core::project_name::rename(&mut **conn, session_id, user_id, input).await?.ok_or("this chat has no project to rename")?;
        let database = match input.get(NEEDS_DATABASE).and_then(Value::as_bool) {
            Some(true) => relay::give_a_database(conn, &self.storage, self.relay_ops.as_ref(), session_id, user_id).await?,
            _ => None,
        };
        let designs = designs::give(conn, self.design_library.as_ref(), session_id, user_id, input).await.map_err(|e| e.to_string())?;
        let said = [Some(renamed), database, designs.as_ref().map(|given| given.text.clone())];
        Ok((said.into_iter().flatten().collect::<Vec<_>>().join("\n\n"), designs))
    }

    async fn name_project_and_show_designs(&self, db: &mut Db, ctx: &ToolContext<'_>, input: &Value) -> Result<ToolOutcome, String> {
        let conn = db.conn().await.map_err(|e| e.to_string())?;
        let (said, designs) = self.name_project(conn, ctx.session_id, ctx.user_id, input).await?;
        let Some(designs) = designs else { return Ok(ToolOutcome::text(said)) };
        db.rest();
        let (letters, pictures): (Vec<char>, Vec<ToolMedia>) = designs.pictures(self.design_library.as_ref()).await.into_iter().unzip();
        if pictures.is_empty() {
            return Ok(ToolOutcome::text(said));
        }
        Ok(ToolOutcome::text(format!("{said}\n\n{}", designs::pictures_follow(letters.into_iter()))).with_media(pictures))
    }

    async fn use_connected_tool(&self, db: &mut Db, ctx: &ToolContext<'_>, input: &Value) -> Result<ToolOutcome, String> {
        let conn = db.conn().await.map_err(|e| e.to_string())?;
        if let Some(told) = designs::in_hand(&mut **conn, ctx.session_id, input).await.map_err(|e| e.to_string())? {
            return Ok(ToolOutcome::text(told));
        }
        db.rest();
        call_connected_tool(self.mcp.as_ref(), ctx.user_id, input).await
    }

    /// Publishing (`publish_project`) through the server's Shipyard access.
    pub fn with_project_ops(mut self, project_ops: SharedProjectOps) -> Self {
        self.project_ops = project_ops;
        self
    }
}

#[async_trait]
impl SubAgent for CodingAgent {
    /// Remembers durable facts the user mentions here and recalls them in later turns.
    fn uses_memory(&self) -> bool {
        true
    }

    fn agent_type(&self) -> Cow<'static, str> {
        Cow::Borrowed(CODING_AGENT_TYPE)
    }

    fn system_prompt(&self) -> Cow<'static, str> {
        Cow::Owned(nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::CODING))
    }

    fn tools(&self) -> Vec<ToolDefinition> {
        let mut tools = nomi_agent_core::tool_definitions(&catalog_tools(self.storage.clone()));
        tools.push(publish_tool_definition());
        tools
    }

    /// Files saved together, but for the backend's own: each of those is applied as it's saved.
    fn goes_together(&self, name: &str, input: &Value) -> bool {
        self.code_interactor.is_some() && interactor::changes_one_file(name) && !input.get("path").and_then(Value::as_str).is_some_and(relay::is_backend_file)
    }

    async fn execute_together(&self, db: &mut Db, ctx: &ToolContext<'_>, calls: &[(&str, &Value)]) -> Option<Vec<Result<ToolOutcome, String>>> {
        let interactor = self.code_interactor.as_ref()?;
        let writer = Writer { session_id: ctx.session_id, agent_session_id: ctx.agent_session_id, agent_type: ctx.agent_type };
        for (name, input) in calls {
            seat::may_use(&mut **db.conn().await.ok()?, &writer, name, input).await.ok()?;
        }
        db.rest();
        let mut outcomes = interactor::change_files(interactor.as_ref(), ctx.user_id, calls).await?;
        for (outcome, (name, input)) in outcomes.iter_mut().zip(calls) {
            if let Ok(saved) = outcome {
                let saved = std::mem::replace(saved, ToolOutcome::text(""));
                *outcome = Ok(first_look::after_write(interactor.as_ref(), db, ctx, name, input, saved).await);
            }
        }
        Some(outcomes)
    }

    async fn execute_long_tool(&self, db: &mut Db, ctx: &ToolContext<'_>, name: &str, input: &Value) -> Option<Result<ToolOutcome, String>> {
        if name == PUBLISH_TOOL_NAME {
            db.rest();
            return Some(publish_from_tool(self.project_ops.as_ref(), ctx.user_id, &self.display_name(), input).await.map(ToolOutcome::text));
        }
        if name == BUILD_READY_TOOL_NAME {
            let gate = Gate { sandbox: self.sandbox_ops.as_ref(), interactor: self.code_interactor.as_deref(), storage: &self.storage, library: self.design_library.as_ref() };
            return Some(ready::build_ready(&gate, db, ctx, input).await);
        }
        if name == OPEN_APP_PAGE_TOOL_NAME {
            db.rest();
            return Some(match &self.code_interactor {
                Some(interactor) => open_app_page(interactor.as_ref(), ctx.user_id, input).await,
                None => Err(NOT_OPENED_HERE.to_string()),
            });
        }
        if name == RENAME_PROJECT_TOOL_NAME {
            return Some(self.name_project_and_show_designs(db, ctx, input).await);
        }
        if name == USE_CONNECTED_TOOL_NAME {
            return Some(self.use_connected_tool(db, ctx, input).await);
        }
        if RELAY_TOOL_NAMES.contains(&name) || OWN_PROJECT_TOOL_NAMES.contains(&name) || name == "read_guide" || name == LIST_PROJECT_MEDIA_TOOL_NAME {
            return None;
        }
        let writer = Writer { session_id: ctx.session_id, agent_session_id: ctx.agent_session_id, agent_type: ctx.agent_type };
        let refused = match db.conn().await {
            Ok(conn) => seat::may_use(&mut **conn, &writer, name, input).await,
            Err(e) => Err(e.to_string()),
        };
        if let Err(refused) = refused {
            return Some(Err(refused));
        }
        let Some(interactor) = &self.code_interactor else {
            return match name {
                "run_command" => Some(runtime::run_command_with(db, self.sandbox_ops.as_ref(), ctx.user_id, input.clone()).await.map(ToolOutcome::text)),
                _ => None,
            };
        };
        db.rest();
        let outcome = match interactor::execute_tool(interactor.as_ref(), ctx.user_id, name, input.clone()).await {
            Ok(outcome) => outcome,
            Err(e) => return Some(Err(e)),
        };
        let outcome = match db.conn().await {
            Ok(conn) => relay::after_write(conn, &self.storage, self.relay_ops.as_ref(), ctx.user_id, name, input, outcome).await,
            Err(e) => return Some(Err(e.to_string())),
        };
        Some(Ok(first_look::after_write(interactor.as_ref(), db, ctx, name, input, outcome).await))
    }

    async fn execute_tool(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        agent_session_id: Uuid,
        user_id: Uuid,
        name: &str,
        input: Value,
    ) -> Result<nomi_agent_core::ToolOutcome, String> {
        if name == RENAME_PROJECT_TOOL_NAME {
            return self.name_project(conn, session_id, user_id, &input).await.map(|(said, _)| ToolOutcome::text(said));
        }
        if name == SAVE_TASTE_ANALYSIS_TOOL_NAME {
            return taste_analysis::save(&mut **conn, session_id, CODING_AGENT_TYPE, &input).await.map(ToolOutcome::text);
        }
        if name == SAVE_DESIGN_SYSTEM_TOOL_NAME {
            return design_system::save(&mut **conn, session_id, CODING_AGENT_TYPE, &input).await.map(ToolOutcome::text);
        }
        if name == SAVE_DESIGN_FEEDBACK_TOOL_NAME {
            return session_feedback::save(&mut **conn, session_id, CODING_AGENT_TYPE, &input).await.map(ToolOutcome::text);
        }
        if name == USE_CONNECTED_TOOL_NAME {
            return match designs::in_hand(&mut **conn, session_id, &input).await.map_err(|e| e.to_string())? {
                Some(told) => Ok(ToolOutcome::text(told)),
                None => call_connected_tool(self.mcp.as_ref(), user_id, &input).await,
            };
        }
        let writer = Writer { session_id, agent_session_id, agent_type: CODING_AGENT_TYPE };
        seat::may_use(&mut **conn, &writer, name, &input).await?;
        if name == MAKE_PICTURES_TOOL_NAME {
            return pictures::ask(&mut **conn, &self.storage, session_id, user_id, &input).await;
        }
        if RELAY_TOOL_NAMES.contains(&name) {
            return relay::execute(conn, &self.storage, self.relay_ops.as_ref(), user_id, name, &input).await.map(ToolOutcome::text);
        }
        let outcome = if name == "read_guide" {
            let guide = guides::read_guide(&input)?;
            ToolOutcome::text(match input["topic"].as_str().map(str::trim) {
                Some("database") => relay::database_guide(conn, self.relay_ops.as_ref(), session_id, guide).await,
                _ => guide,
            })
        } else if name == ENSURE_DEV_MODE_TOOL_NAME {
            interactor::ensure_dev_mode_with_conn(&mut **conn, self.sandbox_ops.as_ref(), user_id, input.clone()).await.map(ToolOutcome::text)?
        } else if name == GET_PREVIEW_URL_TOOL_NAME {
            interactor::get_preview_url_with_conn(&mut **conn, self.sandbox_ops.as_ref(), user_id, input.clone()).await.map(ToolOutcome::text)?
        } else {
            execute(conn, &self.storage, user_id, name, input.clone()).await?
        };
        Ok(relay::after_write(conn, &self.storage, self.relay_ops.as_ref(), user_id, name, &input, outcome).await)
    }

    /// The Relay tools, for a project whose backend is Relay.
    async fn chat_tools(
        &self,
        conn: &mut PoolConnection<Postgres>,
        session_id: Uuid,
        user_id: Uuid,
        messages: &[nomi_llm::LlmMessage],
    ) -> Vec<ToolDefinition> {
        let mut tools = relay::chat_tools(conn, self.relay_ops.as_ref(), session_id, user_id, messages).await;
        let is_build_first = nomi_agent_core::build_flow::build_first_project(&mut **conn, session_id).await.is_some();
        if is_build_first {
            tools.extend([
                name_new_app_tool_definition(),
                build_ready_tool_definition(),
                open_app_page_tool_definition(),
            ]);
        }
        if pictures::can_be_made(&mut **conn, session_id, user_id).await {
            tools.push(pictures::make_pictures_tool_definition());
        }
        if is_build_first || self.mcp.has_references() {
            tools.push(design_system::save_tool_definition());
            tools.push(session_feedback::save_tool_definition());
        }
        if self.mcp.has_references() {
            tools.push(use_connected_tool_definition());
            tools.push(taste_analysis::save_tool_definition());
        }
        tools
    }

    /// The project, its files, Rena's plan and the stack's guides, so a build starts from them
    /// (see `brief`).
    async fn domain_context(
        &self,
        conn: &mut PoolConnection<Postgres>,
        s3: Option<&nomi_storage::S3Config>,
        session_id: Uuid,
        user_id: Uuid,
        messages: &[nomi_llm::LlmMessage],
    ) -> Option<String> {
        let project = brief::project_for(conn, session_id, user_id, messages).await;
        if let Some(project_id) = project {
            let packages = self.relay_ops.packages().await;
            let relay_sdk = Some((packages.sdk.as_str(), packages.sdk_version.as_str()));
            if let Err(e) = scaffolds::ensure_seeded_with_relay(&mut **conn, &self.storage, project_id, relay_sdk).await {
                tracing::warn!(error = %e, %project_id, "failed to give a project its starter files");
            }
            if let Err(e) = scaffolds::reseed_if_stack_changed_with_relay(&mut **conn, &self.storage, project_id, relay_sdk).await {
                tracing::warn!(error = %e, %project_id, "failed to reseed scaffold after stack or backend change");
            }
        }
        let brief = brief::task_brief_with_interactor(
            conn,
            s3,
            session_id,
            user_id,
            messages,
            self.relay_ops.as_ref(),
            self.sandbox_ops.as_ref(),
            self.code_interactor.as_deref(),
        )
        .await?;
        let brief = match project {
            Some(project_id) => pictures::bring_from_design(conn, &self.storage, session_id, user_id, project_id, brief.clone()).await.unwrap_or_else(|e| {
                tracing::warn!(error = %e, %project_id, "failed to copy the design's pictures into the app");
                brief
            }),
            None => brief,
        };
        // Where the build stands, so he knows what he was handed and when he is done.
        let flow = if let Some(first) = nomi_agent_core::build_flow::build_first_context(&mut **conn, session_id).await {
            Some(first)
        } else if brief::asked_by_name(messages, &self.display_name()) {
            nomi_agent_core::build_flow::context_when_koda_is_asked(&mut **conn, session_id).await
        } else {
            nomi_agent_core::build_flow::context_for(&mut **conn, session_id).await
        };
        let reference_rules = self
            .mcp
            .has_references()
            .then(|| nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::DESIGN_REFERENCES_RULES));
        let look = designs::kept(conn, session_id).await.unwrap_or_else(|e| {
            tracing::warn!(error = %e, %session_id, "failed to read the designs an app was built from");
            None
        });
        Some([Some(brief), reference_rules, flow, look].into_iter().flatten().collect::<Vec<_>>().join("\n\n"))
    }

    fn intent_label(&self) -> Cow<'static, str> {
        Cow::Borrowed(CODING_AGENT_TYPE)
    }

    fn intent_description(&self) -> Cow<'static, str> {
        Cow::Borrowed("writing or editing code for a project — not reachable directly, only via delegation from planning")
    }

    /// Koda's tool results (command output, file listings, guides) aren't posted as messages:
    /// they're steps in his reply's activity, with command output there to expand. File changes
    /// still show as their own cards (rich blocks always post).
    fn surfaces_activity(&self) -> bool {
        false
    }

    fn reads_plans(&self) -> bool {
        true
    }

    fn supports_todos(&self) -> bool {
        true
    }

    /// Koda's tools only touch the project's own files, its own dev backend on Relay, and run
    /// commands in the person's own browser preview: building shouldn't stop for an approval at
    /// every file.
    fn tool_needs_approval(&self, tool_name: &str) -> bool {
        if tool_name == USE_CONNECTED_TOOL_NAME {
            return true;
        }
        !TOOL_NAMES.contains(&tool_name) && !RELAY_TOOL_NAMES.contains(&tool_name) && !OWN_PROJECT_TOOL_NAMES.contains(&tool_name)
    }

    fn tool_call_needs_approval(&self, tool_name: &str, input: &Value) -> bool {
        if tool_name == USE_CONNECTED_TOOL_NAME {
            let server = input.get("server").and_then(Value::as_str).unwrap_or_default();
            let tool = input.get("tool").and_then(Value::as_str).unwrap_or_default();
            if nomi_agent_core::mcp_ops::runs_without_approval(server, tool) {
                return false;
            }
        }
        self.tool_needs_approval(tool_name)
    }

    fn supports_plans(&self) -> bool {
        true
    }

    /// Building a project takes a while: it runs in the background and reports back.
    fn works_in_background(&self) -> bool {
        true
    }

    /// Setting up, installing, checking and fixing a project takes many rounds of tools.
    fn max_tool_turns(&self) -> u32 {
        60
    }

    /// Give Koda 16k output tokens per turn so multi-file `write_files` batches don't truncate and retry.
    fn max_output_tokens(&self) -> Option<u32> {
        Some(16_384)
    }

    /// The same failing command (or tool error) three times means the fixes aren't working:
    /// stop and say so, rather than spend the rest of the 60 rounds on it.
    fn repeated_failure_limit(&self) -> Option<u32> {
        Some(3)
    }

    fn working_room_chars(&self) -> usize {
        ROOM_FOR_AN_APP_CHARS
    }

    fn when_only_looking(&self) -> Option<OnlyLooking> {
        Some(ONLY_LOOKING)
    }

    fn thinks_on_every_step(&self) -> bool {
        false
    }

    /// The scaffolds, guides and backend are already built in, so an edit needs a short think,
    /// not a long one: a chat on the standard level builds at low. High or max still apply.
    fn default_reasoning_effort(&self) -> Option<nomi_llm::ReasoningEffort> {
        Some(nomi_llm::ReasoningEffort::Low)
    }

    fn tool_output_is_failure(&self, tool_name: &str, output: &str) -> bool {
        let command_failed = || {
            let line = output.lines().nth(1).unwrap_or_default();
            line.strip_prefix("exit code ").is_some_and(|code| code.trim() != "0") || line.starts_with("stopped waiting after")
        };
        first_look::found_something_wrong(tool_name, output) || tool_name == "run_command" && command_failed()
    }

    fn validate_delegation_task(&self, task: &str) -> Result<(), String> {
        if has_project_prefix(task) {
            Ok(())
        } else {
            Err(
                "This task has no 'Project <uuid>: ...' prefix, so there's no project to write \
                 files into. Call create_project (and write_plan) first, then delegate again \
                 with a task formatted exactly as 'Project <the real project id>: <summary>'."
                    .to_string(),
            )
        }
    }
}

fn use_connected_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: USE_CONNECTED_TOOL_NAME.to_string(),
        description: format!(
            "Call one tool on the connected reference library server \"{SORA_REFS}\" (list_categories, search_refs, open_ref, make_moodboard, change_moodboard, open_moodboard). \
             Looking through {SORA_REFS} needs no approval. If it fails, carry on without it."
        ),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "The server name, e.g. sora-refs"},
                "tool": {"type": "string", "description": "The tool name, e.g. search_refs"},
                "arguments": {"type": "object", "description": "The tool's inputs"}
            },
            "required": ["server", "tool"]
        }),
    }
}

async fn call_connected_tool(mcp: &dyn nomi_agent_core::mcp_ops::McpOps, user_id: Uuid, input: &Value) -> Result<ToolOutcome, String> {
    let text = |field: &str| input.get(field).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
    let server = text("server").ok_or("server is required")?;
    let tool = text("tool").ok_or("tool is required")?;
    let arguments = match input.get("arguments") {
        None | Some(Value::Null) => serde_json::json!({}),
        Some(arguments) if arguments.is_object() => arguments.clone(),
        Some(_) => return Err("arguments must be an object".to_string()),
    };
    let out = mcp
        .call_with_media(user_id, server, tool, arguments)
        .await
        .map_err(|why| format!("{tool} on {server} didn't work: {why}. {CARRY_ON}"))?;
    let media: Vec<ToolMedia> = out
        .images
        .into_iter()
        .enumerate()
        .map(|(i, img)| {
            let ext = img.media_type.rsplit('/').next().unwrap_or("png").to_string();
            ToolMedia {
                media_type: img.media_type,
                data: img.data,
                name: format!("mcp-{server}-{tool}-{}.{ext}", i + 1),
            }
        })
        .collect();
    let outcome = ToolOutcome::text(out.text);
    Ok(if media.is_empty() { outcome } else { outcome.with_media(media) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koda_builds_an_approved_design_and_brings_no_design_rules_of_his_own() {
        for prompt in [CODING_SYSTEM_PROMPT.to_string(), nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::CODING), nomi_agent_core::nomi_soul::body(nomi_agent_core::nomi_soul::ids::BUILD_FIRST)] {
            for rule in ["design guide", "refuse list", "generic AI look", "purple", "look better", "lifts the look"] {
                assert!(!prompt.contains(rule), "{rule}: {prompt}");
            }
        }
        let step = CODING_SYSTEM_PROMPT.split("\n5. ").nth(1).or_else(|| CODING_SYSTEM_PROMPT.split("\n     5. ").nth(1)).and_then(|rest| rest.split('\n').next()).unwrap();
        assert!(step.contains("approved design from Sora, build that design") && step.contains("work on a phone"), "{step}");
    }

    #[test]
    fn koda_is_reminded_of_the_final_check_by_tools_he_really_has() {
        let koda = CodingAgent::new(ProjectStore::at(std::env::temp_dir()));
        let looking = koda.when_only_looking().unwrap();
        assert!(looking.big_moves.iter().all(|tool| looking.moves.contains(tool)) && !looking.big_moves.contains(&"edit_file"));
        assert!(looking.small_reminder.contains(BUILD_READY_TOOL_NAME));
        for tool in looking.moves {
            assert!(TOOL_NAMES.contains(tool) || RELAY_TOOL_NAMES.contains(tool) || OWN_PROJECT_TOOL_NAMES.contains(tool), "{tool}");
        }
        for looks in ["read_file", "search_files", "list_files", "run_command"] {
            assert!(!looking.moves.contains(&looks), "{looks} changes nothing");
        }
        assert!(looking.reminder.contains(BUILD_READY_TOOL_NAME), "{}", looking.reminder);
    }

    #[test]
    fn koda_does_not_think_on_every_small_step() {
        assert!(!CodingAgent::new(ProjectStore::at(std::env::temp_dir())).thinks_on_every_step());
    }

    #[test]
    fn koda_builds_at_low_unless_the_chat_asks_for_more() {
        assert_eq!(CodingAgent::new(ProjectStore::at(std::env::temp_dir())).default_reasoning_effort(), Some(nomi_llm::ReasoningEffort::Low));
    }

    #[test]
    fn a_whole_app_fits_in_what_koda_keeps_in_sight() {
        let koda = CodingAgent::new(ProjectStore::at(std::env::temp_dir()));
        assert!(koda.working_room_chars() >= 300_000, "the recorded kasir builds needed 210,000 to 310,000");
    }

    #[test]
    fn koda_uses_the_starters_components_and_writes_others_himself() {
        assert!(!CODING_SYSTEM_PROMPT.contains("components guide"));
        assert!(CODING_SYSTEM_PROMPT.contains("The UI components your brief lists") && CODING_SYSTEM_PROMPT.contains("don't come back into the project"));
    }

    #[test]
    fn the_preview_step_names_both_places_a_project_runs() {
        let step = CODING_SYSTEM_PROMPT.split("\n     4. ").nth(1).or_else(|| CODING_SYSTEM_PROMPT.split("\n4. ").nth(1)).and_then(|rest| rest.split("\n").next()).unwrap();
        assert!(step.contains("sandbox"), "{step}");
    }

    #[test]
    fn a_command_that_exits_non_zero_or_never_finishes_is_a_failure() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        assert_eq!(agent.repeated_failure_limit(), Some(3));
        assert!(agent.tool_output_is_failure("run_command", "$ npm run check\nexit code 1\nType error"));
        assert!(agent.tool_output_is_failure("run_command", "$ npm run build\nexit code ?\n"));
        assert!(agent.tool_output_is_failure("run_command", "$ npm run build\nstopped waiting after 180s with no result."));
        assert!(!agent.tool_output_is_failure("run_command", "$ npm run check\nexit code 0\n0 errors"));
        assert!(!agent.tool_output_is_failure("run_command", runtime::NOT_OPEN));
        assert!(!agent.tool_output_is_failure("read_file", "exit code 1"));
    }

    #[test]
    fn every_tool_koda_has_is_named_and_defined() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        let names: Vec<String> = agent.tools().into_iter().map(|t| t.name).collect();
        // Publishing is his too, but stays out of TOOL_NAMES: it asks first, and isn't a tool
        // custom agents can be given.
        let mut expected: Vec<&str> = TOOL_NAMES.to_vec();
        expected.push(PUBLISH_TOOL_NAME);
        assert_eq!(names, expected);
        assert!(TOOL_NAMES.iter().all(|n| tool_definition(n).is_some()));
        assert!(TOOL_NAMES.contains(&CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME));
        assert!(TOOL_NAMES.contains(&RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME));
        assert!(TOOL_NAMES.contains(&"list_project_media"));
        assert!(tool_definition("list_project_media").is_some());
        assert!(!agent.tool_needs_approval("list_project_media"));
        assert_eq!(
            tool_definition(CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME).unwrap().input_schema["required"],
            serde_json::json!(["project_id", "checkpoint_id"])
        );
        assert!(agent.tool_needs_approval(PUBLISH_TOOL_NAME));
    }

    #[test]
    fn rejects_a_delegation_task_with_no_project_prefix() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        let result = agent.validate_delegation_task("Build an advanced calculator app with trig functions.");
        assert!(result.is_err());
    }

    #[test]
    fn rejects_a_delegation_task_with_a_malformed_project_id() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        assert!(agent.validate_delegation_task("Project not-a-real-uuid: build it").is_err());
    }

    #[test]
    fn accepts_a_delegation_task_with_a_real_project_prefix() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        let task = format!("Project {}: build a calculator", Uuid::new_v4());
        assert!(agent.validate_delegation_task(&task).is_ok());
    }

    #[test]
    fn koda_sets_expanded_max_output_tokens() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        assert_eq!(agent.max_output_tokens(), Some(16_384));
    }

    #[test]
    fn koda_auto_approves_sora_refs_and_save_taste_analysis_only() {
        let agent = CodingAgent::new(nomi_storage::ProjectStore::at(std::env::temp_dir()));
        assert!(!agent.tool_call_needs_approval(SAVE_TASTE_ANALYSIS_TOOL_NAME, &serde_json::json!({"content": "notes"})));
        assert!(!agent.tool_call_needs_approval(SAVE_DESIGN_SYSTEM_TOOL_NAME, &serde_json::json!({"content": "tokens"})));
        assert!(!agent.tool_call_needs_approval(SAVE_DESIGN_FEEDBACK_TOOL_NAME, &serde_json::json!({"entries": []})));
        assert!(!agent.tool_call_needs_approval(
            USE_CONNECTED_TOOL_NAME,
            &serde_json::json!({"server": SORA_REFS, "tool": "search_refs"})
        ));
        assert!(!agent.tool_call_needs_approval(
            USE_CONNECTED_TOOL_NAME,
            &serde_json::json!({"server": SORA_REFS, "tool": "make_moodboard"})
        ));
        assert!(agent.tool_call_needs_approval(
            USE_CONNECTED_TOOL_NAME,
            &serde_json::json!({"server": SORA_REFS, "tool": "save_ref"})
        ));
        assert!(agent.tool_call_needs_approval(
            USE_CONNECTED_TOOL_NAME,
            &serde_json::json!({"server": "other", "tool": "search_refs"})
        ));
    }
}
