//! Pure domain core for the Nomi client engine.
//!
//! Zero I/O, zero async runtime, zero database drivers, and zero FFI bindings live here.
//! All business validation, error classification, protocol parsing, diffing, and projections
//! execute deterministically in this crate.

pub mod command;
pub mod error;
pub mod event;
pub mod model;
pub mod reducer;
pub mod snapshot;

pub use command::{
    AttachmentScope, Command, CommandEnvelope, CommandOutcome, CommandResultData, DeviceDescriptor,
    MemorySort, NotificationFilter, RegenerateStyle, SessionQueryFilter, SyncScope, TrafficRange,
};
pub use error::{
    classify_http_error, classify_message_error, classify_network_error, clean_server_message,
    AuthErrorKind, ClassifiedError, ConflictCode, CoreError, EmailCodeError, EngineLifecycleState,
    ErrorKind, NetworkErrorKind, ValidationCode,
};
pub use event::{
    CompanionCue, ConnectionStatus, DomainEvent, DomainEventEnvelope, DomainEventType, EngineState,
    LiveNotification, LogLevel, LogRecord, MessageDeliveryStatus, SignOutReason,
};
pub use model::attachments::{
    compose_message_with_attachments, format_bytes, limit_for_mime, split_attachments,
    AttachmentKind, AttachmentPart, ParsedAttachment, SplitMessage, MAX_FILE_BYTES,
    MAX_VIDEO_BYTES,
};
pub use model::content_blocks::{
    group_thinking, is_status_only, parse_content_blocks, parse_reply_steps, phase_activity,
    standalone_suggestions, step_label, thought_of, tool_activity, ApprovalStatus, ContentBlock,
    FileAction, ReplyStep, ThreadEntry, TodoItem, TodoStatus,
};
pub use model::diff::{diff_stats, file_hunks, DiffHunk, DiffLine, DiffLineKind, DiffStats};
pub use reducer::{
    build_connectors, build_model_menu_groups, crew_by_activity, normalize_api_url,
    parse_amount_cents, project_state_of, resolve_plan_action, share_link_url, shift_year_month,
    table_list_columns, validate_username, web_url_for_api,
};
pub use snapshot::{
    AccountSnapshot, ApplicationSnapshot, AuthFlowSnapshot, AuthStep, ChatSnapshot, ChatsSnapshot,
    ConnectionSnapshot, ConnectionsSnapshot, ConnectorItem, HomeSnapshot, MemoriesSnapshot,
    MessagePageSnapshot, ModelMenuGroup, ModelMenuItem, ModelsSnapshot, MoneySnapshot,
    NotificationCounts, NotificationsSnapshot, PlanActionKind, PlanOptionView, PlanSnapshot,
    ProfileHeatmap, ProjectItemView, ProjectToolsSnapshot, ProjectWorkspaceSnapshot,
    ProjectedMessage, ProjectsSnapshot, RemindersSnapshot, SnapshotData, SnapshotQuery,
    SnapshotResponse, StagedAttachment, StagedAttachmentState,
};
