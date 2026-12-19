use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::command::{MemorySort, NotificationFilter, SessionQueryFilter, TrafficRange};
use crate::error::CoreError;
use crate::event::{CompanionCue, ConnectionStatus, EngineState, MessageDeliveryStatus};
use crate::model::attachments::ParsedAttachment;
use crate::model::content_blocks::{ContentBlock, ReplyStep};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SnapshotQuery {
    Application,
    Account,
    AuthFlow,
    Chats {
        filter: SessionQueryFilter,
        query: Option<String>,
    },
    Chat {
        session_id: String,
        limit: Option<u32>,
    },
    MessagesPage {
        session_id: String,
        before_cursor: Option<String>,
        limit: u32,
    },
    Connection,
    Notifications {
        filter: NotificationFilter,
        limit: Option<u32>,
    },
    NotificationCounts,
    Home,
    Money {
        month: String,
    },
    Reminders,
    Memories {
        query: Option<String>,
        sort: MemorySort,
    },
    Connections {
        query: Option<String>,
    },
    Models,
    Plan,
    Projects {
        query: Option<String>,
    },
    ProjectWorkspace {
        project_id: String,
    },
    ProjectTools {
        project_id: String,
        traffic_range: TrafficRange,
    },
    Attachments {
        scope: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotResponse {
    pub as_of_seq: u64,
    pub captured_at_ms: u64,
    pub data: SnapshotData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SnapshotData {
    Application { value: Box<ApplicationSnapshot> },
    Account { value: AccountSnapshot },
    AuthFlow { value: AuthFlowSnapshot },
    Chats { value: ChatsSnapshot },
    Chat { value: ChatSnapshot },
    MessagesPage { value: MessagePageSnapshot },
    Connection { value: ConnectionSnapshot },
    Notifications { value: NotificationsSnapshot },
    NotificationCounts { value: NotificationCounts },
    Home { value: HomeSnapshot },
    Money { value: MoneySnapshot },
    Reminders { value: RemindersSnapshot },
    Memories { value: MemoriesSnapshot },
    Connections { value: ConnectionsSnapshot },
    Models { value: ModelsSnapshot },
    Plan { value: PlanSnapshot },
    Projects { value: ProjectsSnapshot },
    ProjectWorkspace { value: ProjectWorkspaceSnapshot },
    ProjectTools { value: ProjectToolsSnapshot },
    Attachments { value: Vec<StagedAttachment> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationSnapshot {
    pub engine_state: EngineState,
    pub account: AccountSnapshot,
    pub auth_flow: AuthFlowSnapshot,
    pub connection: ConnectionSnapshot,
    pub notification_counts: NotificationCounts,
    pub companion_cue: CompanionCue,
    pub foreground_session_id: Option<String>,
    pub latest_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountSnapshot {
    pub user_id: Option<String>,
    pub email: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub active_org_id: Option<String>,
    pub workspaces: Vec<Value>,
    pub known_accounts: Vec<Value>,
    pub preferences: Value,
    pub profile: Option<Value>,
    pub heatmap: Vec<ProfileHeatmap>,
    pub usage: Option<Value>,
    pub needs_username: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileHeatmap {
    pub date: String,
    pub count: u32,
    pub intensity: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthStep {
    SignedOut,
    SigningIn,
    AwaitingEmailCode,
    AwaitingUsername,
    SignedIn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthFlowSnapshot {
    pub step: AuthStep,
    pub email_hint: Option<String>,
    pub masked_email: Option<String>,
    pub google_in_progress: bool,
    pub last_error: Option<CoreError>,
    pub resend_after_secs: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatsSnapshot {
    pub filter: SessionQueryFilter,
    pub sessions: Vec<Value>,
    pub active_agent_activities: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectedMessage {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub text: String,
    pub attachments: Vec<ParsedAttachment>,
    pub blocks: Vec<ContentBlock>,
    pub thinking: Vec<String>,
    pub thinking_only: bool,
    pub steps: Vec<ReplyStep>,
    pub suggestions: Vec<String>,
    pub status_only: bool,
    pub agent_display_name: Option<String>,
    pub agent_type: Option<String>,
    pub delivery_status: MessageDeliveryStatus,
    pub outbox_id: Option<String>,
    pub error: Option<CoreError>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub can_edit: bool,
    pub can_delete: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatSnapshot {
    pub session_id: String,
    pub session: Option<Value>,
    pub messages: Vec<ProjectedMessage>,
    pub streaming_draft_text: Option<String>,
    pub streaming_draft_phase: Option<String>,
    pub streaming_draft_agent: Option<String>,
    pub outbox: Vec<Value>,
    pub staged_attachments: Vec<StagedAttachment>,
    pub active_activities: Vec<Value>,
    pub has_more_older: bool,
    pub older_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessagePageSnapshot {
    pub session_id: String,
    pub messages: Vec<ProjectedMessage>,
    pub has_more_older: bool,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionSnapshot {
    pub status: ConnectionStatus,
    pub network_available: bool,
    pub reconnect_attempt: u32,
    pub last_error: Option<String>,
    pub watched_topics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotificationCounts {
    pub unread: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotificationsSnapshot {
    pub filter: NotificationFilter,
    pub items: Vec<Value>,
    pub counts: NotificationCounts,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HomeSnapshot {
    pub summary: Option<Value>,
    pub ordered_crew: Vec<Value>,
    pub staged_attachments: Vec<StagedAttachment>,
    pub last_updated_ms: Option<u64>,
    pub stale: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MoneySnapshot {
    pub month: String,
    pub summary: Option<Value>,
    pub last_updated_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemindersSnapshot {
    pub overview: Option<Value>,
    pub last_updated_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoriesSnapshot {
    pub items: Vec<Value>,
    pub query: Option<String>,
    pub sort: MemorySort,
    pub last_updated_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub agent: String,
    pub description: String,
    pub connected: bool,
    pub status_text: String,
    pub soon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectionsSnapshot {
    pub overview: Option<Value>,
    pub connectors: Vec<ConnectorItem>,
    pub filtered_connectors: Vec<ConnectorItem>,
    pub query: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMenuItem {
    pub id: String,
    pub label: String,
    pub provider: String,
    pub description: Option<String>,
    pub selected: bool,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMenuGroup {
    pub label: String,
    pub items: Vec<ModelMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelsSnapshot {
    pub overview: Option<Value>,
    pub groups: Vec<ModelMenuGroup>,
    pub selected_model_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanActionKind {
    Current,
    Upgrade,
    PaymentsClosed,
    JoinWaitlist,
    OnWaitlist,
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanOptionView {
    pub id: String,
    pub name: String,
    pub price_idr: Option<i64>,
    pub monthly_tokens: i64,
    pub is_default: bool,
    pub action: PlanActionKind,
    pub raw: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanSnapshot {
    pub brief: Option<Value>,
    pub overview: Option<Value>,
    pub options: Vec<PlanOptionView>,
    pub current_plan_id: Option<String>,
    pub checkout_available: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectItemView {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub state: String,
    pub raw: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectsSnapshot {
    pub items: Vec<ProjectItemView>,
    pub query: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectWorkspaceSnapshot {
    pub project_id: String,
    pub detail: Option<Value>,
    pub files: Vec<Value>,
    pub issues: Option<Value>,
    pub members: Option<Value>,
    pub deploy: Option<Value>,
    #[serde(default)]
    pub showcase: Option<Value>,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectToolsSnapshot {
    pub project_id: String,
    pub traffic_range: TrafficRange,
    pub domains: Vec<Value>,
    pub tables: Vec<Value>,
    pub relay: Option<Value>,
    pub traffic: Option<Value>,
    pub logs: Option<Value>,
    pub container: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StagedAttachmentState {
    Uploading,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedAttachment {
    pub local_id: String,
    pub scope: String,
    pub filename: String,
    pub mime_type: String,
    pub byte_len: u64,
    pub size_label: String,
    pub state: StagedAttachmentState,
    pub server_id: Option<String>,
    pub error: Option<CoreError>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{AttachmentScope, Command, CommandEnvelope};
    use crate::event::{DomainEvent, DomainEventEnvelope, DomainEventType};
    use crate::model::content_blocks::ContentBlock;

    #[test]
    fn tagged_enums_use_type_discriminator_and_round_trip() {
        let att_data = SnapshotData::Attachments {
            value: vec![StagedAttachment {
                local_id: "l1".into(),
                scope: "home".into(),
                filename: "note.txt".into(),
                mime_type: "text/plain".into(),
                byte_len: 12,
                size_label: "12 B".into(),
                state: StagedAttachmentState::Ready,
                server_id: Some("s1".into()),
                error: None,
            }],
        };
        let val = serde_json::to_value(&att_data).unwrap();
        assert_eq!(val["type"], "attachments");
        assert!(val["value"].is_array());
        assert_eq!(
            serde_json::from_value::<SnapshotData>(val).unwrap(),
            att_data
        );

        let cue = CompanionCue::Working {
            session_id: "s1".into(),
            activity: "thinking".into(),
            agent: None,
        };
        let cue_val = serde_json::to_value(&cue).unwrap();
        assert_eq!(cue_val["type"], "working");
        assert_eq!(
            serde_json::from_value::<CompanionCue>(cue_val).unwrap(),
            cue
        );

        let scope = AttachmentScope::Chat {
            session_id: "s1".into(),
        };
        let scope_val = serde_json::to_value(&scope).unwrap();
        assert_eq!(scope_val["type"], "chat");
        assert_eq!(
            serde_json::from_value::<AttachmentScope>(scope_val).unwrap(),
            scope
        );

        let block = ContentBlock::Reasoning {
            text: "checking".into(),
        };
        let block_val = serde_json::to_value(&block).unwrap();
        assert_eq!(block_val["type"], "reasoning");
        assert_eq!(
            serde_json::from_value::<ContentBlock>(block_val).unwrap(),
            block
        );

        let env = DomainEventEnvelope {
            event_id: "e1".into(),
            seq: 1,
            timestamp_ms: 42,
            event_type: DomainEventType::PreferencesUpdated,
            account_id: Some("u1".into()),
            org_id: None,
            correlation_command_id: Some("c1".into()),
            payload: DomainEvent::PreferencesUpdated,
        };
        let env_val = serde_json::to_value(&env).unwrap();
        assert_eq!(env_val["payload"]["type"], "preferences_updated");
        assert_eq!(
            serde_json::from_value::<DomainEventEnvelope>(env_val).unwrap(),
            env
        );

        let cmd = CommandEnvelope {
            command_id: "c1".into(),
            issued_at_ms: 99,
            expected_account_id: None,
            command: Command::BindChat {
                session_id: "s1".into(),
            },
        };
        let cmd_val = serde_json::to_value(&cmd).unwrap();
        assert_eq!(cmd_val["command"]["type"], "bind_chat");
        assert_eq!(
            serde_json::from_value::<CommandEnvelope>(cmd_val).unwrap(),
            cmd
        );

        let err = CoreError::PermissionError {
            user_message: "Not allowed.".into(),
        };
        let err_val = serde_json::to_value(&err).unwrap();
        assert_eq!(err_val["type"], "permission_error");
        assert_eq!(serde_json::from_value::<CoreError>(err_val).unwrap(), err);
    }
}
