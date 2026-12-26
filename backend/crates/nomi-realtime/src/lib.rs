pub mod gateway;
pub mod mqtt;
pub mod presence;

pub use gateway::{ClientFrame, ServerFrame, Topic};
pub use mqtt::{broker_options, user_topic, MqttError, MqttPublisher, MAX_PACKET_BYTES};
pub use presence::{device_client_id, offline_will, parse_presence_topic, presence_topic, valid_tab_id, PresenceState, PresenceUpdate, PRESENCE_FILTER};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nomi_llm::StreamEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum StreamEnvelope {
    /// `agent_session_id` is the agent whose model call it is, so agents working at once stream
    /// apart (absent from older senders).
    Delta {
        turn_job_id: Uuid,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_session_id: Option<Uuid>,
        event: StreamEvent,
    },
    TurnCompleted { turn_job_id: Uuid, message_id: Uuid },
    TurnFailed { turn_job_id: Uuid, error: String },
    AgentDelegationUpdated { delegation_id: Uuid },
    /// A brand-new message landed — the frontend fetches it and appends it to the conversation
    /// instead of refetching the whole thing.
    MessageCreated { message_id: Uuid },
    /// The chat got a new name (the person renamed it, or asked the crew to).
    SessionRenamed { title: String },
    /// The personality this chat replies in changed (set, reset or rolled back): the page reloads it.
    PersonalityChanged,
    /// An existing message's content_blocks changed in place (a todo list step flipped, an
    /// approval was decided) — the frontend fetches it and replaces its existing entry.
    MessageUpdated { message_id: Uuid },
    /// Messages left the chat: deleted with what went with them, replaced when a turn ran again
    /// (edited, or a reply asked for again), or a failed run's error cleared by a retry. Every
    /// device drops them.
    MessagesDeleted { message_ids: Vec<Uuid> },
    /// The whole chat was deleted: a device showing it leaves it.
    SessionDeleted,
    /// An agent's live status changed — thinking, calling a tool, writing a reply, or back to
    /// waiting. `detail` carries the tool name for `calling_tool`, `None` otherwise. Never sent
    /// for the default (chitchat) agent's turns, which have no real `agent_sessions` row.
    /// `agent_display_name` is who it is, named as their messages are (absent from older senders).
    AgentPhaseChanged {
        agent_session_id: Uuid,
        phase: String,
        detail: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_display_name: Option<String>,
        /// What a tool is working on (a file's path, a search's query), so a person watching sees
        /// "writing src/app.ts" rather than just the tool. Live only; not stored with the phase.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<String>,
        /// The model the agent is thinking on, with the "thinking" phase ("deepseek-flash").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    /// The crew is done with this chat for now: the chat's own copy of `UserEnvelope::ChatActivity`
    /// (same rules, same values), so a device showing the chat knows it finished, failed, or is
    /// waiting on the person (`waiting`: "question", "approval" or "connect").
    ChatSettled { outcome: String, waiting: Option<String>, agent: Option<String> },
    /// An `agent_sessions` row was created — an agent started working. Every field the admin
    /// command center needs to render a new table row is resolved once here (at spawn time,
    /// mirroring how `messages.agent_display_name` is resolved at insert time) so the dashboard
    /// never needs a follow-up lookup per event.
    AgentSessionStarted {
        agent_session_id: Uuid,
        session_id: Uuid,
        agent_type: String,
        agent_display_name: String,
        channel: String,
        sender_label: String,
    },
    /// An `agent_sessions` row was closed. `reason` is one of "completed" | "cancelled" |
    /// "expired", matching `agent_sessions.status`'s possible non-active values exactly.
    AgentSessionEnded { agent_session_id: Uuid, session_id: Uuid, reason: String },
    /// The chat's turn queue changed (an ask started running or was moved to the front).
    QueueChanged,
    /// Koda finished an ask in the preview and files changed: `files` are their paths, `tests`
    /// what the turn's recorded test run said (null when it ran none).
    AskBuilt { job_id: Uuid, files: Vec<String>, tests: Option<TestsOutcome> },
    /// The crew started making a file in this chat. `step` is what it is doing now; `started_at`
    /// is RFC 3339.
    #[serde(rename = "file_generating")]
    FileGenerating { file_id: Uuid, name: String, step: String, started_at: String },
    /// A file the crew made is ready. `rows` is the row count of a CSV or spreadsheet.
    #[serde(rename = "file_ready")]
    FileReady {
        file_id: Uuid,
        name: String,
        mime: String,
        size: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rows: Option<u64>,
        summary: String,
    },
    /// Making the file didn't finish.
    #[serde(rename = "file_failed")]
    FileFailed { file_id: Uuid, code: FileFailCode },
    /// Sora created or updated a design artifact (directions, preview, patch, or approval), so
    /// the Design Studio refreshes immediately mid-turn instead of waiting for the turn to end.
    DesignChanged { tool: String },
    /// What Sora added to one design of preview `version` since the last look, while she is still
    /// drawing it. `step` counts up from 1 per design; a part with an empty `path` is the whole
    /// artboard, so a device that joined late or missed a step waits for the next one of those.
    DesignDrawing {
        version: i32,
        direction_id: String,
        screen_id: String,
        step: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variables: Option<serde_json::Map<String, serde_json::Value>>,
        parts: Vec<DesignPart>,
    },
}

/// An element of an artboard and where it goes: child indexes from the artboard down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignPart {
    pub path: Vec<usize>,
    pub node: serde_json::Value,
}

/// Why a file the crew was making didn't get made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileFailCode {
    /// It couldn't be written or stored.
    WriteFailed,
    /// The person stopped the crew first.
    Stopped,
}

/// How a turn's test run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestsOutcome {
    Passed,
    Failed,
}

/// Events on `user/{id}/stream`: what a person's apps hear about that isn't tied to a chat they
/// have open — the inbox, and replies that landed in any of their chats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum UserEvent {
    NotificationCreated {
        notification_id: Uuid,
        /// The inbox category (`quota`, `deploy`, ...). On the wire it is `category`, because `kind` is the event tag.
        #[serde(rename = "category")]
        kind: String,
        title: String,
        body: String,
        link: Option<String>,
    },
    ChatReply { session_id: Uuid, message_id: Uuid, preview: String },
}

/// What goes to everything a person has open (`user/{user_id}/activity`), whichever chat they're
/// looking at: the app subscribes once while it's open (see `user_topic`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum UserEnvelope {
    /// The crew is done with a chat for now: it finished, failed, or is waiting on the person
    /// (`waiting`: "question", "approval" or "connect"). `project_id` is set for a project's chat.
    ChatActivity {
        session_id: Uuid,
        title: Option<String>,
        project_id: Option<Uuid>,
        /// "done", "failed" or "waiting".
        outcome: String,
        waiting: Option<String>,
        /// Who answered last.
        agent: Option<String>,
    },
    /// Something new was said in one of the person's chats from one of their devices (the
    /// message itself goes to the chat's own topic): their other devices move that chat to the
    /// top of their chat lists. `project_id` is set for a project's chat.
    ChatUpdated { session_id: Uuid, project_id: Option<Uuid>, title: Option<String> },
    /// One of the person's chats was deleted, on any device: every device drops it from its list.
    ChatDeleted { session_id: Uuid },
    /// Messages left one of the person's chats (see `StreamEnvelope::MessagesDeleted`): every
    /// device drops them, whichever chat it has open.
    MessagesDeleted { session_id: Uuid, message_ids: Vec<Uuid> },
    /// A message in one of the person's chats changed in place: every device fetches it again.
    MessageUpdated { session_id: Uuid, message_id: Uuid },
    /// One of the person's devices came on, went to the background, or went off. `last_seen_at`
    /// is RFC 3339.
    DevicePresence { device_id: Uuid, presence: PresenceState, last_seen_at: String },
    /// One of the person's devices was signed out from another: that device signs itself out.
    DeviceSignedOut { device_id: Uuid },
}

#[cfg(test)]
mod file_event_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_file_being_made_is_announced_with_its_step() {
        let file_id = Uuid::nil();
        let event = StreamEnvelope::FileGenerating { file_id, name: "may.csv".into(), step: "writing rows".into(), started_at: "2026-11-18T10:00:00Z".into() };
        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            json!({ "kind": "file_generating", "file_id": file_id, "name": "may.csv", "step": "writing rows", "started_at": "2026-11-18T10:00:00Z" })
        );
    }

    #[test]
    fn a_finished_file_carries_its_size_summary_and_optional_rows() {
        let file_id = Uuid::nil();
        let event = StreamEnvelope::FileReady { file_id, name: "may.csv".into(), mime: "text/csv".into(), size: 42, rows: Some(3), summary: "May spending".into() };
        let value = serde_json::to_value(&event).unwrap();
        assert_eq!(value["kind"], "file_ready");
        assert_eq!(value["rows"], 3);
        assert_eq!(value["size"], 42);
        let no_rows = StreamEnvelope::FileReady { file_id, name: "a.md".into(), mime: "text/markdown".into(), size: 1, rows: None, summary: "x".into() };
        assert!(serde_json::to_value(&no_rows).unwrap().get("rows").is_none());
        let back: StreamEnvelope = serde_json::from_value(value).unwrap();
        assert_eq!(back, event);
    }

    #[test]
    fn a_failed_file_says_why_in_a_code() {
        let file_id = Uuid::nil();
        let event = StreamEnvelope::FileFailed { file_id, code: FileFailCode::WriteFailed };
        assert_eq!(serde_json::to_value(&event).unwrap(), json!({ "kind": "file_failed", "file_id": file_id, "code": "write_failed" }));
        assert_eq!(serde_json::to_value(FileFailCode::Stopped).unwrap(), json!("stopped"));
    }
}
