//! The Nomi client engine.
//!
//! All domain logic, validation, SQLite persistence, transactional outbox, networking, auth,
//! realtime sync, background workers, and snapshot projections live here.

mod client;
mod config;
mod device;
mod engine;
mod error;
mod event;
mod event_broker;
mod logging;
mod network;
mod services;
mod storage;
mod sync;
#[cfg(test)]
mod test_support;
mod workers;

pub use client::{Diagnostics, NomiSdk};
pub use config::{LogLevel, SdkConfig, DEFAULT_EVENT_BUFFER_CAPACITY};
pub use device::DeviceInfo;
pub use engine::ChatCoreEngine;
pub use error::{ClassifiedError, EmailCodeError, ErrorKind, NomiError};
pub use event::{EventSubscription, LogRecord, SdkEvent, SdkState};
pub use event_broker::{
    DomainEventSubscription, EventBatch, EventBroker, EventStreamItem, LiveBatch, LiveBroker,
    LiveFilter, LiveSubscription,
};
pub use network::auth::{
    CredentialStore, Credentials, GoogleSignInChallenge, Profile, ProfileDayActivity, ProfileStats,
    SignInResult, SignOutReason, SignedInUser, VerificationInfo,
};
pub use network::events::RealtimeEvent;
pub use network::google_loopback::DesktopGoogleAuthFlow;
pub use network::realtime::{ConnectionState, TopicWatch};
pub use nomi_core::{
    build_connectors, build_model_menu_groups, classify_http_error, classify_message_error,
    classify_network_error, clean_server_message, compose_message_with_attachments,
    crew_by_activity, diff_stats, file_hunks, format_bytes, group_thinking, is_status_only,
    limit_for_mime, normalize_api_url, parse_amount_cents, parse_content_blocks, parse_reply_steps,
    phase_activity, project_state_of, resolve_plan_action, share_link_url, shift_year_month,
    split_attachments, standalone_suggestions, step_label, table_list_columns, thought_of,
    tool_activity, validate_username, web_url_for_api, AccountSnapshot, ApplicationSnapshot,
    ApprovalStatus, AttachmentKind, AttachmentPart, AttachmentScope, AuthErrorKind,
    AuthFlowSnapshot, AuthStep, ChatSnapshot, ChatsSnapshot, Command, CommandEnvelope,
    CommandOutcome, CommandResultData, CompanionCue, ConflictCode, ConnectionSnapshot,
    ConnectionStatus, ConnectionsSnapshot, ConnectorItem, ContentBlock, CoreError,
    DeviceDescriptor, DiffHunk, DiffLine, DiffLineKind, DiffStats, DomainEvent,
    DomainEventEnvelope, DomainEventType, EngineLifecycleState, EngineState, FileAction,
    HomeSnapshot, LiveNotification, MemoriesSnapshot, MemorySort, MessageDeliveryStatus,
    MessagePageSnapshot, ModelMenuGroup, ModelMenuItem, ModelsSnapshot, MoneySnapshot,
    NetworkErrorKind, NotificationCounts, NotificationFilter, NotificationsSnapshot,
    ParsedAttachment, PlanActionKind, PlanOptionView, PlanSnapshot, ProfileHeatmap,
    ProjectItemView, ProjectToolsSnapshot, ProjectWorkspaceSnapshot, ProjectedMessage,
    ProjectsSnapshot, RegenerateStyle, RemindersSnapshot, ReplyStep, SessionQueryFilter,
    SnapshotData, SnapshotQuery, SnapshotResponse, SplitMessage, StagedAttachment,
    StagedAttachmentState, SyncScope, ThreadEntry, TodoItem, TodoStatus, TrafficRange,
    ValidationCode, MAX_FILE_BYTES, MAX_VIDEO_BYTES,
};
pub use services::account::{
    ConnectionsOverview, CreatedProject, GoogleConnection, HealthConnection, Memory, PlanOption,
    PlansOverview, Project, UsageBrief, UsagePlan,
};
pub use services::attachments::AttachmentRef;
pub use services::home::{
    CrewMember, HomeSummary, OutItem, PlanItem, Preferences, PreferencesUpdate, ProfileUpdate,
    TodayItem,
};
pub use services::models::{
    LlmConnection, LlmProvider, ModelChoice, ModelGroup, ModelOption, ModelOptions,
    ModelVisibilityChange, UserModelOption, UserModelsOverview,
};
pub use services::money::{
    Budget, CategoryTotal, DayTotal, MoneySummary, NewTransaction, NewTransactionItem, Transaction,
    TransactionItem,
};
pub use services::orgs::{Workspace, WorkspaceList};
pub use services::project_tools::{
    ContainerUsage, DataSource, DatabaseTable, DomainChange, DomainCheck, DomainSuggestion,
    ProjectDomain, ProjectLogs, ProjectShowcase, ProjectTraffic, QueryResult, RelayColumn,
    RelayOverview, RelaySetup, RelayTable, TrafficBucket, TrafficCounters, TransferOrg,
};
pub use services::projects::{
    BackendSetup, DeployOverview, IssueCounts, NewProjectIssue, ProjectDetail, ProjectFile,
    ProjectIssue, ProjectIssues, ProjectMembers, ProjectPerson, ProjectPublish,
};
pub use services::reminders::{
    NewReminder, Reminder, ReminderAction, RemindersOverview, ScheduledTask,
};
pub use services::shares::ShareLink;
pub use storage::models::{
    AgentActivity, DatabaseStatus, Draft, Message, MessageCursor, MessagePage, NotificationItem,
    OutboxEntry, OutboxOperation, OutboxState, Session, SessionFilter,
};
pub use storage::observation::{
    AgentActivityObservation, DraftObservation, DraftState, MessagesObservation,
    NotificationsObservation, OutboxObservation, SessionsObservation, UnreadCountObservation,
};
pub use storage::AccountStore;
pub use sync::ChatBinding;

pub fn sdk_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

pub fn realtime_topic(raw: String) -> Result<String, NomiError> {
    network::realtime::normalize_topic(&raw)
}

pub fn decode_realtime_event(topic: String, payload_json: String) -> RealtimeEvent {
    match serde_json::from_str(&payload_json) {
        Ok(payload) => network::events::decode(&topic, &payload),
        Err(_) => RealtimeEvent::Unknown {
            kind: None,
            payload_json,
        },
    }
}

pub fn default_sdk_config(base_url: String, data_dir: String) -> SdkConfig {
    SdkConfig {
        base_url,
        data_dir,
        log_level: LogLevel::Info,
        event_buffer_capacity: DEFAULT_EVENT_BUFFER_CAPACITY,
    }
}
