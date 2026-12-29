//! Concrete `WebContainerInteractor`, reusable canonical project workspace storage, and
//! uniform tool dispatch translating Koda's coding tools onto `AgentCodeInteractor`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use nomi_agent_core::code_interactor::{
    AgentCodeInteractor, AttachmentAddRequest, AttachmentAddResult, CodeCapabilities, CodeContext,
    CodeEnvironmentKind, CommandRequest, CommandStatus, DevModeState, DevModeStatus,
    FileChange, FileDeleteResult, FileEditRequest, FileListing, FileWriteResult, FileWriteSpec, PreviewInfo,
    ReadFileResult, SearchFilesRequest, SearchFilesResult, SharedCodeInteractor,
};
use nomi_agent_core::prompts::{
    ENSURE_DEV_MODE_DESCRIPTION, GET_PREVIEW_URL_DESCRIPTION, KODA_NOT_OPEN,
};
use nomi_agent_core::sandbox_ops::{SandboxOps, WakeOutcome};
use nomi_agent_core::{ContentBlock, FileWriteEntry, ToolOutcome};
use nomi_llm::ToolDefinition;
use nomi_storage::ProjectStore;

use crate::files::{
    self, add_attachment_typed, delete_file_typed, edit_file_typed, list_files_typed,
    parse_project_id, read_file_typed, search_files_typed, str_field, verify_project_access,
    write_file_typed, write_files_typed,
};
use crate::saves::change_files_typed;
use crate::runtime::{
    self, parse_command, queue_and_wait_run, runner_online, DEFAULT_TIMEOUT_SECS,
    SANDBOX_START_WAIT,
};

pub const ENSURE_DEV_MODE_TOOL_NAME: &str = "ensure_dev_mode";
pub const GET_PREVIEW_URL_TOOL_NAME: &str = "get_preview_url";
pub const CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME: &str = "create_workspace_checkpoint";
pub const RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME: &str = "restore_workspace_checkpoint";
const MAX_DEV_MODE_WAIT_SECS: u64 = 120;

pub fn create_workspace_checkpoint_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME.to_string(),
        description: "Create a durable Fly Sprites workspace checkpoint. Supply a stable checkpoint_id; retrying with the same ID is safe. The optional comment is for operators.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "checkpoint_id": {"type": "string", "description": "Stable provider checkpoint ID; reuse it when retrying this operation"},
                "comment": {"type": "string", "description": "Optional short note for the checkpoint"}
            },
            "required": ["project_id", "checkpoint_id"]
        }),
    }
}

pub fn restore_workspace_checkpoint_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME.to_string(),
        description: "Restore a durable Fly Sprites workspace checkpoint by its stable checkpoint_id. Canonical project files are synchronized again before the next command.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "checkpoint_id": {"type": "string", "description": "The ID returned by create_workspace_checkpoint"}
            },
            "required": ["project_id", "checkpoint_id"]
        }),
    }
}

pub fn ensure_dev_mode_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: ENSURE_DEV_MODE_TOOL_NAME.to_string(),
        description: ENSURE_DEV_MODE_DESCRIPTION.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"},
                "timeout_seconds": {"type": "integer", "description": "Optional wait limit in seconds (default 90, at most 120)"}
            },
            "required": ["project_id"]
        }),
    }
}

pub fn get_preview_url_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: GET_PREVIEW_URL_TOOL_NAME.to_string(),
        description: GET_PREVIEW_URL_DESCRIPTION.to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": {"type": "string"}
            },
            "required": ["project_id"]
        }),
    }
}

/// Canonical project file persistence shared across all runtime interactors (WebContainer,
/// Boat, Nirvana, and future backends). Writing through this store updates `ProjectStore`,
/// `project_files`, `project_versions`, bumps `projects.files_version`, and fires
/// `sandbox_events_channel` so whichever runtime is active mirrors the change automatically.
#[derive(Clone)]
pub struct ProjectWorkspaceStore {
    pool: PgPool,
    storage: ProjectStore,
}

impl ProjectWorkspaceStore {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        Self { pool, storage }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        list_files_typed(&mut conn, ctx).await
    }

    pub async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        read_file_typed(&mut conn, &self.storage, ctx, path).await
    }

    pub async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        search_files_typed(&mut conn, &self.storage, ctx, req).await
    }

    pub async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        write_file_typed(&mut conn, &self.storage, ctx, path, content).await
    }

    pub async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        write_files_typed(&mut conn, &self.storage, ctx, files).await
    }

    pub async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        edit_file_typed(&mut conn, &self.storage, ctx, req).await
    }

    pub async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        match self.pool.acquire().await {
            Ok(mut conn) => change_files_typed(&mut conn, &self.storage, ctx, changes).await,
            Err(e) => changes.iter().map(|_| Err(e.to_string())).collect(),
        }
    }

    pub async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        delete_file_typed(&mut conn, &self.storage, ctx, path).await
    }

    pub async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        add_attachment_typed(&mut conn, &self.storage, ctx, req).await
    }
}

/// `AgentCodeInteractor` wrapping Nomi's browser-hosted WebContainer runtime.
///
/// File changes persist to canonical project storage and bump `files_version`, which the open
/// browser tab watches to mirror into WebContainer with instant Vite HMR. Commands queue into
/// `project_runs` and execute while the user's project page checks in online.
#[derive(Clone)]
pub struct WebContainerInteractor {
    workspace: ProjectWorkspaceStore,
}

impl WebContainerInteractor {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        Self { workspace: ProjectWorkspaceStore::new(pool, storage) }
    }

    pub fn from_workspace(workspace: ProjectWorkspaceStore) -> Self {
        Self { workspace }
    }

    pub fn shared(pool: PgPool, storage: ProjectStore) -> SharedCodeInteractor {
        Arc::new(Self::new(pool, storage))
    }
}

#[async_trait]
impl AgentCodeInteractor for WebContainerInteractor {
    async fn environment_kind(&self, _project_id: Uuid) -> CodeEnvironmentKind {
        CodeEnvironmentKind::WebContainer
    }

    async fn capabilities(&self, _project_id: Uuid) -> CodeCapabilities {
        CodeCapabilities::webcontainer()
    }

    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        self.workspace.list_files(ctx).await
    }

    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        self.workspace.read_file(ctx, path).await
    }

    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        self.workspace.search_files(ctx, req).await
    }

    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        self.workspace.write_file(ctx, path, content).await
    }

    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        self.workspace.write_files(ctx, files).await
    }

    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        self.workspace.edit_file(ctx, req).await
    }

    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        self.workspace.change_files(ctx, changes).await
    }

    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        self.workspace.delete_file(ctx, path).await
    }

    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        self.workspace.add_attachment(ctx, req).await
    }

    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        let mut conn = self.workspace.pool().acquire().await.map_err(|e| e.to_string())?;
        verify_project_access(&mut conn, ctx).await?;
        let words = parse_command(&req.command)?;
        if !runner_online(&mut conn, ctx.project_id).await.map_err(|e| e.to_string())? {
            return Ok(CommandStatus::NotOpen);
        }
        drop(conn);
        queue_and_wait_run(self.workspace.pool(), ctx.project_id, &words, req.timeout, false).await
    }

    async fn ensure_dev_mode(&self, ctx: CodeContext, _timeout: Duration) -> Result<DevModeStatus, String> {
        let mut conn = self.workspace.pool().acquire().await.map_err(|e| e.to_string())?;
        verify_project_access(&mut conn, ctx).await?;
        let online = runner_online(&mut conn, ctx.project_id).await.map_err(|e| e.to_string())?;
        Ok(webcontainer_dev_mode_status(online))
    }

    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        let mut conn = self.workspace.pool().acquire().await.map_err(|e| e.to_string())?;
        verify_project_access(&mut conn, ctx).await?;
        let online = runner_online(&mut conn, ctx.project_id).await.map_err(|e| e.to_string())?;
        Ok(webcontainer_preview_info(online))
    }
}

pub fn webcontainer_dev_mode_status(online: bool) -> DevModeStatus {
    if online {
        DevModeStatus {
            kind: CodeEnvironmentKind::WebContainer,
            state: DevModeState::Running,
            phase: "running".to_string(),
            preview_url: None,
            message: Some("Browser workspace is open and managing the live dev server with HMR.".to_string()),
        }
    } else {
        DevModeStatus {
            kind: CodeEnvironmentKind::WebContainer,
            state: DevModeState::NotOpen,
            phase: "not_open".to_string(),
            preview_url: None,
            message: Some(KODA_NOT_OPEN.to_string()),
        }
    }
}

pub fn webcontainer_preview_info(online: bool) -> PreviewInfo {
    PreviewInfo {
        kind: CodeEnvironmentKind::WebContainer,
        ready: online,
        url: None,
        hosted_in_browser: true,
        phase: if online { "running".to_string() } else { "not_open".to_string() },
        status_note: if online {
            "The live dev preview is running inside the user's open browser tab.".to_string()
        } else {
            "The preview starts automatically in the browser as soon as the user opens the project.".to_string()
        },
    }
}

fn sandbox_dev_mode_from_wake(outcome: WakeOutcome) -> DevModeStatus {
    match outcome {
        WakeOutcome::Running => DevModeStatus {
            kind: CodeEnvironmentKind::Custom("sandbox"),
            state: DevModeState::Running,
            phase: "running".to_string(),
            preview_url: None,
            message: Some("Sandbox dev mode is running.".to_string()),
        },
        WakeOutcome::Starting => DevModeStatus {
            kind: CodeEnvironmentKind::Custom("sandbox"),
            state: DevModeState::Starting,
            phase: "waking".to_string(),
            preview_url: None,
            message: Some(nomi_agent_core::prompts::SANDBOX_STARTING.to_string()),
        },
        WakeOutcome::Failed(reason) => DevModeStatus {
            kind: CodeEnvironmentKind::Custom("sandbox"),
            state: DevModeState::Failed,
            phase: "error".to_string(),
            preview_url: None,
            message: Some(reason),
        },
    }
}

fn sandbox_preview_info_from_row(row: Option<(String, String, Option<String>, Option<String>)>) -> PreviewInfo {
    match row {
        Some((provider, state, preview_url, last_error)) => {
            let kind = match provider.as_str() {
                "boat" => CodeEnvironmentKind::BoatSandbox,
                "nirvana" => CodeEnvironmentKind::NirvanaSandbox,
                "fly" => CodeEnvironmentKind::FlySandbox,
                _ => CodeEnvironmentKind::Custom("sandbox"),
            };
            let running = state == "running";
            let url = if running { preview_url } else { None };
            let ready = running && url.is_some();
            let status_note = if ready {
                "The remote sandbox dev server is live.".to_string()
            } else if let Some(err) = last_error {
                err
            } else {
                "The sandbox preview is not ready yet; call ensure_dev_mode to wake it.".to_string()
            };
            PreviewInfo { kind, ready, url, hosted_in_browser: false, phase: state, status_note }
        }
        None => PreviewInfo {
            kind: CodeEnvironmentKind::Custom("sandbox"),
            ready: false,
            url: None,
            hosted_in_browser: false,
            phase: "idle".to_string(),
            status_note: "No sandbox has been started yet; call ensure_dev_mode to wake it.".to_string(),
        },
    }
}

/// Fallback implementation of `ensure_dev_mode` when a caller only holds a `PgConnection`
/// and `SandboxOps` (for standalone tests or tool catalog calls without a `PgPool`).
pub async fn ensure_dev_mode_with_conn(
    conn: &mut PgConnection,
    sandbox: &dyn SandboxOps,
    user_id: Uuid,
    input: Value,
) -> Result<String, String> {
    let project_id = parse_project_id(&input)?;
    verify_project_access(conn, CodeContext::new(project_id, user_id)).await?;
    let timeout_secs = input
        .get("timeout_seconds")
        .and_then(|v| v.as_u64())
        .unwrap_or(SANDBOX_START_WAIT.as_secs())
        .clamp(5, MAX_DEV_MODE_WAIT_SECS);
    if sandbox.uses_sandbox(project_id).await {
        let outcome = sandbox.wake_and_wait(project_id, Duration::from_secs(timeout_secs)).await;
        return Ok(sandbox_dev_mode_from_wake(outcome).format_for_agent());
    }
    let online = runner_online(conn, project_id).await.map_err(|e| e.to_string())?;
    Ok(webcontainer_dev_mode_status(online).format_for_agent())
}

/// Fallback implementation of `get_preview_url` when a caller only holds a `PgConnection`.
pub async fn get_preview_url_with_conn(
    conn: &mut PgConnection,
    sandbox: &dyn SandboxOps,
    user_id: Uuid,
    input: Value,
) -> Result<String, String> {
    let project_id = parse_project_id(&input)?;
    verify_project_access(conn, CodeContext::new(project_id, user_id)).await?;
    if sandbox.uses_sandbox(project_id).await {
        let row: Option<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT provider, state, preview_url, last_error FROM project_sandboxes WHERE project_id = $1",
        )
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
        return Ok(sandbox_preview_info_from_row(row).format_for_agent());
    }
    let online = runner_online(conn, project_id).await.map_err(|e| e.to_string())?;
    Ok(webcontainer_preview_info(online).format_for_agent())
}

fn write_spec(input: &Value) -> Result<FileWriteSpec, String> {
    Ok(FileWriteSpec { path: str_field(input, "path")?.to_string(), content: str_field(input, "content")?.to_string() })
}

fn edit_request(input: &Value) -> Result<FileEditRequest, String> {
    Ok(FileEditRequest {
        path: str_field(input, "path")?.to_string(),
        old_string: str_field(input, "old_string")?.to_string(),
        new_string: str_field(input, "new_string")?.to_string(),
        replace_all: input.get("replace_all").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn wrote(project_id: Uuid, file: FileWriteResult) -> ToolOutcome {
    file_card(project_id, format!("📝 Wrote `{}`", file.path), file)
}

fn edited(project_id: Uuid, file: FileWriteResult) -> ToolOutcome {
    file_card(project_id, format!("✏️ Edited `{}`", file.path), file)
}

fn file_card(project_id: Uuid, display_text: String, file: FileWriteResult) -> ToolOutcome {
    ToolOutcome {
        display_text,
        block: Some(ContentBlock::FileWrite { project_id, path: file.path, content: file.content, previous_content: file.previous_content }),
        media: Vec::new(),
    }
}

/// Whether a call changes one file and nothing else, so it can be saved with others.
pub(crate) fn changes_one_file(name: &str) -> bool {
    matches!(name, "write_file" | "edit_file")
}

/// Several `write_file` and `edit_file` calls on one project, saved together. One outcome for
/// each, in order; `None` when they aren't all for the same project.
pub(crate) async fn change_files(interactor: &dyn AgentCodeInteractor, user_id: Uuid, calls: &[(&str, &Value)]) -> Option<Vec<Result<ToolOutcome, String>>> {
    let project_id = parse_project_id(calls.first()?.1).ok()?;
    if !calls.iter().all(|(name, input)| changes_one_file(name) && parse_project_id(input) == Ok(project_id)) {
        return None;
    }
    let asked: Vec<Result<FileChange, String>> = calls
        .iter()
        .map(|(name, input)| if *name == "edit_file" { edit_request(input).map(FileChange::Edit) } else { write_spec(input).map(FileChange::Write) })
        .collect();
    let mut saved = interactor.change_files(CodeContext::new(project_id, user_id), asked.iter().flatten().cloned().collect()).await.into_iter();
    let outcomes = asked.into_iter().map(|change| {
        let change = change?;
        let file = saved.next().unwrap_or_else(|| Err("the change wasn't saved".to_string()))?;
        Ok(match change {
            FileChange::Write(_) => wrote(project_id, file),
            FileChange::Edit(_) => edited(project_id, file),
        })
    });
    Some(outcomes.collect())
}

/// Dispatches any Koda workspace/runtime tool call through `AgentCodeInteractor`.
pub async fn execute_tool(
    interactor: &dyn AgentCodeInteractor,
    user_id: Uuid,
    name: &str,
    input: Value,
) -> Result<ToolOutcome, String> {
    let project_id = parse_project_id(&input)?;
    let ctx = CodeContext::new(project_id, user_id);
    match name {
        "list_files" => {
            let listing = interactor.list_files(ctx).await?;
            Ok(ToolOutcome::text(listing.format_for_agent()))
        }
        "read_file" => {
            let path = str_field(&input, "path")?;
            let res = interactor.read_file(ctx, path).await?;
            Ok(ToolOutcome::text(res.format_for_agent(path)))
        }
        "search_files" => {
            let query = str_field(&input, "query")?.to_string();
            let path_prefix = input.get("path_prefix").and_then(|v| v.as_str()).map(str::to_string);
            let res = interactor.search_files(ctx, SearchFilesRequest { query, path_prefix }).await?;
            Ok(ToolOutcome::text(res.format_for_agent()))
        }
        "write_file" => {
            let FileWriteSpec { path, content } = write_spec(&input)?;
            files::validate_path(&path)?;
            Ok(wrote(project_id, interactor.write_file(ctx, &path, &content).await?))
        }
        "write_files" => {
            let files = input.get("files").and_then(|v| v.as_array()).ok_or("files is required")?;
            let mut specs = Vec::with_capacity(files.len());
            for file in files {
                let path = str_field(file, "path")?.to_string();
                let content = str_field(file, "content")?.to_string();
                files::validate_path(&path).map_err(|e| format!("{path}: {e}"))?;
                specs.push(FileWriteSpec { path, content });
            }
            let written = interactor.write_files(ctx, specs).await?;
            let list = written.iter().map(|f| format!("`{}`", f.path)).collect::<Vec<_>>().join(", ");
            let entries: Vec<FileWriteEntry> = written
                .into_iter()
                .map(|f| FileWriteEntry { path: f.path, content: f.content, previous_content: f.previous_content })
                .collect();
            Ok(ToolOutcome {
                display_text: format!("📝 Wrote {} files: {list}", entries.len()),
                block: Some(ContentBlock::FileWrites { project_id, files: entries }),
                media: Vec::new(),
            })
        }
        "edit_file" => {
            let req = edit_request(&input)?;
            files::validate_path(&req.path)?;
            Ok(edited(project_id, interactor.edit_file(ctx, req).await?))
        }
        "delete_file" => {
            let path = str_field(&input, "path")?;
            files::validate_path(path)?;
            let deleted = interactor.delete_file(ctx, path).await?;
            Ok(ToolOutcome {
                display_text: format!("🗑️ Deleted `{}`", deleted.path),
                block: Some(ContentBlock::FileDelete {
                    project_id,
                    path: deleted.path,
                    previous_content: deleted.previous_content,
                }),
                media: Vec::new(),
            })
        }
        "add_attachment" => {
            let path = str_field(&input, "path")?.to_string();
            files::validate_path(&path)?;
            let attachment_id: Uuid = str_field(&input, "attachment_id")?
                .trim()
                .parse()
                .map_err(|_| "attachment_id is not an attachment id".to_string())?;
            let added = interactor
                .add_attachment(ctx, AttachmentAddRequest { attachment_id, path })
                .await?;
            let block = added.text_content.map(|content| ContentBlock::FileWrite {
                project_id,
                path: added.path.clone(),
                content,
                previous_content: added.previous_content,
            });
            Ok(ToolOutcome {
                display_text: format!("📎 Added {} as `{}`", added.name, added.path),
                block,
                media: Vec::new(),
            })
        }
        "run_command" => {
            let line = str_field(&input, "command")?;
            let _ = runtime::parse_command(line)?;
            let timeout_secs = input
                .get("timeout_seconds")
                .and_then(|v| v.as_u64())
                .unwrap_or(DEFAULT_TIMEOUT_SECS)
                .clamp(10, 600);
            let status = interactor
                .run_command(ctx, CommandRequest { command: line.to_string(), timeout: Duration::from_secs(timeout_secs) })
                .await?;
            Ok(ToolOutcome::text(status.format_for_agent(line)))
        }
        ENSURE_DEV_MODE_TOOL_NAME => {
            let timeout_secs = input
                .get("timeout_seconds")
                .and_then(|v| v.as_u64())
                .unwrap_or(SANDBOX_START_WAIT.as_secs())
                .clamp(5, MAX_DEV_MODE_WAIT_SECS);
            let status = interactor.ensure_dev_mode(ctx, Duration::from_secs(timeout_secs)).await?;
            Ok(ToolOutcome::text(status.format_for_agent()))
        }
        CREATE_WORKSPACE_CHECKPOINT_TOOL_NAME => {
            let checkpoint_id = str_field(&input, "checkpoint_id")?;
            let comment = input.get("comment").and_then(Value::as_str);
            let id = interactor.create_checkpoint(ctx, checkpoint_id, comment).await?;
            Ok(ToolOutcome::text(format!("Created workspace checkpoint `{id}`")))
        }
        RESTORE_WORKSPACE_CHECKPOINT_TOOL_NAME => {
            let checkpoint_id = str_field(&input, "checkpoint_id")?;
            interactor.restore_checkpoint(ctx, checkpoint_id).await?;
            Ok(ToolOutcome::text(format!("Restored workspace checkpoint `{checkpoint_id}`; canonical project files will be synchronized before the next command.")))
        }
        GET_PREVIEW_URL_TOOL_NAME => {
            let info = interactor.get_preview_url(ctx).await?;
            Ok(ToolOutcome::text(info.format_for_agent()))
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::code_interactor::InMemoryCodeInteractor;

    #[tokio::test]
    async fn koda_tools_run_identically_across_webcontainer_boat_and_nirvana() {
        let interactor = InMemoryCodeInteractor::new(CodeEnvironmentKind::WebContainer);
        let project_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let wrote = execute_tool(
            &interactor,
            user_id,
            "write_file",
            json!({ "project_id": project_id.to_string(), "path": "src/routes/+page.svelte", "content": "<h1>Hello</h1>" }),
        )
        .await
        .unwrap();
        assert_eq!(wrote.display_text, "📝 Wrote `src/routes/+page.svelte`");
        assert!(matches!(wrote.block, Some(ContentBlock::FileWrite { .. })));

        // Preview in WebContainer is hosted in-browser.
        let wc_preview = execute_tool(
            &interactor,
            user_id,
            GET_PREVIEW_URL_TOOL_NAME,
            json!({ "project_id": project_id.to_string() }),
        )
        .await
        .unwrap();
        assert!(wc_preview.display_text.contains("webcontainer"));
        assert!(wc_preview.display_text.contains("browser workspace"));

        // Admin switches to Boat sandbox mid-session; Koda uses the exact same tools and keeps files.
        interactor.switch_environment(CodeEnvironmentKind::BoatSandbox, Some("https://boat-app.preview.test".into()));
        let edited = execute_tool(
            &interactor,
            user_id,
            "edit_file",
            json!({
                "project_id": project_id.to_string(),
                "path": "src/routes/+page.svelte",
                "old_string": "Hello",
                "new_string": "Hello Boat"
            }),
        )
        .await
        .unwrap();
        assert_eq!(edited.display_text, "✏️ Edited `src/routes/+page.svelte`");

        let boat_preview = execute_tool(
            &interactor,
            user_id,
            GET_PREVIEW_URL_TOOL_NAME,
            json!({ "project_id": project_id.to_string() }),
        )
        .await
        .unwrap();
        assert!(boat_preview.display_text.contains("https://boat-app.preview.test"));

        // Admin switches to Nirvana sandbox mid-session; Koda continues seamlessly.
        interactor.switch_environment(CodeEnvironmentKind::NirvanaSandbox, Some("https://nirvana-app.preview.test".into()));
        let dev = execute_tool(
            &interactor,
            user_id,
            ENSURE_DEV_MODE_TOOL_NAME,
            json!({ "project_id": project_id.to_string() }),
        )
        .await
        .unwrap();
        assert!(dev.display_text.contains("Environment: nirvana"));
        assert!(dev.display_text.contains("https://nirvana-app.preview.test"));

        let read = execute_tool(
            &interactor,
            user_id,
            "read_file",
            json!({ "project_id": project_id.to_string(), "path": "src/routes/+page.svelte" }),
        )
        .await
        .unwrap();
        assert_eq!(read.display_text, "<h1>Hello Boat</h1>");

        let cmd = execute_tool(
            &interactor,
            user_id,
            "run_command",
            json!({ "project_id": project_id.to_string(), "command": "npm run check" }),
        )
        .await
        .unwrap();
        assert_eq!(cmd.display_text, "$ npm run check\nexit code 0\nok");

        // Disallowed commands (like manual `npm run dev`) are still refused uniformly.
        let bad = execute_tool(
            &interactor,
            user_id,
            "run_command",
            json!({ "project_id": project_id.to_string(), "command": "npm run dev" }),
        )
        .await;
        assert!(bad.is_err());

        let deleted = execute_tool(
            &interactor,
            user_id,
            "delete_file",
            json!({ "project_id": project_id.to_string(), "path": "src/routes/+page.svelte" }),
        )
        .await
        .unwrap();
        assert_eq!(deleted.display_text, "🗑️ Deleted `src/routes/+page.svelte`");
        assert!(matches!(deleted.block, Some(ContentBlock::FileDelete { .. })));

        // Cover write_files, list_files, search_files, add_attachment, and unknown tool paths.
        let batch = execute_tool(
            &interactor,
            user_id,
            "write_files",
            json!({
                "project_id": project_id.to_string(),
                "files": [
                    { "path": "src/a.ts", "content": "export const alpha = 1;\n" },
                    { "path": "src/b.ts", "content": "export const beta = 2;\n" }
                ]
            }),
        )
        .await
        .unwrap();
        assert!(batch.display_text.contains("Wrote 2 files"));
        assert!(matches!(batch.block, Some(ContentBlock::FileWrites { .. })));

        let listed = execute_tool(&interactor, user_id, "list_files", json!({ "project_id": project_id.to_string() }))
            .await
            .unwrap();
        assert!(listed.display_text.contains("src/a.ts") && listed.display_text.contains("src/b.ts"));

        let searched = execute_tool(
            &interactor,
            user_id,
            "search_files",
            json!({ "project_id": project_id.to_string(), "query": "beta", "path_prefix": "src" }),
        )
        .await
        .unwrap();
        assert!(searched.display_text.contains("src/b.ts:1"));

        let attached = execute_tool(
            &interactor,
            user_id,
            "add_attachment",
            json!({
                "project_id": project_id.to_string(),
                "attachment_id": Uuid::new_v4().to_string(),
                "path": "static/notes.txt"
            }),
        )
        .await
        .unwrap();
        assert!(attached.display_text.contains("static/notes.txt"));
        assert!(matches!(attached.block, Some(ContentBlock::FileWrite { .. })));

        assert!(execute_tool(&interactor, user_id, "unknown_tool", json!({ "project_id": project_id.to_string() })).await.is_err());
    }

    #[tokio::test]
    async fn workspace_checkpoint_tools_create_and_restore_by_stable_id() {
        let interactor = InMemoryCodeInteractor::new(CodeEnvironmentKind::FlySandbox);
        let project_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        execute_tool(
            &interactor,
            user_id,
            "write_file",
            json!({
                "project_id": project_id.to_string(),
                "path": "src/page.svelte",
                "content": "before"
            }),
        )
        .await
        .unwrap();

        let created = execute_tool(
            &interactor,
            user_id,
            "create_workspace_checkpoint",
            json!({
                "project_id": project_id.to_string(),
                "checkpoint_id": "before-refactor",
                "comment": "Before the refactor"
            }),
        )
        .await
        .unwrap();
        assert!(created.display_text.contains("before-refactor"));

        execute_tool(
            &interactor,
            user_id,
            "write_file",
            json!({
                "project_id": project_id.to_string(),
                "path": "src/page.svelte",
                "content": "after"
            }),
        )
        .await
        .unwrap();
        let retried = execute_tool(
            &interactor,
            user_id,
            "create_workspace_checkpoint",
            json!({
                "project_id": project_id.to_string(),
                "checkpoint_id": "before-refactor"
            }),
        )
        .await
        .unwrap();
        assert!(retried.display_text.contains("before-refactor"));

        let restored = execute_tool(
            &interactor,
            user_id,
            "restore_workspace_checkpoint",
            json!({
                "project_id": project_id.to_string(),
                "checkpoint_id": "before-refactor"
            }),
        )
        .await
        .unwrap();
        assert!(restored.display_text.contains("before-refactor"));
        let file = execute_tool(
            &interactor,
            user_id,
            "read_file",
            json!({
                "project_id": project_id.to_string(),
                "path": "src/page.svelte"
            }),
        )
        .await
        .unwrap();
        assert_eq!(file.display_text, "before");
    }

    #[test]
    fn webcontainer_and_sandbox_status_helpers_cover_all_states() {
        let online_dev = webcontainer_dev_mode_status(true);
        assert_eq!(online_dev.state, DevModeState::Running);
        let offline_dev = webcontainer_dev_mode_status(false);
        assert_eq!(offline_dev.state, DevModeState::NotOpen);

        let online_prev = webcontainer_preview_info(true);
        assert!(online_prev.ready && online_prev.hosted_in_browser);
        let offline_prev = webcontainer_preview_info(false);
        assert!(!offline_prev.ready && offline_prev.hosted_in_browser);

        assert_eq!(sandbox_dev_mode_from_wake(WakeOutcome::Running).state, DevModeState::Running);
        assert_eq!(sandbox_dev_mode_from_wake(WakeOutcome::Starting).state, DevModeState::Starting);
        assert_eq!(sandbox_dev_mode_from_wake(WakeOutcome::Failed("err".into())).state, DevModeState::Failed);

        let boat = sandbox_preview_info_from_row(Some(("boat".into(), "running".into(), Some("https://b.test".into()), None)));
        assert_eq!(boat.kind, CodeEnvironmentKind::BoatSandbox);
        assert!(boat.ready);

        let nirvana = sandbox_preview_info_from_row(Some(("nirvana".into(), "error".into(), None, Some("boom".into()))));
        assert_eq!(nirvana.kind, CodeEnvironmentKind::NirvanaSandbox);
        assert!(!nirvana.ready && nirvana.status_note == "boom");

        let fly = sandbox_preview_info_from_row(Some(("fly".into(), "running".into(), Some("https://f.sprites.app".into()), None)));
        assert_eq!(fly.kind, CodeEnvironmentKind::FlySandbox);
        assert!(fly.ready);

        let custom = sandbox_preview_info_from_row(Some(("other".into(), "starting".into(), None, None)));
        assert_eq!(custom.kind, CodeEnvironmentKind::Custom("sandbox"));
        assert!(!custom.ready);

        let none = sandbox_preview_info_from_row(None);
        assert!(!none.ready && none.phase == "idle");
    }
}
