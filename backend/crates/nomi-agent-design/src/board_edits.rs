use std::collections::HashMap;

use nomi_agent_core::design_artifact::ArtifactFile;
use serde::Deserialize;
use serde_json::{json, Map, Value};

pub const MAX_EDITS: usize = 100;
pub const MAX_TEXT_CHARS: usize = 2_000;

#[derive(Debug, Clone, Deserialize)]
pub struct BoardEdit {
    pub screen: String,
    pub part: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub fill: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BoardRefusal {
    Gone(String),
    Invalid(String),
}

type Components = HashMap<String, Value>;
type Props = Map<String, Value>;

pub fn apply(files: &[ArtifactFile], edits: &[BoardEdit]) -> Result<Vec<ArtifactFile>, BoardRefusal> {
    if edits.is_empty() || edits.len() > MAX_EDITS {
        return Err(BoardRefusal::Invalid(format!("send 1 to {MAX_EDITS} changes at a time")));
    }
    let mut boards: Vec<(usize, Value)> = Vec::new();
    for (index, file) in files.iter().enumerate().filter(|(_, file)| file.path.ends_with(".pen")) {
        let board = serde_json::from_str(file.content.trim_start_matches('\u{feff}')).map_err(|_| BoardRefusal::Invalid(format!("{} can't be read", file.path)))?;
        boards.push((index, board));
    }
    let mut components = Components::new();
    for (_, board) in &boards {
        find_components(board, &mut components);
    }
    let mut touched = Vec::new();
    for edit in edits {
        let gone = || BoardRefusal::Gone(edit.part.clone());
        let (index, board) = boards.iter_mut().find(|(_, board)| children(board).iter().any(|screen| id_of(screen) == Some(&edit.screen))).ok_or_else(gone)?;
        let props = props_of(edit, board)?;
        let screen = board["children"].as_array_mut().and_then(|screens| screens.iter_mut().find(|screen| id_of(screen) == Some(&edit.screen))).ok_or_else(gone)?;
        let path: Vec<&str> = edit.part.split('/').collect();
        let node = find(screen, path[0]).ok_or_else(gone)?;
        if !change(node, &path[1..], &props, &components) {
            return Err(gone());
        }
        touched.push(*index);
    }
    let mut changed = files.to_vec();
    for (index, board) in boards.into_iter().filter(|(index, _)| touched.contains(index)) {
        changed[index].content = board.to_string();
    }
    Ok(changed)
}

fn props_of(edit: &BoardEdit, board: &Value) -> Result<Props, BoardRefusal> {
    let mut props = Props::new();
    if let Some(text) = &edit.text {
        if text.chars().count() > MAX_TEXT_CHARS {
            return Err(BoardRefusal::Invalid(format!("words are at most {MAX_TEXT_CHARS} characters")));
        }
        props.insert("content".into(), json!(text));
    }
    if let Some(fill) = &edit.fill {
        if !is_hex(fill) && !is_colour_of(board, fill) {
            return Err(BoardRefusal::Invalid("a colour is one of the design's own or a hex like #2F6F4E".into()));
        }
        props.insert("fill".into(), json!(fill));
    }
    if props.is_empty() {
        return Err(BoardRefusal::Invalid("each change needs words or a colour".into()));
    }
    Ok(props)
}

fn is_hex(fill: &str) -> bool {
    fill.strip_prefix('#').is_some_and(|digits| digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()))
}

fn is_colour_of(board: &Value, fill: &str) -> bool {
    let Some(name) = fill.strip_prefix('$') else { return false };
    let variable = &board["variables"][name];
    variable["type"] == "color" || variable.as_str().is_some_and(|value| value.starts_with('#'))
}

fn id_of(node: &Value) -> Option<&str> {
    node.get("id").and_then(Value::as_str)
}

fn children(node: &Value) -> &[Value] {
    node.get("children").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn component_of(node: &Value) -> Option<&str> {
    let kind = node.get("type").and_then(Value::as_str);
    matches!(kind, Some("ref" | "instance")).then(|| node.get("ref").or_else(|| node.get("componentId")).and_then(Value::as_str)).flatten()
}

fn find_components(node: &Value, found: &mut Components) {
    for child in children(node) {
        let reusable = child["reusable"] == true || child["isComponent"] == true || child["type"] == "component";
        if let Some(id) = id_of(child).filter(|_| reusable) {
            found.insert(id.to_string(), child.clone());
        }
        find_components(child, found);
    }
}

fn find<'a>(node: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    if id_of(node) == Some(id) {
        return Some(node);
    }
    node.get_mut("children")?.as_array_mut()?.iter_mut().find_map(|child| find(child, id))
}

fn change(node: &mut Value, inside: &[&str], props: &Props, components: &Components) -> bool {
    let Some((id, deeper)) = inside.split_first() else {
        if let Some(node) = node.as_object_mut() {
            node.extend(props.clone());
        }
        return true;
    };
    let Some(mut original) = component_of(node).and_then(|used| components.get(used)).cloned() else { return false };
    let Some(original) = find(&mut original, id) else { return false };
    if !node["descendants"].is_object() {
        node["descendants"] = json!({});
    }
    let own = &mut node["descendants"][*id];
    if !own.is_object() {
        *own = json!({});
    }
    if deeper.is_empty() {
        return change(own, deeper, props, components);
    }
    let mut copy = original.clone();
    if let (Some(copy), Some(own)) = (copy.as_object_mut(), own.as_object()) {
        copy.extend(own.clone());
    }
    if !change(&mut copy, deeper, props, components) {
        return false;
    }
    own["descendants"] = copy["descendants"].take();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn file(path: &str, content: &Value) -> ArtifactFile {
        ArtifactFile { path: path.into(), content: content.to_string() }
    }

    fn edits(raw: &Value) -> Vec<BoardEdit> {
        serde_json::from_value(raw.clone()).unwrap()
    }

    #[test]
    fn each_shared_case_changes_the_part_it_names() {
        let shared: Value = serde_json::from_str(include_str!("board_edits_cases.json")).unwrap();
        for case in shared["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let changed = apply(&[file("canvas.pen", &shared["board"])], &edits(&case["edits"]));
            if let Some(gone) = case["gone"].as_str() {
                assert_eq!(changed.err(), Some(BoardRefusal::Gone(gone.to_string())), "{name}");
                continue;
            }
            let board: Value = serde_json::from_str(&changed.unwrap_or_else(|why| panic!("{name}: {why:?}"))[0].content).unwrap();
            for (place, wanted) in case["expect"].as_object().unwrap() {
                assert_eq!(board.pointer(place), Some(wanted), "{name}: {place}");
            }
        }
    }

    #[test]
    fn a_card_kept_in_another_file_is_found() {
        let kit = json!({"variables": {}, "children": [{"id": "kit", "type": "frame", "children": [{"id": "card", "type": "frame", "reusable": true, "children": [{"id": "name", "type": "text", "content": "Kopi"}]}]}]});
        let home = json!({"variables": {}, "children": [{"id": "home", "type": "frame", "children": [{"id": "one", "type": "ref", "ref": "card"}]}]});
        let files = [file("kit.pen", &kit), ArtifactFile { path: "notes.md".into(), content: "# Catatan".into() }, file("home.pen", &home)];

        let changed = apply(&files, &edits(&json!([{"screen": "home", "part": "one/name", "text": "Teh"}]))).unwrap();

        assert_eq!(changed[0].content, files[0].content);
        assert_eq!(changed[1].content, "# Catatan");
        let board: Value = serde_json::from_str(&changed[2].content).unwrap();
        assert_eq!(board["children"][0]["children"][0]["descendants"]["name"]["content"], "Teh");
    }

    #[test]
    fn only_words_and_known_colours_are_taken() {
        let shared: Value = serde_json::from_str(include_str!("board_edits_cases.json")).unwrap();
        let files = [file("canvas.pen", &shared["board"])];
        let long = "a".repeat(MAX_TEXT_CHARS + 1);
        for edit in [
            json!({"screen": "home", "part": "title"}),
            json!({"screen": "home", "part": "title", "text": long}),
            json!({"screen": "home", "part": "title", "fill": "red"}),
            json!({"screen": "home", "part": "title", "fill": "url(https://example.com/a.png)"}),
            json!({"screen": "home", "part": "title", "fill": "$d1-missing"}),
            json!({"screen": "home", "part": "title", "fill": "$d1-gap"}),
        ] {
            assert!(matches!(apply(&files, &edits(&json!([edit]))), Err(BoardRefusal::Invalid(_))), "{edit}");
        }
        assert!(matches!(apply(&files, &[]), Err(BoardRefusal::Invalid(_))));
        let many = vec![json!({"screen": "home", "part": "title", "text": "Kopi"}); MAX_EDITS + 1];
        assert!(matches!(apply(&files, &edits(&json!(many))), Err(BoardRefusal::Invalid(_))));
    }
}
