use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use async_trait::async_trait;
use regex::Regex;
use sqlx::PgPool;
use tokio::time::Instant;
use uuid::Uuid;

use nomi_agent_coding::files::verify_project_access;
use nomi_agent_coding::pictures::address;
use nomi_agent_coding::runtime::{queue_and_wait_run, APP_LOG_COMMAND, CODE_CHECK_COMMAND};
use nomi_agent_core::app_check::{page_path, AppCheck, LayoutFault, PageCheck, PageProblem, Viewport, NOT_OPENED_HERE};
use nomi_agent_core::code_interactor::{CodeContext, CommandStatus};
use nomi_agent_design::reference_browser::{public_request_guard, validate_public_url};
use nomi_render::pages::{AppVisit, Layout, PageLook};

use crate::code_check;

const NOT_RUNNING: &str = "The app isn't running, so its pages can't be opened. Wake it with ensure_dev_mode first.";
const LINKED_PAGES: usize = 12;
const PICTURES: usize = 3;
const LOW_LAPTOP: (u32, u32) = (1280, 640);
const A_FEW_PIXELS: f64 = 4.0;
const SHORT_PAGE: usize = 300;
const FOR_THE_NEWEST_FILES: Duration = Duration::from_secs(12);
const FOR_THE_LOG: Duration = Duration::from_secs(10);
const FOR_THE_CODE: Duration = Duration::from_secs(45);
const LOOK_AGAIN: Duration = Duration::from_millis(150);
const LINES_WITH_AN_ERROR: usize = 3;
const ERROR_SHOWN: usize = 600;
const NOT_THERE: [&str; 5] = ["404", "not found", "tidak ditemukan", "tidak ada halaman", "doesn't exist"];
const NOT_FROM_THE_APP: [&str; 3] = ["ResizeObserver loop", "WebSocket closed without opened", "Script error."];

#[async_trait]
pub trait PageOpener: Send + Sync {
    async fn open(&self, visit: AppVisit) -> Result<Vec<PageLook>, String>;
}

struct Browser;

#[async_trait]
impl PageOpener for Browser {
    async fn open(&self, visit: AppVisit) -> Result<Vec<PageLook>, String> {
        validate_public_url(&visit.address).await?;
        nomi_render::visit_app(&visit, public_request_guard()).await.map_err(|e| e.to_string())
    }
}

#[derive(Clone)]
pub struct AppPages {
    pool: PgPool,
    opener: Arc<dyn PageOpener>,
}

impl AppPages {
    pub fn new(pool: PgPool) -> Self {
        Self { pool, opener: Arc::new(Browser) }
    }

    pub fn with_opener(mut self, opener: Arc<dyn PageOpener>) -> Self {
        self.opener = opener;
        self
    }

    pub async fn open(&self, ctx: CodeContext, path: &str, viewport: Viewport) -> Result<PageCheck, String> {
        let visit = AppVisit { address: self.address(ctx).await?, paths: vec![page_path(path)], viewport: viewport.size(), second_viewport: None, linked_pages: 0, pictures: 1, press: false };
        self.visit(ctx.project_id, visit, viewport).await?.pages.pop().ok_or_else(|| NOT_RUNNING.to_string())
    }

    pub async fn check(&self, ctx: CodeContext, paths: &[String]) -> Result<AppCheck, String> {
        let paths = paths.iter().map(|path| page_path(path)).collect();
        let visit = AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), second_viewport: Some(LOW_LAPTOP), linked_pages: LINKED_PAGES, pictures: PICTURES, press: true };
        let (app, code_mistakes) = tokio::join!(self.visit(ctx.project_id, visit, Viewport::Phone), self.mistakes_in_the_code(ctx.project_id));
        Ok(AppCheck { code_mistakes, ..app? })
    }

    pub async fn as_a_stranger(&self, ctx: CodeContext, paths: &[String]) -> Result<Vec<PageLook>, String> {
        let paths = std::iter::once("/".to_string()).chain(paths.iter().map(|path| page_path(path))).collect();
        let mut looks = self.opener.open(AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), second_viewport: None, linked_pages: 0, pictures: 0, press: false }).await?;
        if looks.first().is_none_or(asks_who_you_are) {
            return Err(NOT_OPENED_HERE.to_string());
        }
        Ok(looks.split_off(1))
    }

    async fn address(&self, ctx: CodeContext) -> Result<String, String> {
        let mut conn = self.pool.acquire().await.map_err(|e| e.to_string())?;
        verify_project_access(&mut conn, ctx).await?;
        let address: Option<Option<String>> = sqlx::query_scalar("SELECT CASE WHEN state = 'running' THEN preview_url END FROM project_sandboxes WHERE project_id = $1")
            .bind(ctx.project_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(|e| e.to_string())?;
        let address = address.ok_or(NOT_OPENED_HERE)?.ok_or_else(|| NOT_RUNNING.to_string())?;
        drop(conn);
        self.wait_for_the_newest_files(ctx.project_id).await.map_err(|e| e.to_string())?;
        Ok(address)
    }

    async fn wait_for_the_newest_files(&self, project_id: Uuid) -> Result<(), sqlx::Error> {
        let started = Instant::now();
        loop {
            let there: bool = sqlx::query_scalar("SELECT s.synced_version >= p.files_version FROM project_sandboxes s JOIN projects p ON p.id = s.project_id WHERE s.project_id = $1")
                .bind(project_id)
                .fetch_one(&self.pool)
                .await?;
            if there || started.elapsed() >= FOR_THE_NEWEST_FILES {
                return Ok(());
            }
            tokio::time::sleep(LOOK_AGAIN).await;
        }
    }

    async fn asks_the_sandbox(&self, project_id: Uuid, command: &str, within: Duration) -> Option<String> {
        let started: Option<bool> = sqlx::query_scalar("SELECT devserver_process IS NOT NULL FROM project_sandboxes WHERE project_id = $1").bind(project_id).fetch_optional(&self.pool).await.ok()?;
        if started != Some(true) {
            return None;
        }
        match queue_and_wait_run(&self.pool, project_id, &[command.to_string()], within, true).await {
            Ok(CommandStatus::Completed { exit_code: Some(0), output, .. }) => Some(output),
            other => {
                tracing::info!(%project_id, command, ?other, "an app's sandbox had no answer");
                None
            }
        }
    }

    async fn what_went_wrong(&self, project_id: Uuid) -> Option<String> {
        last_error(&self.asks_the_sandbox(project_id, APP_LOG_COMMAND, FOR_THE_LOG).await?)
    }

    async fn mistakes_in_the_code(&self, project_id: Uuid) -> Vec<String> {
        self.asks_the_sandbox(project_id, CODE_CHECK_COMMAND, FOR_THE_CODE).await.map(|printed| code_check::mistakes(&printed)).unwrap_or_default()
    }

    async fn visit(&self, project_id: Uuid, visit: AppVisit, seen_on: Viewport) -> Result<AppCheck, String> {
        let mut looks = self.opener.open(visit).await?;
        if looks.iter().any(broke) {
            if let Some(printed) = self.what_went_wrong(project_id).await {
                for look in looks.iter_mut().filter(|look| broke(look)) {
                    look.failed = why_not_open(look).map(|why| format!("{why}. The app printed: {printed}"));
                }
            }
        }
        if !looks.is_empty() && looks.iter().all(|look| asks_who_you_are(look)) {
            return Err(NOT_OPENED_HERE.to_string());
        }
        if looks.iter().any(|look| !look.missing_pictures.is_empty()) {
            let asked = self.pictures_asked_for(project_id).await;
            for look in &mut looks {
                look.missing_pictures = std::mem::take(&mut look.missing_pictures).into_iter().filter_map(|missing| with_its_real_place(missing, &asked)).collect();
            }
        }
        Ok(judge(looks, seen_on))
    }

    async fn pictures_asked_for(&self, project_id: Uuid) -> Vec<AskedPicture> {
        let asked = sqlx::query_as("SELECT DISTINCT ON (path) path, state FROM app_pictures WHERE project_id = $1 ORDER BY path, created_at DESC").bind(project_id).fetch_all(&self.pool).await;
        asked.unwrap_or_else(|why| {
            tracing::warn!(%project_id, %why, "an app's pictures weren't read");
            Vec::new()
        })
    }
}

#[derive(sqlx::FromRow)]
struct AskedPicture {
    path: String,
    state: String,
}

fn with_its_real_place(missing: String, asked: &[AskedPicture]) -> Option<String> {
    let file = |path: &str| path.rsplit('/').next().unwrap_or(path).to_string();
    let same = asked.iter().find(|picture| address(&picture.path) == missing).or_else(|| asked.iter().find(|picture| file(&picture.path) == file(&missing)));
    let Some(picture) = same else { return Some(missing) };
    let real = address(&picture.path);
    match picture.state.as_str() {
        "failed" => Some(format!("{missing} (it couldn't be made, so do without it)")),
        _ if real != missing => Some(format!("{missing} (it is at {real})")),
        "made" => Some(missing),
        _ => None,
    }
}

fn asks_who_you_are(look: &PageLook) -> bool {
    matches!(look.status, Some(401 | 403))
}

fn broke(look: &PageLook) -> bool {
    look.failed.is_none() && look.status.is_some_and(|status| status >= 500)
}

fn last_error(printed: &str) -> Option<String> {
    static COLOURS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;]*m").expect("a valid pattern"));
    static NAMES_AN_ERROR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\S.*?error\b.*?:|^\w*(Error|Exception)\b").expect("a valid pattern"));
    let plain = COLOURS.replace_all(printed, "");
    let lines: Vec<&str> = plain.lines().collect();
    let at = lines.iter().rposition(|line| NAMES_AN_ERROR.is_match(line))?;
    let where_it_is = lines[at + 1..].iter().take_while(|line| line.starts_with([' ', '\t'])).map(|line| line.trim()).filter(|line| line.contains("src/") && !line.contains("node_modules"));
    let told: Vec<&str> = std::iter::once(lines[at].trim()).chain(where_it_is).take(LINES_WITH_AN_ERROR).collect();
    Some(told.join(", ").chars().take(ERROR_SHOWN).collect())
}

fn why_not_open(look: &PageLook) -> Option<String> {
    if look.left_the_app {
        return look.asked_for.then(|| "it leads out of the app".to_string());
    }
    if let Some(why) = &look.failed {
        return Some(why.clone());
    }
    if asks_who_you_are(look) {
        return None;
    }
    if let Some(status) = look.status.filter(|status| *status >= 400) {
        return Some(format!("it answers with status {status}"));
    }
    let said = format!("{} {}", look.heading, look.text).to_lowercase();
    (look.text.len() < SHORT_PAGE && NOT_THERE.iter().any(|words| said.contains(words))).then(|| "the app says there is no such page".to_string())
}

pub fn judge(looks: Vec<PageLook>, seen_on: Viewport) -> AppCheck {
    let closed: HashMap<String, String> = looks.iter().filter_map(|look| Some((look.path.clone(), why_not_open(look)?))).collect();
    let pages = looks.into_iter().filter(|look| look.asked_for || !closed.contains_key(&look.path) && !look.left_the_app);
    AppCheck { pages: pages.map(|look| page_check(look, &closed, seen_on)).collect(), code_mistakes: Vec::new() }
}

fn page_check(look: PageLook, closed: &HashMap<String, String>, seen_on: Viewport) -> PageCheck {
    let problems = match closed.get(&look.path) {
        Some(why) => vec![PageProblem::DoesNotOpen { why: why.clone() }],
        None => problems_on(&look, closed, seen_on),
    };
    PageCheck {
        path: look.path,
        title: if look.heading.is_empty() { look.title } else { look.heading },
        text: look.text,
        picture: look.picture,
        picture_on_computer: look.picture_on_second,
        picture_in_use: look.picture_in_use,
        picture_in_use_on_computer: look.picture_in_use_on_second,
        products_without_picture: look.without_picture,
        products_with_picture: look.with_picture,
        problems,
    }
}

fn layout_problems(layout: &Layout, on: Viewport, already: &[&Layout], when: &str) -> Vec<PageProblem> {
    let new = |found: fn(&Layout) -> &Vec<String>| {
        let unknown = found(layout).iter().filter(|what| !already.iter().any(|known| found(known).contains(what)));
        unknown.map(|what| format!("{what}{when}")).collect::<Vec<_>>()
    };
    let faults = [
        (LayoutFault::TouchesTheEdge, new(|seen| &seen.on_the_edge)),
        (LayoutFault::LiesOnTop, new(|seen| &seen.on_each_other)),
        (LayoutFault::NoRoom, new(|seen| &seen.squeezed)),
        (LayoutFault::Twice, new(|seen| &seen.twice)),
        (LayoutFault::BrokenWords, new(|seen| &seen.broken_words)),
        (LayoutFault::BrokenPrice, new(|seen| &seen.broken_prices)),
        (LayoutFault::OffTheBottom, new(|seen| &seen.off_the_bottom)),
        (LayoutFault::CutName, new(|seen| &seen.cut_names)),
        (LayoutFault::WithoutWords, new(|seen| &seen.without_words)),
        (LayoutFault::WeakText, new(|seen| &seen.weak_text)),
        (LayoutFault::TooClose, new(|seen| &seen.too_close)),
        (LayoutFault::BesideButton, new(|seen| &seen.beside_button)),
    ];
    let covered = Some(new(|seen| &seen.covered)).filter(|what| !what.is_empty()).map(|what| PageProblem::Covered { on, what });
    let badly_placed = faults.into_iter().filter(|(_, what)| !what.is_empty()).map(|(fault, what)| PageProblem::Layout { fault, on, what });
    badly_placed.chain(covered).collect()
}

fn stuck_at(look: &PageLook) -> Option<PageProblem> {
    let (button, before) = look.went_on.split_last().filter(|_| look.stuck)?;
    let after = look.pressed.iter().chain(before).cloned().collect();
    Some(PageProblem::DeadButton { on: Viewport::Desktop, after, button: button.clone() })
}

fn problems_on(look: &PageLook, closed: &HashMap<String, String>, seen_on: Viewport) -> Vec<PageProblem> {
    let from_the_app = look.errors.iter().filter(|error| !NOT_FROM_THE_APP.iter().any(|noise| error.contains(noise)));
    let mut problems: Vec<PageProblem> = from_the_app.map(|error| PageProblem::ScriptError { error: error.clone() }).collect();
    if problems.is_empty() && look.text.is_empty() && look.things_to_see == 0 && !asks_who_you_are(look) {
        problems.push(PageProblem::Empty);
    }
    problems.extend(stuck_at(look));
    problems.extend(look.links.iter().filter(|link| closed.contains_key(&link.to)).map(|link| PageProblem::DeadLink { to: link.to.clone(), label: link.label.clone() }));
    if look.wider_by > A_FEW_PIXELS {
        problems.push(PageProblem::WiderThanScreen { sticks_out: look.sticks_out.clone() });
    }
    if !look.missing_pictures.is_empty() {
        problems.push(PageProblem::PicturesNotThere { what: look.missing_pictures.clone() });
    }
    if look.unstyled {
        problems.push(PageProblem::NoDesign);
        return problems;
    }
    problems.extend(layout_problems(&look.layout, seen_on, &[], ""));
    problems.extend(layout_problems(&look.layout_on_second, Viewport::Desktop, &[&look.layout], ""));
    let after = look.pressed.as_ref().map(|tile| format!(" (after pressing \"{tile}\")")).unwrap_or_default();
    problems.extend(layout_problems(&look.layout_in_use, seen_on, &[&look.layout], &after));
    problems.extend(layout_problems(&look.layout_in_use_on_second, Viewport::Desktop, &[&look.layout, &look.layout_on_second, &look.layout_in_use], &after));
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_render::pages::PageLink;

    fn page(path: &str) -> PageLook {
        PageLook { path: path.into(), asked_for: true, status: Some(200), title: "Kasir".into(), heading: "Menu".into(), text: "Menu Es kopi susu Rp 18.000".into(), ..PageLook::default() }
    }

    fn linked(path: &str) -> PageLook {
        PageLook { asked_for: false, ..page(path) }
    }

    fn only(look: PageLook) -> Vec<PageProblem> {
        judge(vec![look], Viewport::Phone).pages.remove(0).problems
    }

    #[test]
    fn a_layout_mistake_is_named_once_with_the_screen_it_is_on() {
        let order = "div class=\"order\" \"Pesanan\"".to_string();
        let tiles = "div class=\"tiles\" \"Kopi\"".to_string();
        let look = PageLook {
            layout: Layout { on_the_edge: vec![tiles.clone()], on_each_other: vec!["\"Rp 8.000\" and \"Lima\"".into()], ..Layout::default() },
            layout_on_second: Layout { on_the_edge: vec![tiles.clone(), order.clone()], squeezed: vec!["ul class=\"rows\", 17px high".into()], ..Layout::default() },
            ..page("/")
        };
        assert_eq!(
            only(look),
            [
                PageProblem::Layout { fault: LayoutFault::TouchesTheEdge, on: Viewport::Phone, what: vec![tiles] },
                PageProblem::Layout { fault: LayoutFault::LiesOnTop, on: Viewport::Phone, what: vec!["\"Rp 8.000\" and \"Lima\"".into()] },
                PageProblem::Layout { fault: LayoutFault::TouchesTheEdge, on: Viewport::Desktop, what: vec![order] },
                PageProblem::Layout { fault: LayoutFault::NoRoom, on: Viewport::Desktop, what: vec!["ul class=\"rows\", 17px high".into()] },
            ]
        );
    }

    #[test]
    fn what_only_goes_wrong_in_use_says_what_was_pressed() {
        let pay = "button \"Bayar\" under div class=\"lain\"".to_string();
        let header = "header \"Kasir Menu\"".to_string();
        let look = PageLook {
            pressed: Some("Kopi Susu".into()),
            layout: Layout { twice: vec![header.clone()], ..Layout::default() },
            layout_in_use: Layout { twice: vec![header.clone()], covered: vec![pay.clone()], ..Layout::default() },
            layout_in_use_on_second: Layout { covered: vec![pay.clone()], ..Layout::default() },
            ..page("/")
        };
        assert_eq!(
            only(look),
            [
                PageProblem::Layout { fault: LayoutFault::Twice, on: Viewport::Phone, what: vec![header] },
                PageProblem::Covered { on: Viewport::Phone, what: vec![format!("{pay} (after pressing \"Kopi Susu\")")] },
            ]
        );
    }

    #[test]
    fn a_sale_that_gets_stuck_names_the_button_and_the_way_to_it() {
        let sale = |stuck| PageLook { pressed: Some("Kopi Susu".into()), went_on: vec!["Bayar".into(), "Selesaikan".into()], stuck, ..page("/") };
        assert!(only(sale(false)).is_empty());
        assert_eq!(only(sale(true)), [PageProblem::DeadButton { on: Viewport::Desktop, after: vec!["Kopi Susu".into(), "Bayar".into()], button: "Selesaikan".into() }]);
    }

    #[test]
    fn a_button_off_the_bottom_is_named_once_for_the_empty_and_the_filled_order() {
        let panel = Layout { off_the_bottom: vec!["aside with the button \"Bayar\"".into()], ..Layout::default() };
        let look = PageLook { pressed: Some("Kopi Susu".into()), layout_on_second: panel.clone(), layout_in_use_on_second: panel.clone(), ..page("/") };
        assert_eq!(only(look), [PageProblem::Layout { fault: LayoutFault::OffTheBottom, on: Viewport::Desktop, what: panel.off_the_bottom }]);
    }

    #[test]
    fn a_page_without_its_design_is_a_problem() {
        assert_eq!(only(PageLook { unstyled: true, ..page("/") }), [PageProblem::NoDesign]);
    }

    #[test]
    fn one_page_opened_on_a_computer_says_so() {
        let look = PageLook { layout: Layout { on_the_edge: vec!["div \"Pesanan\"".into()], ..Layout::default() }, ..page("/") };
        assert!(matches!(&judge(vec![look], Viewport::Desktop).pages[0].problems[..], [PageProblem::Layout { on: Viewport::Desktop, .. }]));
    }

    #[test]
    fn a_page_that_works_has_nothing_to_say() {
        let check = judge(vec![page("/"), linked("/menu")], Viewport::Phone);
        assert_eq!(check.pages.iter().map(|p| (p.path.as_str(), p.ok())).collect::<Vec<_>>(), [("/", true), ("/menu", true)]);
        assert_eq!(check.pages[0].title, "Menu");
    }

    #[test]
    fn what_goes_wrong_is_named() {
        assert!(matches!(&only(PageLook { failed: Some("timed out".into()), ..page("/") })[..], [PageProblem::DoesNotOpen { why }] if why == "timed out"));
        assert!(matches!(&only(PageLook { status: Some(500), ..page("/") })[..], [PageProblem::DoesNotOpen { why }] if why.contains("500")));
        assert!(matches!(&only(PageLook { heading: "404".into(), text: "404 Halaman tidak ditemukan".into(), ..page("/") })[..], [PageProblem::DoesNotOpen { .. }]));
        assert!(matches!(&only(PageLook { left_the_app: true, ..page("/") })[..], [PageProblem::DoesNotOpen { .. }]));
        assert_eq!(only(PageLook { errors: vec!["total is not defined".into()], text: String::new(), ..page("/") }), [PageProblem::ScriptError { error: "total is not defined".into() }]);
        assert_eq!(only(PageLook { text: String::new(), ..page("/") }), [PageProblem::Empty]);
        assert_eq!(only(PageLook { wider_by: 120.0, sticks_out: vec!["table".into()], ..page("/") }), [PageProblem::WiderThanScreen { sticks_out: vec!["table".into()] }]);
    }

    #[test]
    fn the_last_error_the_app_printed_is_told_with_its_own_files() {
        let printed = "VITE ready\nError: an old one\n    at old (src/old.ts:1:1)\n500 GET /\n\
            \u{1b}[31m[500] GET /laporan\u{1b}[39m\n\u{1b}[31mTypeError: Cannot read properties of undefined (reading 'total')\u{1b}[39m\n\
            \u{20}   at Array.map (<anonymous>)\n    at load (/home/me/project/src/routes/laporan/+page.server.ts:12:9)\n\
            \u{20}   at load_data (/home/me/project/node_modules/@sveltejs/kit/src/runtime/server/page/load_data.js:9:1)\n9:21:24 PM [vite] (ssr) page reload src/env.ts\n";
        assert_eq!(last_error(printed).as_deref(), Some("TypeError: Cannot read properties of undefined (reading 'total'), at load (/home/me/project/src/routes/laporan/+page.server.ts:12:9)"));
        assert_eq!(
            last_error("9:21 PM [vite] Internal server error: Failed to resolve import \"$lib/Cart.svelte\" from \"src/routes/+page.svelte\". Does the file exist?\n  Plugin: vite:import-analysis\n  File: /home/me/project/src/routes/+page.svelte:3:18\n").as_deref(),
            Some("9:21 PM [vite] Internal server error: Failed to resolve import \"$lib/Cart.svelte\" from \"src/routes/+page.svelte\". Does the file exist?, File: /home/me/project/src/routes/+page.svelte:3:18")
        );
        assert_eq!(last_error("VITE ready\n500 GET /\n"), None);
    }

    #[test]
    fn what_is_fine_is_left_alone() {
        let long = "Pesanan 404 sudah dibayar. ".repeat(20);
        for fine in [
            PageLook { status: Some(401), text: String::new(), ..page("/") },
            PageLook { text: String::new(), things_to_see: 3, ..page("/") },
            PageLook { wider_by: 2.0, ..page("/") },
            PageLook { errors: vec!["ResizeObserver loop completed with undelivered notifications.".into()], ..page("/") },
            PageLook { text: long, ..page("/") },
            PageLook { status: None, ..page("/") },
        ] {
            assert!(only(fine.clone()).is_empty(), "{fine:?}");
        }
    }

    #[test]
    fn a_dead_link_belongs_to_the_page_it_is_on() {
        let links = vec![PageLink { to: "/stok".into(), label: "Stok".into() }, PageLink { to: "/menu".into(), label: "Menu".into() }];
        let check = judge(vec![PageLook { links, ..page("/") }, PageLook { status: Some(404), ..linked("/stok") }, linked("/menu"), PageLook { left_the_app: true, ..linked("/masuk") }], Viewport::Phone);
        assert_eq!(check.pages.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["/", "/menu"]);
        assert_eq!(check.pages[0].problems, [PageProblem::DeadLink { to: "/stok".into(), label: "Stok".into() }]);
    }
}
