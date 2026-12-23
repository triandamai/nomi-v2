mod support;

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use support::App;
use tokio::sync::OnceCell;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

static CONNECTOR: OnceCell<MockServer> = OnceCell::const_new();

fn toolkit(slug: &str, name: &str, category: &str, kind: &str) -> Value {
    let mode = if kind == "oauth2" { "oauth_redirect" } else { "credential_submit" };
    json!({ "slug": slug, "name": name, "description": format!("Work in {name}"), "toolsCount": 2, "enabled": true, "deprecated": false,
        "categories": [{ "slug": category, "name": category }],
        "authMethods": [{ "id": format!("{slug}.{kind}"), "kind": kind, "status": "available", "connectionMode": mode, "authConfigFields": [], "managedAvailable": false }] })
}

fn answer(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

async fn connector() -> &'static MockServer {
    CONNECTOR
        .get_or_init(|| async {
            let server = MockServer::builder().start().await;
            let toolkits = json!([toolkit("zoom", "Zoom", "chat", "oauth2"), toolkit("notion", "Notion", "docs", "oauth2"), toolkit("airtable", "Airtable", "docs", "api_key")]);
            Mock::given(method("GET")).and(path("/api/v1/toolkits")).respond_with(answer(json!({ "items": toolkits, "total": 3, "nextCursor": null }))).mount(&server).await;
            Mock::given(method("GET"))
                .and(path("/api/v1/auth-configs"))
                .respond_with(answer(json!({ "items": [{ "id": "ac_notion", "toolkitSlug": "notion", "disabled": false }], "total": 1, "nextCursor": null })))
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/api/v1/tools"))
                .respond_with(answer(json!({ "items": [{ "slug": "NOTION_PAGES_GET", "name": "Read a page", "toolkit": "notion", "annotations": { "readOnlyHint": true } }], "total": 1 })))
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path_regex("^/api/v1/toolkits/[a-z]+/connect-links$"))
                .respond_with(|request: &Request| {
                    let body: Value = serde_json::from_slice(&request.body).unwrap();
                    let app = request.url.path().split('/').nth(4).unwrap().to_string();
                    answer(json!({ "url": format!("https://apps.example.test/{app}"), "linkId": "link", "connectionId": format!("conn-{app}-{}", body["userId"].as_str().unwrap()), "expiresAt": "2026-12-24T00:00:00Z" }))
                })
                .mount(&server)
                .await;
            Mock::given(method("POST")).and(path("/api/v1/auth-configs")).respond_with(answer(json!({ "authConfigId": "ac_made" }))).mount(&server).await;
            Mock::given(method("GET"))
                .and(path("/api/v1/connections"))
                .respond_with(|request: &Request| {
                    let user = request.url.query_pairs().find(|(key, _)| key == "userId").unwrap().1.to_string();
                    answer(json!({ "items": [{ "id": format!("conn-notion-{user}"), "toolkitSlug": "notion", "status": "active", "userId": user }], "nextCursor": null }))
                })
                .mount(&server)
                .await;
            Mock::given(method("DELETE")).and(path_regex("^/api/v1/connections/")).respond_with(answer(json!({ "deleted": true }))).mount(&server).await;
            Mock::given(method("GET"))
                .and(path("/api/logo/notion"))
                .respond_with(ResponseTemplate::new(200).set_body_raw("<svg/>", "image/svg+xml"))
                .mount(&server)
                .await;
            Mock::given(method("GET")).and(path("/api/logo/zoom")).respond_with(ResponseTemplate::new(200).set_body_raw("<html/>", "text/html")).mount(&server).await;
            std::env::set_var("OPEN_CONNECTOR_URL", server.uri());
            std::env::set_var("OPEN_CONNECTOR_API_KEY", "test-key");
            nomi_settings::config::forget();
            server
        })
        .await
}

fn names(page: &Value) -> Vec<&str> {
    page["apps"].as_array().unwrap().iter().map(|app| app["name"].as_str().unwrap()).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_catalog_is_searched_here_and_says_what_can_be_connected(pool: PgPool) {
    connector().await;
    let app = App::new(pool);
    let ana = app.person("ana@acme.test").await;
    let (status, page) = app.get("/api/connections/apps", &ana).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!((page["set_up"].clone(), page["total"].clone()), (json!(true), json!(3)));
    assert_eq!(names(&page), ["Notion", "Airtable", "Zoom"]);
    let connectable: Vec<bool> = page["apps"].as_array().unwrap().iter().map(|a| a["connectable"].as_bool().unwrap()).collect();
    assert_eq!(connectable, [true, true, false]);

    assert_eq!(names(&app.get("/api/connections/apps?q=zoo", &ana).await.1), ["Zoom"]);
    assert_eq!(names(&app.get("/api/connections/apps?category=docs&limit=1&offset=1", &ana).await.1), ["Airtable"]);
    let sent = connector().await.received_requests().await.unwrap();
    assert!(sent.iter().all(|r| !r.url.query().unwrap_or_default().contains("zoo")), "searches stay on this server");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_is_connected_switched_off_for_a_member_and_disconnected_by_its_owner_only(pool: PgPool) {
    connector().await;
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let ben = app.person("ben@acme.test").await;

    let (status, detail) = app.get("/api/connections/apps/notion", &ana).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["can_do"][0]["reads_only"], true);
    assert_eq!(app.get("/api/connections/apps/nothing", &ana).await.0, StatusCode::NOT_FOUND);

    let (status, started) = app.send("POST", "/api/connections/apps/notion/connect", &ana, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    assert_eq!(started["url"], "https://apps.example.test/notion");
    assert_eq!(started["connection"]["status"], "pending");
    assert_eq!(app.send("POST", "/api/connections/apps/zoom/connect", &ana, json!({})).await.0, StatusCode::CONFLICT);

    let (_, mine) = app.get("/api/connections/my-apps", &ana).await;
    assert_eq!(mine["apps"][0]["status"], "active", "{mine}");
    assert!(app.get("/api/connections/my-apps", &ben).await.1["apps"].as_array().unwrap().is_empty());

    let (_, uses) = app.get("/api/agents/money/uses", &ana).await;
    assert_eq!(uses["apps"], json!([{ "app": "notion", "name": "Notion", "on": true }]));
    let (_, uses) = app.send("PUT", "/api/agents/money/uses", &ana, json!({ "kind": "app", "key": "notion", "on": false })).await;
    assert_eq!(uses["apps"][0]["on"], false);
    let mut conn = pool.acquire().await.unwrap();
    assert!(nomi_tools_apps::store::usable(&mut conn, ana.id, "money").await.unwrap().is_empty());
    assert_eq!(nomi_tools_apps::store::usable(&mut conn, ana.id, "chitchat").await.unwrap().len(), 1);
    drop(conn);
    assert_eq!(app.send("PUT", "/api/agents/money/uses", &ana, json!({ "kind": "app", "key": "zoom", "on": false })).await.0, StatusCode::NOT_FOUND);

    let id = mine["apps"][0]["id"].as_str().unwrap();
    assert_eq!(app.send("DELETE", &format!("/api/connections/my-apps/{id}"), &ben, json!({})).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.send("DELETE", &format!("/api/connections/my-apps/{id}"), &ana, json!({})).await.0, StatusCode::NO_CONTENT);
    assert!(app.get("/api/connections/my-apps", &ana).await.1["apps"].as_array().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_connection_the_connector_dropped_goes_and_an_unfinished_one_expires(pool: PgPool) {
    connector().await;
    let app = App::new(pool.clone());
    let ana = app.person("ana@acme.test").await;
    let mut conn = pool.acquire().await.unwrap();
    let gone = nomi_tools_apps::store::add(&mut conn, ana.id, "conn-gone", "zoom", "Zoom").await.unwrap();
    nomi_tools_apps::store::set_status(&mut conn, gone.id, "active").await.unwrap();
    let waiting = nomi_tools_apps::store::add(&mut conn, ana.id, "conn-waiting", "airtable", "Airtable").await.unwrap();
    drop(conn);
    let (_, mine) = app.get("/api/connections/my-apps", &ana).await;
    assert_eq!(names_of(&mine), ["Airtable"]);
    sqlx::query("UPDATE app_connections SET created_at = now() - interval '1 hour' WHERE id = $1").bind(waiting.id).execute(&pool).await.unwrap();
    assert!(names_of(&app.get("/api/connections/my-apps", &ana).await.1).is_empty());
}

fn names_of(mine: &Value) -> Vec<String> {
    mine["apps"].as_array().unwrap().iter().map(|one| one["app_name"].as_str().unwrap().to_string()).collect()
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_pictures_come_back_as_an_apps_icon(pool: PgPool) {
    connector().await;
    let app = App::new(pool);
    let ana = app.person("ana@acme.test").await;
    let icon = |slug: &str| {
        axum::http::Request::builder()
            .uri(format!("/api/connections/apps/{slug}/icon"))
            .header("authorization", format!("Bearer {}", ana.token))
            .body(axum::body::Body::empty())
            .unwrap()
    };
    let (status, headers, _) = app.raw(icon("notion")).await;
    assert_eq!((status, headers["content-type"].to_str().unwrap()), (StatusCode::OK, "image/svg+xml"));
    assert!(headers["content-security-policy"].to_str().unwrap().contains("sandbox"));
    assert_eq!(app.raw(icon("zoom")).await.0, StatusCode::NOT_FOUND);
}
