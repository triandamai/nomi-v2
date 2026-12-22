//! Conventional Markdown + YAML frontmatter parser and validator for Nomi souls.
//!
//! Every soul file follows the standard agent `.md` convention (`---` frontmatter block followed
//! by Markdown instructions), compatible with `SKILL.md` / `AGENTS.md` / `SOUL.md` tooling:
//!
//! ```markdown
//! ---
//! id: agents/coding
//! name: Koda
//! group: agents
//! agent_type: coding
//! description: "Developer who builds, edits, and ships web apps."
//! remixable: true
//! variables: []
//! ---
//!
//! You are Koda...
//! ```

use serde::{Deserialize, Serialize};

/// Maximum size of a single soul Markdown file (64 KiB).
pub const MAX_SOUL_BYTES: usize = 65_536;

const FENCE: &str = "---\n";
const CLOSING_FENCE: &str = "\n---\n";
const BOM: char = '\u{feff}';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SoulGroup {
    Core,
    SubAgents,
    Agents,
}

impl SoulGroup {
    pub const ALL: [SoulGroup; 3] = [SoulGroup::Core, SoulGroup::SubAgents, SoulGroup::Agents];

    pub fn as_str(self) -> &'static str {
        match self {
            SoulGroup::Core => "core",
            SoulGroup::SubAgents => "sub-agents",
            SoulGroup::Agents => "agents",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "core" => Some(SoulGroup::Core),
            "sub-agents" | "sub_agents" => Some(SoulGroup::SubAgents),
            "agents" => Some(SoulGroup::Agents),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoulFrontmatter {
    pub id: String,
    pub name: String,
    pub group: SoulGroup,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_type: Option<String>,
    pub description: String,
    #[serde(default)]
    pub remixable: bool,
    #[serde(default)]
    pub variables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoulDocument {
    pub meta: SoulFrontmatter,
    pub body: String,
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("soul file exceeds maximum size of {MAX_SOUL_BYTES} bytes")]
    TooLarge,
    #[error("soul file must start with a YAML frontmatter block between --- lines")]
    MissingFrontmatter,
    #[error("frontmatter is missing required field '{0}'")]
    MissingField(&'static str),
    #[error("unknown soul group '{0}' (expected core, sub-agents, or agents)")]
    InvalidGroup(String),
    #[error("soul prompt body must not be empty")]
    EmptyBody,
    #[error("frontmatter id '{found}' does not match expected '{expected}'")]
    IdMismatch { expected: String, found: String },
    #[error("frontmatter group '{found}' does not match expected '{expected}'")]
    GroupMismatch { expected: String, found: String },
    #[error("soul body is missing required template placeholder '{{{0}}}'")]
    MissingVariable(String),
}

pub(crate) fn normalise(text: &str) -> String {
    text.strip_prefix(BOM).unwrap_or(text).replace("\r\n", "\n")
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        return inner.replace("\\\"", "\"").replace("\\\\", "\\");
    }
    if let Some(inner) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
        return inner.replace("''", "'");
    }
    value.to_string()
}

fn parse_list(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or(trimmed);
    inner
        .split(',')
        .map(unquote)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_markdown(raw: &str) -> Result<SoulDocument, ParseError> {
    if raw.len() > MAX_SOUL_BYTES {
        return Err(ParseError::TooLarge);
    }
    let normalized = normalise(raw);
    let rest = normalized
        .strip_prefix(FENCE)
        .ok_or(ParseError::MissingFrontmatter)?;
    let (block, body_raw) = match rest.strip_prefix(FENCE) {
        Some(body) => ("", body),
        None => {
            let end = rest
                .find(CLOSING_FENCE)
                .ok_or(ParseError::MissingFrontmatter)?;
            (&rest[..end], &rest[end + CLOSING_FENCE.len()..])
        }
    };

    let mut id = None;
    let mut name = None;
    let mut group_raw = None;
    let mut agent_type = None;
    let mut description = String::new();
    let mut remixable = false;
    let mut variables = Vec::new();
    let mut in_variables_list = false;

    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if in_variables_list {
            if let Some(item) = trimmed.strip_prefix("- ") {
                let var = unquote(item);
                if !var.is_empty() {
                    variables.push(var);
                }
                continue;
            }
            in_variables_list = false;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "id" => id = Some(unquote(value)),
            "name" => name = Some(unquote(value)),
            "group" => group_raw = Some(unquote(value)),
            "agent_type" => {
                let parsed = unquote(value);
                if !parsed.is_empty() && parsed != "null" && parsed != "~" {
                    agent_type = Some(parsed);
                }
            }
            "description" => description = unquote(value),
            "remixable" => remixable = matches!(unquote(value).as_str(), "true" | "yes" | "1"),
            "variables" => {
                if value.is_empty() {
                    in_variables_list = true;
                } else {
                    variables = parse_list(value);
                }
            }
            _ => {}
        }
    }

    let id = id.filter(|s| !s.is_empty()).ok_or(ParseError::MissingField("id"))?;
    let name = name
        .filter(|s| !s.is_empty())
        .ok_or(ParseError::MissingField("name"))?;
    let group_str = group_raw
        .filter(|s| !s.is_empty())
        .ok_or(ParseError::MissingField("group"))?;
    let group = SoulGroup::parse(&group_str).ok_or(ParseError::InvalidGroup(group_str))?;

    let body = body_raw.trim().to_string();
    if body.is_empty() {
        return Err(ParseError::EmptyBody);
    }

    Ok(SoulDocument {
        meta: SoulFrontmatter {
            id,
            name,
            group,
            agent_type,
            description,
            remixable,
            variables,
        },
        body,
        raw: normalized,
    })
}

pub fn validate_for_catalog(
    raw: &str,
    expected_id: &str,
    expected_group: SoulGroup,
    required_vars: &[&str],
) -> Result<SoulDocument, ParseError> {
    let doc = parse_markdown(raw)?;
    if doc.meta.id != expected_id {
        return Err(ParseError::IdMismatch {
            expected: expected_id.to_string(),
            found: doc.meta.id,
        });
    }
    if doc.meta.group != expected_group {
        return Err(ParseError::GroupMismatch {
            expected: expected_group.as_str().to_string(),
            found: doc.meta.group.as_str().to_string(),
        });
    }
    for var in required_vars {
        let placeholder = format!("{{{var}}}");
        if !doc.body.contains(&placeholder) {
            return Err(ParseError::MissingVariable((*var).to_string()));
        }
    }
    Ok(doc)
}

pub fn render_template(body: &str, vars: &[(&str, &str)]) -> String {
    let mut rendered = body.to_string();
    for (key, value) in vars {
        rendered = rendered.replace(&format!("{{{key}}}"), value);
    }
    rendered
}
