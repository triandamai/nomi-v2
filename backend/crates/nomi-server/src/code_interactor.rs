//! Concrete `AgentCodeInteractor` implementations for Nomi's three runtime environments:
//!
//! - `WebContainerInteractor`: browser-hosted WebContainer (re-exported from `nomi-agent-coding`).
//! - `BoatCodeInteractor`: server-side Linux sandbox on Boat (`boat.dev`).
//! - `NirvanaCodeInteractor`: server-side Linux sandbox on Nirvana.
//! - `RoutingCodeInteractor`: dynamically routes every operation to the project's active
//!   environment (admin backend switch, rollout/allowance availability, project runtime, and
//!   browser runner presence), keeping canonical project files shared across all three so
//!   switching environments never breaks Koda's work.

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::files::verify_project_access;
use nomi_agent_coding::runtime::{
    build_state, parse_command, queue_and_wait_run, runner_online, SANDBOX_START_WAIT,
    WORKSPACE_CHECKPOINT_COMMAND,
};
pub use nomi_agent_coding::{ProjectWorkspaceStore, WebContainerInteractor};
use nomi_agent_core::app_check::{AppCheck, PageCheck, Viewport};
use nomi_agent_core::code_interactor::{
    AgentCodeInteractor, AttachmentAddRequest, AttachmentAddResult, CodeCapabilities, CodeContext,
    CodeEnvironmentKind, CommandRequest, CommandStatus, DevModeState, DevModeStatus,
    FileChange, FileDeleteResult, FileEditRequest, FileListing, FileWriteResult, FileWriteSpec, PreviewInfo,
    ReadFileResult, SearchFilesRequest, SearchFilesResult, SharedCodeInteractor,
};
use nomi_agent_core::prompts::{SANDBOX_STARTING, SANDBOX_UNAVAILABLE_NOW};
use nomi_storage::ProjectStore;

use crate::app_check::{AppPages, PageOpener};
use crate::configuration::{ReaperMode, Rollout, SandboxBackend, SandboxConfig};
use crate::routes::project_sandbox::{availability, availability_for_koda, RUNTIME_SANDBOX};
use crate::sandbox_store::{self as store, State, PHASE_IDLE};

const WAKE_POLL: Duration = Duration::from_millis(200);
const UNKNOWN_FAILURE: &str = "no reason was recorded";
const TEST_MINUTES: u32 = 1_000_000;
const TEST_STARTS: u32 = 1_000;

/// Minimal, provider-agnostic runtime note shared by all remote sandbox interactors
/// (Boat, Nirvana, and future backends) so Koda never needs provider-specific instructions.
const REMOTE_SANDBOX_GUIDE_NOTE: &str =
    "This workspace runs in a managed remote sandbox with automatic file sync, a managed dev server \
     (port 5173), and headless command execution. Your file, command, dev-mode, and preview tools \
     work identically regardless of which sandbox provider is active.";

/// The note while the project's sandbox can't be used, which is when `WebContainer` is chosen
/// (`runtime::BROWSER_RUNTIME_ON` is off, so nothing runs in the browser either).
const NO_SANDBOX_GUIDE_NOTE: &str =
    "This workspace's sandbox can't be used right now. Your file tools work as usual and every \
     change is saved; commands, dev mode and the preview wait until the sandbox is back.";

/// Pure environment selector: given the admin sandbox configuration, the project's configured
/// runtime, availability (rollout + allowance + cooldown), and whether a browser tab is currently
/// running the project, returns which `CodeEnvironmentKind` handles the call.
pub fn select_environment_kind(
    config: Option<&SandboxConfig>,
    project_runtime: Option<&str>,
    sandbox_available: bool,
    browser_runner_online: bool,
) -> CodeEnvironmentKind {
    if browser_runner_online || !sandbox_available || project_runtime != Some(RUNTIME_SANDBOX) {
        return CodeEnvironmentKind::WebContainer;
    }
    match config.map(|c| &c.backend) {
        Some(SandboxBackend::Boat) => CodeEnvironmentKind::BoatSandbox,
        Some(SandboxBackend::Nirvana { .. }) => CodeEnvironmentKind::NirvanaSandbox,
        Some(SandboxBackend::Fly { .. }) => CodeEnvironmentKind::FlySandbox,
        None => CodeEnvironmentKind::WebContainer,
    }
}

/// Shared engine backing server-side sandbox interactors (Boat, Nirvana, and future
/// `SandboxProvider` backends).
#[derive(Clone)]
pub struct RemoteSandboxInteractor {
    kind: CodeEnvironmentKind,
    provider_name: &'static str,
    workspace: ProjectWorkspaceStore,
    poll: Duration,
    config_override: Option<SandboxConfig>,
    wait_cap: Option<Duration>,
}

impl RemoteSandboxInteractor {
    pub fn new(
        kind: CodeEnvironmentKind,
        provider_name: &'static str,
        workspace: ProjectWorkspaceStore,
    ) -> Self {
        Self {
            kind,
            provider_name,
            workspace,
            poll: WAKE_POLL,
            config_override: None,
            wait_cap: None,
        }
    }

    pub fn with_config(mut self, config: SandboxConfig) -> Self {
        self.config_override = Some(config);
        self
    }

    pub fn with_timing(mut self, poll: Duration, wait_cap: Option<Duration>) -> Self {
        self.poll = poll;
        self.wait_cap = wait_cap;
        self
    }

    pub fn provider_name(&self) -> &'static str {
        self.provider_name
    }

    async fn config(&self) -> Option<SandboxConfig> {
        match &self.config_override {
            Some(cfg) => Some(cfg.clone()),
            None => crate::configuration::sandbox_config().await,
        }
    }

    async fn usable(&self, conn: &mut sqlx::PgConnection, project_id: Uuid) -> Result<bool, sqlx::Error> {
        let Some(cfg) = self.config().await else { return Ok(false) };
        let found = availability(conn, project_id, None, Some(&cfg)).await?;
        Ok(found.is_some_and(|a| a.runtime == RUNTIME_SANDBOX && a.available))
    }

    async fn wake_for_work(&self, project_id: Uuid, timeout: Duration, retry_preview: bool) -> DevModeStatus {
        let timeout = self.wait_cap.map_or(timeout, |cap| cap.min(timeout));
        let asked = async {
            let mut conn = self.workspace.pool().acquire().await?;
            if !self.usable(&mut conn, project_id).await? {
                return Ok(false);
            }
            store::want_running(&mut conn, project_id, self.provider_name).await?;
            if retry_preview {
                store::retry_preview(&mut conn, project_id).await?;
            }
            Ok::<bool, sqlx::Error>(true)
        }
        .await;

        match asked {
            Ok(true) => {}
            Ok(false) => {
                return DevModeStatus {
                    kind: self.kind,
                    state: DevModeState::Unavailable,
                    phase: PHASE_IDLE.to_string(),
                    preview_url: None,
                    message: Some(SANDBOX_UNAVAILABLE_NOW.to_string()),
                };
            }
            Err(e) => {
                return DevModeStatus {
                    kind: self.kind,
                    state: DevModeState::Failed,
                    phase: State::Error.phase().to_string(),
                    preview_url: None,
                    message: Some(format!("database: {e}")),
                };
            }
        }

        let started = Instant::now();
        loop {
            let row: Result<Option<(String, Option<String>, Option<String>)>, _> = sqlx::query_as(
                "SELECT state, preview_url, last_error FROM project_sandboxes WHERE project_id = $1",
            )
            .bind(project_id)
            .fetch_optional(self.workspace.pool())
            .await;

            match row {
                Ok(Some((state, preview_url, why))) => match State::parse(&state) {
                    Some(State::Running) => {
                        return DevModeStatus {
                            kind: self.kind,
                            state: DevModeState::Running,
                            phase: State::Running.phase().to_string(),
                            preview_url,
                            message: None,
                        };
                    }
                    Some(State::Error) => {
                        return DevModeStatus {
                            kind: self.kind,
                            state: DevModeState::Failed,
                            phase: State::Error.phase().to_string(),
                            preview_url: None,
                            message: Some(why.unwrap_or_else(|| UNKNOWN_FAILURE.to_string())),
                        };
                    }
                    _ => {}
                },
                Ok(None) => {}
                Err(e) => {
                    return DevModeStatus {
                        kind: self.kind,
                        state: DevModeState::Failed,
                        phase: State::Error.phase().to_string(),
                        preview_url: None,
                        message: Some(format!("database: {e}")),
                    };
                }
            }

            if started.elapsed() >= timeout {
                return DevModeStatus {
                    kind: self.kind,
                    state: DevModeState::Starting,
                    phase: State::Starting.phase().to_string(),
                    preview_url: None,
                    message: Some(SANDBOX_STARTING.to_string()),
                };
            }
            tokio::time::sleep(self.poll).await;
        }
    }

    async fn checkpoint_operation(
        &self,
        ctx: CodeContext,
        action: &str,
        checkpoint_id: &str,
        comment: Option<&str>,
    ) -> Result<String, String> {
        if self.kind != CodeEnvironmentKind::FlySandbox {
            return Err(
                "workspace checkpoints are only supported by Fly Sprites workspaces".to_string(),
            );
        }
        {
            let mut conn = self
                .workspace
                .pool()
                .acquire()
                .await
                .map_err(|e| e.to_string())?;
            verify_project_access(&mut conn, ctx).await?;
        }

        let wake = self
            .wake_for_work(ctx.project_id, Duration::from_secs(300), false)
            .await;
        if wake.state != DevModeState::Running {
            return Err(wake
                .message
                .unwrap_or_else(|| "the Fly workspace is not running".to_string()));
        }

        let mut words = vec![
            WORKSPACE_CHECKPOINT_COMMAND.to_string(),
            action.to_string(),
            checkpoint_id.to_string(),
        ];
        if let Some(comment) = comment {
            words.push(comment.to_string());
        }
        let status = queue_and_wait_run(
            self.workspace.pool(),
            ctx.project_id,
            &words,
            Duration::from_secs(300),
            true,
        )
        .await?;
        match status {
            CommandStatus::Completed { exit_code: Some(0), output, .. } => Ok(output.trim().to_string()),
            CommandStatus::Completed { output, .. } if !output.trim().is_empty() => Err(output),
            CommandStatus::Completed { .. } => Err("the Fly provider did not confirm the workspace operation".to_string()),
            CommandStatus::TimedOut { timeout_secs } => Err(format!(
                "the workspace operation was not confirmed within {timeout_secs}s; retry with the same checkpoint ID"
            )),
            CommandStatus::NotOpen => Err("the Fly workspace is not available".to_string()),
            CommandStatus::Starting => Err("the Fly workspace is still starting".to_string()),
            CommandStatus::StoppedMidRun { .. } => Err("the Fly workspace stopped before the operation was confirmed".to_string()),
            CommandStatus::FailedToStart { reason } => Err(reason),
        }
    }
}

#[async_trait]
impl AgentCodeInteractor for RemoteSandboxInteractor {
    async fn environment_kind(&self, _project_id: Uuid) -> CodeEnvironmentKind {
        self.kind
    }

    async fn capabilities(&self, _project_id: Uuid) -> CodeCapabilities {
        CodeCapabilities::remote_sandbox()
    }

    async fn agent_guide_note(&self, _project_id: Uuid) -> Option<String> {
        Some(REMOTE_SANDBOX_GUIDE_NOTE.to_string())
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
        drop(conn);

        let wake = self.wake_for_work(ctx.project_id, SANDBOX_START_WAIT, false).await;
        match wake.state {
            DevModeState::Running => {}
            DevModeState::Starting => return Ok(CommandStatus::Starting),
            DevModeState::Unavailable | DevModeState::Failed | DevModeState::NotOpen => {
                return Ok(CommandStatus::FailedToStart {
                    reason: wake.message.unwrap_or_else(|| UNKNOWN_FAILURE.to_string()),
                });
            }
        }

        queue_and_wait_run(self.workspace.pool(), ctx.project_id, &words, req.timeout, true).await
    }

    async fn create_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
        comment: Option<&str>,
    ) -> Result<String, String> {
        let output = self
            .checkpoint_operation(ctx, "create", checkpoint_id, comment)
            .await?;
        Ok(output
            .strip_prefix("checkpoint created: ")
            .unwrap_or(&output)
            .trim()
            .to_string())
    }

    async fn restore_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
    ) -> Result<(), String> {
        self.checkpoint_operation(ctx, "restore", checkpoint_id, None)
            .await?;
        Ok(())
    }

    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String> {
        if !ctx.user_id.is_nil() {
            let mut conn = self.workspace.pool().acquire().await.map_err(|e| e.to_string())?;
            verify_project_access(&mut conn, ctx).await?;
        }
        Ok(self.wake_for_work(ctx.project_id, timeout, true).await)
    }

    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        let mut conn = self.workspace.pool().acquire().await.map_err(|e| e.to_string())?;
        if !ctx.user_id.is_nil() {
            verify_project_access(&mut conn, ctx).await?;
        }
        let status = store::status(&mut conn, ctx.project_id).await.map_err(|e| e.to_string())?;
        let preview_ready = build_state(&mut conn, ctx.project_id)
            .await
            .map(|s| s.ready_to_preview())
            .unwrap_or(true);
        let state = status.as_ref().map_or(State::None, |s| s.state);
        let running = state == State::Running;
        let url = status.as_ref().filter(|_| running).and_then(|s| s.preview_url.clone());
        let ready = running && url.is_some();
        let status_note = if ready {
            "The remote sandbox dev server is running and serving the live preview.".to_string()
        } else if !preview_ready {
            "The preview starts automatically after the first build completes.".to_string()
        } else if let Some(err) = status.as_ref().and_then(|s| s.last_error.as_deref()) {
            err.to_string()
        } else if matches!(state, State::Creating | State::Starting) {
            "The remote sandbox is currently starting up.".to_string()
        } else {
            "The remote sandbox is not running yet; call ensure_dev_mode to wake it.".to_string()
        };
        Ok(PreviewInfo {
            kind: self.kind,
            ready,
            url,
            hosted_in_browser: false,
            phase: state.phase().to_string(),
            status_note,
        })
    }
}

/// `AgentCodeInteractor` wrapping Nomi's Boat (`boat.dev`) sandbox infrastructure.
#[derive(Clone)]
pub struct BoatCodeInteractor {
    inner: RemoteSandboxInteractor,
}

impl BoatCodeInteractor {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        Self::from_workspace(ProjectWorkspaceStore::new(pool, storage))
    }

    pub fn from_workspace(workspace: ProjectWorkspaceStore) -> Self {
        Self {
            inner: RemoteSandboxInteractor::new(
                CodeEnvironmentKind::BoatSandbox,
                SandboxBackend::Boat.name(),
                workspace,
            ),
        }
    }

    pub fn shared(pool: PgPool, storage: ProjectStore) -> SharedCodeInteractor {
        Arc::new(Self::new(pool, storage))
    }

    pub fn with_config(mut self, config: SandboxConfig) -> Self {
        self.inner = self.inner.with_config(config);
        self
    }

    pub fn with_timing(mut self, poll: Duration, wait_cap: Option<Duration>) -> Self {
        self.inner = self.inner.with_timing(poll, wait_cap);
        self
    }
}

#[async_trait]
impl AgentCodeInteractor for BoatCodeInteractor {
    async fn environment_kind(&self, project_id: Uuid) -> CodeEnvironmentKind {
        self.inner.environment_kind(project_id).await
    }
    async fn capabilities(&self, project_id: Uuid) -> CodeCapabilities {
        self.inner.capabilities(project_id).await
    }
    async fn agent_guide_note(&self, project_id: Uuid) -> Option<String> {
        self.inner.agent_guide_note(project_id).await
    }
    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        self.inner.list_files(ctx).await
    }
    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        self.inner.read_file(ctx, path).await
    }
    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        self.inner.search_files(ctx, req).await
    }
    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        self.inner.write_file(ctx, path, content).await
    }
    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        self.inner.write_files(ctx, files).await
    }
    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        self.inner.edit_file(ctx, req).await
    }

    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        self.inner.change_files(ctx, changes).await
    }
    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        self.inner.delete_file(ctx, path).await
    }
    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        self.inner.add_attachment(ctx, req).await
    }
    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        self.inner.run_command(ctx, req).await
    }
    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String> {
        self.inner.ensure_dev_mode(ctx, timeout).await
    }
    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        self.inner.get_preview_url(ctx).await
    }
}

/// `AgentCodeInteractor` wrapping Nomi's Nirvana sandbox infrastructure.
#[derive(Clone)]
pub struct NirvanaCodeInteractor {
    inner: RemoteSandboxInteractor,
}

impl NirvanaCodeInteractor {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        Self::from_workspace(ProjectWorkspaceStore::new(pool, storage))
    }

    pub fn from_workspace(workspace: ProjectWorkspaceStore) -> Self {
        Self {
            inner: RemoteSandboxInteractor::new(
                CodeEnvironmentKind::NirvanaSandbox,
                "nirvana",
                workspace,
            ),
        }
    }

    pub fn shared(pool: PgPool, storage: ProjectStore) -> SharedCodeInteractor {
        Arc::new(Self::new(pool, storage))
    }

    pub fn with_config(mut self, config: SandboxConfig) -> Self {
        self.inner = self.inner.with_config(config);
        self
    }

    pub fn with_timing(mut self, poll: Duration, wait_cap: Option<Duration>) -> Self {
        self.inner = self.inner.with_timing(poll, wait_cap);
        self
    }
}

#[async_trait]
impl AgentCodeInteractor for NirvanaCodeInteractor {
    async fn environment_kind(&self, project_id: Uuid) -> CodeEnvironmentKind {
        self.inner.environment_kind(project_id).await
    }
    async fn capabilities(&self, project_id: Uuid) -> CodeCapabilities {
        self.inner.capabilities(project_id).await
    }
    async fn agent_guide_note(&self, project_id: Uuid) -> Option<String> {
        self.inner.agent_guide_note(project_id).await
    }
    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        self.inner.list_files(ctx).await
    }
    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        self.inner.read_file(ctx, path).await
    }
    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        self.inner.search_files(ctx, req).await
    }
    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        self.inner.write_file(ctx, path, content).await
    }
    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        self.inner.write_files(ctx, files).await
    }
    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        self.inner.edit_file(ctx, req).await
    }

    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        self.inner.change_files(ctx, changes).await
    }
    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        self.inner.delete_file(ctx, path).await
    }
    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        self.inner.add_attachment(ctx, req).await
    }
    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        self.inner.run_command(ctx, req).await
    }
    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String> {
        self.inner.ensure_dev_mode(ctx, timeout).await
    }
    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        self.inner.get_preview_url(ctx).await
    }
}

/// `AgentCodeInteractor` backed by a Fly.io Sprites sandbox (`FlySpritesProvider`).
#[derive(Clone)]
pub struct FlyCodeInteractor {
    inner: RemoteSandboxInteractor,
}

impl FlyCodeInteractor {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        Self::from_workspace(ProjectWorkspaceStore::new(pool, storage))
    }

    pub fn from_workspace(workspace: ProjectWorkspaceStore) -> Self {
        Self {
            inner: RemoteSandboxInteractor::new(
                CodeEnvironmentKind::FlySandbox,
                "fly",
                workspace,
            ),
        }
    }

    pub fn shared(pool: PgPool, storage: ProjectStore) -> SharedCodeInteractor {
        Arc::new(Self::new(pool, storage))
    }

    pub fn with_config(mut self, config: SandboxConfig) -> Self {
        self.inner = self.inner.with_config(config);
        self
    }

    pub fn with_timing(mut self, poll: Duration, wait_cap: Option<Duration>) -> Self {
        self.inner = self.inner.with_timing(poll, wait_cap);
        self
    }
}

#[async_trait]
impl AgentCodeInteractor for FlyCodeInteractor {
    async fn environment_kind(&self, project_id: Uuid) -> CodeEnvironmentKind {
        self.inner.environment_kind(project_id).await
    }
    async fn capabilities(&self, project_id: Uuid) -> CodeCapabilities {
        self.inner.capabilities(project_id).await
    }
    async fn agent_guide_note(&self, project_id: Uuid) -> Option<String> {
        self.inner.agent_guide_note(project_id).await
    }
    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        self.inner.list_files(ctx).await
    }
    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        self.inner.read_file(ctx, path).await
    }
    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        self.inner.search_files(ctx, req).await
    }
    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        self.inner.write_file(ctx, path, content).await
    }
    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        self.inner.write_files(ctx, files).await
    }
    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        self.inner.edit_file(ctx, req).await
    }

    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        self.inner.change_files(ctx, changes).await
    }
    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        self.inner.delete_file(ctx, path).await
    }
    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        self.inner.add_attachment(ctx, req).await
    }
    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        self.inner.run_command(ctx, req).await
    }
    async fn create_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
        comment: Option<&str>,
    ) -> Result<String, String> {
        self.inner
            .create_checkpoint(ctx, checkpoint_id, comment)
            .await
    }
    async fn restore_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
    ) -> Result<(), String> {
        self.inner.restore_checkpoint(ctx, checkpoint_id).await
    }
    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String> {
        self.inner.ensure_dev_mode(ctx, timeout).await
    }
    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        self.inner.get_preview_url(ctx).await
    }
}

/// Dynamic `AgentCodeInteractor` that dispatches each operation to the project's currently
/// active runtime (`WebContainerInteractor`, `BoatCodeInteractor`, `NirvanaCodeInteractor`, or
/// `FlyCodeInteractor`).
///
/// Whenever an admin switches sandbox provider (Boat ↔ Nirvana ↔ Fly ↔ Off) or a user switches
/// their project between Browser and Sandbox, the very next call routes cleanly to the new
/// runtime over the same canonical project files without Koda noticing or relearning anything.
#[derive(Clone)]
pub struct RoutingCodeInteractor {
    pool: PgPool,
    webcontainer: WebContainerInteractor,
    boat: BoatCodeInteractor,
    nirvana: NirvanaCodeInteractor,
    fly: FlyCodeInteractor,
    pages: AppPages,
    config_override: Option<SandboxConfig>,
}

impl RoutingCodeInteractor {
    pub fn new(pool: PgPool, storage: ProjectStore) -> Self {
        let workspace = ProjectWorkspaceStore::new(pool.clone(), storage);
        Self {
            pages: AppPages::new(pool.clone()),
            pool,
            webcontainer: WebContainerInteractor::from_workspace(workspace.clone()),
            boat: BoatCodeInteractor::from_workspace(workspace.clone()),
            nirvana: NirvanaCodeInteractor::from_workspace(workspace.clone()),
            fly: FlyCodeInteractor::from_workspace(workspace),
            config_override: None,
        }
    }

    pub fn shared(pool: PgPool, storage: ProjectStore) -> SharedCodeInteractor {
        Arc::new(Self::new(pool, storage))
    }

    pub fn with_config(mut self, config: SandboxConfig) -> Self {
        self.boat = self.boat.with_config(config.clone());
        self.nirvana = self.nirvana.with_config(config.clone());
        self.fly = self.fly.with_config(config.clone());
        self.config_override = Some(config);
        self
    }

    pub fn with_page_opener(mut self, opener: Arc<dyn PageOpener>) -> Self {
        self.pages = self.pages.with_opener(opener);
        self
    }

    pub fn for_tests(mut self, backend: SandboxBackend, poll: Duration, cap: Duration) -> Self {
        let config = SandboxConfig {
            backend,
            api_base: String::new(),
            api_key: String::new(),
            network_policy: None,
            size: nomi_sandbox::Size::Small,
            idle_stop_secs: crate::configuration::DEFAULT_IDLE_STOP_SECS,
            auto_stop_secs: crate::configuration::DEFAULT_AUTO_STOP_SECS,
            rollout: Rollout::All,
            starts_per_minute: TEST_STARTS,
            starts_per_hour: TEST_STARTS,
            monthly_minutes_per_user: TEST_MINUTES,
            reaper_mode: ReaperMode::DryRun,
            lanes: 4,
            warm_min: 1,
        };
        self.boat = self.boat.with_config(config.clone()).with_timing(poll, Some(cap));
        self.nirvana = self.nirvana.with_config(config.clone()).with_timing(poll, Some(cap));
        self.fly = self.fly.with_config(config.clone()).with_timing(poll, Some(cap));
        self.config_override = Some(config);
        self
    }

    async fn config(&self) -> Option<SandboxConfig> {
        match &self.config_override {
            Some(cfg) => Some(cfg.clone()),
            None => crate::configuration::sandbox_config().await,
        }
    }

    async fn active_kind(&self, project_id: Uuid) -> CodeEnvironmentKind {
        let config = self.config().await;
        if config.is_none() {
            return CodeEnvironmentKind::WebContainer;
        }
        let decided = async {
            let mut conn = self.pool.acquire().await?;
            let found = availability_for_koda(&mut conn, project_id, config.as_ref()).await?;
            let browser_online = runner_online(&mut conn, project_id).await.unwrap_or(false);
            Ok::<CodeEnvironmentKind, sqlx::Error>(match found {
                Some(avail) => select_environment_kind(
                    config.as_ref(),
                    Some(avail.runtime.as_str()),
                    avail.available,
                    browser_online,
                ),
                None => CodeEnvironmentKind::WebContainer,
            })
        }
        .await;
        decided.unwrap_or(CodeEnvironmentKind::WebContainer)
    }

    fn target_for(&self, kind: CodeEnvironmentKind) -> &dyn AgentCodeInteractor {
        match kind {
            CodeEnvironmentKind::BoatSandbox => &self.boat,
            CodeEnvironmentKind::NirvanaSandbox => &self.nirvana,
            CodeEnvironmentKind::FlySandbox => &self.fly,
            CodeEnvironmentKind::WebContainer | CodeEnvironmentKind::Custom(_) => &self.webcontainer,
        }
    }
}

#[async_trait]
impl AgentCodeInteractor for RoutingCodeInteractor {
    async fn environment_kind(&self, project_id: Uuid) -> CodeEnvironmentKind {
        self.active_kind(project_id).await
    }

    async fn capabilities(&self, project_id: Uuid) -> CodeCapabilities {
        let kind = self.active_kind(project_id).await;
        self.target_for(kind).capabilities(project_id).await
    }

    async fn agent_guide_note(&self, project_id: Uuid) -> Option<String> {
        match self.active_kind(project_id).await {
            CodeEnvironmentKind::WebContainer => Some(NO_SANDBOX_GUIDE_NOTE.to_string()),
            kind => self.target_for(kind).agent_guide_note(project_id).await,
        }
    }

    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).list_files(ctx).await
    }

    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).read_file(ctx, path).await
    }

    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).search_files(ctx, req).await
    }

    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).write_file(ctx, path, content).await
    }

    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).write_files(ctx, files).await
    }

    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).edit_file(ctx, req).await
    }

    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).change_files(ctx, changes).await
    }

    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).delete_file(ctx, path).await
    }

    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).add_attachment(ctx, req).await
    }

    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).run_command(ctx, req).await
    }

    async fn create_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
        comment: Option<&str>,
    ) -> Result<String, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind)
            .create_checkpoint(ctx, checkpoint_id, comment)
            .await
    }

    async fn restore_checkpoint(
        &self,
        ctx: CodeContext,
        checkpoint_id: &str,
    ) -> Result<(), String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind)
            .restore_checkpoint(ctx, checkpoint_id)
            .await
    }

    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).ensure_dev_mode(ctx, timeout).await
    }

    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String> {
        let kind = self.active_kind(ctx.project_id).await;
        self.target_for(kind).get_preview_url(ctx).await
    }

    async fn open_page(&self, ctx: CodeContext, path: &str, viewport: Viewport) -> Result<PageCheck, String> {
        self.pages.open(ctx, path, viewport).await
    }

    async fn check_app(&self, ctx: CodeContext, paths: &[String]) -> Result<AppCheck, String> {
        self.pages.check(ctx, paths).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::project_sandbox::RUNTIME_BROWSER;

    fn cfg(backend: SandboxBackend) -> SandboxConfig {
        SandboxConfig {
            backend,
            api_base: "https://sandbox.test".into(),
            api_key: "secret".into(),
            network_policy: None,
            size: nomi_sandbox::Size::Small,
            idle_stop_secs: crate::configuration::DEFAULT_IDLE_STOP_SECS,
            auto_stop_secs: crate::configuration::DEFAULT_AUTO_STOP_SECS,
            rollout: Rollout::All,
            starts_per_minute: TEST_STARTS,
            starts_per_hour: TEST_STARTS,
            monthly_minutes_per_user: TEST_MINUTES,
            reaper_mode: ReaperMode::DryRun,
            lanes: 4,
            warm_min: 1,
        }
    }

    #[test]
    fn routes_between_webcontainer_boat_nirvana_and_fly_based_on_admin_and_project_state() {
        let boat = cfg(SandboxBackend::Boat);
        let nirvana = cfg(SandboxBackend::Nirvana { vm_id: "vm-1".into(), image: "node:22".into() });
        let fly = cfg(SandboxBackend::Fly { image: None });

        // Sandbox disabled -> always WebContainer.
        assert_eq!(select_environment_kind(None, Some(RUNTIME_SANDBOX), true, false), CodeEnvironmentKind::WebContainer);

        // Project explicitly set to browser -> WebContainer even if Boat, Nirvana, or Fly is enabled.
        assert_eq!(select_environment_kind(Some(&boat), Some(RUNTIME_BROWSER), true, false), CodeEnvironmentKind::WebContainer);
        assert_eq!(select_environment_kind(Some(&nirvana), Some(RUNTIME_BROWSER), true, false), CodeEnvironmentKind::WebContainer);
        assert_eq!(select_environment_kind(Some(&fly), Some(RUNTIME_BROWSER), true, false), CodeEnvironmentKind::WebContainer);

        // Sandbox unavailable (quota / rollout / cooldown) -> falls back to WebContainer.
        assert_eq!(select_environment_kind(Some(&boat), Some(RUNTIME_SANDBOX), false, false), CodeEnvironmentKind::WebContainer);

        // Browser runner actively online -> routes to WebContainer so the open browser tab claims commands.
        assert_eq!(select_environment_kind(Some(&boat), Some(RUNTIME_SANDBOX), true, true), CodeEnvironmentKind::WebContainer);

        // Admin selects Boat -> BoatSandbox.
        assert_eq!(select_environment_kind(Some(&boat), Some(RUNTIME_SANDBOX), true, false), CodeEnvironmentKind::BoatSandbox);

        // Admin switches to Nirvana -> NirvanaSandbox immediately.
        assert_eq!(select_environment_kind(Some(&nirvana), Some(RUNTIME_SANDBOX), true, false), CodeEnvironmentKind::NirvanaSandbox);

        // Admin switches to Fly.io Sprites -> FlySandbox immediately.
        assert_eq!(select_environment_kind(Some(&fly), Some(RUNTIME_SANDBOX), true, false), CodeEnvironmentKind::FlySandbox);
    }

    #[tokio::test]
    async fn boat_nirvana_and_fly_interactors_expose_identical_capabilities_and_guide_note() {
        let pool = sqlx::postgres::PgPoolOptions::new().connect_lazy("postgres://localhost/unused").unwrap();
        let storage = ProjectStore::at(std::env::temp_dir());
        let project_id = Uuid::new_v4();

        let webcontainer = WebContainerInteractor::new(pool.clone(), storage.clone());
        let boat = BoatCodeInteractor::new(pool.clone(), storage.clone());
        let nirvana = NirvanaCodeInteractor::new(pool.clone(), storage.clone());
        let fly = FlyCodeInteractor::new(pool, storage);

        assert_eq!(webcontainer.environment_kind(project_id).await, CodeEnvironmentKind::WebContainer);
        assert_eq!(boat.environment_kind(project_id).await, CodeEnvironmentKind::BoatSandbox);
        assert_eq!(nirvana.environment_kind(project_id).await, CodeEnvironmentKind::NirvanaSandbox);
        assert_eq!(fly.environment_kind(project_id).await, CodeEnvironmentKind::FlySandbox);

        assert!(!webcontainer.capabilities(project_id).await.headless);
        assert_eq!(boat.capabilities(project_id).await, nirvana.capabilities(project_id).await);
        assert_eq!(boat.capabilities(project_id).await, fly.capabilities(project_id).await);
        assert!(boat.capabilities(project_id).await.headless);
        assert!(boat.capabilities(project_id).await.has_remote_preview_url);

        // Koda gets the exact same infra-agnostic guidance on Boat, Nirvana, and Fly.
        assert_eq!(boat.agent_guide_note(project_id).await, nirvana.agent_guide_note(project_id).await);
        assert_eq!(boat.agent_guide_note(project_id).await, fly.agent_guide_note(project_id).await);
        let note = boat.agent_guide_note(project_id).await.unwrap();
        let lower = note.to_lowercase();
        assert!(!lower.contains("boat") && !lower.contains("nirvana") && !lower.contains("fly"));
    }
}
