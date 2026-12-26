use std::collections::{HashMap, HashSet};

use serde_json::Value;

use nomi_llm::{ContentBlock, LlmMessage};

use crate::context::TRIMMED_MARK;

const WORTH_LEAVING_OUT: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    pub message: usize,
    pub block: usize,
    pub file: usize,
}

struct FileCopy<'a> {
    path: &'a str,
    text: &'a str,
    place: Place,
}

pub struct Copies {
    pub newest: HashMap<Place, String>,
    pub older: HashMap<Place, String>,
}

pub fn written_texts<'a>(name: &str, input: &'a mut Value) -> Vec<&'a mut Value> {
    let files: Vec<&mut Value> = match name {
        "write_file" => vec![input],
        "write_files" => input.get_mut("files").and_then(Value::as_array_mut).into_iter().flatten().collect(),
        _ => Vec::new(),
    };
    files.into_iter().filter_map(|file| file.get_mut("content")).collect()
}

fn written<'a>(name: &str, input: &'a Value) -> Vec<(&'a str, &'a str)> {
    let files: Vec<&Value> = match name {
        "write_file" => vec![input],
        "write_files" => input.get("files").and_then(Value::as_array).into_iter().flatten().collect(),
        _ => Vec::new(),
    };
    let text = |file: &'a Value, field: &str| file.get(field).and_then(Value::as_str);
    files.into_iter().filter(|file| file.get("content").is_some()).map(|file| (text(file, "path").unwrap_or_default(), text(file, "content").unwrap_or_default())).collect()
}

fn read_paths<'a>(messages: &'a [LlmMessage]) -> HashMap<&'a str, &'a str> {
    let read = |block: &'a ContentBlock| match block {
        ContentBlock::ToolUse { id, name, input, .. } if name == "read_file" => Some((id.as_str(), input.get("path")?.as_str()?)),
        _ => None,
    };
    messages.iter().flat_map(|m| &m.content).filter_map(read).collect()
}

fn whole_copies(messages: &[LlmMessage]) -> Vec<FileCopy<'_>> {
    let reads = read_paths(messages);
    let went_well: HashSet<&str> = messages
        .iter()
        .flat_map(|m| &m.content)
        .filter_map(|block| match block {
            ContentBlock::ToolResult { tool_use_id, is_error: false, .. } => Some(tool_use_id.as_str()),
            _ => None,
        })
        .collect();
    let mut copies = Vec::new();
    for (message, block, content) in messages.iter().enumerate().flat_map(|(at, m)| m.content.iter().enumerate().map(move |(block, content)| (at, block, content))) {
        let found = match content {
            ContentBlock::ToolUse { id, name, input, .. } if went_well.contains(id.as_str()) => written(name, input),
            ContentBlock::ToolResult { tool_use_id, content, is_error: false } => reads.get(tool_use_id.as_str()).map(|path| (*path, content.as_str())).into_iter().collect(),
            _ => Vec::new(),
        };
        let whole = |text: &str| text.len() > WORTH_LEAVING_OUT && !text.contains(TRIMMED_MARK) && !text.starts_with(UNCHANGED);
        copies.extend(found.into_iter().enumerate().filter(|(_, (_, text))| whole(text)).map(|(file, (path, text))| FileCopy { path, text, place: Place { message, block, file } }));
    }
    copies
}

pub fn copies(messages: &[LlmMessage]) -> Copies {
    let all = whole_copies(messages);
    let last: HashMap<&str, Place> = all.iter().map(|copy| (copy.path, copy.place)).collect();
    let newest: HashMap<Place, String> = last.into_iter().map(|(path, place)| (place, path.to_string())).collect();
    let older = all.iter().filter(|copy| !newest.contains_key(&copy.place)).map(|copy| (copy.place, copy.path.to_string())).collect();
    Copies { newest, older }
}

impl Copies {
    pub fn changed_later_by(&self, message: usize, name: &str, input: &Value) -> bool {
        let edited = input.get("path").and_then(Value::as_str).filter(|_| name == "edit_file");
        edited.is_some_and(|edited| self.newest.iter().any(|(place, path)| path == edited && place.message < message))
    }
}

pub fn older_copy_note(path: &str) -> String {
    format!("{TRIMMED_MARK} an older copy of {path}. A newer copy is further down.]")
}

const UNCHANGED: &str = "[Not sent again: ";

fn unchanged_note(path: &str) -> String {
    format!("{UNCHANGED}{path} hasn't changed since the last time you read it or wrote it. That copy, further up, is exactly what is in the project now: work from it.]")
}

pub fn leave_out_unchanged(messages: &[LlmMessage], results: &mut [ContentBlock]) {
    let reads = read_paths(messages);
    let mut have: HashMap<&str, String> = whole_copies(messages).into_iter().map(|copy| (copy.path, copy.text.to_string())).collect();
    for result in results {
        let ContentBlock::ToolResult { tool_use_id, content, is_error: false } = result else { continue };
        let Some(path) = reads.get(tool_use_id.as_str()).copied().filter(|_| content.len() > WORTH_LEAVING_OUT) else { continue };
        if have.get(path) == Some(content) {
            *content = unchanged_note(path);
        } else {
            have.insert(path, content.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_llm::LlmRole;
    use serde_json::{json, Value};

    fn call(id: &str, name: &str, input: Value) -> ContentBlock {
        ContentBlock::ToolUse { id: id.into(), name: name.into(), input, thought_signature: None }
    }

    fn result(id: &str, content: &str, is_error: bool) -> ContentBlock {
        ContentBlock::ToolResult { tool_use_id: id.into(), content: content.into(), is_error }
    }

    fn asked(calls: Vec<ContentBlock>) -> LlmMessage {
        LlmMessage { role: LlmRole::Assistant, content: calls }
    }

    fn answered(results: Vec<ContentBlock>) -> LlmMessage {
        LlmMessage { role: LlmRole::User, content: results }
    }

    fn read(id: &str, path: &str) -> ContentBlock {
        call(id, "read_file", json!({ "path": path }))
    }

    fn page(price: u32) -> String {
        format!("<p>Kopi susu Rp {price}</p>\n").repeat(40)
    }

    fn content(block: &ContentBlock) -> &str {
        match block {
            ContentBlock::ToolResult { content, .. } => content,
            other => panic!("{other:?}"),
        }
    }

    fn read_again(before: Vec<LlmMessage>, now: &str) -> String {
        let mut messages = before;
        messages.push(asked(vec![read("again", "src/menu.svelte")]));
        let mut results = [result("again", now, false)];
        leave_out_unchanged(&messages, &mut results);
        content(&results[0]).to_string()
    }

    #[test]
    fn a_file_nothing_changed_since_the_last_look_is_not_sent_again() {
        let seen = vec![asked(vec![read("1", "src/menu.svelte")]), answered(vec![result("1", &page(18_000), false)])];
        let told = read_again(seen.clone(), &page(18_000));
        assert!(told.contains("src/menu.svelte") && told.contains("hasn't changed"), "{told}");
        assert!(told.len() < 400, "{told}");
        assert_eq!(read_again(seen, &page(20_000)), page(20_000), "a changed file comes whole");
    }

    #[test]
    fn a_file_koda_wrote_himself_is_not_sent_back_to_him() {
        for (name, input) in [
            ("write_file", json!({ "path": "src/menu.svelte", "content": page(18_000) })),
            ("write_files", json!({ "files": [{ "path": "src/kasir.svelte", "content": page(1) }, { "path": "src/menu.svelte", "content": page(18_000) }] })),
        ] {
            let wrote = vec![asked(vec![call("w", name, input.clone())]), answered(vec![result("w", "Wrote", false)])];
            assert!(read_again(wrote, &page(18_000)).contains("hasn't changed"), "{name}");
            let refused = vec![asked(vec![call("w", name, input)]), answered(vec![result("w", "Not saved", true)])];
            assert_eq!(read_again(refused, &page(18_000)), page(18_000), "{name}: what was never saved is no copy");
        }
    }

    #[test]
    fn a_file_comes_whole_when_the_copy_he_had_is_gone_or_older() {
        let gone = vec![asked(vec![read("1", "src/menu.svelte")]), answered(vec![result("1", "[Trimmed to save room: 900 more characters]", false)])];
        assert_eq!(read_again(gone, &page(18_000)), page(18_000));
        let changed_since = vec![
            asked(vec![read("1", "src/menu.svelte")]),
            answered(vec![result("1", &page(18_000), false)]),
            asked(vec![call("w", "write_file", json!({ "path": "src/menu.svelte", "content": page(20_000) }))]),
            answered(vec![result("w", "Wrote", false)]),
        ];
        assert_eq!(read_again(changed_since, &page(18_000)), page(18_000), "back to an older version is a change too");
    }

    #[test]
    fn another_file_with_the_same_text_a_short_one_and_an_error_come_as_they_are() {
        let other = vec![asked(vec![read("1", "src/laporan.svelte")]), answered(vec![result("1", &page(18_000), false)])];
        assert_eq!(read_again(other, &page(18_000)), page(18_000));
        let short = vec![asked(vec![read("1", "src/menu.svelte")]), answered(vec![result("1", "export {}", false)])];
        assert_eq!(read_again(short, "export {}"), "export {}");
    }

    #[test]
    fn the_same_file_twice_in_one_step_comes_once() {
        let messages = [asked(vec![read("1", "src/menu.svelte"), read("2", "src/menu.svelte")])];
        let mut results = [result("1", &page(18_000), false), result("2", &page(18_000), false)];
        leave_out_unchanged(&messages, &mut results);
        assert_eq!(content(&results[0]), page(18_000));
        assert!(content(&results[1]).contains("hasn't changed"));
    }

    #[test]
    fn copies_tell_the_newest_from_the_older_ones() {
        let messages = [
            asked(vec![read("1", "src/menu.svelte")]),
            answered(vec![result("1", &page(1), false)]),
            asked(vec![call("w", "write_files", json!({ "files": [{ "path": "src/kasir.svelte", "content": page(2) }, { "path": "src/menu.svelte", "content": page(3) }] }))]),
            answered(vec![result("w", "Wrote 2 files", false)]),
        ];
        let copies = copies(&messages);
        assert_eq!(copies.newest.keys().copied().collect::<HashSet<_>>(), HashSet::from([Place { message: 2, block: 0, file: 0 }, Place { message: 2, block: 0, file: 1 }]));
        assert_eq!(copies.older, HashMap::from([(Place { message: 1, block: 0, file: 0 }, "src/menu.svelte".to_string())]));
    }
}
