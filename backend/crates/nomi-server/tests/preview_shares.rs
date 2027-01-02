mod support;

use std::collections::BTreeMap;

use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use nomi_server::sandbox_store::{self as store, Desired, State};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, Person};
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

static GLOBALS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const DOMAIN: &str = "cobain.test";
const PAGE: &str = "<!doctype html><html><body><h1>Kasir Kopi Senja</h1></body></html>";

async fn settings(pool: &PgPool, user: Uuid) {
    std::env::set_var("SETTINGS_ENCRYPTION_KEY", hex::encode(nomi_test_support::TEST_SETTINGS_KEY));
    std::env::set_var("SHARE_DOMAIN", DOMAIN);
    std::env::set_var("APP_URL", "https://app.nomi.test");
    nomi_settings::config::install(pool.clone());
    let values: BTreeMap<String, String> = [("enabled", "on"), ("api_key", "boat-key-123"), ("rollout", "all")].into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    nomi_settings::config::save(pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::SANDBOX, &values, user).await.unwrap();
    nomi_settings::config::forget();
}

struct Shop {
    app: App,
    owner: Person,
    project: Uuid,
    running: MockServer,
}

impl Shop {
    async fn open(pool: PgPool) -> Self {
        let app = App::new(pool.clone());
        let owner = app.person("sari@acme.test").await;
        let (project, _) = app.build_first(&owner, "Kasir Kopi Senja").await;
        sqlx::query("UPDATE projects SET runtime = 'sandbox' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
        settings(&pool, owner.id).await;
        let running = MockServer::start().await;
        Mock::given(method("GET")).and(path("/")).respond_with(ResponseTemplate::new(200).set_body_raw(PAGE, "text/html; charset=utf-8")).mount(&running).await;
        let shop = Shop { app, owner, project, running };
        shop.is(State::Running).await;
        shop
    }

    async fn is(&self, state: State) {
        let mut conn = self.app.pool.acquire().await.unwrap();
        store::want_running(&mut conn, self.project, "boat").await.unwrap();
        store::set_state(&mut conn, self.project, state, None).await.unwrap();
        sqlx::query("UPDATE project_sandboxes SET preview_url = $2 WHERE project_id = $1").bind(self.project).bind(self.running.uri()).execute(&mut *conn).await.unwrap();
    }

    fn shares(&self) -> String {
        format!("/api/projects/{}/preview-shares", self.project)
    }

    async fn share(&self) -> Value {
        let (status, body) = self.app.call("POST", &self.shares(), Some(&self.owner.token), None).await;
        assert!(status.is_success(), "{status} {body}");
        body
    }

    async fn close(&self, share: &Value) {
        let (status, _) = self.app.call("DELETE", &format!("{}/{}", self.shares(), share["id"].as_str().unwrap()), Some(&self.owner.token), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    async fn visit(&self, share: &Value, at: &str) -> (StatusCode, HeaderMap, String) {
        self.knock(share, "GET", at, &[], "").await
    }

    async fn knock(&self, share: &Value, method: &str, at: &str, headers: &[(&str, &str)], body: &str) -> (StatusCode, HeaderMap, String) {
        let mut request = Request::builder().method(method).uri(at).header("host", host(share)).header("accept", "text/html,*/*");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let (status, headers, bytes) = self.app.raw(request.body(Body::from(body.to_string())).unwrap()).await;
        (status, headers, String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn report(&self, share: &Value, from: &str) -> StatusCode {
        self.knock(share, "POST", "/_nomi/report", &[("x-forwarded-for", from), ("content-type", "application/x-www-form-urlencoded")], "reason=spam").await.0
    }
}

fn host(share: &Value) -> String {
    share["url"].as_str().unwrap().trim_start_matches("https://").trim_end_matches('/').to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn anyone_with_the_link_opens_the_app(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    let share = shop.share().await;
    assert!(host(&share).ends_with(&format!(".{DOMAIN}")), "{share}");
    let days = (share["expires_at"].as_str().unwrap().parse::<chrono::DateTime<chrono::Utc>>().unwrap() - chrono::Utc::now()).num_hours();
    assert!((166..=168).contains(&days), "{days}");

    let (status, headers, page) = shop.visit(&share, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.starts_with(PAGE), "{page}");
    assert!(page.contains("/_nomi/report"), "{page}");
    assert_eq!(headers["x-robots-tag"], "noindex");
    assert_eq!(headers["referrer-policy"], "same-origin");

    let (status, _) = shop.app.call("GET", &shop.shares(), None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_second_click_gives_the_same_link(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    let first = shop.share().await;
    assert_eq!(shop.share().await, first);
    let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
    assert_eq!(listed, json!({ "available": true, "shares": [first], "closed_by": null }));

    shop.close(&first).await;
    let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
    assert_eq!(listed["shares"], json!([]));
    assert_ne!(shop.share().await["url"], first["url"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_closed_link_stops_at_once(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    assert_eq!(shop.visit(&share, "/").await.0, StatusCode::OK);
    shop.close(&share).await;
    let (status, _, page) = shop.visit(&share, "/").await;
    assert_eq!(status, StatusCode::GONE);
    assert!(!page.contains("Kasir Kopi Senja"), "{page}");

    let next = shop.share().await;
    sqlx::query("UPDATE preview_shares SET expires_at = now() - interval '1 minute' WHERE revoked_at IS NULL").execute(&pool).await.unwrap();
    assert_eq!(shop.visit(&next, "/").await.0, StatusCode::GONE);
    let made_up = json!({ "url": format!("https://{}.{DOMAIN}/", "a".repeat(32)) });
    assert_eq!(shop.visit(&made_up, "/").await.0, StatusCode::GONE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_link_never_carries_a_nomi_cookie(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    Mock::given(method("GET"))
        .and(path("/masuk"))
        .respond_with(ResponseTemplate::new(200).append_header("set-cookie", "kasir=1; Path=/; Domain=.cobain.test; HttpOnly").append_header("set-cookie", "tema=gelap"))
        .mount(&shop.running)
        .await;
    let share = shop.share().await;
    let sent = [("cookie", "access_token=rahasia; kasir=7; refresh_token=rahasia; nm_theme=dark"), ("x-forwarded-for", "10.1.2.3")];
    let (_, headers, _) = shop.knock(&share, "GET", "/masuk", &sent, "").await;
    let kept: Vec<_> = headers.get_all("set-cookie").iter().map(|value| value.to_str().unwrap()).collect();
    assert_eq!(kept, ["kasir=1; Path=/; HttpOnly", "tema=gelap"]);

    let asked = shop.running.received_requests().await.unwrap();
    assert_eq!(asked[0].headers["cookie"], "kasir=7");
    assert!(!asked[0].headers.contains_key("x-forwarded-for"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_form_in_the_app_still_works(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    let there = format!("{}/pesanan/7", shop.running.uri());
    Mock::given(method("POST")).and(path("/pesan")).respond_with(ResponseTemplate::new(303).append_header("location", there.as_str())).mount(&shop.running).await;
    let share = shop.share().await;
    let from = format!("https://{}", host(&share));
    let (status, headers, _) = shop.knock(&share, "POST", "/pesan?meja=2", &[("origin", &from), ("content-type", "application/x-www-form-urlencoded")], "menu=kopi").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers["location"], "/pesanan/7");
    let asked = shop.running.received_requests().await.unwrap();
    assert_eq!(asked[0].headers["origin"], shop.running.uri());
    assert_eq!(asked[0].url.query(), Some("meja=2"));
    assert_eq!(asked[0].body, b"menu=kopi");

    shop.knock(&share, "POST", "/pesan", &[("origin", "https://jahat.example")], "").await;
    assert_eq!(shop.running.received_requests().await.unwrap()[1].headers["origin"], "https://jahat.example");
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_builders_can_make_one(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let viewer = shop.app.person("lihat@acme.test").await;
    let member = shop.app.person("bantu@acme.test").await;
    let stranger = shop.app.person("orang@lain.test").await;
    shop.app.joins(&viewer, shop.project, "viewer").await;
    shop.app.joins(&member, shop.project, "member").await;
    let share = shop.share().await;
    let one = format!("{}/{}", shop.shares(), share["id"].as_str().unwrap());
    for (who, expected) in [(&viewer, StatusCode::FORBIDDEN), (&stranger, StatusCode::NOT_FOUND)] {
        for (verb, uri) in [("GET", shop.shares()), ("POST", shop.shares()), ("DELETE", one.clone())] {
            let (status, _) = shop.app.call(verb, &uri, Some(&who.token), None).await;
            assert_eq!(status, expected, "{verb}");
        }
    }
    let (status, same) = shop.app.call("POST", &shop.shares(), Some(&member.token), None).await;
    assert_eq!((status, same["url"].clone()), (StatusCode::OK, share["url"].clone()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_token_is_not_saved_readable(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    let token = host(&share).trim_end_matches(&format!(".{DOMAIN}")).to_string();
    assert_eq!(token.len(), 32);
    let row: String = sqlx::query_scalar("SELECT row_to_json(s)::text FROM preview_shares s").fetch_one(&pool).await.unwrap();
    assert!(!row.contains(&token), "{row}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_sleeping_app_stays_asleep_and_sends_the_visitor_to_its_owner(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    shop.is(State::Stopped).await;
    store::want_stopped(&mut pool.acquire().await.unwrap(), shop.project).await.unwrap();

    for (spoken, title, ask) in [
        ("id-ID,id;q=0.9", "Pratinjau ini sedang tidak aktif", "Minta pemilik aplikasi membukanya di Nomi"),
        ("en", "This preview isn’t active", "Ask the app’s owner to open it in Nomi"),
    ] {
        let (status, headers, page) = shop.knock(&share, "GET", "/menu", &[("accept-language", spoken)], "").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(page.contains(title) && page.contains(ask), "{page}");
        assert!(page.contains("alt=\"Nomi\""), "{page}");
        assert!(!page.contains("Kasir Kopi Senja"), "{page}");
        assert_eq!(headers["refresh"], "30");
    }
    assert_eq!(store::get(&mut pool.acquire().await.unwrap(), shop.project).await.unwrap().unwrap().desired, Desired::Stopped);

    let (status, headers, page) = shop.knock(&share, "GET", "/app.js", &[("sec-fetch-dest", "script")], "").await;
    assert_eq!((status, page.as_str()), (StatusCode::SERVICE_UNAVAILABLE, ""));
    assert!(!headers.contains_key("refresh"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_visitor_waits_while_the_owners_app_starts(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    for state in [State::Stopped, State::Starting] {
        shop.is(state).await;
        let (status, headers, page) = shop.knock(&share, "GET", "/", &[("accept-language", "id")], "").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(page.contains("Membuka aplikasi..."), "{page}");
        assert_eq!(headers["refresh"], "3");
    }
    shop.is(State::Running).await;
    assert_eq!(shop.visit(&share, "/").await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_never_had_a_sandbox_is_not_given_one_by_a_visitor(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    sqlx::query("DELETE FROM project_sandboxes WHERE project_id = $1").bind(shop.project).execute(&pool).await.unwrap();
    let (status, _, page) = shop.knock(&share, "GET", "/", &[("accept-language", "en")], "").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(page.contains("This preview isn’t active"), "{page}");
    assert!(store::get(&mut pool.acquire().await.unwrap(), shop.project).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_cannot_wake_says_so_without_going_round(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    shop.is(State::Error).await;
    sqlx::query("UPDATE project_sandboxes SET retry_at = now() + interval '10 minutes'").execute(&pool).await.unwrap();
    let (status, headers, page) = shop.knock(&share, "GET", "/", &[("accept-language", "en")], "").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(page.contains("can’t be opened right now"), "{page}");
    assert!(!headers.contains_key("refresh"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_of_the_project_is_reached_through_it(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_string("isi")).with_priority(200).mount(&shop.running).await;
    let share = shop.share().await;
    for at in [
        "/.env",
        "/%2eenv.local",
        "/.git/config",
        "/package.json",
        "/vite.config.ts",
        "/src/lib/server/db.ts",
        "/src/routes/api/pesan/+server.ts",
        "/src/routes/+page.server.ts?t=1",
        "/@fs/home/user/app/.env",
        "/drizzle/0001_awal.sql",
        "/server/index.ts",
        "/@id/$lib/server/db",
        "/README.md",
        "/node_modules/../src/server/db.js",
        "/__open-in-editor?file=src/app.ts",
    ] {
        assert_eq!(shop.visit(&share, at).await.0, StatusCode::NOT_FOUND, "{at}");
    }
    for at in ["/src/routes/+page.svelte", "/@fs/app/node_modules/svelte/index.js", "/.svelte-kit/generated/client/app.js", "/node_modules/.vite/deps/svelte.js", "/server", "/api/pesan"] {
        assert_eq!(shop.visit(&share, at).await.0, StatusCode::OK, "{at}");
    }
    let (status, _, page) = shop.visit(&share, "/api/projects").await;
    assert_eq!((status, page.as_str()), (StatusCode::OK, "isi"), "Nomi's own routes don't answer on a share address");
}

#[sqlx::test(migrations = "../../migrations")]
async fn three_people_reporting_closes_it(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    assert_eq!(shop.visit(&share, "/_nomi/report").await.0, StatusCode::OK);
    for _ in 0..3 {
        assert_eq!(shop.report(&share, "10.0.0.1").await, StatusCode::OK);
    }
    assert_eq!(shop.visit(&share, "/").await.0, StatusCode::OK, "one person can't close it alone");
    shop.report(&share, "10.0.0.2").await;
    shop.report(&share, "10.0.0.3").await;
    assert_eq!(shop.visit(&share, "/").await.0, StatusCode::GONE);
    let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
    assert_eq!((listed["shares"].clone(), listed["closed_by"].clone()), (json!([]), json!("reports")));
    let kept: Vec<String> = sqlx::query_scalar("SELECT reporter FROM preview_share_reports").fetch_all(&pool).await.unwrap();
    assert!(kept.iter().all(|who| !who.contains("10.0.0")), "{kept:?}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn staff_close_it_with_one_click(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    let share = shop.share().await;
    shop.report(&share, "10.0.0.1").await;
    let staff = shop.app.admin("dana@nomi.test").await;
    let (status, _) = shop.app.get("/api/admin/preview-share-reports", &shop.owner).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, seen) = shop.app.get("/api/admin/preview-share-reports", &staff).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((seen["reports"][0]["project"].clone(), seen["reports"][0]["reason"].clone(), seen["reports"][0]["open"].clone()), (json!("Kasir Kopi Senja"), json!("spam"), json!(true)));

    let one = format!("/api/admin/preview-shares/{}", share["id"].as_str().unwrap());
    let (status, _) = shop.app.call("DELETE", &one, Some(&shop.owner.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = shop.app.call("DELETE", &one, Some(&staff.token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(shop.visit(&share, "/").await.0, StatusCode::GONE);
    let (status, body) = shop.app.call("POST", &shop.shares(), Some(&shop.owner.token), None).await;
    assert_eq!((status, body), (StatusCode::FORBIDDEN, json!({ "error": "closed_by_staff" })));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_only_runs_in_a_browser_has_no_link(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    sqlx::query("UPDATE projects SET runtime = 'browser' WHERE id = $1").bind(shop.project).execute(&pool).await.unwrap();
    let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
    assert_eq!(listed["available"], false);
    let (status, body) = shop.app.call("POST", &shop.shares(), Some(&shop.owner.token), None).await;
    assert_eq!((status, body), (StatusCode::CONFLICT, json!({ "error": "not_available" })));
}

#[sqlx::test(migrations = "../../migrations")]
async fn without_a_domain_apart_from_nomi_there_are_no_links(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool).await;
    for domain in ["", "coba.nomi.test", "nomi.test"] {
        std::env::set_var("SHARE_DOMAIN", domain);
        nomi_settings::config::forget();
        let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
        assert_eq!(listed["available"], false, "{domain:?}");
        let (status, _) = shop.app.call("POST", &shop.shares(), Some(&shop.owner.token), None).await;
        assert_eq!(status, StatusCode::CONFLICT, "{domain:?}");
    }
    std::env::set_var("SHARE_DOMAIN", DOMAIN);
    nomi_settings::config::forget();
}

async fn apps_live_at(pool: &PgPool, user: Uuid, domain: &str) {
    let values: BTreeMap<String, String> = [("apps_base_domain".to_string(), domain.to_string())].into();
    nomi_settings::config::save(pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::DOMAINS, &values, user).await.unwrap();
    nomi_settings::config::forget();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_link_is_a_dev_address_next_to_the_published_apps(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let old = shop.share().await;
    apps_live_at(&pool, shop.owner.id, "apps.test").await;

    let share = shop.share().await;
    let host = host(&share);
    let token = host.strip_prefix("dev-").and_then(|rest| rest.strip_suffix(".apps.test")).unwrap_or_else(|| panic!("{share}"));
    assert_eq!(token.len(), 32);
    assert_eq!((share["id"].clone(), shop.visit(&share, "/").await.0), (old["id"].clone(), StatusCode::OK));
    assert_eq!(shop.visit(&old, "/").await.0, StatusCode::OK, "a link already sent keeps working");

    let elsewhere = json!({ "url": "https://kopi-senja-1a2b3c.apps.test/" });
    assert_eq!(shop.visit(&elsewhere, "/").await.0, StatusCode::NOT_FOUND, "a published app's address isn't a shared link");
    std::env::set_var("SHARE_DOMAIN", "");
    nomi_settings::config::forget();
    let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
    std::env::set_var("SHARE_DOMAIN", DOMAIN);
    nomi_settings::config::forget();
    assert_eq!((&listed["available"], &listed["shares"][0]["url"]), (&json!(true), &share["url"]), "no other domain is needed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn looking_at_an_older_link_gives_the_router_its_key_once(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    shop.share().await;
    let cloudflare = MockServer::start().await;
    Mock::given(wiremock::matchers::any()).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true }))).mount(&cloudflare).await;
    let values: BTreeMap<String, String> = [("cf_account_id", "acc".to_string()), ("cf_api_token", "t".into()), ("cf_kv_namespace_id", "kv".into()), ("cf_api_base", cloudflare.uri())]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect();
    nomi_settings::config::save(&pool, &nomi_test_support::TEST_SETTINGS_KEY, &nomi_settings::config::HOSTING, &values, shop.owner.id).await.unwrap();
    nomi_settings::config::forget();
    for _ in 0..2 {
        let (_, listed) = shop.app.get(&shop.shares(), &shop.owner).await;
        assert_eq!(listed["shares"].as_array().unwrap().len(), 1);
    }
    let told = cloudflare.received_requests().await.unwrap();
    assert_eq!(told.iter().filter(|one| one.url.path().ends_with("/values/previews")).count(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_nomis_router_may_say_which_link_was_opened(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    apps_live_at(&pool, shop.owner.id, "apps.test").await;
    let share = shop.share().await;
    let opened = host(&share);
    let nomi = json!({ "url": "https://api.nomi.test/" });
    let key = nomi_server::share_door::router_key(&nomi_test_support::TEST_SETTINGS_KEY);

    let (status, _, page) = shop.knock(&nomi, "GET", "/", &[("x-forwarded-host", &opened), ("x-nomi-router", &key)], "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.starts_with(PAGE), "{page}");
    let passed_on = shop.running.received_requests().await.unwrap();
    assert!(!passed_on.last().unwrap().headers.contains_key("x-nomi-router"), "the key never reaches an app");

    // A proxy in front of Nomi puts its own name in x-forwarded-host, so the router says it in a header of its own too.
    let behind_a_proxy = [("x-forwarded-host", "api.nomi.test"), ("x-nomi-opened", opened.as_str()), ("x-nomi-router", key.as_str())];
    let (status, _, _) = shop.knock(&nomi, "GET", "/", &behind_a_proxy, "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = shop.knock(&nomi, "GET", "/", &behind_a_proxy[..2], "").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "anyone can say that; only the router is believed");

    for headers in [vec![("x-forwarded-host", opened.as_str())], vec![("x-forwarded-host", opened.as_str()), ("x-nomi-router", "guess")]] {
        let (_, _, page) = shop.knock(&nomi, "GET", "/", &headers, "").await;
        assert!(!page.contains("Kasir Kopi Senja"), "an app never opens at Nomi's own address: {page}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_link_opens_when_a_proxy_rewrites_the_forwarded_host(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    apps_live_at(&pool, shop.owner.id, "apps.test").await;
    let share = shop.share().await;
    let opened = host(&share);
    let nomi = json!({ "url": "https://api.nomi.test/" });
    let key = nomi_server::share_door::router_key(&nomi_test_support::TEST_SETTINGS_KEY);
    let rewritten = ("x-forwarded-host", "api.nomi.test");

    let (status, _, page) = shop.knock(&nomi, "GET", "/", &[rewritten, ("x-nomi-opened", &opened), ("x-nomi-router", &key)], "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.starts_with(PAGE), "{page}");
    let passed_on = shop.running.received_requests().await.unwrap();
    assert!(!passed_on.last().unwrap().headers.contains_key("x-nomi-opened"), "what the router says never reaches an app");

    for headers in [vec![rewritten, ("x-nomi-opened", opened.as_str())], vec![rewritten, ("x-nomi-opened", opened.as_str()), ("x-nomi-router", "guess")]] {
        let (_, _, page) = shop.knock(&nomi, "GET", "/", &headers, "").await;
        assert!(!page.contains("Kasir Kopi Senja"), "only Nomi's router may say which link was opened: {page}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_cold_shared_app_that_returns_502_triggers_urgent_liveness(pool: PgPool) {
    let _turn = GLOBALS.lock().await;
    let shop = Shop::open(pool.clone()).await;
    let share = shop.share().await;
    shop.running.reset().await;
    Mock::given(method("GET")).and(path("/")).respond_with(ResponseTemplate::new(502)).mount(&shop.running).await;
    sqlx::query("UPDATE project_sandboxes SET sandbox_id = 'demo', alive_checked_at = now() - interval '30 seconds' WHERE project_id = $1")
        .bind(shop.project)
        .execute(&pool)
        .await
        .unwrap();

    let (status, _, _) = shop.visit(&share, "/").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let mut conn = pool.acquire().await.unwrap();
    let urgent = store::alive_due_urgent(&mut conn, 10, 0.0, 600.0).await.unwrap();
    assert_eq!(urgent.iter().map(|item| item.project_id).collect::<Vec<_>>(), vec![shop.project]);
}
