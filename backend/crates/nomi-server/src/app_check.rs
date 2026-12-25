use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgPool;

use nomi_agent_coding::files::verify_project_access;
use nomi_agent_core::app_check::{page_path, AppCheck, PageCheck, PageProblem, Viewport, NOT_OPENED_HERE};
use nomi_agent_core::code_interactor::CodeContext;
use nomi_agent_design::reference_browser::{public_request_guard, validate_public_url};
use nomi_render::pages::{AppVisit, PageLook};

const NOT_RUNNING: &str = "The app isn't running, so its pages can't be opened. Wake it with ensure_dev_mode first.";
const LINKED_PAGES: usize = 12;
const PICTURES: usize = 3;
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
        let visit = AppVisit { address: self.address(ctx).await?, paths: vec![page_path(path)], viewport: viewport.size(), linked_pages: 0, pictures: 1 };
        self.visit(visit).await?.pages.pop().ok_or_else(|| NOT_RUNNING.to_string())
    }

    pub async fn check(&self, ctx: CodeContext, paths: &[String]) -> Result<AppCheck, String> {
        let paths = paths.iter().map(|path| page_path(path)).collect();
        self.visit(AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), linked_pages: LINKED_PAGES, pictures: PICTURES }).await
    }

    pub async fn as_a_stranger(&self, ctx: CodeContext, paths: &[String]) -> Result<Vec<PageLook>, String> {
        let paths = std::iter::once("/".to_string()).chain(paths.iter().map(|path| page_path(path))).collect();
        let mut looks = self.opener.open(AppVisit { address: self.address(ctx).await?, paths, viewport: Viewport::Phone.size(), linked_pages: 0, pictures: 0 }).await?;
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

    async fn visit(&self, visit: AppVisit) -> Result<AppCheck, String> {
        let looks = self.opener.open(visit).await?;
        if !looks.is_empty() && looks.iter().all(|look| asks_who_you_are(look)) {
            return Err(NOT_OPENED_HERE.to_string());
        }
        Ok(judge(looks))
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

pub fn judge(looks: Vec<PageLook>) -> AppCheck {
    let closed: HashMap<String, String> = looks.iter().filter_map(|look| Some((look.path.clone(), why_not_open(look)?))).collect();
    let pages = looks.into_iter().filter(|look| look.asked_for || !closed.contains_key(&look.path) && !look.left_the_app);
    AppCheck { pages: pages.map(|look| page_check(look, &closed)).collect() }
}

fn page_check(look: PageLook, closed: &HashMap<String, String>) -> PageCheck {
    let problems = match closed.get(&look.path) {
        Some(why) => vec![PageProblem::DoesNotOpen { why: why.clone() }],
        None => problems_on(&look, closed),
    };
    PageCheck { path: look.path, title: if look.heading.is_empty() { look.title } else { look.heading }, text: look.text, picture: look.picture, problems }
}

fn problems_on(look: &PageLook, closed: &HashMap<String, String>) -> Vec<PageProblem> {
    let from_the_app = look.errors.iter().filter(|error| !NOT_FROM_THE_APP.iter().any(|noise| error.contains(noise)));
    let mut problems: Vec<PageProblem> = from_the_app.map(|error| PageProblem::ScriptError { error: error.clone() }).collect();
    if problems.is_empty() && look.text.is_empty() && look.things_to_see == 0 && !asks_who_you_are(look) {
        problems.push(PageProblem::Empty);
    }
    problems.extend(look.links.iter().filter(|link| closed.contains_key(&link.to)).map(|link| PageProblem::DeadLink { to: link.to.clone(), label: link.label.clone() }));
    if look.wider_by > A_FEW_PIXELS {
        problems.push(PageProblem::WiderThanScreen { sticks_out: look.sticks_out.clone() });
    }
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
        judge(vec![look]).pages.remove(0).problems
    }

    #[test]
    fn a_page_that_works_has_nothing_to_say() {
        let check = judge(vec![page("/"), linked("/menu")]);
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
        let check = judge(vec![PageLook { links, ..page("/") }, PageLook { status: Some(404), ..linked("/stok") }, linked("/menu"), PageLook { left_the_app: true, ..linked("/masuk") }]);
        assert_eq!(check.pages.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["/", "/menu"]);
        assert_eq!(check.pages[0].problems, [PageProblem::DeadLink { to: "/stok".into(), label: "Stok".into() }]);
    }
}
