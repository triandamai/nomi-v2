use nomi_llm::{ContentBlock, LlmMessage};

#[derive(Debug, Clone, Copy)]
pub struct OnlyLooking {
    pub moves: &'static [&'static str],
    pub after_steps: usize,
    pub reminder: &'static str,
    pub big_moves: &'static [&'static str],
    pub after_small_steps: usize,
    pub small_reminder: &'static str,
}

impl OnlyLooking {
    pub fn due(&self, this_run: &[LlmMessage]) -> Option<&'static str> {
        let steps: Vec<Vec<&str>> = this_run.iter().map(tools_called).filter(|calls| !calls.is_empty()).collect();
        let every = |after: usize, moves: &[&str]| steps_since(&steps, moves).is_some_and(|since| since > 0 && since % after == 0);
        if every(self.after_steps, self.moves) {
            return Some(self.reminder);
        }
        every(self.after_small_steps, self.big_moves).then_some(self.small_reminder)
    }
}

fn tools_called(message: &LlmMessage) -> Vec<&str> {
    message.content.iter().filter_map(|block| if let ContentBlock::ToolUse { name, .. } = block { Some(name.as_str()) } else { None }).collect()
}

fn steps_since(steps: &[Vec<&str>], moves: &[&str]) -> Option<usize> {
    let last = steps.iter().rposition(|calls| calls.iter().any(|name| moves.contains(name)))?;
    Some(steps.len() - 1 - last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_llm::LlmRole;
    use serde_json::json;

    const KODA: OnlyLooking = OnlyLooking {
        moves: &["write_file", "edit_file", "build_ready"],
        after_steps: 6,
        reminder: "Go to the final check",
        big_moves: &["write_file", "build_ready"],
        after_small_steps: 10,
        small_reminder: "No more small changes",
    };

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
        (1..=all.len()).filter(|&n| KODA.due(&all[..n]) == Some(KODA.reminder)).collect()
    }

    fn told_to_stop_polishing_after(names: &[&str]) -> Vec<usize> {
        let all = steps(names);
        (1..=all.len()).filter(|&n| KODA.due(&all[..n]) == Some(KODA.small_reminder)).collect()
    }

    #[test]
    fn small_changes_after_the_last_page_lead_to_the_final_check() {
        let polishing = ["edit_file", "read_file"].repeat(5);
        assert_eq!(told_to_stop_polishing_after(&[&["write_file"][..], &polishing, &polishing].concat()), [11, 21]);
        assert_eq!(told_to_stop_polishing_after(&[&["write_file"][..], &polishing[..8], &["write_file"], &polishing[..8], &["build_ready"], &polishing[..8]].concat()), [0usize; 0], "a new page or a check starts the count again");
        assert_eq!(told_to_stop_polishing_after(&["edit_file"; 30]), [0usize; 0], "a small change to a finished app is left alone");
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
        assert!(KODA.due(&messages).is_some());
        messages.push(LlmMessage { role: LlmRole::User, content: vec![ContentBlock::Text { text: "Tambahin diskon".into() }] });
        assert!(KODA.due(&messages).is_some());
        messages.truncate(6);
        assert!(KODA.due(&messages).is_none());
    }
}
