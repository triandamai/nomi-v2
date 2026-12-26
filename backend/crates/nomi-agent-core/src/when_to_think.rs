use nomi_llm::{ContentBlock, LlmMessage, ReasoningEffort};

use crate::plan_mode::Part;
use crate::subagent::SubAgent;

pub(crate) struct Step<'a> {
    pub agent: &'a dyn SubAgent,
    pub part: Part,
    pub effort: ReasoningEffort,
    pub first: bool,
    pub heard_the_person: bool,
    pub messages: &'a [LlmMessage],
}

impl Step<'_> {
    pub(crate) fn needs_thinking(&self) -> bool {
        self.agent.thinks_on_every_step()
            || self.part == Part::Planner
            || matches!(self.effort, ReasoningEffort::High | ReasoningEffort::Max)
            || self.first
            || self.heard_the_person
            || !self.last_one_went_well()
    }

    fn last_one_went_well(&self) -> bool {
        let [.., asked, answered] = self.messages else { return false };
        let mut results = answered.content.iter().filter_map(|block| match block {
            ContentBlock::ToolResult { tool_use_id, content, is_error } => Some(!is_error && !self.agent.tool_output_is_failure(tool_name(asked, tool_use_id), content)),
            _ => None,
        });
        results.next().is_some_and(|went_well| went_well) && results.all(|went_well| went_well)
    }
}

fn tool_name<'a>(asked: &'a LlmMessage, tool_use_id: &str) -> &'a str {
    asked.content.iter().find_map(|block| if let ContentBlock::ToolUse { id, name, .. } = block { (id == tool_use_id).then_some(name.as_str()) } else { None }).unwrap_or_default()
}
