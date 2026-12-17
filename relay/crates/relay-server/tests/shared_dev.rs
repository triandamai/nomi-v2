//! Path-based routing on a shared development Relay: one host serves `/control/…`, `/health`,
//! and every project under `/p/<slug>/…`.
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use object_store::memory::InMemory;
use relay_control::backend::ensure_backend;
use relay_control::storage;
use relay_control::Relay;
use relay_core::backend::{BucketConfig, Rule, StorageConfig};
use relay_core::config::Shared;
use relay_core::{Env, Tier};
use relay_server::app::router;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CONTROL_KEY: &str = "shared-dev-control-key";

async fn own_url(pool: &PgPool) -> String {
    let base = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await.unwrap();
    let (server, _) = base.rsplit_once('/').unwrap();
    format!("{server}/{database}")
}

struct World {
    relay: Arc<Relay>,
    router: axum::Router,
    postgrest: MockServer,
}

async fn world(pool: &PgPool) -> World {
    let postgrest = MockServer::start().await;
    let config = Shared {
        env: Env::Dev,
        postgrest_url: postgrest.uri(),
        pgrst_password: "pgrst-shared-pw".into(),
        functions: None,
        path_routing: true,
    };
    let relay = Relay::start_shared(pool.clone(), [8u8; 32], own_url(pool).await, config)
        .await
        .unwrap()
        .with_settings(|s| s.public_domain = "nomi-dev-relay.apps.test".into())
        .with_store(Arc::new(InMemory::new()));
    let relay = Arc::new(relay);
    World { router: router(relay.clone(), CONTROL_KEY.into()), relay, postgrest }
}

async fn send(router: &axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[sqlx::test(migrations = "../../migrations")]
async fn path_routing_serves_control_and_multiple_projects_on_one_host(pool: PgPool) {
    let w = world(&pool).await;

    // Health and control plane work on the shared host.
    let health = Request::get("/health").header("host", "nomi-dev-relay.apps.test").body(Body::empty()).unwrap();
    assert_eq!(send(&w.router, health).await.0, StatusCode::OK);
    let unauth = Request::get("/control/settings").header("host", "nomi-dev-relay.apps.test").body(Body::empty()).unwrap();
    assert_eq!(send(&w.router, unauth).await.0, StatusCode::UNAUTHORIZED);

    // Two projects on the same shared dev Relay get isolated path URLs and schema headers.
    let project_a = Uuid::new_v4();
    let project_b = Uuid::new_v4();
    let keys_a = ensure_backend(&w.relay, project_a, "Alpha", Tier::Free, None).await.unwrap();
    let keys_b = ensure_backend(&w.relay, project_b, "Beta", Tier::Free, None).await.unwrap();
    let schema_a = relay_core::names::schema_for(project_a, Tier::Free);
    let schema_b = relay_core::names::schema_for(project_b, Tier::Free);

    Mock::given(method("GET"))
        .and(path("/task"))
        .and(header("accept-profile", schema_a.as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "from": "alpha" }])))
        .expect(1)
        .mount(&w.postgrest)
        .await;
    Mock::given(method("GET"))
        .and(path("/task"))
        .and(header("accept-profile", schema_b.as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "from": "beta" }])))
        .expect(1)
        .mount(&w.postgrest)
        .await;

    let anon_a = &keys_a.environments["dev"].anon_key;
    let req_a = Request::get(format!("/p/{}/rest/task?select=*", keys_a.slug))
        .header("host", "nomi-dev-relay.apps.test")
        .header("apikey", anon_a)
        .header("authorization", format!("Bearer {anon_a}"))
        .body(Body::empty())
        .unwrap();
    let (status_a, body_a) = send(&w.router, req_a).await;
    assert_eq!(status_a, StatusCode::OK, "{body_a}");
    assert_eq!(body_a, json!([{ "from": "alpha" }]));

    let anon_b = &keys_b.environments["dev"].anon_key;
    let req_b = Request::get(format!("/p/{}/rest/task?select=*", keys_b.slug))
        .header("host", "nomi-dev-relay.apps.test")
        .header("apikey", anon_b)
        .header("authorization", format!("Bearer {anon_b}"))
        .body(Body::empty())
        .unwrap();
    let (status_b, body_b) = send(&w.router, req_b).await;
    assert_eq!(status_b, StatusCode::OK, "{body_b}");
    assert_eq!(body_b, json!([{ "from": "beta" }]));

    // Project A's key cannot access Project B's path.
    let cross = Request::get(format!("/p/{}/rest/task", keys_b.slug))
        .header("host", "nomi-dev-relay.apps.test")
        .header("apikey", anon_a)
        .header("authorization", format!("Bearer {anon_a}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&w.router, cross).await.0, StatusCode::UNAUTHORIZED);

    // Opening `/p/<slug>` shows the running status JSON.
    let about = Request::get(format!("/p/{}", keys_a.slug)).header("host", "nomi-dev-relay.apps.test").body(Body::empty()).unwrap();
    let (about_status, about_body) = send(&w.router, about).await;
    assert_eq!(about_status, StatusCode::OK, "{about_body}");
    assert_eq!(about_body["environment"], "dev");
}

#[sqlx::test(migrations = "../../migrations")]
async fn path_routed_storage_signed_url_includes_the_project_prefix(pool: PgPool) {
    let w = world(&pool).await;
    let project = Uuid::new_v4();
    let keys = ensure_backend(&w.relay, project, "Files", Tier::Free, None).await.unwrap();
    storage::save(
        &w.relay,
        project,
        Env::Dev,
        &StorageConfig {
            buckets: vec![BucketConfig {
                name: "docs".into(),
                public: false,
                read: Rule::Anyone,
                write: Rule::Anyone,
                max_size_mb: 5,
                types: vec![],
            }],
        },
    )
    .await
    .unwrap();
    let anon = &keys.environments["dev"].anon_key;
    let prefix = format!("/p/{}", keys.slug);

    let upload = Request::put(format!("{prefix}/storage/object/docs/hello.txt"))
        .header("host", "nomi-dev-relay.apps.test")
        .header("apikey", anon)
        .header("authorization", format!("Bearer {anon}"))
        .header("content-type", "text/plain")
        .body(Body::from("hi"))
        .unwrap();
    assert_eq!(send(&w.router, upload).await.0, StatusCode::OK);

    let sign = Request::post(format!("{prefix}/storage/sign/docs/hello.txt"))
        .header("host", "nomi-dev-relay.apps.test")
        .header("apikey", anon)
        .header("authorization", format!("Bearer {anon}"))
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let (sign_status, sign_body) = send(&w.router, sign).await;
    assert_eq!(sign_status, StatusCode::OK, "{sign_body}");
    let signed_url = sign_body["signed_url"].as_str().unwrap();
    assert!(signed_url.starts_with(&format!("{prefix}/storage/sign/docs/hello.txt?token=")), "{signed_url}");

    // Opening the returned signed_url directly against the router downloads the file.
    let download = Request::get(signed_url).header("host", "nomi-dev-relay.apps.test").body(Body::empty()).unwrap();
    let resp = w.router.clone().oneshot(download).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&bytes[..], b"hi");
}
