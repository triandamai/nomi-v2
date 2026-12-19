use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{CoreError, ValidationCode};
use crate::model::attachments::{format_bytes, limit_for_mime};
use crate::reducer::{parse_amount_cents, validate_username};

const MAX_MESSAGE_LEN: usize = 32_000;
const MAX_TITLE_LEN: usize = 200;
const MAX_FILE_PATH_LEN: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceDescriptor {
    pub platform: String,
    pub name: Option<String>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub app_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionQueryFilter {
    Active,
    Pinned,
    Archived,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationFilter {
    All,
    Unread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemorySort {
    Newest,
    Oldest,
    Important,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegenerateStyle {
    Default,
    Shorter,
    Longer,
    MoreDirect,
    Simpler,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrafficRange {
    Day,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AttachmentScope {
    Home,
    Chat { session_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncScope {
    All,
    Sessions,
    Messages,
    Notifications,
    Home,
    Profile,
    Usage,
    Money,
    Reminders,
    Memories,
    Models,
    Projects,
    ProjectWorkspace,
    ProjectTools,
    Connections,
    Workspaces,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandEnvelope {
    pub command_id: String,
    pub issued_at_ms: u64,
    pub expected_account_id: Option<String>,
    pub command: Command,
}

impl CommandEnvelope {
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.command_id.trim().is_empty() {
            return Err(CoreError::validation(
                Some("command_id"),
                ValidationCode::Required,
                "Command ID is required.",
            ));
        }
        self.command.validate()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    RegisterDevice {
        device: DeviceDescriptor,
    },
    RestoreSession,
    BeginGoogleSignIn {
        redirect_uri: String,
    },
    BeginDesktopGoogleSignIn {
        client_id: String,
        client_secret: Option<String>,
    },
    AwaitDesktopGoogleSignIn,
    SignInWithGoogleIdToken {
        id_token: String,
        raw_nonce: Option<String>,
    },
    SignInWithGoogleCode {
        code: String,
        state: String,
        redirect_uri: String,
    },
    CancelGoogleSignIn,
    LoginWithPassword {
        identifier: String,
        password: String,
    },
    RequestPasswordReset {
        email: String,
        language: String,
    },
    VerifyEmailCode {
        code: String,
    },
    ResendEmailCode,
    CancelEmailVerification,
    CompleteUsername {
        username: String,
    },
    Logout,
    SwitchAccount {
        user_id: String,
    },
    RemoveAccount {
        user_id: String,
    },
    SwitchWorkspace {
        org_id: Option<String>,
    },
    CreateWorkspace {
        name: String,
    },
    SetNetworkAvailable {
        available: bool,
    },
    SetForegroundChat {
        session_id: Option<String>,
    },
    WatchTopic {
        topic: String,
    },
    UnwatchTopic {
        topic: String,
    },
    Refresh {
        scope: SyncScope,
        session_id: Option<String>,
    },
    LoadOlderMessages {
        session_id: String,
        before_cursor: Option<String>,
        limit: Option<u32>,
    },
    CreateChat {
        title: Option<String>,
        project_id: Option<String>,
        agent_type: Option<String>,
        model_id: Option<String>,
    },
    BindChat {
        session_id: String,
    },
    UnbindChat {
        session_id: String,
    },
    RenameChat {
        session_id: String,
        title: String,
    },
    SetChatPinned {
        session_id: String,
        pinned: bool,
    },
    SetChatProject {
        session_id: String,
        project_id: Option<String>,
    },
    DeleteChat {
        session_id: String,
    },
    SendMessage {
        session_id: String,
        text: String,
        attachment_ids: Vec<String>,
        agent_type: Option<String>,
        model_id: Option<String>,
        client_idempotency_key: Option<String>,
    },
    EditMessage {
        session_id: String,
        message_id: String,
        text: String,
    },
    DeleteMessage {
        session_id: String,
        message_id: String,
    },
    RetryOutboxMessage {
        outbox_id: String,
    },
    DiscardOutboxMessage {
        outbox_id: String,
    },
    RegenerateMessage {
        session_id: String,
        message_id: String,
        style: RegenerateStyle,
    },
    StopChatTurn {
        session_id: String,
    },
    ApproveToolCall {
        session_id: String,
        approval_id: String,
        approved: bool,
        reason: Option<String>,
    },
    SetMessageFeedback {
        session_id: String,
        message_id: String,
        rating: Option<String>,
        note: Option<String>,
    },
    MarkMessageAsRead {
        session_id: String,
        message_id: String,
    },
    MarkChatAsRead {
        session_id: String,
    },
    StageAttachment {
        scope: AttachmentScope,
        filename: String,
        mime_type: String,
        byte_len: u64,
        bytes_base64: Option<String>,
        local_path: Option<String>,
    },
    RetryAttachmentUpload {
        scope: AttachmentScope,
        local_id: String,
    },
    RemoveAttachment {
        scope: AttachmentScope,
        local_id: String,
    },
    ClearAttachments {
        scope: AttachmentScope,
    },
    FetchAttachmentBytes {
        attachment_id: String,
        preview: bool,
    },
    LoadMoreNotifications,
    MarkNotificationRead {
        notification_id: String,
    },
    MarkAllNotificationsRead,
    DismissNotification {
        notification_id: String,
    },
    UpdatePreferences {
        patch: Value,
    },
    UpdateProfile {
        patch: Value,
    },
    RevokeSession {
        session_id: String,
    },
    RevokeOtherSessions,
    DeleteAccount {
        confirmation: String,
    },
    CreateShareLink {
        session_id: String,
        message_id: String,
    },
    RevokeShareLink {
        token: String,
    },
    CreateTransaction {
        kind: String,
        amount_text: String,
        currency: String,
        category: Option<String>,
        merchant: Option<String>,
        note: Option<String>,
        occurred_at: Option<String>,
    },
    DeleteTransaction {
        transaction_id: String,
    },
    UpsertBudget {
        category: String,
        limit_text: String,
        month: String,
    },
    CreateReminder {
        title: String,
        due_at: String,
        recurrence: Option<String>,
        note: Option<String>,
    },
    CompleteReminder {
        reminder_id: String,
    },
    CancelReminder {
        reminder_id: String,
    },
    SnoozeReminder {
        reminder_id: String,
        until: String,
    },
    CancelScheduledTask {
        task_id: String,
    },
    CreateMemory {
        text: String,
        category: Option<String>,
    },
    EditMemory {
        memory_id: String,
        content: String,
        kind: Option<String>,
    },
    ConfirmMemory {
        memory_id: String,
    },
    DeleteMemory {
        memory_id: String,
    },
    ClearMemories,
    SetModelVisibility {
        model_id: String,
        visible: bool,
    },
    SetDefaultModel {
        model_id: String,
    },
    SetChatModel {
        session_id: String,
        model_id: String,
    },
    SetCodingSelection {
        kind: String,
        admin_model_id: Option<String>,
    },
    ConnectLlmProvider {
        provider: String,
        api_key: String,
        label: Option<String>,
    },
    DisconnectLlmProvider {
        connection_id: String,
    },
    StartPlanCheckout {
        plan_id: String,
    },
    JoinPlanWaitlist {
        plan_id: String,
    },
    DisconnectGoogle,
    DisconnectHevy,
    CreateProject {
        name: String,
        description: Option<String>,
        template: Option<String>,
    },
    UpdateProject {
        project_id: String,
        name: Option<String>,
        description: Option<String>,
    },
    DeleteProject {
        project_id: String,
    },
    LoadProjectFile {
        project_id: String,
        path: String,
    },
    WriteProjectFile {
        project_id: String,
        path: String,
        content: String,
    },
    DeleteProjectFile {
        project_id: String,
        path: String,
    },
    CreateProjectIssue {
        project_id: String,
        title: String,
        body: Option<String>,
        labels: Vec<String>,
    },
    UpdateProjectIssue {
        project_id: String,
        issue_id: String,
        status: Option<String>,
        title: Option<String>,
        body: Option<String>,
    },
    PublishProject {
        project_id: String,
        enabled: bool,
    },
    DeployProject {
        project_id: String,
    },
    CheckProjectDomain {
        project_id: String,
        subdomain: String,
    },
    AddProjectDomain {
        project_id: String,
        domain: String,
    },
    RemoveProjectDomain {
        project_id: String,
        domain: String,
    },
    RunProjectQuery {
        project_id: String,
        sql: String,
        #[serde(default)]
        source: Option<String>,
        #[serde(default)]
        relay: bool,
    },
    SetupProjectBackend {
        project_id: String,
        #[serde(default)]
        source: Option<String>,
    },
    SetProjectShowcase {
        project_id: String,
        showcase: bool,
        blurb: Option<String>,
    },
    SearchTransferOrgs {
        project_id: String,
        query: String,
    },
    TransferProject {
        project_id: String,
        org_id: String,
        #[serde(default)]
        confirm_name: Option<String>,
    },
}

impl Command {
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Command::LoginWithPassword {
                identifier,
                password,
            } => {
                require_non_empty("identifier", identifier, "Enter your email or username.")?;
                require_non_empty("password", password, "Enter your password.")?;
            }
            Command::VerifyEmailCode { code } => {
                let digits = code.trim();
                if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_digit()) {
                    return Err(CoreError::validation(
                        Some("code"),
                        ValidationCode::InvalidCode,
                        "Enter the 6-digit code from your email.",
                    ));
                }
            }
            Command::SignInWithGoogleIdToken { id_token, .. } => {
                require_non_empty("id_token", id_token, "Google sign-in token is missing.")?;
            }
            Command::SignInWithGoogleCode {
                code,
                state,
                redirect_uri,
            } => {
                require_non_empty("code", code, "Google authorization code is missing.")?;
                require_non_empty("state", state, "Google sign-in state is missing.")?;
                require_non_empty("redirect_uri", redirect_uri, "Redirect URI is missing.")?;
            }
            Command::BeginGoogleSignIn { redirect_uri } => {
                require_non_empty("redirect_uri", redirect_uri, "Redirect URI is missing.")?;
            }
            Command::BeginDesktopGoogleSignIn { client_id, .. } => {
                require_non_empty("client_id", client_id, "Google client ID is missing.")?;
            }
            Command::RequestPasswordReset { email, .. } => {
                require_non_empty("email", email, "Enter your email address.")?;
            }
            Command::CompleteUsername { username } => {
                validate_username(username)?;
            }
            Command::SwitchAccount { user_id } | Command::RemoveAccount { user_id } => {
                require_non_empty("user_id", user_id, "Account ID is required.")?;
            }
            Command::CreateWorkspace { name } => {
                require_non_empty("name", name, "Workspace name is required.")?;
                require_max_len("name", name, MAX_TITLE_LEN, "Workspace name is too long.")?;
            }
            Command::WatchTopic { topic } | Command::UnwatchTopic { topic } => {
                require_non_empty("topic", topic, "Topic cannot be empty.")?;
            }
            Command::RenameChat { session_id, title } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                require_non_empty("title", title, "Enter a chat title.")?;
                require_max_len("title", title, MAX_TITLE_LEN, "Chat title is too long.")?;
            }
            Command::BindChat { session_id }
            | Command::UnbindChat { session_id }
            | Command::DeleteChat { session_id }
            | Command::StopChatTurn { session_id }
            | Command::MarkChatAsRead { session_id }
            | Command::SetChatPinned { session_id, .. }
            | Command::SetChatProject { session_id, .. }
            | Command::LoadOlderMessages { session_id, .. } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
            }
            Command::SendMessage {
                session_id,
                text,
                attachment_ids,
                ..
            } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                if text.trim().is_empty() && attachment_ids.is_empty() {
                    return Err(CoreError::validation(
                        Some("text"),
                        ValidationCode::EmptyMessage,
                        "Write a message or attach a file before sending.",
                    ));
                }
                require_max_len(
                    "text",
                    text,
                    MAX_MESSAGE_LEN,
                    "That message is too long. Shorten it and try again.",
                )?;
            }
            Command::EditMessage {
                session_id,
                message_id,
                text,
            } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                require_non_empty("message_id", message_id, "Message ID is required.")?;
                require_non_empty("text", text, "Edited message cannot be empty.")?;
                require_max_len(
                    "text",
                    text,
                    MAX_MESSAGE_LEN,
                    "That message is too long. Shorten it and try again.",
                )?;
            }
            Command::DeleteMessage {
                session_id,
                message_id,
            }
            | Command::RegenerateMessage {
                session_id,
                message_id,
                ..
            }
            | Command::SetMessageFeedback {
                session_id,
                message_id,
                ..
            }
            | Command::MarkMessageAsRead {
                session_id,
                message_id,
            }
            | Command::CreateShareLink {
                session_id,
                message_id,
            } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                require_non_empty("message_id", message_id, "Message ID is required.")?;
            }
            Command::RetryOutboxMessage { outbox_id }
            | Command::DiscardOutboxMessage { outbox_id } => {
                require_non_empty("outbox_id", outbox_id, "Pending message ID is required.")?;
            }
            Command::ApproveToolCall {
                session_id,
                approval_id,
                ..
            } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                require_non_empty("approval_id", approval_id, "Approval ID is required.")?;
            }
            Command::StageAttachment {
                filename,
                mime_type,
                byte_len,
                bytes_base64,
                local_path,
                ..
            } => {
                require_non_empty("filename", filename, "File name is required.")?;
                if bytes_base64.is_none() && local_path.is_none() {
                    return Err(CoreError::validation(
                        Some("file"),
                        ValidationCode::Required,
                        "Select a file to attach.",
                    ));
                }
                let max = limit_for_mime(mime_type);
                if *byte_len > max {
                    return Err(CoreError::StorageLimitError {
                        max_bytes: Some(max),
                        quota_exceeded: false,
                        user_message: format!(
                            "That file is too large ({}). Maximum size is {}.",
                            format_bytes(*byte_len),
                            format_bytes(max)
                        ),
                    });
                }
            }
            Command::RetryAttachmentUpload { local_id, .. }
            | Command::RemoveAttachment { local_id, .. } => {
                require_non_empty("local_id", local_id, "Attachment ID is required.")?;
            }
            Command::MarkNotificationRead { notification_id }
            | Command::DismissNotification { notification_id } => {
                require_non_empty(
                    "notification_id",
                    notification_id,
                    "Notification ID is required.",
                )?;
            }
            Command::DeleteAccount { confirmation } => {
                if !confirmation.trim().eq_ignore_ascii_case("DELETE") {
                    return Err(CoreError::validation(
                        Some("confirmation"),
                        ValidationCode::ConfirmationMismatch,
                        "Type DELETE to confirm account deletion.",
                    ));
                }
            }
            Command::CreateTransaction { amount_text, .. } => {
                let cents = parse_amount_cents(amount_text).ok_or_else(|| {
                    CoreError::validation(
                        Some("amount"),
                        ValidationCode::InvalidAmount,
                        "Enter a valid amount greater than zero.",
                    )
                })?;
                if cents <= 0 {
                    return Err(CoreError::validation(
                        Some("amount"),
                        ValidationCode::InvalidAmount,
                        "Enter an amount greater than zero.",
                    ));
                }
            }
            Command::UpsertBudget {
                category,
                limit_text,
                month,
            } => {
                require_non_empty("category", category, "Budget category is required.")?;
                if parse_amount_cents(limit_text)
                    .map(|v| v <= 0)
                    .unwrap_or(true)
                {
                    return Err(CoreError::validation(
                        Some("limit"),
                        ValidationCode::InvalidAmount,
                        "Enter a valid budget limit greater than zero.",
                    ));
                }
                if !is_year_month(month) {
                    return Err(CoreError::validation(
                        Some("month"),
                        ValidationCode::InvalidMonth,
                        "Month must use YYYY-MM format.",
                    ));
                }
            }
            Command::CreateReminder { title, due_at, .. } => {
                require_non_empty("title", title, "Enter a reminder title.")?;
                require_non_empty("due_at", due_at, "Choose when to remind you.")?;
            }
            Command::CreateMemory { text, .. } => {
                require_non_empty("text", text, "Enter something for Nomi to remember.")?;
            }
            Command::ConnectLlmProvider {
                provider, api_key, ..
            } => {
                require_non_empty("provider", provider, "Choose a provider.")?;
                require_non_empty("api_key", api_key, "Enter your API key.")?;
            }
            Command::CreateProject { name, .. } => {
                require_non_empty("name", name, "Enter a project name.")?;
                require_max_len("name", name, MAX_TITLE_LEN, "Project name is too long.")?;
            }
            Command::FetchAttachmentBytes { attachment_id, .. } => {
                require_non_empty("attachment_id", attachment_id, "Attachment ID is required.")?;
            }
            Command::CancelScheduledTask { task_id } => {
                require_non_empty("task_id", task_id, "Task ID is required.")?;
            }
            Command::EditMemory {
                memory_id, content, ..
            } => {
                require_non_empty("memory_id", memory_id, "Memory ID is required.")?;
                require_non_empty("content", content, "Memory text cannot be empty.")?;
            }
            Command::ConfirmMemory { memory_id } => {
                require_non_empty("memory_id", memory_id, "Memory ID is required.")?;
            }
            Command::SetDefaultModel { model_id } => {
                require_non_empty("model_id", model_id, "Choose a model.")?;
            }
            Command::SetChatModel {
                session_id,
                model_id,
            } => {
                require_non_empty("session_id", session_id, "Chat ID is required.")?;
                require_non_empty("model_id", model_id, "Choose a model.")?;
            }
            Command::SetCodingSelection { kind, .. } => {
                require_non_empty("kind", kind, "Choose a coding model option.")?;
            }
            Command::LoadProjectFile { project_id, path }
            | Command::WriteProjectFile {
                project_id, path, ..
            }
            | Command::DeleteProjectFile { project_id, path } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
                require_non_empty("path", path, "File path is required.")?;
                require_max_len("path", path, MAX_FILE_PATH_LEN, "File path is too long.")?;
            }
            Command::CreateProjectIssue {
                project_id, title, ..
            } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
                require_non_empty("title", title, "Issue title is required.")?;
            }
            Command::CheckProjectDomain {
                project_id,
                subdomain,
            } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
                require_non_empty("subdomain", subdomain, "Subdomain is required.")?;
            }
            Command::AddProjectDomain { project_id, domain }
            | Command::RemoveProjectDomain { project_id, domain } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
                require_non_empty("domain", domain, "Domain name is required.")?;
            }
            Command::RunProjectQuery {
                project_id, sql, ..
            } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
                require_non_empty("sql", sql, "SQL query cannot be empty.")?;
            }
            Command::SetProjectShowcase { project_id, .. }
            | Command::SearchTransferOrgs { project_id, .. } => {
                require_non_empty("project_id", project_id, "Project ID is required.")?;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn name(&self) -> &'static str {
        match self {
            Command::RegisterDevice { .. } => "register_device",
            Command::RestoreSession => "restore_session",
            Command::BeginGoogleSignIn { .. } => "begin_google_sign_in",
            Command::BeginDesktopGoogleSignIn { .. } => "begin_desktop_google_sign_in",
            Command::AwaitDesktopGoogleSignIn => "await_desktop_google_sign_in",
            Command::SignInWithGoogleIdToken { .. } => "sign_in_with_google_id_token",
            Command::SignInWithGoogleCode { .. } => "sign_in_with_google_code",
            Command::CancelGoogleSignIn => "cancel_google_sign_in",
            Command::LoginWithPassword { .. } => "login_with_password",
            Command::RequestPasswordReset { .. } => "request_password_reset",
            Command::VerifyEmailCode { .. } => "verify_email_code",
            Command::ResendEmailCode => "resend_email_code",
            Command::CancelEmailVerification => "cancel_email_verification",
            Command::CompleteUsername { .. } => "complete_username",
            Command::Logout => "logout",
            Command::SwitchAccount { .. } => "switch_account",
            Command::RemoveAccount { .. } => "remove_account",
            Command::SwitchWorkspace { .. } => "switch_workspace",
            Command::CreateWorkspace { .. } => "create_workspace",
            Command::SetNetworkAvailable { .. } => "set_network_available",
            Command::SetForegroundChat { .. } => "set_foreground_chat",
            Command::WatchTopic { .. } => "watch_topic",
            Command::UnwatchTopic { .. } => "unwatch_topic",
            Command::Refresh { .. } => "refresh",
            Command::LoadOlderMessages { .. } => "load_older_messages",
            Command::CreateChat { .. } => "create_chat",
            Command::BindChat { .. } => "bind_chat",
            Command::UnbindChat { .. } => "unbind_chat",
            Command::RenameChat { .. } => "rename_chat",
            Command::SetChatPinned { .. } => "set_chat_pinned",
            Command::SetChatProject { .. } => "set_chat_project",
            Command::DeleteChat { .. } => "delete_chat",
            Command::SendMessage { .. } => "send_message",
            Command::EditMessage { .. } => "edit_message",
            Command::DeleteMessage { .. } => "delete_message",
            Command::RetryOutboxMessage { .. } => "retry_outbox_message",
            Command::DiscardOutboxMessage { .. } => "discard_outbox_message",
            Command::RegenerateMessage { .. } => "regenerate_message",
            Command::StopChatTurn { .. } => "stop_chat_turn",
            Command::ApproveToolCall { .. } => "approve_tool_call",
            Command::SetMessageFeedback { .. } => "set_message_feedback",
            Command::MarkMessageAsRead { .. } => "mark_message_as_read",
            Command::MarkChatAsRead { .. } => "mark_chat_as_read",
            Command::StageAttachment { .. } => "stage_attachment",
            Command::RetryAttachmentUpload { .. } => "retry_attachment_upload",
            Command::RemoveAttachment { .. } => "remove_attachment",
            Command::ClearAttachments { .. } => "clear_attachments",
            Command::FetchAttachmentBytes { .. } => "fetch_attachment_bytes",
            Command::LoadMoreNotifications => "load_more_notifications",
            Command::MarkNotificationRead { .. } => "mark_notification_read",
            Command::MarkAllNotificationsRead => "mark_all_notifications_read",
            Command::DismissNotification { .. } => "dismiss_notification",
            Command::UpdatePreferences { .. } => "update_preferences",
            Command::UpdateProfile { .. } => "update_profile",
            Command::RevokeSession { .. } => "revoke_session",
            Command::RevokeOtherSessions => "revoke_other_sessions",
            Command::DeleteAccount { .. } => "delete_account",
            Command::CreateShareLink { .. } => "create_share_link",
            Command::RevokeShareLink { .. } => "revoke_share_link",
            Command::CreateTransaction { .. } => "create_transaction",
            Command::DeleteTransaction { .. } => "delete_transaction",
            Command::UpsertBudget { .. } => "upsert_budget",
            Command::CreateReminder { .. } => "create_reminder",
            Command::CompleteReminder { .. } => "complete_reminder",
            Command::CancelReminder { .. } => "cancel_reminder",
            Command::SnoozeReminder { .. } => "snooze_reminder",
            Command::CancelScheduledTask { .. } => "cancel_scheduled_task",
            Command::CreateMemory { .. } => "create_memory",
            Command::EditMemory { .. } => "edit_memory",
            Command::ConfirmMemory { .. } => "confirm_memory",
            Command::DeleteMemory { .. } => "delete_memory",
            Command::ClearMemories => "clear_memories",
            Command::SetModelVisibility { .. } => "set_model_visibility",
            Command::SetDefaultModel { .. } => "set_default_model",
            Command::SetChatModel { .. } => "set_chat_model",
            Command::SetCodingSelection { .. } => "set_coding_selection",
            Command::ConnectLlmProvider { .. } => "connect_llm_provider",
            Command::DisconnectLlmProvider { .. } => "disconnect_llm_provider",
            Command::StartPlanCheckout { .. } => "start_plan_checkout",
            Command::JoinPlanWaitlist { .. } => "join_plan_waitlist",
            Command::DisconnectGoogle => "disconnect_google",
            Command::DisconnectHevy => "disconnect_hevy",
            Command::CreateProject { .. } => "create_project",
            Command::UpdateProject { .. } => "update_project",
            Command::DeleteProject { .. } => "delete_project",
            Command::LoadProjectFile { .. } => "load_project_file",
            Command::WriteProjectFile { .. } => "write_project_file",
            Command::DeleteProjectFile { .. } => "delete_project_file",
            Command::CreateProjectIssue { .. } => "create_project_issue",
            Command::UpdateProjectIssue { .. } => "update_project_issue",
            Command::PublishProject { .. } => "publish_project",
            Command::DeployProject { .. } => "deploy_project",
            Command::CheckProjectDomain { .. } => "check_project_domain",
            Command::AddProjectDomain { .. } => "add_project_domain",
            Command::RemoveProjectDomain { .. } => "remove_project_domain",
            Command::RunProjectQuery { .. } => "run_project_query",
            Command::SetupProjectBackend { .. } => "setup_project_backend",
            Command::SetProjectShowcase { .. } => "set_project_showcase",
            Command::SearchTransferOrgs { .. } => "search_transfer_orgs",
            Command::TransferProject { .. } => "transfer_project",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOutcome {
    pub command_id: String,
    pub committed_seq: u64,
    pub result: CommandResultData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CommandResultData {
    Accepted,
    Queued {
        local_id: String,
        outbox_id: Option<String>,
    },
    Created {
        id: String,
        payload: Option<Value>,
    },
    ShareLink {
        token: String,
        url: String,
    },
    CheckoutUrl {
        url: String,
    },
    GoogleChallenge {
        auth_url: String,
        state: String,
        nonce: String,
        hashed_nonce: String,
    },
    QueryResult {
        payload: Value,
    },
    Payload {
        value: Value,
    },
}

fn require_non_empty(field: &str, value: &str, msg: &str) -> Result<(), CoreError> {
    if value.trim().is_empty() {
        return Err(CoreError::validation(
            Some(field),
            ValidationCode::Required,
            msg,
        ));
    }
    Ok(())
}

fn require_max_len(field: &str, value: &str, max: usize, msg: &str) -> Result<(), CoreError> {
    if value.chars().count() > max {
        return Err(CoreError::validation(
            Some(field),
            ValidationCode::TooLong,
            msg,
        ));
    }
    Ok(())
}

fn is_year_month(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return false;
    }
    let year_ok = bytes[0..4].iter().all(u8::is_ascii_digit);
    let month_ok = std::str::from_utf8(&bytes[5..7])
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .map(|m| (1..=12).contains(&m))
        .unwrap_or(false);
    year_ok && month_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_send_message_and_email_code() {
        let empty = Command::SendMessage {
            session_id: "s1".into(),
            text: "   ".into(),
            attachment_ids: vec![],
            agent_type: None,
            model_id: None,
            client_idempotency_key: None,
        };
        assert!(matches!(
            empty.validate(),
            Err(CoreError::ValidationError {
                code: ValidationCode::EmptyMessage,
                ..
            })
        ));

        let ok = Command::VerifyEmailCode {
            code: "123456".into(),
        };
        assert!(ok.validate().is_ok());

        let bad_code = Command::VerifyEmailCode {
            code: "12ab".into(),
        };
        assert!(bad_code.validate().is_err());
    }

    #[test]
    fn validates_attachment_limits_and_budget_month() {
        let too_big = Command::StageAttachment {
            scope: AttachmentScope::Home,
            filename: "doc.pdf".into(),
            mime_type: "application/pdf".into(),
            byte_len: 12 * 1024 * 1024,
            bytes_base64: Some("AA==".into()),
            local_path: None,
        };
        assert!(matches!(
            too_big.validate(),
            Err(CoreError::StorageLimitError {
                quota_exceeded: false,
                ..
            })
        ));

        let video_ok = Command::StageAttachment {
            scope: AttachmentScope::Home,
            filename: "clip.mp4".into(),
            mime_type: "video/mp4".into(),
            byte_len: 20 * 1024 * 1024,
            bytes_base64: None,
            local_path: Some("/tmp/clip.mp4".into()),
        };
        assert!(video_ok.validate().is_ok());

        let bad_month = Command::UpsertBudget {
            category: "Food".into(),
            limit_text: "500".into(),
            month: "2026-13".into(),
        };
        assert!(bad_month.validate().is_err());
    }
}
