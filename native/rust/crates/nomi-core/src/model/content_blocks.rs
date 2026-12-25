use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::attachments::SplitMessage;

const ROLE_ASSISTANT: &str = "assistant";
const LEGACY_THOUGHT_PREFIX: &str = "🧠 ";
const TOOL_DELEGATE: &str = "delegate_to_agent";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    Cancelled,
}

impl ApprovalStatus {
    fn from_wire(wire: &str) -> Option<Self> {
        match wire {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "denied" => Some(Self::Denied),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Done,
}

impl TodoStatus {
    fn from_wire(wire: Option<&str>) -> Self {
        match wire {
            Some("in_progress") => Self::InProgress,
            Some("done") => Self::Done,
            _ => Self::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub text: String,
    pub status: TodoStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileAction {
    Created,
    Updated,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Approval {
        id: String,
        tool_name: String,
        description: String,
        status: ApprovalStatus,
    },
    TodoList {
        items: Vec<TodoItem>,
    },
    Plan {
        plan_id: String,
        agent_session_id: String,
        title: String,
        version: i64,
    },
    FileChange {
        path: String,
        action: FileAction,
        content: Option<String>,
        previous_content: Option<String>,
    },
    Reasoning {
        text: String,
    },
    View {
        view_name: String,
        payload: Value,
    },
    Questions {
        payload: Value,
    },
    Notice {
        text: Option<String>,
    },
    BuildReady {
        version: i64,
        first: bool,
        pages: Vec<String>,
        left_out: Vec<String>,
        problems: Vec<String>,
    },
    RunFailed,
    Unknown {
        raw_kind: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplyStep {
    pub tool: String,
    pub detail: Option<String>,
    pub ok: bool,
    pub output: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThreadEntry {
    pub message_id: String,
    pub thinking: Vec<String>,
    pub thinking_only: bool,
}

pub fn parse_content_blocks(json: Option<&str>) -> Vec<ContentBlock> {
    let Some(raw) = json.map(str::trim).filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let mut blocks = Vec::new();
    for item in items {
        if let Value::Object(map) = item {
            blocks.extend(parse_single_block(&map));
        }
    }
    blocks
}

fn parse_single_block(block: &Map<String, Value>) -> Vec<ContentBlock> {
    let kind = str_field(block, "kind").unwrap_or("unknown");
    let parsed: Option<Vec<ContentBlock>> = match kind {
        "approval_request" => parse_approval(block).map(|b| vec![b]),
        "todo_list" => parse_todo_list(block).map(|b| vec![b]),
        "plan" => parse_plan(block).map(|b| vec![b]),
        "file_write" => parse_file_write(block).map(|b| vec![b]),
        "file_writes" => parse_file_writes(block),
        "file_delete" => str_field(block, "path").map(|path| {
            vec![ContentBlock::FileChange {
                path: path.to_owned(),
                action: FileAction::Deleted,
                content: None,
                previous_content: str_field(block, "previous_content").map(str::to_owned),
            }]
        }),
        "reasoning" => str_field(block, "text").map(|text| {
            vec![ContentBlock::Reasoning {
                text: text.to_owned(),
            }]
        }),
        "view" => str_field(block, "view").map(|view_name| {
            vec![ContentBlock::View {
                view_name: view_name.to_owned(),
                payload: Value::Object(block.clone()),
            }]
        }),
        "table" => {
            let mut normalized = block.clone();
            normalized.insert("view".to_owned(), Value::String("table".to_owned()));
            Some(vec![ContentBlock::View {
                view_name: "table".to_owned(),
                payload: Value::Object(normalized),
            }])
        }
        "suggestions" => {
            let mut normalized = block.clone();
            normalized.insert("view".to_owned(), Value::String("suggestions".to_owned()));
            Some(vec![ContentBlock::View {
                view_name: "suggestions".to_owned(),
                payload: Value::Object(normalized),
            }])
        }
        "questions" => {
            parse_questions(block).map(|payload| vec![ContentBlock::Questions { payload }])
        }
        "build_ready" => parse_build_ready(block).map(|b| vec![b]),
        "run_failed" => Some(vec![ContentBlock::RunFailed]),
        "summary" => Some(vec![ContentBlock::Notice { text: None }]),
        "project_event" => Some(vec![ContentBlock::Notice {
            text: str_field(block, "text").map(str::to_owned),
        }]),
        _ => None,
    };
    parsed.unwrap_or_else(|| {
        vec![ContentBlock::Unknown {
            raw_kind: kind.to_owned(),
        }]
    })
}

fn parse_approval(block: &Map<String, Value>) -> Option<ContentBlock> {
    let status = ApprovalStatus::from_wire(str_field(block, "status")?)?;
    Some(ContentBlock::Approval {
        id: str_field(block, "id")?.to_owned(),
        tool_name: str_field(block, "tool_name")?.to_owned(),
        description: str_field(block, "description")?.to_owned(),
        status,
    })
}

fn parse_todo_list(block: &Map<String, Value>) -> Option<ContentBlock> {
    let items_val = block.get("items")?.as_array()?;
    let mut items = Vec::with_capacity(items_val.len());
    for (idx, val) in items_val.iter().enumerate() {
        let Some(obj) = val.as_object() else {
            continue;
        };
        let Some(text) = str_field(obj, "text") else {
            continue;
        };
        let id = str_field(obj, "id")
            .map(str::to_owned)
            .unwrap_or_else(|| idx.to_string());
        let status = TodoStatus::from_wire(str_field(obj, "status"));
        items.push(TodoItem {
            id,
            text: text.to_owned(),
            status,
        });
    }
    Some(ContentBlock::TodoList { items })
}

fn parse_plan(block: &Map<String, Value>) -> Option<ContentBlock> {
    Some(ContentBlock::Plan {
        plan_id: str_field(block, "plan_id")?.to_owned(),
        agent_session_id: str_field(block, "agent_session_id")?.to_owned(),
        title: str_field(block, "title")?.to_owned(),
        version: block.get("version")?.as_i64()?,
    })
}

fn parse_file_write(block: &Map<String, Value>) -> Option<ContentBlock> {
    let path = str_field(block, "path")?.to_owned();
    let content = str_field(block, "content")?.to_owned();
    let previous_content = str_field(block, "previous_content").map(str::to_owned);
    let action = if previous_content.is_none() {
        FileAction::Created
    } else {
        FileAction::Updated
    };
    Some(ContentBlock::FileChange {
        path,
        action,
        content: Some(content),
        previous_content,
    })
}

fn parse_file_writes(block: &Map<String, Value>) -> Option<Vec<ContentBlock>> {
    let files = block.get("files")?.as_array()?;
    let mut parsed = Vec::with_capacity(files.len());
    for file in files {
        if let Some(obj) = file.as_object() {
            if let Some(change) = parse_file_write(obj) {
                parsed.push(change);
            }
        }
    }
    Some(parsed)
}

fn parse_build_ready(block: &Map<String, Value>) -> Option<ContentBlock> {
    let pages = block
        .get("pages")?
        .as_array()?
        .iter()
        .filter_map(|page| str_field(page.as_object()?, "name").map(str::to_owned))
        .collect();
    Some(ContentBlock::BuildReady {
        version: block.get("version").and_then(Value::as_i64)?,
        first: block.get("first").and_then(Value::as_bool).unwrap_or(false),
        pages,
        left_out: lines(block, "left_out"),
        problems: lines(block, "problems"),
    })
}

fn lines(block: &Map<String, Value>, key: &str) -> Vec<String> {
    block
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn parse_questions(block: &Map<String, Value>) -> Option<Value> {
    let questions = block.get("questions")?.as_array()?;
    let mut normalized = Vec::new();
    for entry in questions {
        let Some(obj) = entry.as_object() else {
            continue;
        };
        let Some(question) = str_field(obj, "question") else {
            continue;
        };
        let options: Vec<Value> = obj
            .get("options")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|opt| {
                        let o = opt.as_object()?;
                        let label = str_field(o, "label")?;
                        Some(serde_json::json!({
                            "label": label,
                            "detail": str_field(o, "detail"),
                        }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let multiple = obj
            .get("multiple")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        normalized.push(serde_json::json!({
            "question": question,
            "options": options,
            "multiple": multiple,
        }));
    }
    Some(serde_json::json!({
        "intro": str_field(block, "intro"),
        "questions": normalized,
    }))
}

pub fn parse_reply_steps(json: Option<&str>) -> Vec<ReplyStep> {
    let Some(raw) = json.map(str::trim).filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|item| {
            let obj = item.as_object()?;
            let tool = str_field(obj, "tool")?.to_owned();
            let detail = str_field(obj, "detail").map(str::to_owned);
            let ok = obj.get("ok").and_then(Value::as_bool).unwrap_or(true);
            let output = str_field(obj, "output").map(str::to_owned);
            Some(ReplyStep {
                tool,
                detail,
                ok,
                output,
            })
        })
        .collect()
}

pub fn thought_of(role: &str, content: &str, content_json: Option<&str>) -> Option<String> {
    if role != ROLE_ASSISTANT {
        return None;
    }
    let blocks = parse_content_blocks(content_json);
    if let Some(ContentBlock::Reasoning { text }) = blocks.first() {
        return Some(text.clone());
    }
    if content_json.map(str::trim).unwrap_or("").is_empty() {
        if let Some(rest) = content.strip_prefix(LEGACY_THOUGHT_PREFIX) {
            return Some(rest.to_owned());
        }
    }
    None
}

/// Folds assistant reasoning messages into the reply they preceded per agent.
pub fn group_thinking<'a, I>(messages: I) -> Vec<ThreadEntry>
where
    I: IntoIterator<
        Item = (
            &'a str,
            &'a str,
            &'a str,
            Option<&'a str>,
            Option<&'a str>,
            i64,
        ),
    >,
{
    let mut entries: Vec<(ThreadEntry, i64)> = Vec::new();
    let mut pending: Vec<(Option<String>, String, i64, Vec<String>)> = Vec::new();

    for (id, role, content, content_json, agent_name, created_at) in messages {
        if let Some(thought) = thought_of(role, content, content_json) {
            let key = agent_name.map(str::to_owned);
            if let Some(bucket) = pending.iter_mut().find(|(k, _, _, _)| *k == key) {
                bucket.3.push(thought);
            } else {
                pending.push((key, id.to_owned(), created_at, vec![thought]));
            }
            continue;
        }
        let thinking = if role == ROLE_ASSISTANT {
            let key = agent_name.map(str::to_owned);
            if let Some(pos) = pending.iter().position(|(k, _, _, _)| *k == key) {
                pending.remove(pos).3
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        entries.push((
            ThreadEntry {
                message_id: id.to_owned(),
                thinking,
                thinking_only: false,
            },
            created_at,
        ));
    }

    for (_agent, first_id, first_ts, steps) in pending {
        let insert_at = entries
            .iter()
            .position(|(_, ts)| *ts > first_ts)
            .unwrap_or(entries.len());
        entries.insert(
            insert_at,
            (
                ThreadEntry {
                    message_id: first_id,
                    thinking: steps,
                    thinking_only: true,
                },
                first_ts,
            ),
        );
    }

    entries.into_iter().map(|(e, _)| e).collect()
}

pub fn is_status_only(split: &SplitMessage, blocks: &[ContentBlock]) -> bool {
    if !split.files.is_empty() || !split.text.trim().is_empty() {
        return false;
    }
    blocks.is_empty()
        || blocks.iter().all(|b| {
            matches!(
                b,
                ContentBlock::Notice { text: None } | ContentBlock::Reasoning { .. }
            )
        })
}

pub fn standalone_suggestions(blocks: &[ContentBlock]) -> Vec<String> {
    let mut out = Vec::new();
    for block in blocks {
        if let ContentBlock::View { view_name, payload } = block {
            if view_name == "suggestions" {
                if let Some(items) = payload.get("items").and_then(Value::as_array) {
                    for item in items {
                        if let Some(text) = item.as_str() {
                            let trimmed = text.trim();
                            if !trimmed.is_empty() {
                                out.push(trimmed.to_owned());
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn step_label(step: &ReplyStep) -> String {
    if step.tool == TOOL_DELEGATE {
        if let Some(detail) = step.detail.as_deref().filter(|s| !s.is_empty()) {
            return format!("Handed it to {}", capitalize(detail));
        }
    }
    match step.tool.as_str() {
        "cancel_reminder" => "Cancelled a reminder".to_owned(),
        "create_project" => "Set up the project".to_owned(),
        "create_reminder" => "Set a reminder".to_owned(),
        TOOL_DELEGATE => "Handed it over".to_owned(),
        "delete_file" => "Deleted a file".to_owned(),
        "edit_file" => "Edited a file".to_owned(),
        "list_reminders" => "Checked reminders".to_owned(),
        "list_transactions" => "Checked transactions".to_owned(),
        "read_attachment" => "Read the attachment".to_owned(),
        "read_file" => "Read a file".to_owned(),
        "read_web_page" => "Read a page".to_owned(),
        "run_command" => "Ran".to_owned(),
        "search_files" => "Searched the code".to_owned(),
        "summarize_budget" => "Summed up the budget".to_owned(),
        "web_search" => "Searched the web".to_owned(),
        "write_file" => "Wrote a file".to_owned(),
        "write_files" => "Wrote files".to_owned(),
        other => format!("Used {}", other.replace('_', " ")),
    }
}

pub fn tool_activity(tool: &str) -> String {
    match tool {
        "complete_task" => "wrapping up".to_owned(),
        TOOL_DELEGATE => "delegating to another agent".to_owned(),
        "update_todos" => "updating the to-do list".to_owned(),
        "write_plan" => "writing the plan".to_owned(),
        "list_transactions" => "checking your transactions".to_owned(),
        "summarize_budget" => "summarizing your budget".to_owned(),
        "create_project" => "setting up the project".to_owned(),
        "read_file" => "reading a file".to_owned(),
        "write_file" => "writing a file".to_owned(),
        "delete_file" => "deleting a file".to_owned(),
        "list_files" => "listing files".to_owned(),
        "set_personality" => "updating its personality".to_owned(),
        "rollback_personality" => "rolling back its personality".to_owned(),
        "list_personality_versions" => "checking personality history".to_owned(),
        "list_recent_agent_activity" => "checking recent agent activity".to_owned(),
        other => format!("using {}", other.replace('_', " ")),
    }
}

pub fn phase_activity(phase: &str, detail: Option<&str>) -> String {
    match phase {
        "thinking" => "thinking".to_owned(),
        "writing_reply" | "writing" => "finalizing a reply".to_owned(),
        "calling_tool" => detail
            .filter(|s| !s.is_empty())
            .map(tool_activity)
            .unwrap_or_else(|| "using a tool".to_owned()),
        "running_command" => detail
            .filter(|s| !s.is_empty())
            .map(|d| format!("running {d}"))
            .unwrap_or_else(|| "running a command".to_owned()),
        "retrying" => "trying again".to_owned(),
        "slow" => "still working on it".to_owned(),
        _ => "working".to_owned(),
    }
}

fn str_field<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key).and_then(Value::as_str)
}

fn capitalize(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW_CARDS: [&str; 3] = [
        include_str!("../../../../../../backend/contracts/build/questions.json"),
        include_str!("../../../../../../backend/contracts/build/plan.json"),
        include_str!("../../../../../../backend/contracts/build/build-ready.json"),
    ];

    #[test]
    fn draws_every_card_of_a_build() {
        let blocks = parse_content_blocks(Some(&format!("[{}]", NEW_CARDS.join(","))));
        assert_eq!(blocks.len(), 3);
        let ContentBlock::Questions { payload } = &blocks[0] else {
            panic!("{:?}", blocks[0]);
        };
        assert_eq!(
            payload["questions"][0]["options"][0]["label"],
            "Tunai + QRIS"
        );
        assert!(
            matches!(&blocks[1], ContentBlock::Plan { title, .. } if title == "Kasir Warung Kopi")
        );
        assert_eq!(
            blocks[2],
            ContentBlock::BuildReady {
                version: 12,
                first: true,
                pages: vec!["Menu".into()],
                left_out: vec!["Stok bahan".into()],
                problems: Vec::new(),
            }
        );
    }

    #[test]
    fn an_older_app_shows_text_for_every_new_card() {
        for card in NEW_CARDS {
            let mut newer: Value = serde_json::from_str(card).unwrap();
            newer["kind"] = "from_a_newer_nomi".into();
            assert_eq!(
                parse_content_blocks(Some(&format!("[{newer}]"))),
                [ContentBlock::Unknown {
                    raw_kind: "from_a_newer_nomi".into()
                }]
            );
        }
    }

    #[test]
    fn parses_file_writes_and_reasoning_blocks() {
        let json = r#"[
            {"kind":"reasoning","text":"Checking data"},
            {"kind":"file_writes","files":[{"path":"a.txt","content":"hi"},{"path":"b.txt","content":"yo","previous_content":"old"}]},
            {"kind":"suggestions","items":["Next one","Next two"]}
        ]"#;
        let blocks = parse_content_blocks(Some(json));
        assert_eq!(blocks.len(), 4);
        assert!(matches!(&blocks[0], ContentBlock::Reasoning { text } if text == "Checking data"));
        assert!(matches!(
            &blocks[1],
            ContentBlock::FileChange {
                action: FileAction::Created,
                ..
            }
        ));
        assert!(matches!(
            &blocks[2],
            ContentBlock::FileChange {
                action: FileAction::Updated,
                ..
            }
        ));
        assert_eq!(
            standalone_suggestions(&blocks),
            vec!["Next one", "Next two"]
        );
    }

    #[test]
    fn groups_thinking_per_agent_into_following_reply() {
        let raw = vec![
            (
                "m1",
                "assistant",
                "",
                Some(r#"[{"kind":"reasoning","text":"step 1"}]"#),
                Some("Money"),
                10,
            ),
            ("m2", "assistant", "Done", None, Some("Money"), 20),
            ("m3", "assistant", "🧠 trailing", None, None, 30),
        ];
        let grouped = group_thinking(raw);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].message_id, "m2");
        assert_eq!(grouped[0].thinking, vec!["step 1"]);
        assert!(!grouped[0].thinking_only);
        assert_eq!(grouped[1].message_id, "m3");
        assert_eq!(grouped[1].thinking, vec!["trailing"]);
        assert!(grouped[1].thinking_only);
    }

    #[test]
    fn formats_steps_and_phase_activity() {
        let step = ReplyStep {
            tool: "delegate_to_agent".to_owned(),
            detail: Some("money".to_owned()),
            ok: true,
            output: None,
        };
        assert_eq!(step_label(&step), "Handed it to Money");
        assert_eq!(
            phase_activity("calling_tool", Some("list_transactions")),
            "checking your transactions"
        );
        assert_eq!(phase_activity("writing_reply", None), "finalizing a reply");
    }
}
