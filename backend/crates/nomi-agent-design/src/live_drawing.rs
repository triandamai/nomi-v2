use std::sync::{Mutex, PoisonError};

use nomi_realtime::{DesignPart, StreamEnvelope};
use serde_json::{Map, Value};

enum Open {
    Object,
    Array { of_elements: bool },
}

struct Cut {
    end: usize,
    closers: String,
}

pub fn finished_so_far(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let text = &text[start..];
    let cut = last_finished_element(text)?;
    serde_json::from_str(&format!("{}{}", &text[..cut.end], cut.closers)).ok()
}

fn last_finished_element(text: &str) -> Option<Cut> {
    let mut open: Vec<Open> = Vec::new();
    let mut cut = None;
    let mut last_string = "";
    let mut string_start = None;
    let mut escaped = false;
    for (at, byte) in text.bytes().enumerate() {
        if let Some(start) = string_start {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => {
                    last_string = &text[start..at];
                    string_start = None;
                }
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => string_start = Some(at + 1),
            b'{' => open.push(Open::Object),
            b'[' => {
                let of_elements = last_string == "children" && text[..at].trim_end().ends_with(':');
                open.push(Open::Array { of_elements });
                if of_elements {
                    cut = Some(cut_after(at, &open));
                }
            }
            b'}' | b']' => {
                open.pop()?;
                if matches!(open.last(), None | Some(Open::Array { of_elements: true })) {
                    cut = Some(cut_after(at, &open));
                }
                if open.is_empty() {
                    break;
                }
            }
            _ => {}
        }
    }
    cut
}

fn cut_after(at: usize, open: &[Open]) -> Cut {
    let closers = open.iter().rev().map(|container| if matches!(container, Open::Object) { '}' } else { ']' }).collect();
    Cut { end: at + 1, closers }
}

pub fn parts_drawn_since(before: Option<&Value>, now: &Value) -> Vec<DesignPart> {
    let mut parts = Vec::new();
    collect_new_parts(before, now, &mut Vec::new(), &mut parts);
    parts
}

fn collect_new_parts(before: Option<&Value>, now: &Value, path: &mut Vec<usize>, parts: &mut Vec<DesignPart>) {
    if before == Some(now) {
        return;
    }
    let grew_in_place = before.filter(|before| own_properties(before) == own_properties(now) && children(before).len() <= children(now).len());
    let Some(before) = grew_in_place else {
        parts.push(DesignPart { path: path.clone(), node: now.clone() });
        return;
    };
    for (index, child) in children(now).iter().enumerate() {
        path.push(index);
        collect_new_parts(children(before).get(index), child, path, parts);
        path.pop();
    }
}

fn children(node: &Value) -> &[Value] {
    node.get("children").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn own_properties(node: &Value) -> Vec<(&String, &Value)> {
    node.as_object().into_iter().flatten().filter(|(key, _)| *key != "children").collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrawingUpdate {
    pub direction_id: String,
    pub screen_id: String,
    pub step: u32,
    pub variables: Option<Map<String, Value>>,
    pub parts: Vec<DesignPart>,
}

impl DrawingUpdate {
    pub fn on_preview(self, version: i32) -> StreamEnvelope {
        let DrawingUpdate { direction_id, screen_id, step, variables, parts } = self;
        StreamEnvelope::DesignDrawing { version, direction_id, screen_id, step, variables, parts }
    }
}

pub type LiveUpdates = futures::channel::mpsc::UnboundedSender<DrawingUpdate>;

const WHOLE_ARTBOARD_EVERY: u32 = 10;

#[derive(Default)]
struct Shown {
    step: u32,
    frame: Option<Value>,
    variables: Map<String, Value>,
}

pub struct LiveArtboard<'a> {
    updates: &'a LiveUpdates,
    direction_id: &'a str,
    screen_id: String,
    shown: Mutex<Shown>,
}

impl<'a> LiveArtboard<'a> {
    pub fn new(updates: &'a LiveUpdates, direction_id: &'a str, screen_id: String) -> Self {
        Self { updates, direction_id, screen_id, shown: Mutex::default() }
    }

    pub fn look(&self, text: &str, place: impl FnOnce(Value) -> Option<(Value, Map<String, Value>)>) {
        let Some((frame, variables)) = finished_so_far(text).and_then(place) else { return };
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        if shown.frame.as_ref() == Some(&frame) && shown.variables == variables {
            return;
        }
        let step = shown.step + 1;
        let whole = step % WHOLE_ARTBOARD_EVERY == 0 || shown.variables != variables;
        let parts = parts_drawn_since(shown.frame.as_ref().filter(|_| !whole), &frame);
        let starts_over = parts.iter().any(|part| part.path.is_empty());
        let update = DrawingUpdate {
            direction_id: self.direction_id.to_string(),
            screen_id: self.screen_id.clone(),
            step,
            variables: starts_over.then(|| variables.clone()),
            parts,
        };
        *shown = Shown { step, frame: Some(frame), variables };
        let _ = self.updates.unbounded_send(update);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HEAD: &str = r##"{"version":"1.0","variables":{"ink":{"type":"color","value":"#111827"}},"children":[{"id":"root","type":"frame","padding":[48,64],"fill":"#FFFFFF","children":["##;

    fn frame(doc: &Value) -> &Value {
        &doc["children"][0]
    }

    #[test]
    fn nothing_shows_before_the_artboard_opens() {
        for text in ["", "Here is", r#"{"version":"1.0","variables":{"#, r#"{"version":"1.0","children":[{"id":"root","padding":["#] {
            assert_eq!(finished_so_far(text).and_then(|doc| doc["children"].get(0).cloned()), None, "{text}");
        }
    }

    #[test]
    fn the_artboard_shows_as_soon_as_its_children_start() {
        let doc = finished_so_far(HEAD).unwrap();
        assert_eq!(frame(&doc)["padding"], json!([48, 64]));
        assert_eq!(frame(&doc)["children"], json!([]));
        assert_eq!(doc["variables"]["ink"]["value"], "#111827");
    }

    #[test]
    fn an_element_shows_only_once_it_is_finished() {
        let title = r##"{"id":"t","type":"text","content":"Kopi \"Pagi\" {baru}","fill":{"type":"color","color":"#111827"},"fontSize":40}"##;
        let half = &title[..title.len() - 1];
        assert_eq!(frame(&finished_so_far(&format!("{HEAD}{half}")).unwrap())["children"], json!([]));
        let doc = finished_so_far(&format!("{HEAD}{title},{{\"id\":\"next\",\"ty")).unwrap();
        assert_eq!(frame(&doc)["children"].as_array().unwrap().len(), 1);
        assert_eq!(frame(&doc)["children"][0]["content"], "Kopi \"Pagi\" {baru}");
    }

    #[test]
    fn a_group_shows_when_it_opens_and_fills_up() {
        let text = format!(r#"{HEAD}{{"id":"row","type":"frame","layout":"horizontal","children":[{{"id":"a","type":"text"}},{{"id":"b""#);
        let doc = finished_so_far(&text).unwrap();
        assert_eq!(frame(&doc)["children"][0]["children"], json!([{"id": "a", "type": "text"}]));
    }

    #[test]
    fn a_reply_in_a_code_fence_is_read_too() {
        assert!(finished_so_far(&format!("```json\n{HEAD}")).is_some());
    }

    #[test]
    fn text_cut_anywhere_never_shows_something_the_finished_design_lacks() {
        let whole = format!(r##"{HEAD}{{"id":"row","type":"frame","gap":8,"children":[{{"id":"é","type":"text","content":"Rp 25.000 \\ ☕"}}]}},{{"id":"end","type":"rectangle","fill":"#000"}}]}}]}}"##);
        let done: Value = serde_json::from_str(&whole).unwrap();
        for cut in (0..=whole.len()).filter(|i| whole.is_char_boundary(*i)) {
            let Some(doc) = finished_so_far(&whole[..cut]) else { continue };
            let Some(shown) = doc["children"].get(0) else { continue };
            assert!(is_part_of(shown, frame(&done)), "cut at {cut}: {shown}");
        }
        assert_eq!(finished_so_far(&whole).unwrap(), done);
    }

    fn is_part_of(shown: &Value, whole: &Value) -> bool {
        let empty = Vec::new();
        let children = |node: &Value| node["children"].as_array().unwrap_or(&empty).clone();
        let own = |node: &Value| {
            let mut node = node.as_object().unwrap().clone();
            node.remove("children");
            node
        };
        own(shown) == own(whole) && children(shown).iter().zip(children(whole).iter()).all(|(a, b)| is_part_of(a, b)) && children(shown).len() <= children(whole).len()
    }

    #[test]
    fn the_first_look_is_the_whole_artboard() {
        let now = json!({"id": "design-1", "children": [{"id": "a"}]});
        assert_eq!(parts_drawn_since(None, &now), vec![DesignPart { path: vec![], node: now }]);
    }

    #[test]
    fn later_looks_carry_only_what_is_new() {
        let before = json!({"id": "design-1", "children": [{"id": "nav"}, {"id": "row", "children": [{"id": "a"}]}]});
        let now = json!({"id": "design-1", "children": [{"id": "nav"}, {"id": "row", "children": [{"id": "a"}, {"id": "b"}]}, {"id": "foot"}]});
        assert_eq!(
            parts_drawn_since(Some(&before), &now),
            vec![DesignPart { path: vec![1, 1], node: json!({"id": "b"}) }, DesignPart { path: vec![2], node: json!({"id": "foot"}) }]
        );
        assert!(parts_drawn_since(Some(&now), &now).is_empty());
    }

    #[test]
    fn an_element_that_changed_is_sent_again_whole() {
        let before = json!({"id": "design-1", "children": [{"id": "row", "children": [{"id": "a"}]}]});
        let now = json!({"id": "design-1", "children": [{"id": "row", "gap": 8, "children": [{"id": "a"}]}]});
        assert_eq!(parts_drawn_since(Some(&before), &now), vec![DesignPart { path: vec![0], node: now["children"][0].clone() }]);
    }

    #[test]
    fn a_device_that_joins_late_gets_the_whole_artboard_again() {
        let (updates, mut sent) = futures::channel::mpsc::unbounded();
        let live = LiveArtboard::new(&updates, "editorial", "design-1".into());
        let elements: Vec<String> = (0..WHOLE_ARTBOARD_EVERY).map(|n| json!({"id": format!("e{n}")}).to_string()).collect();
        for drawn in 0..WHOLE_ARTBOARD_EVERY as usize {
            live.look(&format!("{HEAD}{}", elements[..drawn].join(",")), |doc| Some((doc["children"][0].clone(), Map::new())));
        }
        let steps: Vec<DrawingUpdate> = std::iter::from_fn(|| sent.try_recv().ok()).collect();
        let whole: Vec<u32> = steps.iter().filter(|update| update.parts[0].path.is_empty()).map(|update| update.step).collect();
        assert_eq!(whole, vec![1, WHOLE_ARTBOARD_EVERY]);
        assert_eq!(steps.last().unwrap().parts[0].node["children"].as_array().unwrap().len(), WHOLE_ARTBOARD_EVERY as usize - 1);
        assert!(steps.last().unwrap().variables.is_some());
    }

    #[test]
    fn starting_over_replaces_the_artboard() {
        let before = json!({"id": "design-1", "children": [{"id": "a"}, {"id": "b"}]});
        let now = json!({"id": "design-1", "children": [{"id": "a"}]});
        assert_eq!(parts_drawn_since(Some(&before), &now), vec![DesignPart { path: vec![], node: now }]);
    }
}
