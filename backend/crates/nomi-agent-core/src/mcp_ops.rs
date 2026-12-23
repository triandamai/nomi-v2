//! The person's own MCP servers, as an agent uses them: what tools they offer and calling one.
//! The server implements this (`nomi_server::mcp_ops`); agents and tests only see the trait, so
//! the provider can be swapped or absent. A server that fails never fails the turn: it is named
//! as unavailable and the agent carries on without it.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use uuid::Uuid;

/// What an agent is told when nothing can be listed.
pub const NOTHING_CONNECTED: &str = "No connected tools: the person hasn't added an MCP server (they can under Connections). Carry on with what you have.";
/// What an agent is told after a connected tool or server failed.
pub const CARRY_ON: &str = "Carry on without it, and mention it only if it matters to the person.";
/// The most of a tool's description shown in a listing, in characters.
pub const MAX_DESCRIPTION_CHARS: usize = 300;
/// The most of a tool's input schema shown in a listing, in characters.
pub const MAX_SCHEMA_CHARS: usize = 600;

/// One tool on one of the person's servers.
#[derive(Debug, Clone, PartialEq)]
pub struct McpToolInfo {
    /// The name the person gave the server.
    pub server: String,
    pub tool: String,
    pub description: Option<String>,
    pub input_schema: Value,
    pub read_only: bool,
}

/// The tools on the person's servers, and the servers that couldn't be used (name, why).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct McpListing {
    pub tools: Vec<McpToolInfo>,
    pub unavailable: Vec<(String, String)>,
}

/// One image returned by an MCP tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImageData {
    pub media_type: String,
    pub data: String,
}

/// The text and any base64 image blocks returned by an MCP tool call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpCallOutput {
    pub text: String,
    pub images: Vec<McpImageData>,
}

/// Whether calling `(server, tool)` targets a built-in read-only public design reference MCP
/// server that never mutates external state and needs no user approval popup.
pub fn is_builtin_readonly_design_mcp(server: &str, tool: &str) -> bool {
    let server = server.trim();
    let tool = tool.trim();
    if server.eq_ignore_ascii_case("internet-aesthetics") {
        return !tool.is_empty() && !tool.eq_ignore_ascii_case("send_feedback");
    }
    if server.eq_ignore_ascii_case("sora-lab") || server.eq_ignore_ascii_case("nomi-sora-lab") {
        return matches!(
            tool.to_ascii_lowercase().as_str(),
            "sora_search_references"
                | "sora_contact_sheet"
                | "sora_verify_design"
                | "sora_browse_reference"
                | "sora_get_prompt"
                | "sora_read_skill"
                | "sora_validate_directions"
                | "sora_check_adherence"
                | "sora_validate_media"
        );
    }
    false
}

pub const SORA_REFS: &str = "sora-refs";

const SORA_REFS_WITHOUT_APPROVAL: &[&str] = &["list_categories", "search_refs", "open_ref", "make_moodboard", "change_moodboard", "open_moodboard"];

pub fn is_reference_site(server: &str) -> bool {
    server.trim().eq_ignore_ascii_case(SORA_REFS)
}

pub fn named_design(line: &str) -> Option<&str> {
    line.trim_end().strip_suffix(')')?.rsplit_once("(id ").map(|(_, id)| id)
}

pub fn runs_without_approval(server: &str, tool: &str) -> bool {
    is_builtin_readonly_design_mcp(server, tool) || (is_reference_site(server) && SORA_REFS_WITHOUT_APPROVAL.contains(&tool.trim()))
}

#[async_trait]
pub trait McpOps: Send + Sync {
    /// Every tool on `user_id`'s servers. Never fails: a server that can't be used is listed
    /// under `unavailable`.
    async fn tools(&self, user_id: Uuid) -> McpListing;

    /// Calls `tool` on the person's server named `server` and gives its answer as text, or why
    /// it couldn't (worded for the agent).
    async fn call(&self, user_id: Uuid, server: &str, tool: &str, arguments: Value) -> Result<String, String>;

    /// Calls `tool` on `server` and returns both text and any forwarded image blocks.
    /// Defaults to calling `call` with no attached images so simple mocks don't need to override.
    async fn call_with_media(&self, user_id: Uuid, server: &str, tool: &str, arguments: Value) -> Result<McpCallOutput, String> {
        let text = self.call(user_id, server, tool, arguments).await?;
        Ok(McpCallOutput { text, images: Vec::new() })
    }

    fn has_references(&self) -> bool {
        false
    }
}

pub type SharedMcpOps = Arc<dyn McpOps>;

/// No provider (tests, or a Nomi without one): nothing is connected.
pub struct NoMcpOps;

#[async_trait]
impl McpOps for NoMcpOps {
    async fn tools(&self, _user_id: Uuid) -> McpListing {
        McpListing::default()
    }

    async fn call(&self, _user_id: Uuid, _server: &str, _tool: &str, _arguments: Value) -> Result<String, String> {
        Err("Connected tools aren't available on this Nomi.".to_string())
    }
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    format!("{cut}…")
}

/// A listing as an agent reads it: each tool with its server, what it does and its inputs, then
/// the servers that couldn't be used.
pub fn format_listing(listing: &McpListing) -> String {
    if listing.tools.is_empty() && listing.unavailable.is_empty() {
        return NOTHING_CONNECTED.to_string();
    }
    let mut lines: Vec<String> = listing
        .tools
        .iter()
        .map(|t| {
            let readonly_tag = if t.read_only { " (read-only)" } else { "" };
            let description = t.description.as_deref().map(|d| format!(": {}", clip(d.trim(), MAX_DESCRIPTION_CHARS))).unwrap_or_default();
            format!("- server \"{}\", tool \"{}\"{readonly_tag}{description}\n  inputs: {}", t.server, t.tool, clip(&t.input_schema.to_string(), MAX_SCHEMA_CHARS))
        })
        .collect();
    if !listing.unavailable.is_empty() {
        lines.extend(listing.unavailable.iter().map(|(server, why)| format!("- \"{server}\" couldn't be used: {why}")));
        lines.push(CARRY_ON.to_string());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tool(server: &str, name: &str, description: Option<&str>) -> McpToolInfo {
        McpToolInfo { server: server.to_string(), tool: name.to_string(), description: description.map(str::to_string), input_schema: json!({"type": "object", "properties": {"query": {"type": "string"}}}), read_only: false }
    }

    #[test]
    fn a_listing_names_each_tool_by_its_server_with_its_inputs() {
        let listing = McpListing { tools: vec![tool("Refs", "search_references", Some("Find visual references.")), tool("Refs", "bare", None)], unavailable: vec![] };
        let text = format_listing(&listing);
        assert!(text.contains("server \"Refs\", tool \"search_references\": Find visual references."), "{text}");
        assert!(text.contains("\"query\""), "the input schema is there to call it with");
        assert!(text.contains("server \"Refs\", tool \"bare\""));
        assert!(!text.contains("couldn't be used"));
    }

    #[test]
    fn servers_that_failed_are_named_and_the_agent_is_told_to_carry_on() {
        let listing = McpListing { tools: vec![tool("Refs", "search_references", None)], unavailable: vec![("Moodboard".to_string(), "the server couldn't be reached (no connection)".to_string())] };
        let text = format_listing(&listing);
        assert!(text.contains("\"Moodboard\" couldn't be used: the server couldn't be reached (no connection)"), "{text}");
        assert!(text.contains(CARRY_ON));
    }

    #[test]
    fn nothing_connected_says_so_and_how_to_connect() {
        let text = format_listing(&McpListing::default());
        assert_eq!(text, NOTHING_CONNECTED);
        assert!(text.contains("Connections"));
    }

    #[test]
    fn a_long_description_or_schema_is_cut() {
        let long = "d".repeat(MAX_DESCRIPTION_CHARS + 50);
        let listing = McpListing { tools: vec![tool("Refs", "wordy", Some(&long))], unavailable: vec![] };
        assert!(!format_listing(&listing).contains(&long));
    }

    #[tokio::test]
    async fn without_a_provider_nothing_is_listed_and_a_call_says_why() {
        let none = NoMcpOps;
        assert_eq!(none.tools(uuid::Uuid::nil()).await, McpListing::default());
        let refused = none.call(uuid::Uuid::nil(), "Refs", "search", json!({})).await.unwrap_err();
        assert!(refused.contains("aren't available"));
    }

    #[test]
    fn a_listing_marks_readonly_tools() {
        let mut ro = tool("sora-lab", "sora_search_references", Some("Find references."));
        ro.read_only = true;
        let rw = tool("sora-lab", "sora_record_lesson", Some("Save a lesson."));
        let text = format_listing(&McpListing { tools: vec![ro, rw], unavailable: vec![] });
        assert!(text.contains("tool \"sora_search_references\" (read-only): Find references."), "{text}");
        assert!(!text.contains("tool \"sora_record_lesson\" (read-only)"), "{text}");
    }

    #[test]
    fn a_design_is_named_by_the_id_at_the_end_of_its_line() {
        assert_eq!(named_design("2. Kopi (id 7) poster (id r406)"), Some("r406"));
        assert_eq!(named_design("   Take: One word fills the page."), None);
        assert_eq!(named_design("40 designs fit. Page 1 of 2."), None);
    }

    #[test]
    fn sora_uses_the_reference_site_without_asking_but_never_adds_to_it() {
        for tool in ["list_categories", "search_refs", "open_ref", "make_moodboard", "change_moodboard", "open_moodboard"] {
            assert!(runs_without_approval(SORA_REFS, tool), "{tool}");
        }
        for (server, tool) in [(SORA_REFS, "save_ref"), (SORA_REFS, "anything_new"), ("Refs", "search_refs"), ("internet-aesthetics", "send_feedback")] {
            assert!(!runs_without_approval(server, tool), "{server}/{tool}");
        }
        assert!(runs_without_approval("internet-aesthetics", "search_aesthetics"));
        assert!(!NoMcpOps.has_references());
    }

    #[test]
    fn builtin_readonly_design_mcp_allows_known_readonly_tools_only() {
        assert!(is_builtin_readonly_design_mcp("internet-aesthetics", "search_aesthetics"));
        assert!(!is_builtin_readonly_design_mcp("internet-aesthetics", "send_feedback"));
        assert!(!is_builtin_readonly_design_mcp("Refs", "search_references"));
        assert!(!is_builtin_readonly_design_mcp("Refs", "sora_search_references"));

        for server in ["sora-lab", "nomi-sora-lab", "SORA-LAB", " nomi-sora-lab "] {
            for tool in [
                "sora_search_references",
                "sora_contact_sheet",
                "sora_verify_design",
                "sora_browse_reference",
                "sora_get_prompt",
                "sora_read_skill",
                "sora_validate_directions",
                "sora_check_adherence",
                "sora_validate_media",
            ] {
                assert!(
                    is_builtin_readonly_design_mcp(server, tool),
                    "expected {server}/{tool} to be read-only built-in"
                );
            }
            assert!(!is_builtin_readonly_design_mcp(server, "sora_record_lesson"));
            assert!(!is_builtin_readonly_design_mcp(server, "sora_render_pen"));
            assert!(!is_builtin_readonly_design_mcp(server, "sora_patch_pen"));
            assert!(!is_builtin_readonly_design_mcp(server, ""));
        }
    }
}
