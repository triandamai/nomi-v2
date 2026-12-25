use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgPool;

use nomi_agent_coding::files::verify_project_access;
use nomi_agent_core::app_check::{page_path, AppCheck, LayoutFault, PageCheck, PageProblem, Viewport, NOT_OPENED_HERE};
use nomi_agent_core::code_interactor::CodeContext;
use nomi_agent_design::reference_browser::{public_request_guard, validate_public_url};
use nomi_render::pages::{AppVisit, Layout, PageLook};

const NOT_RUNNING: &str = "The app isn't running, so its pages can't be opened. Wake it with ensure_dev_mode first.";
const LINKED_PAGES: usize = 12;
const PICTURES: usize = 3;
const LOW_LAPTOP: (u32, u32) = (1280, 640);
const A_FEW_PIXELS: f64 = 4.0;
const SHORT_PAGE: usize = 300;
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
        let visit = AppVisit { address: self.address(ctx).await?, paths: vec![page_path(path)], viewport: viewport.size(), second_viewport: None, linked_pages: 0, pictures: 1 };
        self.visit(visit, viewport).await?.pages.pop().ok_or_else(|| NOT_RUNNING.to_string())
    }

    pub async fn check(&self, ctx: CodeContext, paths: &[String]) -> Result<AppCheck, String> {
        let paths = paths.iter().map(|path| page_path(path)).collect();
        let visit = AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), second_viewport: Some(LOW_LAPTOP), linked_pages: LINKED_PAGES, pictures: PICTURES };
        self.visit(visit, Viewport::Phone).await
    }

    pub async fn as_a_stranger(&self, ctx: CodeContext, paths: &[String]) -> Result<Vec<PageLook>, String> {
        let paths = std::iter::once("/".to_string()).chain(paths.iter().map(|path| page_path(path))).collect();
        let mut looks = self.opener.open(AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), second_viewport: None, linked_pages: 0, pictures: 0 }).await?;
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
        address.ok_or(NOT_OPENED_HERE)?.ok_or_else(|| NOT_RUNNING.to_string())
    }

    async fn visit(&self, visit: AppVisit, seen_on: Viewport) -> Result<AppCheck, String> {
        let looks = self.opener.open(visit).await?;
        if !looks.is_empty() && looks.iter().all(|look| asks_who_you_are(look)) {
            return Err(NOT_OPENED_HERE.to_string());
        }
        Ok(judge(looks, seen_on))
    }
}

fn asks_who_you_are(look: &PageLook) -> bool {
    matches!(look.status, Some(401 | 403))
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
    AppCheck { pages: pages.map(|look| page_check(look, &closed, seen_on)).collect() }
}

fn page_check(look: PageLook, closed: &HashMap<String, String>, seen_on: Viewport) -> PageCheck {
    let problems = match closed.get(&look.path) {
        Some(why) => vec![PageProblem::DoesNotOpen { why: why.clone() }],
        None => problems_on(&look, closed, seen_on),
    };
    PageCheck { path: look.path, title: if look.heading.is_empty() { look.title } else { look.heading }, text: look.text, picture: look.picture, problems }
}

fn layout_problems(layout: &Layout, on: Viewport, already: &Layout) -> Vec<PageProblem> {
    let faults = [
        (LayoutFault::TouchesTheEdge, &layout.on_the_edge, &already.on_the_edge),
        (LayoutFault::LiesOnTop, &layout.on_each_other, &already.on_each_other),
        (LayoutFault::NoRoom, &layout.squeezed, &already.squeezed),
    ];
    let new = faults.into_iter().map(|(fault, found, known)| (fault, found.iter().filter(|what| !known.contains(what)).cloned().collect::<Vec<_>>()));
    new.filter(|(_, what)| !what.is_empty()).map(|(fault, what)| PageProblem::Layout { fault, on, what }).collect()
}

fn problems_on(look: &PageLook, closed: &HashMap<String, String>, seen_on: Viewport) -> Vec<PageProblem> {
    let from_the_app = look.errors.iter().filter(|error| !NOT_FROM_THE_APP.iter().any(|noise| error.contains(noise)));
    let mut problems: Vec<PageProblem> = from_the_app.map(|error| PageProblem::ScriptError { error: error.clone() }).collect();
    if problems.is_empty() && look.text.is_empty() && look.things_to_see == 0 && !asks_who_you_are(look) {
        problems.push(PageProblem::Empty);
    }
    problems.extend(look.links.iter().filter(|link| closed.contains_key(&link.to)).map(|link| PageProblem::DeadLink { to: link.to.clone(), label: link.label.clone() }));
    if look.wider_by > A_FEW_PIXELS {
        problems.push(PageProblem::WiderThanScreen { sticks_out: look.sticks_out.clone() });
    }
    problems.extend(layout_problems(&look.layout, seen_on, &Layout::default()));
    problems.extend(layout_problems(&look.layout_on_second, Viewport::Desktop, &look.layout));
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
