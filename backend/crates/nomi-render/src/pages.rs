use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::time::Duration;

use reqwest::Url;
use serde::Deserialize;

use crate::cdp::{CdpNetworkPolicy, CdpPage, UrlGuard};
use crate::RenderError;

const PAGE_OPENS_WITHIN: Duration = Duration::from_secs(25);
const SETTLES_ON_A_NEW_SCREEN: Duration = Duration::from_millis(250);
const LAYOUT_JS: &str = include_str!("layout.js");
const PRESS_JS: &str = include_str!("press.js");
const HEARD_JS: &str = "[location.href, ...(window.__heard || [])]";

#[derive(Debug, Clone)]
pub struct AppVisit {
    pub address: String,
    pub paths: Vec<String>,
    pub viewport: (u32, u32),
    pub second_viewport: Option<(u32, u32)>,
    pub linked_pages: usize,
    pub pictures: usize,
    pub press: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct PageLink {
    pub to: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub on_the_edge: Vec<String>,
    pub on_each_other: Vec<String>,
    pub squeezed: Vec<String>,
    pub covered: Vec<String>,
    pub twice: Vec<String>,
    pub broken_words: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct PageLook {
    #[serde(skip)]
    pub path: String,
    #[serde(skip)]
    pub asked_for: bool,
    #[serde(skip)]
    pub failed: Option<String>,
    #[serde(skip)]
    pub left_the_app: bool,
    #[serde(skip)]
    pub landed_elsewhere: bool,
    #[serde(skip)]
    pub picture: Option<Vec<u8>>,
    #[serde(skip)]
    pub picture_on_second: Option<Vec<u8>>,
    pub status: Option<u16>,
    pub title: String,
    pub heading: String,
    pub text: String,
    pub things_to_see: u32,
    pub errors: Vec<String>,
    pub wider_by: f64,
    pub sticks_out: Vec<String>,
    #[serde(skip)]
    pub layout: Layout,
    #[serde(skip)]
    pub layout_on_second: Layout,
    #[serde(skip)]
    pub pressed: Option<String>,
    #[serde(skip)]
    pub layout_in_use: Layout,
    #[serde(skip)]
    pub layout_in_use_on_second: Layout,
    pub unstyled: bool,
    pub links: Vec<PageLink>,
    pub landed_on: String,
    pub asks_to_sign_in: bool,
}

const LISTEN_JS: &str = r#"(() => {
    const heard = [];
    const add = (text) => {
        const line = String(text || '').split('\n')[0].trim().slice(0, 300);
        if (line && heard.length < 8 && !heard.includes(line)) heard.push(line);
    };
    Object.defineProperty(window, '__heard', { value: heard });
    const withoutOurBadge = new CSSStyleSheet();
    withoutOurBadge.replaceSync('a[href="https://nomi.build"][style*="2147483640"] { display: none !important }');
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, withoutOurBadge];
    window.addEventListener('error', (event) => {
        if (!event.message) return;
        const file = (event.filename || '').split('?')[0].split('/').slice(3).join('/');
        add(file ? `${event.message} (${file}:${event.lineno})` : event.message);
    });
    window.addEventListener('unhandledrejection', (event) => add(event.reason && event.reason.message ? event.reason.message : event.reason));
    window.alert = () => {};
    window.confirm = () => false;
    window.prompt = () => null;
})();"#;

const LOOK_JS: &str = r#"(async () => {
    const wait = (ms) => new Promise((done) => setTimeout(done, ms));
    const read = () => (document.body ? document.body.innerText : '').trim();
    let before = null;
    for (let at = 0; at < 20; at++) {
        const now = read();
        if (now && now === before) break;
        before = now;
        await wait(200);
    }
    const heard = [...(window.__heard || [])];
    const overlay = document.querySelector('vite-error-overlay');
    if (overlay && overlay.shadowRoot) {
        const part = (name) => (overlay.shadowRoot.querySelector(name)?.textContent || '').trim();
        heard.unshift(`${part('.message-body')} ${part('.file')}`.trim().split('\n')[0].slice(0, 300));
    }
    const room = document.documentElement.clientWidth;
    const wide = document.documentElement.scrollWidth - room;
    const shown = (el) => { const box = el.getBoundingClientRect(); return box.width > 0 && box.height > 0; };
    const out = wide > 1 ? [...document.body.querySelectorAll('*')].filter((el) => shown(el) && el.getBoundingClientRect().right > room + 1) : [];
    const deepest = out.filter((el) => !out.some((other) => other !== el && el.contains(other)));
    const name = (el) => `${el.tagName.toLowerCase()}${el.className && typeof el.className === 'string' ? '.' + el.className.trim().split(/\s+/)[0] : ''} "${(el.innerText || el.getAttribute('alt') || '').trim().replace(/\s+/g, ' ').slice(0, 40)}"`;
    const links = new Map();
    for (const link of document.querySelectorAll('a[href]')) {
        const url = new URL(link.href, location.href);
        if (url.origin !== location.origin || link.hasAttribute('download')) continue;
        const to = url.pathname + url.search;
        if (!links.has(to)) links.set(to, (link.innerText || link.getAttribute('aria-label') || '').trim().replace(/\s+/g, ' ').slice(0, 40));
    }
    const fields = [...document.querySelectorAll('input, textarea, select')].filter((el) => el.type !== 'hidden' && shown(el));
    const forAnAccount = (el) => el.type === 'email' || ['email', 'username', 'one-time-code'].includes(el.autocomplete);
    const opened = performance.getEntriesByType('navigation')[0];
    const bare = document.createElement('i');
    bare.style.all = 'initial';
    document.body.append(bare);
    const plain = getComputedStyle(bare).fontFamily;
    bare.remove();
    const look = (el) => getComputedStyle(el);
    const without_ground = (el) => look(el).backgroundColor === 'rgba(0, 0, 0, 0)' && look(el).backgroundImage === 'none';
    const words = [...document.body.querySelectorAll('h1, h2, h3, p, span, a, li, td, label')].filter((el) => shown(el) && el.innerText.trim() && !el.closest('button'));
    return {
        status: opened && opened.responseStatus ? opened.responseStatus : null,
        title: document.title.slice(0, 120),
        heading: (document.querySelector('h1')?.innerText || '').trim().slice(0, 120),
        text: read().slice(0, 6000),
        things_to_see: [...document.querySelectorAll('img, svg, canvas, video, input, button, iframe')].filter(shown).length,
        errors: heard.filter(Boolean),
        wider_by: Math.max(0, wide),
        sticks_out: deepest.slice(0, 3).map(name),
        links: [...links].slice(0, 40).map(([to, label]) => ({ to, label })),
        landed_on: location.pathname,
        unstyled: words.length > 0 && without_ground(document.documentElement) && without_ground(document.body) && [document.body, ...words].every((el) => look(el).fontFamily === plain),
        asks_to_sign_in: fields.some((el) => el.type === 'password') || (fields.length <= 3 && fields.some(forAnAccount) && read().length < 600),
    };
})()"#;

pub(crate) async fn visit_app(chromium: &Path, work_dir: &Path, visit: &AppVisit, guard: UrlGuard) -> Result<Vec<PageLook>, RenderError> {
    let address = Url::parse(&visit.address).map_err(|e| RenderError::InvalidInput(format!("not an address: {e}")))?;
    let (width, height) = visit.viewport;
    let mut page = CdpPage::launch_with_policy(chromium, work_dir, width, height, true, CdpNetworkPolicy::PublicOnly, Some(guard)).await?;
    let looked = visit_each(&mut page, &address, visit).await;
    page.close().await;
    looked
}

async fn visit_each(page: &mut CdpPage, address: &Url, visit: &AppVisit) -> Result<Vec<PageLook>, RenderError> {
    page.run_before_every_page(LISTEN_JS).await?;
    let mut ahead: VecDeque<(String, bool)> = visit.paths.iter().map(|path| (path.clone(), true)).collect();
    let mut known: HashSet<String> = visit.paths.iter().map(|path| without_query(path)).collect();
    let mut linked = 0;
    let mut looks = Vec::new();
    while let Some((path, asked_for)) = ahead.pop_front() {
        let look = look_at(page, address, &path, asked_for, looks.len() < visit.pictures, visit).await?;
        for link in &look.links {
            if linked < visit.linked_pages && known.insert(without_query(&link.to)) {
                linked += 1;
                ahead.push_back((link.to.clone(), false));
            }
        }
        looks.push(look);
    }
    Ok(looks)
}

fn without_query(path: &str) -> String {
    let path = path.split(['?', '#']).next().unwrap_or(path).trim_end_matches('/');
    if path.is_empty() { "/".to_string() } else { path.to_string() }
}

async fn measured(page: &mut CdpPage) -> Layout {
    let measured = page.eval_json(LAYOUT_JS).await.map_err(|e| e.to_string()).and_then(|seen| serde_json::from_value(seen).map_err(|e| e.to_string()));
    measured.unwrap_or_else(|why| {
        tracing::warn!(%why, "a page's layout wasn't measured");
        Layout::default()
    })
}

async fn measured_on(page: &mut CdpPage, second: (u32, u32), first: (u32, u32), picture: bool) -> Result<(Layout, Option<Vec<u8>>), RenderError> {
    page.set_viewport(second.0, second.1).await?;
    tokio::time::sleep(SETTLES_ON_A_NEW_SCREEN).await;
    let layout = measured(page).await;
    let picture = if picture { page.screenshot_png_scaled(second.0, second.1, 1.0).await.ok() } else { None };
    page.set_viewport(first.0, first.1).await?;
    tokio::time::sleep(SETTLES_ON_A_NEW_SCREEN).await;
    Ok((layout, picture))
}

async fn heard(page: &mut CdpPage) -> Result<(String, Vec<String>), RenderError> {
    let said: Vec<String> = serde_json::from_value(page.eval_json(HEARD_JS).await?).unwrap_or_default();
    let mut said = said.into_iter();
    Ok((said.next().unwrap_or_default(), said.collect()))
}

async fn in_use(page: &mut CdpPage, visit: &AppVisit, look: PageLook) -> Result<PageLook, RenderError> {
    let (opened_at, _) = heard(page).await?;
    let Some(pressed) = page.eval_json(PRESS_JS).await?.as_str().map(str::to_string) else { return Ok(look) };
    let (now_at, errors) = heard(page).await?;
    if now_at != opened_at {
        return Ok(look);
    }
    let layout_in_use = measured(page).await;
    let layout_in_use_on_second = match visit.second_viewport {
        Some(second) => measured_on(page, second, visit.viewport, false).await?.0,
        None => Layout::default(),
    };
    let new: Vec<String> = errors.into_iter().filter(|error| !look.errors.contains(error)).collect();
    Ok(PageLook { pressed: Some(pressed), layout_in_use, layout_in_use_on_second, errors: [look.errors.clone(), new].concat(), ..look })
}

async fn look_at(page: &mut CdpPage, address: &Url, path: &str, asked_for: bool, picture: bool, visit: &AppVisit) -> Result<PageLook, RenderError> {
    let (width, height) = visit.viewport;
    let here = PageLook { path: path.to_string(), asked_for, ..PageLook::default() };
    let target = address.join(path).ok().filter(|url| url.origin() == address.origin());
    let Some(target) = target else { return Ok(PageLook { left_the_app: true, ..here }) };
    if let Err(e) = page.navigate_with_timeout(target.as_str(), PAGE_OPENS_WITHIN).await {
        return Ok(PageLook { failed: Some(e.to_string()), ..here });
    }
    let landed = page.eval_json("location.origin").await?;
    if landed.as_str() != Some(address.origin().ascii_serialization().as_str()) {
        return Ok(PageLook { left_the_app: true, ..here });
    }
    let seen = match page.eval_json(LOOK_JS).await {
        Ok(seen) => seen,
        Err(e) => return Ok(PageLook { failed: Some(e.to_string()), ..here }),
    };
    let look: PageLook = serde_json::from_value(seen).map_err(|e| RenderError::Failed(format!("the page couldn't be read: {e}")))?;
    let picture = if picture { page.screenshot_png_scaled(width, height, 1.0).await.ok() } else { None };
    let landed_elsewhere = without_query(&look.landed_on) != without_query(target.path());
    let layout = measured(page).await;
    let (layout_on_second, picture_on_second) = match visit.second_viewport {
        Some(second) => measured_on(page, second, visit.viewport, picture.is_some()).await?,
        None => (Layout::default(), None),
    };
    let look = PageLook { path: here.path, asked_for, picture, picture_on_second, landed_elsewhere, layout, layout_on_second, ..look };
    if !visit.press || look.landed_elsewhere {
        return Ok(look);
    }
    in_use(page, visit, look.clone()).await.or_else(|why| {
        tracing::info!(%path, %why, "a page wasn't tried out");
        Ok(look)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cdp::find_chromium;
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn app(pages: &[(&str, u16, &str)]) -> MockServer {
        let server = MockServer::start().await;
        for (at, status, body) in pages {
            let html = format!("<!doctype html><html><head><title>Kasir</title></head><body>{body}</body></html>");
            Mock::given(path(*at)).respond_with(ResponseTemplate::new(*status).set_body_raw(html, "text/html")).mount(&server).await;
        }
        server
    }

    async fn visit(server: &MockServer, paths: &[&str], linked_pages: usize) -> Option<Vec<PageLook>> {
        let chromium = find_chromium(None)?;
        let dir = tempfile::tempdir().unwrap();
        let visit = AppVisit { address: server.uri(), paths: paths.iter().map(|p| p.to_string()).collect(), viewport: (390, 844), second_viewport: Some((1280, 640)), linked_pages, pictures: 1, press: true };
        Some(visit_app(&chromium, dir.path(), &visit, std::sync::Arc::new(|_| Box::pin(async { Ok(()) }))).await.unwrap())
    }

    #[tokio::test]
    async fn a_page_says_what_is_on_it_and_what_goes_wrong() {
        let server = app(&[
            ("/", 200, "<h1>Kasir Warung Budi</h1><a href='/menu'>Menu</a><a href='/laporan'>Laporan</a><a href='https://example.com/'>Lain</a>"),
            ("/menu", 200, "<h1>Menu</h1><table class='daftar'><tr><td><div class='lebar' style='width:700px'>Es kopi susu</div></td></tr></table>"),
            ("/laporan", 500, "Internal error"),
            ("/kosong", 200, "<script>alert('halo'); setTimeout(() => { throw new Error('total is not defined') }, 10); Promise.reject(new Error('rusak'))</script>"),
        ])
        .await;
        let Some(looks) = visit(&server, &["/", "/kosong"], 5).await else { return };
        let by = |at: &str| looks.iter().find(|look| look.path == at).unwrap_or_else(|| panic!("{at}: {looks:?}"));

        assert_eq!(looks.iter().map(|look| (look.path.as_str(), look.asked_for)).collect::<Vec<_>>(), [("/", true), ("/kosong", true), ("/menu", false), ("/laporan", false)]);
        assert_eq!((by("/").status, by("/").heading.as_str(), by("/").title.as_str()), (Some(200), "Kasir Warung Budi", "Kasir"));
        assert!(by("/").picture.as_ref().is_some_and(|png| png.starts_with(b"\x89PNG")) && by("/kosong").picture.is_none());
        assert!(by("/").errors.is_empty() && by("/").wider_by == 0.0);

        assert_eq!((by("/kosong").text.as_str(), by("/kosong").things_to_see), ("", 0));
        let errors = by("/kosong").errors.join("|");
        assert!(errors.contains("total is not defined") && errors.contains("rusak"), "{errors}");

        assert!(by("/menu").wider_by > 300.0, "{:?}", by("/menu"));
        assert!(by("/menu").sticks_out[0].contains("div.lebar") && by("/menu").sticks_out[0].contains("Es kopi susu"), "{:?}", by("/menu").sticks_out);
        assert_eq!(by("/laporan").status, Some(500));
    }

    #[tokio::test]
    async fn nomis_own_badge_is_not_part_of_the_app() {
        let badge = "<a href='https://nomi.build' style='position:fixed;right:12px;bottom:12px;z-index:2147483640'><span style='background:#22c55e'>o</span>Built with Nomi</a>";
        let server = app(&[("/", 200, badge), ("/tentang", 200, "<h1>Tentang</h1><a href='https://nomi.build'>Dibuat dengan Nomi</a>")]).await;
        let Some(looks) = visit(&server, &["/", "/tentang"], 0).await else { return };
        assert_eq!((looks[0].text.as_str(), looks[0].things_to_see), ("", 0), "an app with only the badge shows nothing");
        assert!(looks[1].text.contains("Dibuat dengan Nomi"), "what the person wrote about Nomi stays");
    }

    #[tokio::test]
    async fn a_page_behind_a_sign_in_says_so() {
        let server = app(&[
            ("/laporan", 200, "<script>location.replace('/masuk')</script>"),
            ("/masuk", 200, "<h1>Masuk</h1><form><input type='email'><button>Kirim kode</button></form>"),
            ("/pesanan", 200, "<form><input type='password'></form>"),
            ("/stok/", 200, "<h1>Stok hari ini</h1><input type='search'><input type='hidden' name='email'>"),
            ("/pesan", 200, "<h1>Pesan kopi</h1><input name='nama'><input type='tel'><input type='email'><textarea></textarea>"),
        ])
        .await;
        Mock::given(path("/stok")).respond_with(ResponseTemplate::new(308).insert_header("location", "/stok/")).mount(&server).await;
        let Some(looks) = visit(&server, &["/laporan", "/masuk", "/pesanan", "/stok", "/pesan"], 0).await else { return };
        let told: Vec<(&str, bool, bool)> = looks.iter().map(|look| (look.path.as_str(), look.landed_elsewhere, look.asks_to_sign_in)).collect();
        assert_eq!(told, [("/laporan", true, true), ("/masuk", false, true), ("/pesanan", false, true), ("/stok", false, false), ("/pesan", false, false)]);
    }

    const KASIR: &str = "<style>*{box-sizing:border-box;margin:0} body{font:15px/1.4 sans-serif;padding:16px} .box{border:1px solid #ccc;border-radius:12px} .inside{padding:16px} button{padding:8px 12px}</style>";

    #[tokio::test]
    async fn a_box_or_a_screen_without_space_inside_is_seen() {
        let order = "<h2>Pesanan</h2><p>Kopi hitam 2 x Rp 8.000</p><button>Bayar</button>";
        let server = app(&[
            ("/rapat", 200, &format!("{KASIR}<div class='box order'>{order}</div>")),
            ("/lega", 200, &format!("{KASIR}<div class='box inside'>{order}</div>")),
            ("/layar", 200, &format!("{KASIR}<main style='margin:0 -16px'><h1>Menu hari ini</h1><p>Kopi hitam</p><p>Es teh</p></main>")),
            ("/lebar", 200, &format!("{KASIR}<div class='box' style='overflow:hidden'><img alt='Kopi' style='display:block;width:100%;height:120px' src='data:image/gif;base64,R0lGODlhAQABAAAAACw='><div class='inside'>{order}</div><div style='border-top:1px solid #ccc'><p style='padding:16px'>Buka 07.00</p></div></div>")),
        ])
        .await;
        let Some(looks) = visit(&server, &["/rapat", "/lega", "/layar", "/lebar"], 0).await else { return };
        let edges: Vec<usize> = looks.iter().map(|look| look.layout.on_the_edge.len()).collect();
        assert_eq!(edges, [1, 0, 1, 0], "{looks:#?}");
        assert!(looks[0].layout.on_the_edge[0].contains("class=\"box order\"") && looks[0].layout.on_the_edge[0].contains("Pesanan"), "{:?}", looks[0].layout.on_the_edge);
        assert!(looks[2].layout.on_the_edge[0].starts_with("the screen: h1 \"Menu hari ini\""), "{:?}", looks[2].layout.on_the_edge);
    }

    #[tokio::test]
    async fn a_good_product_tile_and_a_field_are_left_alone() {
        let tile = "<button style='width:160px;height:100px;padding:12px;background:#eee;border:0;border-radius:12px;text-align:left'>Kopi hitam<br>Rp 8.000</button>";
        let field = "<input placeholder='Cari menu' style='width:100%;padding:8px 12px'>";
        let flush = "<button style='width:100px'>Hapus</button>";
        let server = app(&[
            ("/petak", 200, &format!("{KASIR}{field}<p style='height:16px'></p>{tile} {tile}")),
            ("/kotak", 200, &format!("{KASIR}<div class='box inside'>{field}<p>Menu</p>{tile}</div>")),
            ("/tepi", 200, &format!("{KASIR}<div class='box' style='width:300px;height:120px'>{flush}<p style='padding:16px'>Kopi hitam</p></div>")),
        ])
        .await;
        let Some(looks) = visit(&server, &["/petak", "/kotak", "/tepi"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.on_the_edge.len()).collect::<Vec<_>>(), [0, 0, 1], "{looks:#?}");
    }

    #[tokio::test]
    async fn texts_that_lie_on_each_other_are_seen() {
        let row = |style: &str| format!("<div style='display:flex;width:300px;{style}'><div style='flex:1;min-width:0'><span style='white-space:nowrap'>Kopi robusta panas dengan gula aren asli</span></div><b>Rp 8.000</b></div>");
        let server = app(&[
            ("/tumpuk", 200, &format!("{KASIR}{}", row(""))),
            ("/rapi", 200, &format!("{KASIR}{}", row("flex-wrap:wrap;flex-direction:column"))),
            ("/lapis", 200, &format!("{KASIR}<p>Halaman di belakang</p><div style='position:fixed;inset:0;background:#fff;padding:16px'><p>Bayar pesanan</p></div>")),
        ])
        .await;
        let Some(looks) = visit(&server, &["/tumpuk", "/rapi", "/lapis"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.on_each_other.len()).collect::<Vec<_>>(), [1, 0, 0], "{looks:#?}");
        assert!(looks[0].layout.on_each_other[0].contains("Kopi robusta") && looks[0].layout.on_each_other[0].contains("Rp 8.000"), "{:?}", looks[0].layout.on_each_other);
    }

    #[tokio::test]
    async fn a_list_without_room_is_seen() {
        let rows = "<p style='height:44px'>Kopi hitam</p>".repeat(6);
        let panel = |high: u32| format!("<div class='box inside' style='display:flex;flex-direction:column;height:{high}px'><h2>Pesanan</h2><div class='daftar' style='flex:1;min-height:0;overflow-y:auto'>{rows}</div><button>Bayar</button></div>");
        let server = app(&[("/sempit", 200, &format!("{KASIR}{}", panel(130))), ("/cukup", 200, &format!("{KASIR}{}", panel(400))), ("/pendek", 200, &format!("{KASIR}<div style='overflow-y:auto;height:40px'>Satu baris</div>"))]).await;
        let Some(looks) = visit(&server, &["/sempit", "/cukup", "/pendek"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.squeezed.len()).collect::<Vec<_>>(), [1, 0, 0], "{looks:#?}");
        assert!(looks[0].layout.squeezed[0].contains("class=\"daftar\""), "{:?}", looks[0].layout.squeezed);
    }

    #[tokio::test]
    async fn a_mistake_that_only_a_computer_shows_is_seen_there() {
        let page = format!("{KASIR}<style>.panel{{display:none}} @media (min-width:900px){{.panel{{display:block;width:360px}}}}</style><h1>Kasir</h1><aside class='box panel'><h2>Pesanan</h2><p>Belum ada pesanan</p><button>Bayar</button></aside>");
        let server = app(&[("/", 200, &page), ("/lagi", 200, &page)]).await;
        let Some(looks) = visit(&server, &["/", "/lagi"], 0).await else { return };
        for look in &looks {
            assert_eq!((look.layout.on_the_edge.len(), look.layout_on_second.on_the_edge.len()), (0, 1), "every page starts on the phone again: {look:?}");
        }
    }

    #[tokio::test]
    async fn a_page_without_its_design_says_so() {
        let words = "<h1>Kasir</h1><p>Kopi hitam</p><button><span>Bayar</span></button>";
        let server = app(&[
            ("/polos", 200, &format!("<style data-sveltekit>.x{{color:red}}</style>{words}")),
            ("/huruf", 200, &format!("<style>body{{font-family:sans-serif}}</style>{words}")),
            ("/dasar", 200, &format!("<style>body{{background:#fbf6ef}}</style>{words}")),
            ("/kasir", 200, &format!("{KASIR}{words}")),
            ("/kosong", 200, ""),
        ])
        .await;
        let Some(looks) = visit(&server, &["/polos", "/huruf", "/dasar", "/kasir", "/kosong"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.unstyled).collect::<Vec<_>>(), [true, false, false, false, false], "{looks:#?}");
    }

    const BARS: &str = "<style>.bawah{position:fixed;left:0;right:0;bottom:0;padding:16px;background:#fff} .lain{position:fixed;left:0;right:0;bottom:0;padding:16px;background:#eee;z-index:9}</style>";

    #[tokio::test]
    async fn a_button_under_another_bar_is_seen() {
        let pay = "<div class='bawah'><button>Bayar Rp 38.000</button></div>";
        let server = app(&[
            ("/tertutup", 200, &format!("{KASIR}{BARS}<h1>Kasir</h1>{pay}<div class='lain'><p>3 item di keranjang</p></div>")),
            ("/terbuka", 200, &format!("{KASIR}{BARS}<h1>Kasir</h1>{pay}")),
            ("/dialog", 200, &format!("{KASIR}{BARS}<h1>Kasir</h1>{pay}<div style='position:fixed;inset:0;z-index:50;background:#0008'></div>")),
            ("/kabar", 200, &format!("{KASIR}{BARS}<h1>Kasir</h1>{pay}<div class='lain' role='status'><p>Tersimpan</p></div>")),
            ("/gulir", 200, &format!("{KASIR}{BARS}<div style='height:790px'></div><button>Ubah</button><div style='height:400px'></div>{pay}")),
        ])
        .await;
        let Some(looks) = visit(&server, &["/tertutup", "/terbuka", "/dialog", "/kabar", "/gulir"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.covered.len()).collect::<Vec<_>>(), [1, 0, 0, 0, 0], "{looks:#?}");
        assert!(looks[0].layout.covered[0].contains("Bayar Rp 38.000") && looks[0].layout.covered[0].contains("class=\"lain\""), "{:?}", looks[0].layout.covered);
    }

    #[tokio::test]
    async fn the_same_bar_twice_is_seen() {
        let menu = "<nav><a href='/'>Kasir</a> <a href='/menu'>Menu</a></nav>";
        let bar = |class: &str| format!("<header class='{class}'>{menu}</header>");
        let server = app(&[
            ("/dua", 200, &format!("{KASIR}{}<main>{}<h1>Kasir</h1></main>", bar("atas"), bar("atas"))),
            ("/satu", 200, &format!("{KASIR}{}<h1>Kasir</h1>", bar("atas"))),
            ("/kaki", 200, &format!("{KASIR}<header>{menu}</header><h1>Kasir</h1><footer>{menu}</footer>")),
            ("/lipat", 200, &format!("{KASIR}{}<div style='display:none'>{}</div><h1>Kasir</h1>", bar("atas"), bar("atas"))),
        ])
        .await;
        let Some(looks) = visit(&server, &["/dua", "/satu", "/kaki", "/lipat"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.twice.len()).collect::<Vec<_>>(), [1, 0, 0, 0], "{looks:#?}");
    }

    #[tokio::test]
    async fn a_name_squeezed_into_single_letters_is_seen() {
        let name = |wide: &str| format!("{KASIR}<div style='width:{wide};overflow-wrap:anywhere'><b>Warung Kopi</b></div>");
        let server = app(&[
            ("/gepeng", 200, &name("24px")),
            ("/dua-baris", 200, &name("60px")),
            ("/alamat", 200, &format!("{KASIR}<p style='width:200px;overflow-wrap:anywhere'>https://warungkopi.example/pesanan/2026-12-25</p>")),
        ])
        .await;
        let Some(looks) = visit(&server, &["/gepeng", "/dua-baris", "/alamat"], 0).await else { return };
        assert_eq!(looks.iter().map(|look| look.layout.broken_words.len()).collect::<Vec<_>>(), [1, 0, 0], "{looks:#?}");
        assert!(looks[0].layout.broken_words[0].contains("Warung Kopi"), "{:?}", looks[0].layout.broken_words);
    }

    #[tokio::test]
    async fn a_page_is_looked_at_again_after_one_press() {
        let tiles = |says: &str, does: &str| (1..=4).map(|n| format!("<button style='width:160px;height:88px' class='petak' onclick=\"{does}\">{says} {n}</button> ")).collect::<String>();
        let bars = "<div class='bawah'><button>Bayar</button></div><div class='lain' id='pita' hidden><p>1 item di keranjang</p></div>";
        let shows_the_bar = "fetch('/simpan', {method: 'POST'}); document.getElementById('pita').hidden = false";
        let deletes = "document.body.innerHTML = '<h1>Terhapus</h1>'";
        let server = app(&[
            ("/", 200, &format!("{KASIR}{BARS}<h1>Kasir</h1>{}{bars}", tiles("Kopi", shows_the_bar))),
            ("/rusak", 200, &format!("{KASIR}<h1>Kasir</h1>{}", tiles("Kopi", "tambah(1)"))),
            ("/hapus", 200, &format!("{KASIR}<h1>Menu</h1>{}", tiles("Hapus", deletes))),
            ("/kirim", 200, &format!("{KASIR}<h1>Menu</h1><form action='/'>{}</form>", tiles("Pilih", ""))),
            ("/pindah", 200, &format!("{KASIR}<h1>Menu</h1>{}", tiles("Buka", "location.href = '/'"))),
        ])
        .await;
        let Some(looks) = visit(&server, &["/", "/rusak", "/hapus", "/kirim", "/pindah"], 0).await else { return };
        assert!(looks[0].layout.covered.is_empty() && looks[0].layout_on_second.covered.is_empty(), "{:#?}", looks[0]);
        assert_eq!(looks[0].pressed.as_deref(), Some("Kopi 1"));
        assert_eq!((looks[0].layout_in_use.covered.len(), looks[0].layout_in_use_on_second.covered.len()), (1, 1), "{:#?}", looks[0]);
        assert!(looks[1].errors.iter().any(|error| error.contains("tambah is not defined")), "{:?}", looks[1].errors);
        assert_eq!(looks[2..].iter().map(|look| look.pressed.as_deref()).collect::<Vec<_>>(), [None, None, None], "nothing is deleted, sent or left");
        assert!(server.received_requests().await.unwrap().iter().all(|request| request.url.path() != "/simpan"), "and nothing is saved");
    }

    #[tokio::test]
    async fn a_tile_is_pressed_at_the_size_it_has_on_the_first_screen() {
        let tiles = "<button class='petak' onclick='this.append(1)'>Kopi</button> ".repeat(3);
        let sizes = "<style>.petak{width:160px;height:88px;transition:width .15s} @media (min-width:900px){.petak{width:40px}}</style>";
        let server = app(&[("/", 200, &format!("{KASIR}{sizes}<h1>Kasir</h1>{tiles}"))]).await;
        let Some(looks) = visit(&server, &["/"], 0).await else { return };
        assert_eq!(looks[0].pressed.as_deref(), Some("Kopi"), "{looks:#?}");
    }

    #[tokio::test]
    async fn a_page_that_wakes_up_late_is_still_pressed() {
        let tiles = "<button class='petak' style='width:160px;height:88px'>Kopi</button> ".repeat(3);
        let wakes = "<script>setTimeout(() => document.querySelectorAll('.petak').forEach((tile) => { tile.onclick = () => { document.getElementById('pita').hidden = false } }), 1500)</script>";
        let page = format!("{KASIR}{BARS}<h1>Kasir</h1>{tiles}<div class='bawah'><button>Bayar</button></div><div class='lain' id='pita' hidden><p>1 item di keranjang</p></div>");
        let server = app(&[("/lambat", 200, &format!("{page}{wakes}")), ("/diam", 200, &page)]).await;
        let Some(looks) = visit(&server, &["/lambat", "/diam"], 0).await else { return };
        assert_eq!((looks[0].pressed.as_deref(), looks[0].layout_in_use.covered.len()), (Some("Kopi"), 1), "{looks:#?}");
        assert_eq!(looks[1].pressed, None, "a press that does nothing is no use");
    }

    #[tokio::test]
    async fn a_page_is_pictured_on_both_screens() {
        let server = app(&[("/", 200, "<h1>Kasir</h1>"), ("/menu", 200, "<h1>Menu</h1>")]).await;
        let Some(looks) = visit(&server, &["/", "/menu"], 0).await else { return };
        let wide = |png: &Option<Vec<u8>>| png.as_ref().map(|png| u32::from_be_bytes(png[16..20].try_into().unwrap()));
        assert_eq!((wide(&looks[0].picture), wide(&looks[0].picture_on_second)), (Some(390), Some(1280)));
        assert!(looks[1].picture.is_none() && looks[1].picture_on_second.is_none());
    }

    #[tokio::test]
    async fn only_this_app_is_opened() {
        let elsewhere = app(&[("/", 200, "<h1>Bukan aplikasi ini</h1>")]).await;
        let server = app(&[("/", 200, "<h1>Kasir</h1>"), ("/keluar", 200, &format!("<script>location.href = '{}/'</script>", elsewhere.uri()))]).await;
        let outside = format!("{}/", elsewhere.uri());
        let Some(looks) = visit(&server, &[&outside, "//example.com/x", "/keluar"], 0).await else { return };
        assert_eq!(looks.len(), 3);
        for look in &looks {
            assert!(!look.text.contains("Bukan aplikasi ini"), "{look:?}");
        }
        assert!(looks[0].left_the_app && looks[1].left_the_app);
        assert_eq!(elsewhere.received_requests().await.unwrap().iter().filter(|r| r.url.path() == "/x").count(), 0);
    }
}
