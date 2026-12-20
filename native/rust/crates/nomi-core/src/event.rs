use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn allows(self, level: LogLevel) -> bool {
        level <= self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogRecord {
    pub level: LogLevel,
    pub target: String,
    pub message: String,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineState {
    Created,
    Starting,
    Running,
    Stopping,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignOutReason {
    UserRequested,
    SessionExpired,
    SessionRevoked,
    AccountDeleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageDeliveryStatus {
    Queued,
    Sending,
    Sent,
    Failed,
    Discarded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainEventType {
    EngineStateChanged,
    UserAuthenticated,
    UserLoggedOut,
    AccountChanged,
    WorkspaceChanged,
    AuthFlowUpdated,
    ChatCreated,
    ChatUpdated,
    ChatDeleted,
    MessageCreated,
    MessageUpdated,
    MessageDeleted,
    MessageDeliveryChanged,
    ChatTurnFailed,
    ApprovalUpdated,
    AttachmentStateChanged,
    NotificationCreated,
    NotificationsUpdated,
    PreferencesUpdated,
    ProfileUpdated,
    ProjectChanged,
    ProjectWorkspaceUpdated,
    DomainCollectionUpdated,
    SynchronizationCompleted,
    TopicAccessLost,
    CommandFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomainEventEnvelope {
    pub event_id: String,
    pub seq: u64,
    pub timestamp_ms: u64,
    pub event_type: DomainEventType,
    pub account_id: Option<String>,
    pub org_id: Option<String>,
    pub correlation_command_id: Option<String>,
    pub payload: DomainEvent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DomainEvent {
    EngineStateChanged {
        state: EngineState,
    },
    UserAuthenticated {
        user_id: String,
        org_id: Option<String>,
    },
    UserLoggedOut {
        reason: SignOutReason,
    },
    AccountChanged {
        account_id: Option<String>,
        org_id: Option<String>,
    },
    WorkspaceChanged {
        org_id: Option<String>,
    },
    AuthFlowUpdated {
        step: String,
        error: Option<CoreError>,
    },
    ChatCreated {
        session_id: String,
    },
    ChatUpdated {
        session_id: String,
    },
    ChatDeleted {
        session_id: String,
    },
    MessageCreated {
        session_id: String,
        message_id: String,
        local_id: Option<String>,
    },
    MessageUpdated {
        session_id: String,
        message_id: String,
    },
    MessageDeleted {
        session_id: String,
        message_id: String,
    },
    MessageDeliveryChanged {
        session_id: String,
        outbox_id: String,
        local_id: Option<String>,
        server_message_id: Option<String>,
        status: MessageDeliveryStatus,
        error: Option<CoreError>,
    },
    ChatTurnFailed {
        session_id: String,
        turn_job_id: String,
        error: CoreError,
    },
    ApprovalUpdated {
        session_id: String,
        approval_id: String,
        status: String,
    },
    AttachmentStateChanged {
        scope: String,
        local_id: String,
        state: String,
        server_id: Option<String>,
        error: Option<CoreError>,
    },
    NotificationCreated {
        notification_id: String,
    },
    NotificationsUpdated {
        unread_count: u64,
    },
    PreferencesUpdated,
    ProfileUpdated,
    ProjectChanged {
        project_id: String,
        action: String,
    },
    ProjectWorkspaceUpdated {
        project_id: String,
    },
    DomainCollectionUpdated {
        collection: String,
    },
    SynchronizationCompleted {
        scope: String,
        session_id: Option<String>,
    },
    TopicAccessLost {
        topic: String,
    },
    CommandFailed {
        command_id: String,
        command_name: String,
        error: CoreError,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CompanionCue {
    Idle,
    Working {
        session_id: String,
        activity: String,
        agent: Option<String>,
    },
    ApprovalNeeded {
        session_id: String,
        approval_id: String,
        title: String,
    },
    Done {
        session_id: String,
        title: String,
    },
    Error {
        session_id: String,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LiveNotification {
    ConnectionChanged {
        status: ConnectionStatus,
        attempt: u32,
        last_error: Option<String>,
    },
    ChatDelta {
        session_id: String,
        message_id: String,
        delta: String,
    },
    ChatThinkingDelta {
        session_id: String,
        message_id: String,
        delta: String,
        #[serde(default)]
        agent: Option<String>,
    },
    ChatPhase {
        session_id: String,
        phase: String,
        detail: Option<String>,
        #[serde(default)]
        subject: Option<String>,
        agent: Option<String>,
    },
    ChatDraftReset {
        session_id: String,
    },
    CompanionCueChanged {
        cue: CompanionCue,
    },
    Log {
        record: LogRecord,
    },
    TransportPayload {
        topic: String,
        event_kind: String,
        payload: Value,
    },
}
