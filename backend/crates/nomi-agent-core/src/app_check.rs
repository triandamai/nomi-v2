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

    pub fn named(self) -> &'static str {
        match self {
            Viewport::Phone => "on a phone",
            Viewport::Desktop => "on a computer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutFault {
    TouchesTheEdge,
    LiesOnTop,
    NoRoom,
    Twice,
    BrokenWords,
    BrokenPrice,
    OffTheBottom,
    CutName,
    WithoutWords,
    WeakText,
    TooClose,
    BesideButton,
}

impl LayoutFault {
    fn for_builder(self) -> &'static str {
        match self {
            LayoutFault::TouchesTheEdge => "something touches the edge of its box, so give that box space inside",
            LayoutFault::LiesOnTop => "one text lies on top of another",
            LayoutFault::NoRoom => "a list has no room left",
            LayoutFault::Twice => "the same bar is on the page twice, so draw it only in the shared layout",
            LayoutFault::BrokenWords => "a text has so little room that its words break into letters",
            LayoutFault::BrokenPrice => "a price is broken over two lines, so keep it on one with whitespace-nowrap and give it the room",
            LayoutFault::OffTheBottom => "a panel starts below the header but is as high as the whole screen, so its button falls off the bottom",
            LayoutFault::CutName => "a name is cut off with dots, so let it take a second line",
            LayoutFault::WithoutWords => "the menu shows icons without words, so give every page its word under the icon",
            LayoutFault::WeakText => "a text is hard to read on what lies behind it, so change how light or dark it is: 4.5:1 for normal text, 3:1 for large text",
            LayoutFault::TooClose => "a button is pressed against what lies beside it, so give it the same space on every side, at least 8px",
            LayoutFault::BesideButton => "a status label sits right beside a button and reads as a second one, so put the status up with the name and let the button stand alone",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageProblem {
    DoesNotOpen { why: String },
    ScriptError { error: String },
    Empty,
    NoDesign,
    Covered { on: Viewport, what: Vec<String> },
    DeadButton { on: Viewport, after: Vec<String>, button: String },
    DeadLink { to: String, label: String },
    WiderThanScreen { sticks_out: Vec<String> },
    PicturesNotThere { what: Vec<String> },
    Layout { fault: LayoutFault, on: Viewport, what: Vec<String> },
}

impl PageProblem {
    pub fn for_builder(&self, path: &str) -> String {
        match self {
            PageProblem::DoesNotOpen { why } => format!("{path} doesn't open: {why}"),
            PageProblem::ScriptError { error } => format!("{path} has a script error: {error}"),
            PageProblem::Empty => format!("{path} opens but shows nothing"),
            PageProblem::NoDesign => format!("{path} shows no design at all: the main CSS file isn't loaded. In SvelteKit src/routes/+layout.svelte starts with import './layout.css'"),
            PageProblem::Covered { on, what } => format!("{path} {}: a button lies under another bar, so nobody can press it: {}", on.named(), what.join("; ")),
            PageProblem::DeadButton { on, after, button } => {
                let after = after.iter().map(|pressed| format!("\"{pressed}\"")).collect::<Vec<_>>().join(", then ");
                format!("{path} {}: after pressing {after}, the button \"{button}\" does nothing: nothing is sent and nothing on the page changes. Read what its onclick or the onsubmit of its form really points to", on.named())
            }
            PageProblem::DeadLink { to, label } if label.is_empty() => format!("{path} links to {to}, which isn't there"),
            PageProblem::DeadLink { to, label } => format!("{path} links to {to} (\"{label}\"), which isn't there"),
            PageProblem::WiderThanScreen { sticks_out } if sticks_out.is_empty() => format!("{path} is wider than the screen"),
            PageProblem::WiderThanScreen { sticks_out } => format!("{path} is wider than the screen; sticking out: {}", sticks_out.join(", ")),
            PageProblem::PicturesNotThere { what } => format!("{path} shows pictures that aren't there: {}. Correct each address where the app keeps it. Example data that is already saved keeps the old address until the app changes it there too", what.join(", ")),
            PageProblem::Layout { fault, on, what } => format!("{path} {}: {}: {}", on.named(), fault.for_builder(), what.join("; ")),
        }
    }

    pub fn is_layout(&self) -> bool {
        matches!(self, PageProblem::Layout { .. })
    }

    pub fn for_person(&self, page: &str, locale: Locale) -> Option<String> {
        let said = match self {
            PageProblem::DoesNotOpen { .. } => locale.tf("app_check.does_not_open", &[("page", page)]),
            PageProblem::ScriptError { .. } => locale.tf("app_check.script_error", &[("page", page)]),
            PageProblem::Empty => locale.tf("app_check.empty", &[("page", page)]),
            PageProblem::NoDesign => locale.tf("app_check.no_design", &[("page", page)]),
            PageProblem::Covered { .. } => locale.tf("app_check.covered", &[("page", page)]),
            PageProblem::DeadButton { button, .. } => locale.tf("app_check.dead_button", &[("page", page), ("button", button)]),
            PageProblem::DeadLink { label, .. } if label.is_empty() => locale.tf("app_check.dead_link_without_words", &[("page", page)]),
            PageProblem::DeadLink { label, .. } => locale.tf("app_check.dead_link", &[("page", page), ("link", label)]),
            PageProblem::WiderThanScreen { .. } => locale.tf("app_check.wider_than_screen", &[("page", page)]),
            PageProblem::PicturesNotThere { .. } => locale.tf("app_check.pictures_not_there", &[("page", page)]),
            PageProblem::Layout { .. } => return None,
        };
        Some(said)
    }
}

fn as_png(picture: &[u8], name: String) -> ToolMedia {
    ToolMedia { media_type: "image/png".to_string(), data: base64::engine::general_purpose::STANDARD.encode(picture), name }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageCheck {
    pub path: String,
    pub title: String,
    pub text: String,
    pub picture: Option<Vec<u8>>,
    pub picture_on_computer: Option<Vec<u8>>,
    pub picture_in_use: Option<Vec<u8>>,
    pub picture_in_use_on_computer: Option<Vec<u8>>,
    pub products_without_picture: Vec<String>,
    pub products_with_picture: usize,
    pub problems: Vec<PageProblem>,
}

impl PageCheck {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn does_not_open(&self) -> bool {
        self.problems.iter().any(|problem| matches!(problem, PageProblem::DoesNotOpen { .. }))
    }

    pub fn as_media(&self) -> Option<ToolMedia> {
        Some(as_png(self.picture.as_ref()?, format!("{} on screen", self.path)))
    }

    pub fn on_every_screen(&self) -> impl Iterator<Item = ToolMedia> + '_ {
        let screens = [
            (&self.picture, "", Viewport::Phone),
            (&self.picture_on_computer, "", Viewport::Desktop),
            (&self.picture_in_use, " with something chosen", Viewport::Phone),
            (&self.picture_in_use_on_computer, " with something chosen", Viewport::Desktop),
        ];
        screens.into_iter().filter_map(|(picture, when, on)| Some(as_png(picture.as_ref()?, format!("{}{when} {}", self.path, on.named()))))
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
    pub code_mistakes: Vec<String>,
}

impl AppCheck {
    pub fn problems(&self) -> impl Iterator<Item = (&str, &PageProblem)> {
        self.pages.iter().flat_map(|page| page.problems.iter().map(|problem| (page.path.as_str(), problem)))
    }
}

pub fn open_app_page_tool_definition() -> ToolDefinition {
    ToolDefinition {
        name: OPEN_APP_PAGE_TOOL_NAME.to_string(),
        description: "Open one page of the project's running app and look at it: what is on it, errors, what sticks out of the screen, touches the edge of its box or lies on something else, and a picture when you can see pictures. Changes nothing.".to_string(),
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
            (PageProblem::NoDesign, "/laporan shows no design at all: the main CSS file isn't loaded. In SvelteKit src/routes/+layout.svelte starts with import './layout.css'", "Laporan tampil tanpa desain"),
            (
                PageProblem::PicturesNotThere { what: vec!["/menu/espresso.jpg (it is at /images/espresso.jpg)".into(), "/foto/warung.jpg".into()] },
                "/laporan shows pictures that aren't there: /menu/espresso.jpg (it is at /images/espresso.jpg), /foto/warung.jpg. Correct each address where the app keeps it. Example data that is already saved keeps the old address until the app changes it there too",
                "Ada gambar di Laporan yang belum muncul",
            ),
            (
                PageProblem::Covered { on: Viewport::Phone, what: vec!["button \"Bayar\" under div class=\"lain\"".into()] },
                "/laporan on a phone: a button lies under another bar, so nobody can press it: button \"Bayar\" under div class=\"lain\"",
                "Ada tombol di Laporan yang tertutup bagian lain",
            ),
            (
                PageProblem::DeadButton { on: Viewport::Desktop, after: vec!["Kopi Susu".into(), "Bayar".into()], button: "Selesaikan".into() },
                "/laporan on a computer: after pressing \"Kopi Susu\", then \"Bayar\", the button \"Selesaikan\" does nothing: nothing is sent and nothing on the page changes. Read what its onclick or the onsubmit of its form really points to",
                "Tombol \"Selesaikan\" di Laporan belum berfungsi",
            ),
        ];
        for (problem, builder, person) in problems {
            assert_eq!(problem.for_builder("/laporan"), builder);
            assert_eq!(problem.for_person("Laporan", Locale::Id).as_deref(), Some(person));
            assert!(problem.for_person("Laporan", Locale::En).is_some_and(|said| !said.contains("app_check.")));
        }
    }

    #[test]
    fn a_layout_mistake_is_for_the_builder_only_and_comes_with_its_rule() {
        let faults = [
            (LayoutFault::TouchesTheEdge, Viewport::Desktop, "div class=\"flex p-0\" \"Pesanan\"", "/ on a computer: something touches the edge of its box, so give that box space inside: div class=\"flex p-0\" \"Pesanan\"", "space_inside"),
            (LayoutFault::LiesOnTop, Viewport::Phone, "\"Rp 8.000\" and \"Lima potong\"", "/ on a phone: one text lies on top of another: \"Rp 8.000\" and \"Lima potong\"", "crowded_row"),
            (LayoutFault::NoRoom, Viewport::Desktop, "ul class=\"flex\", 17px high", "/ on a computer: a list has no room left: ul class=\"flex\", 17px high", "squeezed_list"),
            (LayoutFault::Twice, Viewport::Phone, "header \"Kasir Menu\"", "/ on a phone: the same bar is on the page twice, so draw it only in the shared layout: header \"Kasir Menu\"", "one_shell"),
            (LayoutFault::BrokenWords, Viewport::Phone, "\"Warung Kopi\"", "/ on a phone: a text has so little room that its words break into letters: \"Warung Kopi\"", "room_for_words"),
            (LayoutFault::BrokenPrice, Viewport::Phone, "\"Rp 7.000\"", "/ on a phone: a price is broken over two lines, so keep it on one with whitespace-nowrap and give it the room: \"Rp 7.000\"", "whole_price"),
            (LayoutFault::OffTheBottom, Viewport::Desktop, "aside with the button \"Bayar\"", "/ on a computer: a panel starts below the header but is as high as the whole screen, so its button falls off the bottom: aside with the button \"Bayar\"", "whole_panel"),
            (LayoutFault::CutName, Viewport::Phone, "\"Kopi Susu Gula Aren\"", "/ on a phone: a name is cut off with dots, so let it take a second line: \"Kopi Susu Gula Aren\"", "whole_name"),
            (LayoutFault::WithoutWords, Viewport::Phone, "nav class=\"flex\"", "/ on a phone: the menu shows icons without words, so give every page its word under the icon: nav class=\"flex\"", "named_menu"),
            (LayoutFault::WeakText, Viewport::Phone, "\"Laporan\" 2.9:1", "/ on a phone: a text is hard to read on what lies behind it, so change how light or dark it is: 4.5:1 for normal text, 3:1 for large text: \"Laporan\" 2.9:1", "contrast"),
            (LayoutFault::TooClose, Viewport::Desktop, "button \"Habis\" is 0px from the picture \"Es loli\"", "/ on a computer: a button is pressed against what lies beside it, so give it the same space on every side, at least 8px: button \"Habis\" is 0px from the picture \"Es loli\"", "room_around_button"),
            (LayoutFault::BesideButton, Viewport::Phone, "p \"Siap\" beside button \"Antar\"", "/ on a phone: a status label sits right beside a button and reads as a second one, so put the status up with the name and let the button stand alone: p \"Siap\" beside button \"Antar\"", "status_with_name"),
        ];
        for (fault, on, what, builder, rule) in faults {
            let problem = PageProblem::Layout { fault, on, what: vec![what.to_string()] };
            assert_eq!(problem.for_builder("/"), builder);
            assert_eq!(problem.for_person("Kasir", Locale::Id), None);
            assert_eq!(crate::craft_rules::CraftRule::for_check(builder).map(|rule| rule.slug), Some(rule));
        }
    }
}
