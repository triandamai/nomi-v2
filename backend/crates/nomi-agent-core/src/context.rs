//! Keeping what each model call carries in check.
//!
//! A turn's tool loop resends everything said so far on every round: a long build (read a
//! file, write it, run the build, read the error, ...) grows each request by every earlier
//! result, and by every file the agent wrote (a write's content sits in the agent's own tool
//! call). [`compact_tool_results`] keeps the latest rounds whole and, once the conversation
//! passes a budget, trims older tool results and the long text inside older tool calls (the
//! files are in the project; the agent reads one again when it needs it). It trims everything
//! old at once, and leaves trimmed parts as they are, so the request's prefix only changes now
//! and then (a provider's prompt cache keeps serving it in between).
//!
//! Earlier turns are bounded elsewhere: only the chat's latest messages are sent in full
//! (`working_memory::RECENT_MESSAGES`, older ones as a running summary), and
//! [`clip_older_message`] shortens long ones among those that aren't the newest few.

use std::collections::HashSet;

use crate::design_library::is_to_learn_from;
use nomi_llm::{ContentBlock, LlmMessage, LlmRole};

use crate::file_copies::{self, Copies, Place};

/// About 30k tokens of conversation before older tool results are trimmed.
pub const TURN_BUDGET_CHARS: usize = 120_000;
/// Rounds of tool calls (an assistant message with tool calls and its results) kept whole.
pub const KEEP_RECENT_ROUNDS: usize = 4;
/// A trimmed tool result keeps this much of its start.
const TRIMMED_KEEP_CHARS: usize = 600;
/// Tool results shorter than this are left alone.
const TRIM_OVER_CHARS: usize = 1_500;
/// The marker a trimmed result ends with (also how an already-trimmed one is recognized).
pub(crate) const TRIMMED_MARK: &str = "[Trimmed to save room:";
/// A long text inside an older tool call (a file's content, a replaced block) is replaced
/// whole when it's longer than this.
const TRIM_INPUT_OVER_CHARS: usize = 400;
/// Tools whose results are instructions the agent keeps following (a stack's guide, the
/// person's plan, Sora's design skills): never trimmed, so a long build doesn't drift from them
/// or waste turns re-reading them.
const KEPT_WHOLE: &[&str] = &["read_guide", "read_plan", "read_design_skill", crate::project_name::RENAME_PROJECT_TOOL_NAME];

/// Roughly how much text/vision payload a conversation carries.
pub fn conversation_chars(messages: &[LlmMessage]) -> usize {
    messages
        .iter()
        .flat_map(|m| &m.content)
        .map(|block| match block {
            ContentBlock::Text { text } => text.len(),
            ContentBlock::ToolResult { content, .. } => content.len(),
            ContentBlock::ToolUse { input, .. } => input.to_string().len(),
            ContentBlock::Thinking { text, .. } => text.len(),
            ContentBlock::Media { data, name, .. } => data.len().min(if is_to_learn_from(name) { 4_000 } else { 40_000 }),
        })
        .sum()
}

/// Trims tool results, and long texts inside tool calls, older than the last `keep_rounds`
/// rounds once the conversation is over `budget_chars`. Also compacts older tool-produced
/// `Media` blocks (such as earlier screenshots or generated images) after at most 2 rounds
/// so vision payloads aren't re-uploaded on every subsequent LLM call, while preserving user
/// attachments outside tool-result messages. Returns how many blocks were trimmed.
pub fn compact_tool_results(messages: &mut [LlmMessage], budget_chars: usize, keep_rounds: usize) -> usize {
    // Where the kept rounds start: the `keep_rounds`-th newest assistant message that called tools.
    let rounds: Vec<usize> = messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.role == LlmRole::Assistant && m.content.iter().any(|b| matches!(b, ContentBlock::ToolUse { .. })))
        .map(|(i, _)| i)
        .collect();

    let mut trimmed = 0;

    // Always compact tool-result Media blocks older than the last `keep_rounds.min(2)` rounds
    // so multi-step visual workflows (like Sora) never re-send old base64 PNGs on every turn.
    let media_keep = keep_rounds.min(2);
    if let Some(&media_kept_from) = rounds.len().checked_sub(media_keep).and_then(|i| rounds.get(i)) {
        for message in &mut messages[..media_kept_from] {
            let is_tool_result_msg = message.content.iter().any(|b| matches!(b, ContentBlock::ToolResult { .. }));
            if !is_tool_result_msg {
                continue;
            }
            for block in &mut message.content {
                if let ContentBlock::Media { name, .. } = block {
                    if is_to_learn_from(name) {
                        continue;
                    }
                    *block = ContentBlock::Text { text: format!("[{TRIMMED_MARK} earlier image: {name}]") };
                    trimmed += 1;
                }
            }
        }
    }

    if conversation_chars(messages) <= budget_chars {
        return trimmed;
    }
    let Some(&kept_from) = rounds.len().checked_sub(keep_rounds).and_then(|i| rounds.get(i)) else {
        return trimmed;
    };
    let kept_whole: HashSet<String> = messages
        .iter()
        .flat_map(|m| &m.content)
        .filter_map(|block| match block {
            ContentBlock::ToolUse { id, name, .. } if KEPT_WHOLE.contains(&name.as_str()) => Some(id.clone()),
            _ => None,
        })
        .collect();
    let copies = file_copies::copies(messages);
    trimmed += trim_older(&mut messages[..kept_from], &kept_whole, Some(&copies));
    if conversation_chars(messages) > budget_chars {
        trimmed += trim_older(&mut messages[..kept_from], &kept_whole, None);
    }
    trimmed
}

fn trim_older(older: &mut [LlmMessage], kept_whole: &HashSet<String>, copies: Option<&Copies>) -> usize {
    let mut trimmed = 0;
    for (message, blocks) in older.iter_mut().map(|m| &mut m.content).enumerate() {
        for (block, part) in blocks.iter_mut().enumerate() {
            let is_newest = |file| copies.is_some_and(|copies| copies.newest.contains_key(&Place { message, block, file }));
            let replaced = |file| copies.and_then(|copies| copies.older.get(&Place { message, block, file })).map(|path| file_copies::older_copy_note(path));
            match part {
                ContentBlock::ToolResult { tool_use_id, content, .. } => {
                    let long = content.len() > TRIM_OVER_CHARS && !content.contains(TRIMMED_MARK) && !kept_whole.contains(tool_use_id);
                    if let Some(note) = replaced(0) {
                        *content = note;
                        trimmed += 1;
                    } else if long && !is_newest(0) {
                        *content = trim(content);
                        trimmed += 1;
                    }
                }
                ContentBlock::ToolUse { name, input, .. } => {
                    let mut spared = copies.is_some_and(|copies| copies.changed_later_by(message, name, input));
                    for (file, text) in file_copies::written_texts(name, input).into_iter().enumerate() {
                        if let Some(note) = replaced(file) {
                            *text = note.into();
                            trimmed += 1;
                        }
                        spared |= is_newest(file);
                    }
                    if !spared {
                        trimmed += shorten_input(input);
                    }
                }
                ContentBlock::Media { name, .. } => {
                    *part = ContentBlock::Text { text: format!("[{TRIMMED_MARK} earlier image: {name}]") };
                    trimmed += 1;
                }
                _ => {}
            }
        }
    }
    trimmed
}

/// Replaces every long text inside a tool call's input (keeping its shape, so it's still a valid
/// call): what the agent wrote is in the project, not lost. Returns how many were replaced.
pub(crate) fn shorten_input(value: &mut serde_json::Value) -> usize {
    match value {
        serde_json::Value::String(text) if text.chars().count() > TRIM_INPUT_OVER_CHARS && !text.starts_with(TRIMMED_MARK) => {
            let lines = text.lines().count();
            *text = format!(
                "{TRIMMED_MARK} {} characters ({lines} lines) sent in this earlier call. Files written then are in the project: read one to see it as it is now.]",
                text.chars().count()
            );
            1
        }
        serde_json::Value::Array(items) => items.iter_mut().map(shorten_input).sum(),
        serde_json::Value::Object(fields) => fields.values_mut().map(shorten_input).sum(),
        _ => 0,
    }
}

fn trim(content: &str) -> String {
    let kept: String = content.chars().take(TRIMMED_KEEP_CHARS).collect();
    let dropped = content.chars().count() - kept.chars().count();
    format!("{kept}\n…\n{TRIMMED_MARK} {dropped} more characters of an earlier tool result. Call the tool again if you need it in full.]")
}

/// A message among the chat's earlier ones, shortened to `max_chars` with a note saying so.
/// Messages carrying attachment tags are left whole (the tags are read later).
pub fn clip_older_message(text: String, max_chars: usize) -> String {
    if text.chars().count() <= max_chars || text.contains("<attachment") {
        return text;
    }
    let kept: String = text.chars().take(max_chars).collect();
    format!("{kept}\n…[This earlier message was longer; the rest is left out to save room.]")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn round(id: &str, result: &str) -> [LlmMessage; 2] {
        [
            LlmMessage { role: LlmRole::Assistant, content: vec![ContentBlock::ToolUse { id: id.into(), name: "read_file".into(), input: json!({}), thought_signature: None }] },
            LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: id.into(), content: result.into(), is_error: false }] },
        ]
    }

    fn result_of(message: &LlmMessage) -> &str {
        match &message.content[0] {
            ContentBlock::ToolResult { content, .. } => content,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_designs_to_learn_from_stay_in_sight_while_other_pictures_go() {
        let mut messages: Vec<LlmMessage> = (0..5).flat_map(|at| round(&format!("t{at}"), "seen")).collect();
        let picture = |name: &str| ContentBlock::Media { media_type: "image/jpeg".into(), data: "A".repeat(60_000), name: name.into() };
        messages[1].content.extend([picture(&crate::design_library::picture_name('A')), picture("/ on a phone")]);
        assert_eq!(compact_tool_results(&mut messages, 20_000, 4), 1, "only the picture of the page");
        assert!(matches!(&messages[1].content[1], ContentBlock::Media { .. }));
        assert!(matches!(&messages[1].content[2], ContentBlock::Text { .. }));
    }

    #[test]
    fn under_budget_nothing_changes() {
        let mut messages: Vec<LlmMessage> = (0..6).flat_map(|i| round(&i.to_string(), &"x".repeat(5_000))).collect();
        assert_eq!(compact_tool_results(&mut messages, 1_000_000, 4), 0);
        assert!(messages.iter().skip(1).step_by(2).all(|m| result_of(m).len() == 5_000));
    }

    #[test]
    fn over_budget_older_results_are_trimmed_and_the_latest_rounds_kept() {
        let mut messages = vec![LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "build it".into() }] }];
        messages.extend((0..6).flat_map(|i| round(&i.to_string(), &"x".repeat(5_000))));
        assert_eq!(compact_tool_results(&mut messages, 10_000, 4), 2);
        // Rounds 0 and 1 trimmed, rounds 2..5 whole.
        assert!(result_of(&messages[2]).contains(TRIMMED_MARK));
        assert!(result_of(&messages[4]).contains(TRIMMED_MARK));
        assert!(result_of(&messages[2]).len() < 800);
        for i in [6, 8, 10, 12] {
            assert_eq!(result_of(&messages[i]).len(), 5_000);
        }
        // Already trimmed results stay as they are, so the prefix is stable.
        let before = messages.clone();
        assert_eq!(compact_tool_results(&mut messages, 10_000, 4), 0);
        assert_eq!(before, messages);
    }

    fn write_round(id: &str, path: &str, content: &str) -> [LlmMessage; 2] {
        [
            LlmMessage {
                role: LlmRole::Assistant,
                content: vec![ContentBlock::ToolUse {
                    id: id.into(),
                    name: "write_files".into(),
                    input: json!({ "files": [{ "path": path, "content": content }] }),
                    thought_signature: None,
                }],
            },
            LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: id.into(), content: format!("Wrote {path}"), is_error: false }] },
        ]
    }

    #[test]
    fn older_file_writes_are_trimmed_but_paths_and_the_latest_writes_kept() {
        let code = "let x = 1;\n".repeat(600);
        let mut messages: Vec<LlmMessage> = (0..6).flat_map(|i| write_round(&i.to_string(), &format!("src/file{i}.ts"), &code)).collect();
        let before = conversation_chars(&messages);
        assert_eq!(compact_tool_results(&mut messages, 10_000, 4), 2);
        let input_of = |m: &LlmMessage| match &m.content[0] {
            ContentBlock::ToolUse { input, .. } => input.clone(),
            other => panic!("{other:?}"),
        };
        let old = input_of(&messages[0]);
        assert_eq!(old["files"][0]["path"], "src/file0.ts", "the call keeps its shape and its paths");
        let note = old["files"][0]["content"].as_str().unwrap();
        assert!(note.starts_with(TRIMMED_MARK) && note.contains("600 lines"), "{note}");
        assert_eq!(input_of(&messages[4])["files"][0]["content"], code, "the latest rounds stay whole");
        assert!(conversation_chars(&messages) < before - 2 * code.len() + 1_000);
        // Stable: a second pass changes nothing.
        let again = messages.clone();
        assert_eq!(compact_tool_results(&mut messages, 10_000, 4), 0);
        assert_eq!(again, messages);
    }

    #[test]
    fn guides_and_the_plan_stay_whole() {
        let guide = |id: &str, name: &str| {
            [
                LlmMessage { role: LlmRole::Assistant, content: vec![ContentBlock::ToolUse { id: id.into(), name: name.into(), input: json!({}), thought_signature: None }] },
                LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: id.into(), content: "rule ".repeat(1_000), is_error: false }] },
            ]
        };
        let mut messages: Vec<LlmMessage> = guide("g", "read_guide").into_iter().chain(guide("p", "read_plan")).chain(guide("d", "rename_project")).chain(guide("f", "read_file")).collect();
        messages.extend((0..4).flat_map(|i| round(&i.to_string(), "ok")));
        assert_eq!(compact_tool_results(&mut messages, 1_000, 4), 1, "only the file read");
        assert_eq!(result_of(&messages[1]).len(), 5_000);
        assert_eq!(result_of(&messages[3]).len(), 5_000);
        assert_eq!(result_of(&messages[5]).len(), 5_000, "the designs an app is built from stay in sight");
        assert!(result_of(&messages[7]).contains(TRIMMED_MARK));
    }

    #[test]
    fn the_newest_copy_of_each_file_stays_when_older_copies_make_room() {
        let v = |n: usize| format!("let harga = {n};\n").repeat(300);
        let read = |id: &str, path: &str, text: String| {
            [
                LlmMessage { role: LlmRole::Assistant, content: vec![ContentBlock::ToolUse { id: id.into(), name: "read_file".into(), input: json!({ "path": path }), thought_signature: None }] },
                LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: id.into(), content: text, is_error: false }] },
            ]
        };
        let mut messages: Vec<LlmMessage> = Vec::new();
        messages.extend(read("a1", "src/menu.ts", v(1)));
        messages.extend(write_round("a2", "src/menu.ts", &v(2)));
        messages.extend(read("a3", "src/menu.ts", v(3)));
        messages.extend(write_round("b", "src/kasir.ts", &v(4)));
        messages.extend((0..4).flat_map(|i| round(&i.to_string(), "ok")));
        let room = 2 * v(1).len() + 2_000;
        assert_eq!(compact_tool_results(&mut messages, room, 4), 2, "both older copies of the menu");
        let older = result_of(&messages[1]);
        assert!(older.contains("src/menu.ts") && older.contains("newer copy") && !older.contains("Call the tool again"), "{older}");
        let written = |m: &LlmMessage| match &m.content[0] {
            ContentBlock::ToolUse { input, .. } => input["files"][0].clone(),
            other => panic!("{other:?}"),
        };
        assert!(written(&messages[2])["content"].as_str().unwrap().contains("newer copy"));
        assert_eq!(written(&messages[2])["path"], "src/menu.ts");
        assert_eq!(result_of(&messages[5]), v(3), "the newest copy of the menu is still whole");
        assert_eq!(written(&messages[6])["content"], v(4), "and the only copy of the till");
        let again = messages.clone();
        assert_eq!(compact_tool_results(&mut messages, room, 4), 0);
        assert_eq!(again, messages);
        assert_eq!(compact_tool_results(&mut messages, 5_000, 4), 2, "with too little room for the newest copies, they go too");
        assert!(conversation_chars(&messages) < 5_000);
    }

    #[test]
    fn an_edit_stays_whole_as_long_as_the_copy_it_changed_does() {
        let page = "<li>Kopi susu</li>\n".repeat(300);
        let edit = json!({ "path": "src/menu.ts", "old_string": "<li>Kopi susu</li>\n".repeat(30), "new_string": "<li>Es kopi susu</li>\n".repeat(30) });
        let mut messages: Vec<LlmMessage> = write_round("w", "src/menu.ts", &page).into();
        messages.push(LlmMessage { role: LlmRole::Assistant, content: vec![ContentBlock::ToolUse { id: "e".into(), name: "edit_file".into(), input: edit.clone(), thought_signature: None }] });
        messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::ToolResult { tool_use_id: "e".into(), content: "Edited".into(), is_error: false }] });
        messages.extend(round("s", &"src/menu.ts:1: match\n".repeat(200)));
        messages.extend((0..4).flat_map(|i| round(&i.to_string(), "ok")));
        let input_of = |m: &LlmMessage| match &m.content[0] {
            ContentBlock::ToolUse { input, .. } => input.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(compact_tool_results(&mut messages, 9_000, 4), 1, "only the search");
        assert_eq!(input_of(&messages[2]), edit);
        compact_tool_results(&mut messages, 5_000, 4);
        assert_ne!(input_of(&messages[2]), edit, "both go when even that doesn't fit");
    }

    #[test]
    fn short_tool_inputs_are_left_alone() {
        let mut input = json!({ "path": "src/app.ts", "old_string": "a", "new_string": "b" });
        assert_eq!(shorten_input(&mut input), 0);
        assert_eq!(input["path"], "src/app.ts");
    }

    #[test]
    fn small_results_and_short_conversations_are_left_alone() {
        let mut messages: Vec<LlmMessage> = (0..3).flat_map(|i| round(&i.to_string(), "ok")).collect();
        assert_eq!(compact_tool_results(&mut messages, 0, 4), 0);
    }

    #[test]
    fn long_earlier_messages_are_clipped_but_attachments_kept() {
        let clipped = clip_older_message("a".repeat(5_000), 1_000);
        assert!(clipped.starts_with(&"a".repeat(1_000)) && clipped.contains("left out"));
        let with_file = format!("{}<attachment id=\"x\"/>", "a".repeat(5_000));
        assert_eq!(clip_older_message(with_file.clone(), 1_000), with_file);
        assert_eq!(clip_older_message("short".into(), 1_000), "short");
    }

    #[test]
    fn older_tool_media_is_compacted_while_user_and_recent_media_stay_intact() {
        let mut messages = vec![LlmMessage {
            role: LlmRole::User,
            content: vec![
                ContentBlock::Text { text: "design this".into() },
                ContentBlock::Media { media_type: "image/png".into(), data: "user-ref".into(), name: "ref.png".into() },
            ],
        }];
        // Round 0: tool result with generated image (should be compacted once 2 newer rounds exist)
        messages.push(LlmMessage {
            role: LlmRole::Assistant,
            content: vec![ContentBlock::ToolUse { id: "r0".into(), name: "generate_image".into(), input: json!({}), thought_signature: None }],
        });
        messages.push(LlmMessage {
            role: LlmRole::User,
            content: vec![
                ContentBlock::ToolResult { tool_use_id: "r0".into(), content: "Generated".into(), is_error: false },
                ContentBlock::Media { media_type: "image/png".into(), data: "old-gen".into(), name: "hero.png".into() },
            ],
        });
        // Round 1 & Round 2: newer rounds, Round 2 has latest screenshot
        messages.extend(round("r1", "saved"));
        messages.push(LlmMessage {
            role: LlmRole::Assistant,
            content: vec![ContentBlock::ToolUse { id: "r2".into(), name: "screenshot_preview".into(), input: json!({}), thought_signature: None }],
        });
        messages.push(LlmMessage {
            role: LlmRole::User,
            content: vec![
                ContentBlock::ToolResult { tool_use_id: "r2".into(), content: "Shot".into(), is_error: false },
                ContentBlock::Media { media_type: "image/png".into(), data: "new-shot".into(), name: "shot.png".into() },
            ],
        });

        // Even with a huge budget, Round 0's tool-produced Media is compacted.
        assert_eq!(compact_tool_results(&mut messages, 1_000_000, 4), 1);
        assert!(matches!(messages[0].content[1], ContentBlock::Media { .. }), "user reference image stays intact");
        assert!(matches!(&messages[2].content[1], ContentBlock::Text { text } if text.contains("earlier image: hero.png")));
        assert!(matches!(messages[6].content[1], ContentBlock::Media { .. }), "latest screenshot stays intact");
    }
}
