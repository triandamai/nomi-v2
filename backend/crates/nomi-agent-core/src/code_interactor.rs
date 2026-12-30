//! Uniform abstraction for every workspace and runtime operation a coding agent performs:
//! reading, searching, writing, editing, and deleting files, attaching assets, running
//! commands, ensuring dev mode is running, and retrieving the live preview URL.
//!
//! Concrete environments (browser WebContainer, Boat sandbox, Nirvana sandbox, or any
//! future runtime) implement `AgentCodeInteractor`. A coding agent talks only to this
//! trait so switching sandboxes or moving between browser and server execution needs no
//! prompt changes or workflow relearning.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use crate::app_check::{AppCheck, PageCheck, Viewport, NOT_OPENED_HERE};
use crate::prompts::{KODA_NOT_OPEN, SANDBOX_FAILED, SANDBOX_STARTING, SANDBOX_STOPPED_MID_RUN};
use crate::sandbox_ops::{SandboxOps, WakeOutcome};

/// Identifies who is acting and which project workspace is targeted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeContext {
    pub project_id: Uuid,
    pub user_id: Uuid,
}

impl CodeContext {
    pub fn new(project_id: Uuid, user_id: Uuid) -> Self {
        Self { project_id, user_id }
    }
}

/// Which runtime environment currently backs a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeEnvironmentKind {
    /// Browser-side WebContainer running inside the user's open project page.
    WebContainer,
    /// Remote Linux sandbox managed by Boat (`boat.dev`).
    BoatSandbox,
    /// Remote Linux sandbox managed by Nirvana.
    NirvanaSandbox,
    /// Remote Linux sandbox managed by Fly.io Sprites.
    FlySandbox,
    /// Any future or custom runtime implementation.
    Custom(&'static str),
}

impl CodeEnvironmentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebContainer => "webcontainer",
            Self::BoatSandbox => "boat",
            Self::NirvanaSandbox => "nirvana",
            Self::FlySandbox => "fly",
            Self::Custom(name) => name,
        }
    }

    /// True when commands and dev mode execute on a remote sandbox rather than in the user's browser.
    pub fn is_remote_sandbox(self) -> bool {
        !matches!(self, Self::WebContainer)
    }
}

impl fmt::Display for CodeEnvironmentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Runtime capabilities exposed uniformly to the coding agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeCapabilities {
    /// Commands and dev mode can run without the user's browser tab open.
    pub headless: bool,
    /// Preview is exposed as a direct remote HTTP(S) URL rather than rendered only inside the browser pane.
    pub has_remote_preview_url: bool,
    /// File writes mirror automatically and trigger hot module replacement in the running dev server.
    pub auto_hmr: bool,
    /// The environment owns and restarts `npm run dev` automatically; the agent should not launch it manually.
    pub managed_dev_server: bool,
}

impl CodeCapabilities {
    pub const fn webcontainer() -> Self {
        Self {
            headless: false,
            has_remote_preview_url: false,
            auto_hmr: true,
            managed_dev_server: true,
        }
    }

    pub const fn remote_sandbox() -> Self {
        Self {
            headless: true,
            has_remote_preview_url: true,
            auto_hmr: true,
            managed_dev_server: true,
        }
    }
}

/// One file entry returned by `list_files`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFileEntry {
    pub path: String,
    pub size_bytes: i32,
}

/// The project's stack and its current files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileListing {
    pub stack: String,
    pub files: Vec<ProjectFileEntry>,
}

impl FileListing {
    pub fn format_for_agent(&self) -> String {
        let mut out = format!("Stack: {}\n", self.stack);
        if self.files.is_empty() {
            out.push_str("no files yet");
        } else {
            for entry in &self.files {
                out.push_str(&format!("{} ({} B)\n", entry.path, entry.size_bytes));
            }
        }
        out.trim_end().to_string()
    }
}

/// Outcome of reading one file from the project workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadFileResult {
    Text {
        content: String,
        truncated: bool,
        total_bytes: usize,
    },
    Binary {
        size_bytes: usize,
        content_type: String,
    },
    NotFound,
}

impl ReadFileResult {
    pub fn format_for_agent(&self, path: &str) -> String {
        match self {
            Self::Text { content, truncated: true, total_bytes } => {
                format!("{content}\n… (cut off: the file is {} KB)", total_bytes / 1024)
            }
            Self::Text { content, truncated: false, .. } => content.clone(),
            Self::Binary { size_bytes, content_type } => format!(
                "{path} is a binary file ({} KB, {content_type}), so it can't be read or edited as text. Use it by its path: \
                 reference it from the code (an <img src>, a CSS url(), an import) where the stack serves it from.",
                size_bytes.div_ceil(1024)
            ),
            Self::NotFound => "file not found".to_string(),
        }
    }
}

/// Input for writing one file in a batch (`write_files`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileWriteSpec {
    pub path: String,
    pub content: String,
}

/// Result of creating, overwriting, or editing one text file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileWriteResult {
    pub path: String,
    pub content: String,
    pub previous_content: Option<String>,
}

/// Input for an in-place string replacement edit (`edit_file`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEditRequest {
    pub path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,
}

/// One change in a group saved together (`change_files`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileChange {
    Write(FileWriteSpec),
    Edit(FileEditRequest),
}

impl FileChange {
    pub fn path(&self) -> &str {
        match self {
            Self::Write(file) => &file.path,
            Self::Edit(req) => &req.path,
        }
    }
}

/// Result of deleting a file from the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDeleteResult {
    pub path: String,
    pub previous_content: Option<String>,
    pub existed: bool,
}

/// Input for copying a user-uploaded chat attachment into the project workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentAddRequest {
    pub attachment_id: Uuid,
    pub path: String,
}

/// Result of copying an attachment into the project workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentAddResult {
    pub name: String,
    pub path: String,
    pub text_content: Option<String>,
    pub previous_content: Option<String>,
}

/// Input for searching project files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchFilesRequest {
    pub query: String,
    pub path_prefix: Option<String>,
}

/// One matching line returned by `search_files`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub path: String,
    pub line: usize,
    pub text: String,
}

/// Matches returned by `search_files`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchFilesResult {
    pub matches: Vec<SearchMatch>,
    pub truncated: bool,
}

impl SearchFilesResult {
    pub fn format_for_agent(&self) -> String {
        if self.matches.is_empty() {
            return "no matches".to_string();
        }
        let lines: Vec<String> = self.matches.iter().map(|m| format!("{}:{}: {}", m.path, m.line, m.text)).collect();
        let more = if self.truncated { "\n… (more matches; narrow the search)" } else { "" };
        format!("{}{more}", lines.join("\n"))
    }
}

/// A single command execution request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRequest {
    pub command: String,
    pub timeout: Duration,
}

/// Uniform outcome of executing a command across any runtime environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandStatus {
    /// The command ran and exited (exit code may be `None` if terminated abnormally).
    Completed {
        exit_code: Option<i32>,
        output: String,
        output_truncated: bool,
    },
    /// The environment stayed online, but the command exceeded its timeout.
    TimedOut {
        timeout_secs: u64,
    },
    /// Browser workspace is not currently open (WebContainer).
    NotOpen,
    /// Remote sandbox is still starting up.
    Starting,
    /// The runtime stopped or disconnected before the command finished.
    StoppedMidRun {
        remote_sandbox: bool,
    },
    /// The environment could not be started for the command.
    FailedToStart {
        reason: String,
    },
}

impl CommandStatus {
    /// Formats the outcome consistently for the coding agent regardless of the underlying runtime.
    pub fn format_for_agent(&self, command: &str) -> String {
        match self {
            Self::Completed { exit_code, output, output_truncated } => {
                let cut = if *output_truncated { "… (earlier output cut)\n" } else { "" };
                let code = exit_code.map_or("?".to_string(), |c| c.to_string());
                format!("$ {command}\nexit code {code}\n{cut}{output}")
            }
            Self::TimedOut { timeout_secs } => {
                format!("$ {command}\nstopped waiting after {timeout_secs}s with no result.")
            }
            Self::NotOpen => KODA_NOT_OPEN.to_string(),
            Self::Starting => SANDBOX_STARTING.to_string(),
            Self::StoppedMidRun { remote_sandbox: true } => {
                format!("$ {command}\n{SANDBOX_STOPPED_MID_RUN}")
            }
            Self::StoppedMidRun { remote_sandbox: false } => {
                format!("$ {command}\nThe user closed the project before it finished. {KODA_NOT_OPEN}")
            }
            Self::FailedToStart { reason } => SANDBOX_FAILED.replace("{why}", reason),
        }
    }
}

/// Lifecycle state of the project's live dev mode (`npm run dev` / preview runtime).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevModeState {
    /// Dev mode is running and ready to serve changes.
    Running,
    /// Dev mode / sandbox is starting up in the background.
    Starting,
    /// Browser-hosted environment is waiting for the user to open the project page.
    NotOpen,
    /// Environment cannot currently start (e.g. quota, cooldown, or disabled).
    Unavailable,
    /// Environment reported an error starting dev mode.
    Failed,
}

impl DevModeState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Starting => "starting",
            Self::NotOpen => "not_open",
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
        }
    }
}

/// Status returned by `ensure_dev_mode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevModeStatus {
    pub kind: CodeEnvironmentKind,
    pub state: DevModeState,
    pub phase: String,
    pub preview_url: Option<String>,
    pub message: Option<String>,
}

impl DevModeStatus {
    pub fn format_for_agent(&self) -> String {
        let mut lines = vec![
            format!("Environment: {}", self.kind),
            format!("Dev mode: {} (phase: {})", self.state.as_str(), self.phase),
        ];
        if let Some(url) = &self.preview_url {
            lines.push(format!("Preview URL: {url}"));
        }
        if let Some(msg) = &self.message {
            if !msg.trim().is_empty() {
                lines.push(msg.trim().to_string());
            }
        }
        lines.join("\n")
    }
}

/// Preview endpoint details returned by `get_preview_url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewInfo {
    pub kind: CodeEnvironmentKind,
    pub ready: bool,
    pub url: Option<String>,
    /// True when preview renders directly inside the user's browser workspace (WebContainer)
    /// instead of a standalone server-hosted URL.
    pub hosted_in_browser: bool,
    pub phase: String,
    pub status_note: String,
}

impl PreviewInfo {
    pub fn format_for_agent(&self) -> String {
        let mut lines = vec![format!("Environment: {}", self.kind)];
        if let Some(url) = &self.url {
            lines.push(format!("Preview URL: {url}"));
        } else if self.hosted_in_browser {
            lines.push("Preview: hosted inside the user's browser workspace (no separate remote URL)".to_string());
        } else {
            lines.push("Preview URL: not ready yet".to_string());
        }
        lines.push(format!("Ready: {} (phase: {})", if self.ready { "yes" } else { "no" }, self.phase));
        if !self.status_note.trim().is_empty() {
            lines.push(self.status_note.trim().to_string());
        }
        lines.join("\n")
    }
}

/// Unified workspace and runtime interface for coding agents across WebContainer, Boat,
/// Nirvana, and any future sandbox/execution provider.
#[async_trait]
pub trait AgentCodeInteractor: Send + Sync {
    /// Identifies which runtime environment currently handles `project_id`.
    async fn environment_kind(&self, project_id: Uuid) -> CodeEnvironmentKind;

    /// Capabilities of the active runtime for `project_id`.
    async fn capabilities(&self, project_id: Uuid) -> CodeCapabilities;

    /// Optional minimal runtime note appended to the agent's brief. Keep this short and
    /// infra-agnostic so switching providers never forces the agent to relearn its workflow.
    async fn agent_guide_note(&self, _project_id: Uuid) -> Option<String> {
        None
    }

    async fn list_files(&self, ctx: CodeContext) -> Result<FileListing, String>;
    async fn read_file(&self, ctx: CodeContext, path: &str) -> Result<ReadFileResult, String>;
    async fn search_files(&self, ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String>;
    async fn write_file(&self, ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String>;
    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String>;
    async fn edit_file(&self, ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String>;

    /// Makes several changes in order, with one answer for each. A workspace that can save them
    /// together does; otherwise they are saved one by one.
    async fn change_files(&self, ctx: CodeContext, changes: Vec<FileChange>) -> Vec<Result<FileWriteResult, String>> {
        let mut saved = Vec::with_capacity(changes.len());
        for change in changes {
            saved.push(match change {
                FileChange::Write(file) => self.write_file(ctx, &file.path, &file.content).await,
                FileChange::Edit(req) => self.edit_file(ctx, req).await,
            });
        }
        saved
    }

    async fn delete_file(&self, ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String>;
    async fn add_attachment(&self, ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String>;

    async fn run_command(&self, ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String>;

    /// Creates a provider checkpoint using a stable caller-supplied ID. Runtimes that do not
    /// support durable workspace checkpoints keep the default refusal.
    async fn create_checkpoint(
        &self,
        _ctx: CodeContext,
        _checkpoint_id: &str,
        _comment: Option<&str>,
    ) -> Result<String, String> {
        Err("workspace checkpoints are only supported by Fly Sprites workspaces".to_string())
    }

    /// Restores a provider checkpoint by its stable ID. Runtimes that do not support restore
    /// keep the default refusal.
    async fn restore_checkpoint(&self, _ctx: CodeContext, _checkpoint_id: &str) -> Result<(), String> {
        Err("workspace checkpoint restore is only supported by Fly Sprites workspaces".to_string())
    }

    /// Ensures dev mode (the managed dev server / preview runtime) is running and ready.
    async fn ensure_dev_mode(&self, ctx: CodeContext, timeout: Duration) -> Result<DevModeStatus, String>;

    /// Returns the live preview URL or browser-hosted preview readiness status.
    async fn get_preview_url(&self, ctx: CodeContext) -> Result<PreviewInfo, String>;

    async fn open_page(&self, _ctx: CodeContext, _path: &str, _viewport: Viewport) -> Result<PageCheck, String> {
        Err(NOT_OPENED_HERE.to_string())
    }

    async fn check_app(&self, _ctx: CodeContext, _paths: &[String]) -> Result<AppCheck, String> {
        Err(NOT_OPENED_HERE.to_string())
    }
}

pub type SharedCodeInteractor = Arc<dyn AgentCodeInteractor>;

/// Adapts any `AgentCodeInteractor` to the legacy `SandboxOps` trait so existing callers
/// can check sandbox status and wake dev mode through the unified interactor.
pub struct CodeInteractorSandboxOps {
    interactor: SharedCodeInteractor,
}

impl CodeInteractorSandboxOps {
    pub fn new(interactor: SharedCodeInteractor) -> Self {
        Self { interactor }
    }
}

#[async_trait]
impl SandboxOps for CodeInteractorSandboxOps {
    async fn uses_sandbox(&self, project_id: Uuid) -> bool {
        self.interactor.environment_kind(project_id).await.is_remote_sandbox()
    }

    async fn wake_and_wait(&self, project_id: Uuid, timeout: Duration) -> WakeOutcome {
        let ctx = CodeContext::new(project_id, Uuid::nil());
        match self.interactor.ensure_dev_mode(ctx, timeout).await {
            Ok(status) => match status.state {
                DevModeState::Running => WakeOutcome::Running,
                DevModeState::Starting => WakeOutcome::Starting,
                DevModeState::NotOpen | DevModeState::Unavailable | DevModeState::Failed => {
                    WakeOutcome::Failed(status.message.unwrap_or_else(|| "dev mode could not start".to_string()))
                }
            },
            Err(err) => WakeOutcome::Failed(err),
        }
    }
}

/// Pure in-memory `AgentCodeInteractor` for fast, database-free unit tests and prototyping
/// across any `CodeEnvironmentKind` (WebContainer, Boat, Nirvana, or Custom).
pub struct InMemoryCodeInteractor {
    state: Mutex<InMemoryState>,
}

struct InMemoryState {
    kind: CodeEnvironmentKind,
    stack: String,
    files: BTreeMap<String, String>,
    command_responses: BTreeMap<String, CommandStatus>,
    default_command_status: CommandStatus,
    dev_mode: DevModeStatus,
    preview_url: Option<String>,
    executed_commands: Vec<String>,
    checkpoints: BTreeMap<String, BTreeMap<String, String>>,
    app_checks: VecDeque<AppCheck>,
    page: Option<PageCheck>,
    opened_pages: Vec<(String, Viewport)>,
}

impl InMemoryCodeInteractor {
    pub fn new(kind: CodeEnvironmentKind) -> Self {
        let remote = kind.is_remote_sandbox();
        let preview_url = if remote {
            Some(format!("https://preview.{}.test", kind.as_str()))
        } else {
            None
        };
        let dev_mode = DevModeStatus {
            kind,
            state: DevModeState::Running,
            phase: "running".to_string(),
            preview_url: preview_url.clone(),
            message: None,
        };
        Self {
            state: Mutex::new(InMemoryState {
                kind,
                stack: "sveltekit".to_string(),
                files: BTreeMap::new(),
                command_responses: BTreeMap::new(),
                default_command_status: CommandStatus::Completed {
                    exit_code: Some(0),
                    output: "ok".to_string(),
                    output_truncated: false,
                },
                dev_mode,
                preview_url,
                executed_commands: Vec::new(),
                checkpoints: BTreeMap::new(),
                app_checks: VecDeque::new(),
                page: None,
                opened_pages: Vec::new(),
            }),
        }
    }

    pub fn switch_environment(&self, kind: CodeEnvironmentKind, preview_url: Option<String>) {
        let mut s = self.state.lock().unwrap();
        s.kind = kind;
        s.preview_url = preview_url.clone();
        s.dev_mode.kind = kind;
        s.dev_mode.preview_url = preview_url;
    }

    pub fn set_command_response(&self, command: impl Into<String>, status: CommandStatus) {
        self.state.lock().unwrap().command_responses.insert(command.into(), status);
    }

    pub fn set_dev_mode(&self, status: DevModeStatus) {
        let mut s = self.state.lock().unwrap();
        s.preview_url = status.preview_url.clone();
        s.dev_mode = status;
    }

    pub fn set_app_checks(&self, checks: impl IntoIterator<Item = AppCheck>) {
        self.state.lock().unwrap().app_checks = checks.into_iter().collect();
    }

    pub fn set_page(&self, page: Option<PageCheck>) {
        self.state.lock().unwrap().page = page;
    }

    pub fn opened_pages(&self) -> Vec<(String, Viewport)> {
        self.state.lock().unwrap().opened_pages.clone()
    }

    pub fn app_checks_left(&self) -> usize {
        self.state.lock().unwrap().app_checks.len()
    }

    pub fn executed_commands(&self) -> Vec<String> {
        self.state.lock().unwrap().executed_commands.clone()
    }
}

#[async_trait]
impl AgentCodeInteractor for InMemoryCodeInteractor {
    async fn environment_kind(&self, _project_id: Uuid) -> CodeEnvironmentKind {
        self.state.lock().unwrap().kind
    }

    async fn capabilities(&self, _project_id: Uuid) -> CodeCapabilities {
        if self.state.lock().unwrap().kind.is_remote_sandbox() {
            CodeCapabilities::remote_sandbox()
        } else {
            CodeCapabilities::webcontainer()
        }
    }

    async fn list_files(&self, _ctx: CodeContext) -> Result<FileListing, String> {
        let s = self.state.lock().unwrap();
        Ok(FileListing {
            stack: s.stack.clone(),
            files: s
                .files
                .iter()
                .map(|(path, content)| ProjectFileEntry { path: path.clone(), size_bytes: content.len() as i32 })
                .collect(),
        })
    }

    async fn read_file(&self, _ctx: CodeContext, path: &str) -> Result<ReadFileResult, String> {
        let s = self.state.lock().unwrap();
        Ok(match s.files.get(path) {
            Some(content) => ReadFileResult::Text {
                content: content.clone(),
                truncated: false,
                total_bytes: content.len(),
            },
            None => ReadFileResult::NotFound,
        })
    }

    async fn search_files(&self, _ctx: CodeContext, req: SearchFilesRequest) -> Result<SearchFilesResult, String> {
        let query = req.query.to_lowercase();
        if query.trim().is_empty() {
            return Err("query is empty".to_string());
        }
        let prefix = req.path_prefix.unwrap_or_default();
        let prefix = prefix.trim_end_matches('/');
        let s = self.state.lock().unwrap();
        let mut matches = Vec::new();
        for (path, content) in &s.files {
            if !prefix.is_empty() && path != prefix && !path.starts_with(&format!("{prefix}/")) {
                continue;
            }
            for (idx, line) in content.lines().enumerate() {
                if line.to_lowercase().contains(&query) {
                    matches.push(SearchMatch {
                        path: path.clone(),
                        line: idx + 1,
                        text: line.trim().chars().take(200).collect(),
                    });
                }
            }
        }
        Ok(SearchFilesResult { matches, truncated: false })
    }

    async fn write_file(&self, _ctx: CodeContext, path: &str, content: &str) -> Result<FileWriteResult, String> {
        let mut s = self.state.lock().unwrap();
        let previous_content = s.files.insert(path.to_string(), content.to_string());
        Ok(FileWriteResult {
            path: path.to_string(),
            content: content.to_string(),
            previous_content,
        })
    }

    async fn write_files(&self, ctx: CodeContext, files: Vec<FileWriteSpec>) -> Result<Vec<FileWriteResult>, String> {
        if files.is_empty() {
            return Err("files is empty".to_string());
        }
        let mut results = Vec::with_capacity(files.len());
        for file in files {
            results.push(self.write_file(ctx, &file.path, &file.content).await?);
        }
        Ok(results)
    }

    async fn edit_file(&self, _ctx: CodeContext, req: FileEditRequest) -> Result<FileWriteResult, String> {
        if req.old_string.is_empty() {
            return Err("old_string is empty; use write_file to write a whole file".to_string());
        }
        let mut s = self.state.lock().unwrap();
        let current = s
            .files
            .get(&req.path)
            .cloned()
            .ok_or_else(|| format!("{} doesn't exist; use write_file to create it", req.path))?;
        let count = current.matches(&req.old_string).count();
        let updated = match (count, req.replace_all) {
            (0, _) => return Err(format!("old_string isn't in {}. Read the file and copy the text exactly, including spaces and tabs.", req.path)),
            (1, _) | (_, true) => current.replace(&req.old_string, &req.new_string),
            (n, false) => return Err(format!("old_string is in {} {n} times. Add surrounding lines to make it unique, or set replace_all.", req.path)),
        };
        s.files.insert(req.path.clone(), updated.clone());
        Ok(FileWriteResult {
            path: req.path,
            content: updated,
            previous_content: Some(current),
        })
    }

    async fn delete_file(&self, _ctx: CodeContext, path: &str) -> Result<FileDeleteResult, String> {
        let mut s = self.state.lock().unwrap();
        let previous_content = s.files.remove(path);
        Ok(FileDeleteResult {
            path: path.to_string(),
            existed: previous_content.is_some(),
            previous_content,
        })
    }

    async fn add_attachment(&self, _ctx: CodeContext, req: AttachmentAddRequest) -> Result<AttachmentAddResult, String> {
        let mut s = self.state.lock().unwrap();
        let content = format!("attachment:{}", req.attachment_id);
        let previous_content = s.files.insert(req.path.clone(), content.clone());
        Ok(AttachmentAddResult {
            name: req.path.clone(),
            path: req.path,
            text_content: Some(content),
            previous_content,
        })
    }

    async fn run_command(&self, _ctx: CodeContext, req: CommandRequest) -> Result<CommandStatus, String> {
        let mut s = self.state.lock().unwrap();
        s.executed_commands.push(req.command.clone());
        Ok(s.command_responses.get(&req.command).cloned().unwrap_or_else(|| s.default_command_status.clone()))
    }

    async fn create_checkpoint(
        &self,
        _ctx: CodeContext,
        checkpoint_id: &str,
        _comment: Option<&str>,
    ) -> Result<String, String> {
        let mut s = self.state.lock().unwrap();
        if s.kind != CodeEnvironmentKind::FlySandbox {
            return Err("workspace checkpoints are only supported by Fly Sprites workspaces".to_string());
        }
        let files = s.files.clone();
        s.checkpoints.entry(checkpoint_id.to_string()).or_insert(files);
        Ok(checkpoint_id.to_string())
    }

    async fn restore_checkpoint(&self, _ctx: CodeContext, checkpoint_id: &str) -> Result<(), String> {
        let mut s = self.state.lock().unwrap();
        if s.kind != CodeEnvironmentKind::FlySandbox {
            return Err("workspace checkpoint restore is only supported by Fly Sprites workspaces".to_string());
        }
        let files = s
            .checkpoints
            .get(checkpoint_id)
            .cloned()
            .ok_or_else(|| format!("workspace checkpoint {checkpoint_id} was not found"))?;
        s.files = files;
        Ok(())
    }

    async fn ensure_dev_mode(&self, _ctx: CodeContext, _timeout: Duration) -> Result<DevModeStatus, String> {
        Ok(self.state.lock().unwrap().dev_mode.clone())
    }

    async fn get_preview_url(&self, _ctx: CodeContext) -> Result<PreviewInfo, String> {
        let s = self.state.lock().unwrap();
        let hosted_in_browser = !s.kind.is_remote_sandbox();
        let ready = s.dev_mode.state == DevModeState::Running && (hosted_in_browser || s.preview_url.is_some());
        Ok(PreviewInfo {
            kind: s.kind,
            ready,
            url: s.preview_url.clone(),
            hosted_in_browser,
            phase: s.dev_mode.phase.clone(),
            status_note: s.dev_mode.message.clone().unwrap_or_default(),
        })
    }

    async fn open_page(&self, _ctx: CodeContext, path: &str, viewport: Viewport) -> Result<PageCheck, String> {
        let mut s = self.state.lock().unwrap();
        s.opened_pages.push((path.to_string(), viewport));
        s.page.clone().ok_or_else(|| NOT_OPENED_HERE.to_string())
    }

    async fn check_app(&self, _ctx: CodeContext, _paths: &[String]) -> Result<AppCheck, String> {
        self.state.lock().unwrap().app_checks.pop_front().ok_or_else(|| NOT_OPENED_HERE.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn in_memory_interactor_supports_full_lifecycle_across_environment_switches() {
        let interactor = InMemoryCodeInteractor::new(CodeEnvironmentKind::WebContainer);
        let ctx = CodeContext::new(Uuid::new_v4(), Uuid::new_v4());

        assert_eq!(interactor.environment_kind(ctx.project_id).await, CodeEnvironmentKind::WebContainer);
        assert!(!interactor.capabilities(ctx.project_id).await.headless);

        interactor.write_file(ctx, "src/app.ts", "const count = 1;\n").await.unwrap();
        interactor
            .edit_file(
                ctx,
                FileEditRequest {
                    path: "src/app.ts".into(),
                    old_string: "count = 1".into(),
                    new_string: "count = 2".into(),
                    replace_all: false,
                },
            )
            .await
            .unwrap();

        // Switch from WebContainer -> Boat -> Nirvana seamlessly without losing workspace state.
        interactor.switch_environment(CodeEnvironmentKind::BoatSandbox, Some("https://boat-1.preview.test".into()));
        assert_eq!(interactor.environment_kind(ctx.project_id).await, CodeEnvironmentKind::BoatSandbox);
        assert!(interactor.capabilities(ctx.project_id).await.headless);

        let read = interactor.read_file(ctx, "src/app.ts").await.unwrap();
        assert_eq!(read.format_for_agent("src/app.ts"), "const count = 2;\n");

        let preview = interactor.get_preview_url(ctx).await.unwrap();
        assert!(preview.ready);
        assert_eq!(preview.url.as_deref(), Some("https://boat-1.preview.test"));

        interactor.switch_environment(CodeEnvironmentKind::NirvanaSandbox, Some("https://nirvana-1.preview.test".into()));
        assert_eq!(interactor.environment_kind(ctx.project_id).await, CodeEnvironmentKind::NirvanaSandbox);
        let dev = interactor.ensure_dev_mode(ctx, Duration::from_secs(10)).await.unwrap();
        assert_eq!(dev.state, DevModeState::Running);
        assert_eq!(dev.preview_url.as_deref(), Some("https://nirvana-1.preview.test"));

        let cmd = interactor
            .run_command(ctx, CommandRequest { command: "npm run check".into(), timeout: Duration::from_secs(30) })
            .await
            .unwrap();
        assert_eq!(cmd.format_for_agent("npm run check"), "$ npm run check\nexit code 0\nok");

        let del = interactor.delete_file(ctx, "src/app.ts").await.unwrap();
        assert!(del.existed);
        assert_eq!(interactor.read_file(ctx, "src/app.ts").await.unwrap(), ReadFileResult::NotFound);
    }

    #[tokio::test]
    async fn sandbox_ops_bridge_reflects_active_environment() {
        let inner = Arc::new(InMemoryCodeInteractor::new(CodeEnvironmentKind::WebContainer));
        let ops = CodeInteractorSandboxOps::new(inner.clone());
        let project_id = Uuid::new_v4();

        assert!(!ops.uses_sandbox(project_id).await);

        inner.switch_environment(CodeEnvironmentKind::NirvanaSandbox, Some("https://n.test".into()));
        assert!(ops.uses_sandbox(project_id).await);
        assert_eq!(ops.wake_and_wait(project_id, Duration::from_secs(5)).await, WakeOutcome::Running);
    }

    #[test]
    fn command_status_formats_consistently() {
        let done = CommandStatus::Completed {
            exit_code: Some(1),
            output: "boom".into(),
            output_truncated: true,
        };
        assert_eq!(done.format_for_agent("npm test"), "$ npm test\nexit code 1\n… (earlier output cut)\nboom");
        assert_eq!(CommandStatus::NotOpen.format_for_agent("npm test"), KODA_NOT_OPEN);
        for said in [KODA_NOT_OPEN, crate::prompts::SANDBOX_UNAVAILABLE_NOW, crate::prompts::RUN_COMMAND_DESCRIPTION] {
            assert!(said.contains("sandbox") && !said.contains("browser"), "commands only run in the sandbox: {said}");
        }
        assert_eq!(CommandStatus::Starting.format_for_agent("npm test"), SANDBOX_STARTING);
        assert!(CommandStatus::FailedToStart { reason: "quota".into() }.format_for_agent("npm test").contains("quota"));
    }
}
