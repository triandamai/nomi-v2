use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::build::{BuiltPage, PlanParts};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Done,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub text: String,
    pub status: TodoStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableVariant {
    Data,
    Comparison,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    /// The user stopped the agent before deciding (see `nomi-agent-supervisor`'s stop).
    Cancelled,
}

/// What a failed run's Try again button reruns (see `ContentBlock::RunFailed`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "target", rename_all = "snake_case")]
pub enum RetryTarget {
    /// The chat turn that failed: queued again with the same message.
    Turn { turn_job_id: Uuid },
    /// A specialist's background run (a build, a plan): handed to it again with the same task.
    Delegation { delegation_id: Uuid },
    /// A turn with no job of its own (resuming after an approval): the person's latest message again.
    LastMessage,
}

/// One question an agent asks with `ask_user`, with ready answers to tap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Question {
    #[serde(default)]
    pub id: Option<String>,
    pub question: String,
    #[serde(default)]
    pub options: Vec<QuestionOption>,
    /// Several options can be picked together.
    #[serde(default)]
    pub multiple: bool,
    /// A line under the question saying why it is asked ("You and Sari, from Jakarta.").
    #[serde(default)]
    pub helper: Option<String>,
    #[serde(default)]
    pub answer: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionOption {
    pub label: String,
    /// A line on what this option means (a design direction's look, a feature's scope).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The answer the agent suggests: picked to start, and what Skip takes.
    #[serde(default)]
    pub recommended: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PictureState {
    Waiting,
    Made,
    Failed,
}

impl PictureState {
    pub fn as_str(self) -> &'static str {
        match self {
            PictureState::Waiting => "waiting",
            PictureState::Made => "made",
            PictureState::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppPicture {
    pub path: String,
    pub alt: String,
    pub shape: String,
    pub state: PictureState,
}

/// One file of a [`ContentBlock::FileWrites`] batch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileWriteEntry {
    pub path: String,
    pub content: String,
    pub previous_content: Option<String>,
}

/// Structured widget data attached to a chat message alongside its plain-text `content` fallback
/// (see `messages.content_blocks`). Named `ContentBlock` to match the design spec; callers that
/// also need `nomi_llm::ContentBlock` (a different type — LLM message content, not chat-UI
/// widgets) in the same scope should import this one aliased, e.g.
/// `use nomi_agent_core::ContentBlock as RichBlock;` (see `engine.rs`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContentBlock {
    FileWrite {
        project_id: Uuid,
        path: String,
        content: String,
        previous_content: Option<String>,
    },
    /// Several files written by one call: each one is shown, not only the first.
    FileWrites {
        project_id: Uuid,
        files: Vec<FileWriteEntry>,
    },
    FileDelete {
        project_id: Uuid,
        path: String,
        /// The file's content before it was deleted (absent on older messages).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        previous_content: Option<String>,
    },
    TodoList {
        items: Vec<TodoItem>,
    },
    Table {
        variant: TableVariant,
        columns: Vec<TableColumn>,
        rows: Vec<Value>,
        /// What the table is, one line ("Query results"); older tables have none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Where its rows came from, one line ("12 rows from the preview database").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
    ApprovalRequest {
        id: Uuid,
        tool_name: String,
        description: String,
        input: Value,
        status: ApprovalStatus,
        decided_at: Option<DateTime<Utc>>,
        /// The model's call this card is about, so the result finds its card once the batch runs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool_use_id: Option<String>,
        /// The person changed the input before approving; `input` is what ran.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        edited: bool,
        /// Where what the tool did can be seen (the sent mail), when it returned one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        result_url: Option<String>,
        /// What "don't ask again" was kept as: `{ "scope": "recipient", "value": ... }` or `{ "scope": "tool" }`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remembered: Option<Value>,
    },
    /// Questions an agent needs answered before it carries on, each with options to tap and room
    /// for the person's own answer. Their reply is an ordinary message.
    Questions {
        intro: Option<String>,
        #[serde(default = "stops_the_crew")]
        blocking: bool,
        questions: Vec<Question>,
    },
    Plan {
        plan_id: Uuid,
        agent_session_id: Uuid,
        title: String,
        version: i32,
        #[serde(default)]
        parts: Option<PlanParts>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        started: bool,
    },
    BuildReady {
        version: i64,
        first: bool,
        pages: Vec<BuiltPage>,
        left_out: Vec<String>,
        problems: Vec<String>,
    },
    /// The model's own thinking before it acted or replied. The chat shows it collapsed, folded
    /// into the agent's next reply.
    Reasoning {
        text: String,
    },
    /// Something the crew said out loud (the `speak` tool): a player for the recording, and its
    /// words. `url` is the app path the audio is served at.
    Voice {
        url: String,
        text: String,
        voice: Option<String>,
    },
    /// A reminder going off (posted by the Reminders agent's worker), with Done / Snooze.
    Reminder {
        reminder_id: Uuid,
        title: String,
        notes: Option<String>,
        due_at: DateTime<Utc>,
        recurrence: Option<String>,
    },
    /// The Workspace agent needs the user's own Google account: a card with a Connect button.
    /// `services` are the ones the request needs; `reason` is "not_connected" or
    /// "service_not_allowed".
    WorkspaceConnect {
        reason: String,
        services: Vec<String>,
        /// Who needs it, so the card can say so; older cards have none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_type: Option<String>,
    },
    /// A connector (Connections) the request needs isn't connected, or its key stopped working:
    /// a card linking to its setup page. `connector` is its id ("hevy"); `reason` is
    /// "not_connected" or "key_rejected".
    ConnectorConnect {
        connector: String,
        reason: String,
        /// Who needs it, so the card can say so; older cards have none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent_type: Option<String>,
    },
    /// The person's allowance on Nomi's models ran out, so this reply couldn't be written: a card
    /// saying so, with where to go next (their own key, or a bigger plan).
    QuotaNotice {
        /// "used_up".
        reason: String,
    },
    /// What the person might want next, when the crew finished (see `crate::suggestions`):
    /// buttons that send their text as the person's next message.
    Suggestions {
        items: Vec<String>,
    },
    /// Something stopped the crew (the provider failed, a turn ran too long, a build broke): an
    /// error bubble instead of plain text, with a Try again button when `retry` says what to rerun.
    RunFailed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry: Option<RetryTarget>,
        /// What kind of failure ("content_filter", "out_of_credits", "rate_limited"…). Named
        /// `failure_kind` because `kind` is the block's own tag.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failure_kind: Option<String>,
        /// The HTTP status the provider answered with.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        status: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider: Option<String>,
        /// What the provider said, to quote.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider_message: Option<String>,
        /// The model that was asked, when the failing turn knew it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    /// The older part of the chat, summarised by the person's request ("Summarise and continue"):
    /// the message's text is the summary; `replaced` is how many messages it stands in for.
    Summary {
        replaced: u32,
    },
    /// A request to build something moved to its own project chat: a card linking to it.
    ProjectLink {
        project_id: Uuid,
        session_id: Uuid,
        name: String,
        /// What kind of project it is: `web`, `presentation` or `video` (older cards were all web).
        #[serde(default = "web_project")]
        project_type: String,
    },
    /// What a stop stopped, task by task (the supervisor's reply to "stop").
    Stopped {
        tasks: Vec<StoppedTask>,
    },
    /// An image Sora made for the chat (`generate_image`): `url` is the app path it is served at to
    /// the people who can open the chat, with its shape, its size, the model and what it cost.
    Image {
        url: String,
        aspect: String,
        size: String,
        model: String,
        usd: f64,
    },
    AppPictures {
        project_id: Uuid,
        batch_id: Uuid,
        pictures: Vec<AppPicture>,
    },
    /// A view (a list, a timeline, a chart, a form…; see `crate::views`), from the `show` tool or
    /// an agent's own tool. Stored flat: `{"kind": "view", "view": "timeline", "events": [...]}`.
    View(crate::views::View),
}

fn stops_the_crew() -> bool {
    true
}

fn web_project() -> String {
    "web".to_string()
}

/// One thing a stop ended: `stopped` part-way, or `waiting` (it never started).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoppedTask {
    /// The agent type that had it (`money`, `coding`, `chitchat`…).
    pub agent: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub state: String,
    /// The hand-off this was, so discarding the stop can clear its partial result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delegation_id: Option<Uuid>,
    /// The background task this was, likewise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_task_id: Option<Uuid>,
}

/// A media attachment (such as a rendered PNG screenshot) returned by a tool for the model to
/// inspect visually in the next turn. Never stored in `messages.content_blocks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolMedia {
    pub media_type: String,
    /// Base64-encoded bytes.
    pub data: String,
    pub name: String,
}

impl ToolOutcome {
    /// A tool's result shown as a view, with the view's plain text as the message's text.
    pub fn view(view: crate::views::View) -> Self {
        Self { display_text: view.plain_text(), block: Some(ContentBlock::View(view.trimmed())), media: Vec::new() }
    }
}

/// What `SubAgent::execute_tool` returns on success — `display_text` is the plain-text mirror
/// stored in `messages.content` (and used for anything that reads `content` directly: search,
/// memory extraction, notifications); `block` is the structured widget, when this call warrants
/// one. Most tools return `block: None`. `media` carries optional images for the model to see.
#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub display_text: String,
    pub block: Option<ContentBlock>,
    pub media: Vec<ToolMedia>,
}

impl ToolOutcome {
    /// Convenience for the common case (no block) — most agents' tools just wrap their existing
    /// return string in this.
    pub fn text(display_text: impl Into<String>) -> Self {
        Self { display_text: display_text.into(), block: None, media: Vec::new() }
    }

    /// Attaches one or more media items (e.g. PNG screenshots) for the model to inspect.
    pub fn with_media(mut self, media: Vec<ToolMedia>) -> Self {
        self.media = media;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_project_card_is_a_web_project() {
        let old = serde_json::json!({"kind": "project_link", "project_id": Uuid::nil(), "session_id": Uuid::nil(), "name": "Bakery"});
        let ContentBlock::ProjectLink { project_type, .. } = serde_json::from_value(old).unwrap() else { panic!() };
        assert_eq!(project_type, "web");
    }

    #[test]
    fn an_image_is_shown_by_its_app_address_with_what_made_it() {
        let block = ContentBlock::Image { url: "/design-images/c/a.jpg".into(), aspect: "4:5".into(), size: "2K".into(), model: "gemini".into(), usd: 0.04 };
        let out = serde_json::to_value(&block).unwrap();
        assert_eq!(out, serde_json::json!({"kind": "image", "url": "/design-images/c/a.jpg", "aspect": "4:5", "size": "2K", "model": "gemini", "usd": 0.04}));
        assert_eq!(serde_json::from_value::<ContentBlock>(out).unwrap(), block);
    }

    #[test]
    fn questions_carry_a_recommended_option_and_a_helper_line() {
        let block: ContentBlock = serde_json::from_value(serde_json::json!({
            "kind": "questions",
            "questions": [{"question": "Which days?", "helper": "You and Sari, from Jakarta.",
                           "options": [{"label": "1-2 Nov", "recommended": true}, {"label": "8-9 Nov"}]}]
        }))
        .unwrap();
        let ContentBlock::Questions { questions, .. } = &block else { panic!() };
        assert_eq!(questions[0].helper.as_deref(), Some("You and Sari, from Jakarta."));
        assert!(questions[0].options[0].recommended && !questions[0].options[1].recommended);
        let out = serde_json::to_value(&block).unwrap();
        assert_eq!(out["questions"][0]["options"][0]["recommended"], true);
        assert_eq!(out["questions"][0]["options"][1]["recommended"], false);
    }

    #[test]
    fn old_questions_without_the_new_fields_still_parse_and_default() {
        let block: ContentBlock = serde_json::from_value(serde_json::json!({
            "kind": "questions", "intro": null,
            "questions": [{"question": "When?", "options": [{"label": "Today", "detail": null}], "multiple": false}]
        }))
        .unwrap();
        let out = serde_json::to_value(&block).unwrap();
        assert_eq!(out["questions"][0]["helper"], serde_json::Value::Null);
        assert_eq!(out["questions"][0]["options"][0]["recommended"], false);
    }

    #[test]
    fn a_run_failed_block_carries_the_providers_details_and_old_ones_still_parse() {
        let old: ContentBlock = serde_json::from_value(serde_json::json!({"kind": "run_failed"})).unwrap();
        assert_eq!(serde_json::to_value(&old).unwrap(), serde_json::json!({"kind": "run_failed"}));
        let rich: ContentBlock = serde_json::from_value(serde_json::json!({
            "kind": "run_failed", "failure_kind": "content_filter", "status": 400, "provider": "openai",
            "provider_message": "filtered", "model": "gpt-x"
        }))
        .unwrap();
        let ContentBlock::RunFailed { failure_kind, status, provider, provider_message, model, .. } = rich else { panic!() };
        assert_eq!((failure_kind.as_deref(), status, provider.as_deref(), provider_message.as_deref(), model.as_deref()), (Some("content_filter"), Some(400), Some("openai"), Some("filtered"), Some("gpt-x")));
    }

    #[test]
    fn file_write_serializes_with_a_kind_tag_and_snake_case_fields() {
        let block = ContentBlock::FileWrite {
            project_id: uuid::Uuid::nil(),
            path: "index.html".to_string(),
            content: "<h1>hi</h1>".to_string(),
            previous_content: Some("<h1>old</h1>".to_string()),
        };
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json["kind"], "file_write");
        assert_eq!(json["path"], "index.html");
        assert_eq!(json["previous_content"], "<h1>old</h1>");
    }

    #[test]
    fn file_write_with_no_previous_content_serializes_previous_content_as_null() {
        let block = ContentBlock::FileWrite {
            project_id: uuid::Uuid::nil(),
            path: "new.js".to_string(),
            content: "x".to_string(),
            previous_content: None,
        };
        let json = serde_json::to_value(&block).unwrap();
        assert!(json["previous_content"].is_null());
    }

    #[test]
    fn todo_status_serializes_as_snake_case_strings() {
        assert_eq!(serde_json::to_value(TodoStatus::InProgress).unwrap(), "in_progress");
        assert_eq!(serde_json::to_value(TodoStatus::Done).unwrap(), "done");
    }

    #[test]
    fn approval_request_round_trips_through_json() {
        let block = ContentBlock::ApprovalRequest {
            id: uuid::Uuid::nil(),
            tool_name: "delete_file".to_string(),
            description: "Delete src/old.js".to_string(),
            input: serde_json::json!({"path": "src/old.js"}),
            status: ApprovalStatus::Pending,
            decided_at: None,
            tool_use_id: None,
            edited: false,
            result_url: None,
            remembered: None,
        };
        let json = serde_json::to_string(&block).unwrap();
        let parsed: ContentBlock = serde_json::from_str(&json).unwrap();
        assert_eq!(block, parsed);
    }

    #[test]
    fn an_old_approval_block_parses_and_new_fields_stay_out_when_unset() {
        let block: ContentBlock = serde_json::from_value(serde_json::json!({
            "kind": "approval_request", "id": uuid::Uuid::nil(), "tool_name": "gmail.send", "description": "Send",
            "input": {}, "status": "approved", "decided_at": null
        }))
        .unwrap();
        let json = serde_json::to_value(&block).unwrap();
        assert!(json.get("result_url").is_none() && json.get("edited").is_none() && json.get("remembered").is_none());
        let ContentBlock::ApprovalRequest { edited, .. } = block else { panic!() };
        assert!(!edited);
    }

    #[test]
    fn plan_serializes_with_a_kind_tag_and_snake_case_fields() {
        let block = ContentBlock::Plan {
            plan_id: uuid::Uuid::nil(),
            agent_session_id: uuid::Uuid::nil(),
            title: "Build the login page".to_string(),
            version: 2,
            parts: None,
            started: false,
        };
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json["kind"], "plan");
        assert_eq!(json["title"], "Build the login page");
        assert_eq!(json["version"], 2);
    }

    #[test]
    fn a_table_carries_its_title_and_source_and_older_tables_still_read() {
        let block = ContentBlock::Table {
            variant: TableVariant::Data,
            columns: vec![TableColumn { key: "a".into(), label: "A".into() }],
            rows: vec![serde_json::json!({"a": 1})],
            title: Some("Query results".into()),
            source: Some("1 row".into()),
        };
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json["title"], "Query results");
        assert_eq!(json["source"], "1 row");

        let older: ContentBlock = serde_json::from_value(serde_json::json!({"kind": "table", "variant": "data", "columns": [], "rows": []})).unwrap();
        assert!(matches!(older, ContentBlock::Table { title: None, source: None, .. }));
    }

    #[test]
    fn a_connect_card_names_who_needs_it_and_older_cards_still_read() {
        let block = ContentBlock::ConnectorConnect { connector: "hevy".into(), reason: "not_connected".into(), agent_type: Some("health".into()) };
        assert_eq!(serde_json::to_value(&block).unwrap()["agent_type"], "health");

        let older: ContentBlock = serde_json::from_value(serde_json::json!({"kind": "workspace_connect", "reason": "not_connected", "services": ["gmail"]})).unwrap();
        assert!(matches!(older, ContentBlock::WorkspaceConnect { agent_type: None, .. }));
        let none = ContentBlock::WorkspaceConnect { reason: "not_connected".into(), services: vec![], agent_type: None };
        assert!(serde_json::to_value(&none).unwrap().get("agent_type").is_none());
    }
}
