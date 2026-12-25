use nomi_llm::{ContentBlock, LlmMessage};

#[derive(Debug, Clone, Copy)]
pub struct OnlyLooking {
    pub moves: &'static [&'static str],
    pub after_steps: usize,
    pub reminder: &'static str,
}

impl OnlyLooking {
    pub fn due(&self, this_run: &[LlmMessage]) -> bool {
        let steps: Vec<bool> = this_run.iter().filter_map(|message| self.step_moves(message)).collect();
        let Some(last_move) = steps.iter().rposition(|moves| *moves) else { return false };
        let looked = steps.len() - 1 - last_move;
        looked > 0 && looked % self.after_steps == 0
    }

    fn step_moves(&self, message: &LlmMessage) -> Option<bool> {
        let calls: Vec<&str> = message.content.iter().filter_map(|block| if let ContentBlock::ToolUse { name, .. } = block { Some(name.as_str()) } else { None }).collect();
        (!calls.is_empty()).then(|| calls.iter().any(|name| self.moves.contains(name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_llm::LlmRole;
    use serde_json::json;

    const KODA: OnlyLooking = OnlyLooking { moves: &["write_file", "edit_file", "build_ready"], after_steps: 6, reminder: "Go to the final check" };

    fn steps(names: &[&str]) -> Vec<LlmMessage> {
        names
            .iter()
            .map(|step| LlmMessage {
                role: LlmRole::Assistant,
                content: step.split('+').map(|name| ContentBlock::ToolUse { id: name.into(), name: name.into(), input: json!({}), thought_signature: None }).collect(),
            })
            .collect()
    }

    fn due_after(names: &[&str]) -> Vec<usize> {
        let all = steps(names);
        (1..=all.len()).filter(|&n| KODA.due(&all[..n])).collect()
    }

    #[test]
    fn it_is_due_after_every_six_steps_without_a_change() {
        let looking = ["read_file", "search_files", "read_file+read_file", "list_files", "run_command", "read_file"];
        assert_eq!(due_after(&[&["write_file"][..], &looking, &looking].concat()), [7, 13]);
    }

    #[test]
    fn a_change_starts_the_count_again() {
        let row = ["write_file", "read_file", "read_file", "read_file", "read_file", "read_file", "read_file+edit_file", "read_file", "read_file", "read_file", "read_file", "read_file"];
        assert_eq!(due_after(&row), [0usize; 0]);
    }

    #[test]
    fn reading_before_the_first_change_is_fine() {
        assert_eq!(due_after(&["read_guide"; 14]), [0usize; 0]);
    }

    #[test]
    fn a_message_without_a_tool_is_not_a_step() {
        let mut messages = steps(&["write_file", "read_file", "read_file", "read_file", "read_file", "read_file", "read_file"]);
        assert!(KODA.due(&messages));
        messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "Tambahin diskon".into() }] });
        assert!(KODA.due(&messages));
        messages.truncate(6);
        assert!(!KODA.due(&messages));
    }
}
