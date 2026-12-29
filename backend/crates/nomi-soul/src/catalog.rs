//! Embedded canonical seed catalog for every system prompt in Nomi.
//!
//! Each entry compiles a conventional `.md` file from `seed/{core,sub-agents,agents}/` via
//! `include_str!`. On first boot, any missing file is seeded to disk (`SOUL_DIR`) and synced to S3.

use crate::format::SoulGroup;

pub mod ids {
    // Core
    pub const ABOUT_NOMI: &str = "core/about-nomi";
    pub const FINISH_THE_TASK: &str = "core/finish-the-task";
    pub const BACKGROUND_EXECUTION: &str = "core/background-execution";
    pub const REASONING_STYLE: &str = "core/reasoning-style";
    pub const FOLLOW_UP_SUGGESTIONS: &str = "core/follow-up-suggestions";
    pub const LONG_CONTENT_AS_MD: &str = "core/long-content-as-md";
    pub const INTENT_CLASSIFICATION: &str = "core/intent-classification";
    pub const MEMORY_EXTRACTION: &str = "core/memory-extraction";
    pub const MEMORY_PROFILE: &str = "core/memory-profile";
    pub const RECENT_ACTIVITY: &str = "core/recent-activity";
    pub const SUMMARIZE_CHAT: &str = "core/summarize-chat";
    pub const CHAT_EPISODE: &str = "core/chat-episode";
    pub const CHAT_FILE_NOTE: &str = "core/chat-file-note";
    pub const WORK_NOTES: &str = "core/work-notes";
    pub const SECOND_LOOK: &str = "core/second-look";
    pub const DESIGN_CRITIC: &str = "core/design-critic";
    pub const DESIGN_CRAFT_RULES: &str = "core/design-craft-rules";
    pub const SESSION_TITLE: &str = "core/session-title";
    pub const BUILD_FLOW_GUIDE: &str = "core/build-flow-guide";
    pub const MEDIA_FLOW_GUIDE: &str = "core/media-flow-guide";
    pub const BUILD_FIRST: &str = "core/build-first";
    pub const PLAN_MODE: &str = "core/plan-mode";
    pub const ISSUE_CHAT: &str = "core/issue-chat";
    pub const MEMBER_SOUL_WRAPPER: &str = "core/member-soul-wrapper";
    pub const PERSONAL_MEMBER_TEMPLATE: &str = "core/personal-member-template";
    pub const REMIXED_MEMBER_WRAPPER: &str = "core/remixed-member-wrapper";
    pub const SUPPORT_WIDGET: &str = "core/support-widget";
    pub const ATTACHMENT_IMAGE: &str = "core/attachment-image";
    pub const ATTACHMENT_VOICE: &str = "core/attachment-voice";
    pub const ATTACHMENT_AUDIO: &str = "core/attachment-audio";
    pub const ATTACHMENT_VIDEO: &str = "core/attachment-video";
    pub const ATTACHMENT_DOCUMENT: &str = "core/attachment-document";

    // Sub-agents (internal system sub-agents)
    pub const SUPERVISOR: &str = "sub-agents/supervisor";
    pub const PERSONALITY: &str = "sub-agents/personality";

    // Agents (named crew members + specialized playbooks/stage rules)
    pub const CHITCHAT: &str = "agents/chitchat";
    pub const PLANNING: &str = "agents/planning";
    pub const PLANNING_APP_PLAYBOOK: &str = "agents/planning-app-playbook";
    pub const PLANNING_DESIGN_DISCOVERY: &str = "agents/planning-design-discovery";
    pub const DESIGN: &str = "agents/design";
    pub const DESIGN_MEDIA_RULES: &str = "agents/design-media-rules";
    pub const DESIGN_REFERENCES_RULES: &str = "agents/design-references-rules";
    pub const DESIGN_PREVIEW_RULES: &str = "agents/design-preview-rules";
    pub const DESIGN_CHANGE_RULES: &str = "agents/design-change-rules";
    pub const DESIGN_HANDOFF_RULES: &str = "agents/design-handoff-rules";
    pub const CODING: &str = "agents/coding";
    pub const INSPECTOR: &str = "agents/inspector";
    pub const MONEY: &str = "agents/money";
    pub const FILES: &str = "agents/files";
    pub const HEALTH: &str = "agents/health";
    pub const REMINDERS: &str = "agents/reminders";
    pub const WORKSPACE: &str = "agents/workspace";
}

#[derive(Debug, Clone, Copy)]
pub struct SoulSpec {
    pub id: &'static str,
    pub group: SoulGroup,
    pub slug: &'static str,
    pub agent_type: Option<&'static str>,
    /// True when this soul is the primary system soul of its `agent_type`.
    pub is_primary_agent: bool,
    pub remixable: bool,
    pub required_vars: &'static [&'static str],
    pub seed_md: &'static str,
}

impl SoulSpec {
    pub fn relative_path(&self) -> String {
        format!("{}/{}.md", self.group.as_str(), self.slug)
    }
}

pub const CATALOG: &[SoulSpec] = &[
    // Core
    SoulSpec {
        id: ids::ABOUT_NOMI,
        group: SoulGroup::Core,
        slug: "about-nomi",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/about-nomi.md"),
    },
    SoulSpec {
        id: ids::FINISH_THE_TASK,
        group: SoulGroup::Core,
        slug: "finish-the-task",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/finish-the-task.md"),
    },
    SoulSpec {
        id: ids::BACKGROUND_EXECUTION,
        group: SoulGroup::Core,
        slug: "background-execution",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/background-execution.md"),
    },
    SoulSpec {
        id: ids::REASONING_STYLE,
        group: SoulGroup::Core,
        slug: "reasoning-style",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/reasoning-style.md"),
    },
    SoulSpec {
        id: ids::FOLLOW_UP_SUGGESTIONS,
        group: SoulGroup::Core,
        slug: "follow-up-suggestions",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/follow-up-suggestions.md"),
    },
    SoulSpec {
        id: ids::LONG_CONTENT_AS_MD,
        group: SoulGroup::Core,
        slug: "long-content-as-md",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/long-content-as-md.md"),
    },
    SoulSpec {
        id: ids::INTENT_CLASSIFICATION,
        group: SoulGroup::Core,
        slug: "intent-classification",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["labels", "default_label", "options"],
        seed_md: include_str!("../seed/core/intent-classification.md"),
    },
    SoulSpec {
        id: ids::MEMORY_EXTRACTION,
        group: SoulGroup::Core,
        slug: "memory-extraction",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/memory-extraction.md"),
    },
    SoulSpec {
        id: ids::MEMORY_PROFILE,
        group: SoulGroup::Core,
        slug: "memory-profile",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/memory-profile.md"),
    },
    SoulSpec {
        id: ids::RECENT_ACTIVITY,
        group: SoulGroup::Core,
        slug: "recent-activity",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/recent-activity.md"),
    },
    SoulSpec {
        id: ids::SUMMARIZE_CHAT,
        group: SoulGroup::Core,
        slug: "summarize-chat",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/summarize-chat.md"),
    },
    SoulSpec {
        id: ids::CHAT_EPISODE,
        group: SoulGroup::Core,
        slug: "chat-episode",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/chat-episode.md"),
    },
    SoulSpec {
        id: ids::WORK_NOTES,
        group: SoulGroup::Core,
        slug: "work-notes",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/work-notes.md"),
    },
    SoulSpec {
        id: ids::SECOND_LOOK,
        group: SoulGroup::Core,
        slug: "second-look",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/second-look.md"),
    },
    SoulSpec {
        id: ids::DESIGN_CRITIC,
        group: SoulGroup::Core,
        slug: "design-critic",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/design-critic.md"),
    },
    SoulSpec {
        id: ids::DESIGN_CRAFT_RULES,
        group: SoulGroup::Core,
        slug: "design-craft-rules",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/design-craft-rules.md"),
    },
    SoulSpec {
        id: ids::CHAT_FILE_NOTE,
        group: SoulGroup::Core,
        slug: "chat-file-note",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/chat-file-note.md"),
    },
    SoulSpec {
        id: ids::SESSION_TITLE,
        group: SoulGroup::Core,
        slug: "session-title",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/session-title.md"),
    },
    SoulSpec {
        id: ids::BUILD_FLOW_GUIDE,
        group: SoulGroup::Core,
        slug: "build-flow-guide",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/build-flow-guide.md"),
    },
    SoulSpec {
        id: ids::MEDIA_FLOW_GUIDE,
        group: SoulGroup::Core,
        slug: "media-flow-guide",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/media-flow-guide.md"),
    },
    SoulSpec {
        id: ids::BUILD_FIRST,
        group: SoulGroup::Core,
        slug: "build-first",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/build-first.md"),
    },
    SoulSpec {
        id: ids::PLAN_MODE,
        group: SoulGroup::Core,
        slug: "plan-mode",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/plan-mode.md"),
    },
    SoulSpec {
        id: ids::ISSUE_CHAT,
        group: SoulGroup::Core,
        slug: "issue-chat",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["number", "title", "assignee"],
        seed_md: include_str!("../seed/core/issue-chat.md"),
    },
    SoulSpec {
        id: ids::MEMBER_SOUL_WRAPPER,
        group: SoulGroup::Core,
        slug: "member-soul-wrapper",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["soul"],
        seed_md: include_str!("../seed/core/member-soul-wrapper.md"),
    },
    SoulSpec {
        id: ids::PERSONAL_MEMBER_TEMPLATE,
        group: SoulGroup::Core,
        slug: "personal-member-template",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["name", "role"],
        seed_md: include_str!("../seed/core/personal-member-template.md"),
    },
    SoulSpec {
        id: ids::REMIXED_MEMBER_WRAPPER,
        group: SoulGroup::Core,
        slug: "remixed-member-wrapper",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["name", "system_soul", "individual_soul"],
        seed_md: include_str!("../seed/core/remixed-member-wrapper.md"),
    },
    SoulSpec {
        id: ids::SUPPORT_WIDGET,
        group: SoulGroup::Core,
        slug: "support-widget",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &["product", "json_shape", "ui_instruction", "kb"],
        seed_md: include_str!("../seed/core/support-widget.md"),
    },
    SoulSpec {
        id: ids::ATTACHMENT_IMAGE,
        group: SoulGroup::Core,
        slug: "attachment-image",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/attachment-image.md"),
    },
    SoulSpec {
        id: ids::ATTACHMENT_VOICE,
        group: SoulGroup::Core,
        slug: "attachment-voice",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/attachment-voice.md"),
    },
    SoulSpec {
        id: ids::ATTACHMENT_AUDIO,
        group: SoulGroup::Core,
        slug: "attachment-audio",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/attachment-audio.md"),
    },
    SoulSpec {
        id: ids::ATTACHMENT_VIDEO,
        group: SoulGroup::Core,
        slug: "attachment-video",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/attachment-video.md"),
    },
    SoulSpec {
        id: ids::ATTACHMENT_DOCUMENT,
        group: SoulGroup::Core,
        slug: "attachment-document",
        agent_type: None,
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/core/attachment-document.md"),
    },
    // Sub-agents
    SoulSpec {
        id: ids::SUPERVISOR,
        group: SoulGroup::SubAgents,
        slug: "supervisor",
        agent_type: Some("supervisor"),
        is_primary_agent: true,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/sub-agents/supervisor.md"),
    },
    SoulSpec {
        id: ids::PERSONALITY,
        group: SoulGroup::SubAgents,
        slug: "personality",
        agent_type: Some("personality"),
        is_primary_agent: true,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/sub-agents/personality.md"),
    },
    // Agents
    SoulSpec {
        id: ids::CHITCHAT,
        group: SoulGroup::Agents,
        slug: "chitchat",
        agent_type: Some("chitchat"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/chitchat.md"),
    },
    SoulSpec {
        id: ids::PLANNING,
        group: SoulGroup::Agents,
        slug: "planning",
        agent_type: Some("planning"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/planning.md"),
    },
    SoulSpec {
        id: ids::PLANNING_APP_PLAYBOOK,
        group: SoulGroup::Agents,
        slug: "planning-app-playbook",
        agent_type: Some("planning"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/planning-app-playbook.md"),
    },
    SoulSpec {
        id: ids::PLANNING_DESIGN_DISCOVERY,
        group: SoulGroup::Agents,
        slug: "planning-design-discovery",
        agent_type: Some("planning"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/planning-design-discovery.md"),
    },
    SoulSpec {
        id: ids::DESIGN,
        group: SoulGroup::Agents,
        slug: "design",
        agent_type: Some("design"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design.md"),
    },
    SoulSpec {
        id: ids::DESIGN_MEDIA_RULES,
        group: SoulGroup::Agents,
        slug: "design-media-rules",
        agent_type: Some("design"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design-media-rules.md"),
    },
    SoulSpec {
        id: ids::DESIGN_REFERENCES_RULES,
        group: SoulGroup::Agents,
        slug: "design-references-rules",
        agent_type: Some("design"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design-references-rules.md"),
    },
    SoulSpec {
        id: ids::DESIGN_PREVIEW_RULES,
        group: SoulGroup::Agents,
        slug: "design-preview-rules",
        agent_type: Some("design"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design-preview-rules.md"),
    },
    SoulSpec {
        id: ids::DESIGN_CHANGE_RULES,
        group: SoulGroup::Agents,
        slug: "design-change-rules",
        agent_type: Some("design"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design-change-rules.md"),
    },
    SoulSpec {
        id: ids::DESIGN_HANDOFF_RULES,
        group: SoulGroup::Agents,
        slug: "design-handoff-rules",
        agent_type: Some("design"),
        is_primary_agent: false,
        remixable: false,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/design-handoff-rules.md"),
    },
    SoulSpec {
        id: ids::CODING,
        group: SoulGroup::Agents,
        slug: "coding",
        agent_type: Some("coding"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/coding.md"),
    },
    SoulSpec {
        id: ids::INSPECTOR,
        group: SoulGroup::Agents,
        slug: "inspector",
        agent_type: Some("inspector"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/inspector.md"),
    },
    SoulSpec {
        id: ids::MONEY,
        group: SoulGroup::Agents,
        slug: "money",
        agent_type: Some("money"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/money.md"),
    },
    SoulSpec {
        id: ids::FILES,
        group: SoulGroup::Agents,
        slug: "files",
        agent_type: Some("files"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/files.md"),
    },
    SoulSpec {
        id: ids::HEALTH,
        group: SoulGroup::Agents,
        slug: "health",
        agent_type: Some("health"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/health.md"),
    },
    SoulSpec {
        id: ids::REMINDERS,
        group: SoulGroup::Agents,
        slug: "reminders",
        agent_type: Some("reminders"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/reminders.md"),
    },
    SoulSpec {
        id: ids::WORKSPACE,
        group: SoulGroup::Agents,
        slug: "workspace",
        agent_type: Some("workspace"),
        is_primary_agent: true,
        remixable: true,
        required_vars: &[],
        seed_md: include_str!("../seed/agents/workspace.md"),
    },
];

pub fn find(id: &str) -> Option<&'static SoulSpec> {
    CATALOG.iter().find(|s| s.id == id)
}

pub fn find_by_group_slug(group: &str, slug: &str) -> Option<&'static SoulSpec> {
    let parsed = SoulGroup::parse(group)?;
    CATALOG
        .iter()
        .find(|s| s.group == parsed && s.slug == slug)
}

pub fn find_primary_agent(agent_type: &str) -> Option<&'static SoulSpec> {
    CATALOG
        .iter()
        .find(|s| s.is_primary_agent && s.agent_type == Some(agent_type))
}

pub fn is_remixable_agent(agent_type: &str) -> bool {
    find_primary_agent(agent_type).is_some_and(|s| s.remixable)
}

pub fn remixable_agents() -> Vec<&'static SoulSpec> {
    CATALOG
        .iter()
        .filter(|s| s.is_primary_agent && s.remixable)
        .collect()
}
