use base64::Engine as _;
use serde_json::{json, Value};
use uuid::Uuid;

use nomi_i18n::Locale;
use nomi_llm::ToolDefinition;

use crate::code_interactor::{AgentCodeInteractor, CodeContext};
use crate::content_block::{ToolMedia, ToolOutcome};

pub const OPEN_APP_PAGE_TOOL_NAME: &str = "open_app_page";
pub const NOT_OPENED_HERE: &str = "This app runs in the person's own browser, so its pages can't be opened from here.";
const TEXT_SHOWN: usize = 3_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Viewport {
    #[default]
    Phone,
    Desktop,
}

impl Viewport {
    fn parse(value: Option<&str>) -> Self {
        if value == Some("desktop") { Viewport::Desktop } else { Viewport::Phone }
    }

    pub fn size(self) -> (u32, u32) {
        match self {
            Viewport::Phone => (390, 844),
            Viewport::Desktop => (1280, 800),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageProblem {
    DoesNotOpen { why: String },
    ScriptError { error: String },
    Empty,
    DeadLink { to: String, label: String },
    WiderThanScreen { sticks_out: Vec<String> },
}

impl PageProblem {
    pub fn for_builder(&self, path: &str) -> String {
        match self {
            PageProblem::DoesNotOpen { why } => format!("{path} doesn't open: {why}"),
            PageProblem::ScriptError { error } => format!("{path} has a script error: {error}"),
            PageProblem::Empty => format!("{path} opens but shows nothing"),
            PageProblem::DeadLink { to, label } if label.is_empty() => format!("{path} links to {to}, which isn't there"),
            PageProblem::DeadLink { to, label } => format!("{path} links to {to} (\"{label}\"), which isn't there"),
            PageProblem::WiderThanScreen { sticks_out } if sticks_out.is_empty() => format!("{path} is wider than the screen"),
            PageProblem::WiderThanScreen { sticks_out } => format!("{path} is wider than the screen; sticking out: {}", sticks_out.join(", ")),
        }
    }

    pub fn for_person(&self, page: &str, locale: Locale) -> String {
        match self {
            PageProblem::DoesNotOpen { .. } => locale.tf("app_check.does_not_open", &[("page", page)]),
            PageProblem::ScriptError { .. } => locale.tf("app_check.script_error", &[("page", page)]),
            PageProblem::Empty => locale.tf("app_check.empty", &[("page", page)]),
            PageProblem::DeadLink { label, .. } if label.is_empty() => locale.tf("app_check.dead_link_without_words", &[("page", page)]),
            PageProblem::DeadLink { label, .. } => locale.tf("app_check.dead_link", &[("page", page), ("link", label)]),
            PageProblem::WiderThanScreen { .. } => locale.tf("app_check.wider_than_screen", &[("page", page)]),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageCheck {
    pub path: String,
    pub title: String,
    pub text: String,
    pub picture: Option<Vec<u8>>,
    pub problems: Vec<PageProblem>,
}

impl PageCheck {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn as_media(&self) -> Option<ToolMedia> {
        let picture = self.picture.as_ref()?;
        Some(ToolMedia { media_type: "image/png".to_string(), data: base64::engine::general_purpose::STANDARD.encode(picture), name: format!("{} on screen", self.path) })
    }

    fn for_builder(&self) -> String {
        let problems = if self.ok() { "Nothing wrong found.".to_string() } else { self.problems.iter().map(|problem| format!("- {}", problem.for_builder(&self.path))).collect::<Vec<_>>().join("\n") };
        let text: String = self.text.chars().take(TEXT_SHOWN).collect();
        format!("{} \"{}\"\n{problems}\n\nText on the page:\n{}", self.path, self.title, if text.is_empty() { "(none)" } else { &text })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppCheck {
    pub pages: Vec<PageCheck>,
}

impl AppCheck {
    pub fn problems(&self) -> impl Iterator<Item = (&str, &PageProblem)> {
        self.pages.iter().flat_map(|page| page.problems.iter().map(|problem| (page.path.as_str(), problem)))
    }
}

pub fn open_app_page_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: OPEN_APP_PAGE_TOOL_NAME.to_string(),
        description: "Open one page of the project's running app and look at it: what is on it, errors, what sticks out of the screen, and a picture when you can see pictures. Changes nothing.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "project_id": { "type": "string" },
                "path": { "type": "string", "description": "The page's address in the app, like /laporan" },
                "viewport": { "type": "string", "enum": ["phone", "desktop"], "description": "How wide the screen is. phone when left out" }
            },
            "required": ["project_id", "path"]
        }),
    }
}

pub fn page_path(path: &str) -> String {
    let path = path.trim();
    if path.starts_with('/') { path.to_string() } else { format!("/{path}") }
}

pub async fn open_app_page(interactor: &dyn AgentCodeInteractor, user_id: Uuid, input: &Value) -> Result<ToolOutcome, String> {
    let field = |name: &str| input.get(name).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
    let project_id = field("project_id").and_then(|id| id.parse::<Uuid>().ok()).ok_or("project_id must be a project's id")?;
    let path = page_path(field("path").ok_or("path is required, like /laporan")?);
    let page = interactor.open_page(CodeContext { project_id, user_id }, &path, Viewport::parse(field("viewport"))).await?;
    Ok(ToolOutcome::text(page.for_builder()).with_media(page.as_media().into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_person_reads_plain_words_and_the_builder_reads_the_cause() {
        let problems = [
            (PageProblem::DoesNotOpen { why: "it answers with status 500".into() }, "/laporan doesn't open: it answers with status 500", "Laporan belum bisa dibuka"),
            (PageProblem::ScriptError { error: "total is not defined (src/a.ts:3)".into() }, "/laporan has a script error: total is not defined (src/a.ts:3)", "Ada yang rusak di Laporan"),
            (PageProblem::Empty, "/laporan opens but shows nothing", "Laporan masih kosong"),
            (PageProblem::DeadLink { to: "/stok".into(), label: "Stok".into() }, "/laporan links to /stok (\"Stok\"), which isn't there", "Tautan \"Stok\" di Laporan belum membuka apa-apa"),
            (PageProblem::DeadLink { to: "/stok".into(), label: String::new() }, "/laporan links to /stok, which isn't there", "Ada tautan di Laporan yang belum membuka apa-apa"),
            (PageProblem::WiderThanScreen { sticks_out: vec!["table.daftar \"Es kopi\"".into()] }, "/laporan is wider than the screen; sticking out: table.daftar \"Es kopi\"", "Laporan lebih lebar dari layar HP"),
        ];
        for (problem, builder, person) in problems {
            assert_eq!(problem.for_builder("/laporan"), builder);
            assert_eq!(problem.for_person("Laporan", Locale::Id), person);
            assert!(!problem.for_person("Laporan", Locale::En).contains("app_check."));
        }
    }
}
