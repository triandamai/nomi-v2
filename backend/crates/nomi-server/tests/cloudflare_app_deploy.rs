//! End-to-end integration tests for Cloudflare Workers for Platforms app deployments:
//! Admin Configuration (`domains.apps_base_domain`, `hosting`, `build_runner`), Shipyard Build
//! Runner compilation, Workers for Platforms upload, live secret sync, `<slug>.<apps_base_domain>`
//! subdomain rename, zero-rebuild 1-second rollback, Monitor metrics/usage/logs, take offline, and
//! project deletion.

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use base64::Engine;
use http_body_util::BodyExt;
use nomi_agent_coding::project_file_key;
use nomi_sandbox::plan::build_archive;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: JWT_SECRET.to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: nomi_test_support::test_project_storage(),
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

async fn request(
    router: axum::Router,
    verb: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
    let body = match body {
        Some(b) => {
            builder = builder.header("content-type", "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let response = router.oneshot(builder.body(body).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, parsed)
}

async fn login_admin(router: axum::Router, pool: &PgPool, email: &str) -> (String, Uuid) {
    let reg = Request::builder()
        .method("POST")
        .uri("/api/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "correct-password",
                "org": { "mode": "create", "name": "Warung Kopi" }
            })
            .to_string(),
        ))
        .unwrap();
    router.clone().oneshot(reg).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar(
        "UPDATE users SET is_platform_admin = true WHERE id = (SELECT user_id FROM web_credentials WHERE email = $1) RETURNING id",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .unwrap();

    let login = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "email": email, "password": "correct-password" }).to_string(),
        ))
        .unwrap();
    let resp = router.oneshot(login).await.unwrap();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    (body["access_token"].as_str().unwrap().to_string(), user_id)
}

async fn seed_sveltekit_project(state: &AppState, user_id: Uuid) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar(
        "SELECT org_id FROM memberships WHERE user_id = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id",
    )
    .bind(org_id)
    .bind(user_id)
    .bind(Uuid::new_v4().to_string())
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (user_id, org_id, session_id, name, stack, files_version, version) \
         VALUES ($1, $2, $3, 'Kopi Nusantara', 'sveltekit', 3, 2) RETURNING id",
    )
    .bind(user_id)
    .bind(org_id)
    .bind(session_id)
    .fetch_one(&state.pool)
    .await
    .unwrap();

    let files = [
        (
            "package.json",
            r#"{"name":"kopi","private":true,"scripts":{"build":"vite build"},"devDependencies":{"@sveltejs/kit":"^3.0.1","@sveltejs/adapter-node":"^6.0.0"}}"#,
        ),
        (
            "vite.config.ts",
            "import adapter from '@sveltejs/adapter-node';\nexport default {};\n",
        ),
        (
            "src/routes/+page.svelte",
            "<h1>Kopi Nusantara</h1>\n",
        ),
    ];
    for (p, content) in files {
        state
            .project_storage
            .put_bytes(
                &project_file_key(project_id, p),
                content.as_bytes().to_vec(),
                "text/plain",
            )
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, $2, $3)",
        )
        .bind(project_id)
        .bind(p)
        .bind(content.len() as i32)
        .execute(&state.pool)
        .await
        .unwrap();
    }
    project_id
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishes_renames_rolls_back_syncs_secrets_and_deletes_app_on_cloudflare(pool: PgPool) {
    let cf_server = MockServer::start().await;
    let builder_server = MockServer::start().await;

    let built_tar = build_archive(&[
        (
            ".svelte-kit/cloudflare/_worker.js".to_string(),
            b"export default { fetch(req, env) { return env.ASSETS.fetch(req); } };".to_vec(),
        ),
        (
            ".svelte-kit/cloudflare/index.html".to_string(),
            b"<!doctype html><h1>Kopi Nusantara</h1>".to_vec(),
        ),
    ])
    .unwrap();
    let built_tar_b64 = base64::engine::general_purpose::STANDARD.encode(&built_tar);

    // Expect the Shipyard Build Runner to be called ONLY ONCE (publish #1); domain rename and
    // rollback reuse the stored BuildArtifact without rebuilding!
    Mock::given(method("POST"))
        .and(path("/build"))
        .and(header("authorization", "Bearer builder-key-xyz"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok": true,
            "output_dir": ".svelte-kit/cloudflare",
            "artifact_tar_b64": built_tar_b64,
            "log_tail": []
        })))
        .expect(1)
        .mount(&builder_server)
        .await;

    // Mock Cloudflare Workers for Platforms endpoints
    Mock::given(method("GET"))
        .and(path(
            "/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "result": { "namespace_name": "nomi-apps-prod" }
        })))
        .mount(&cf_server)
        .await;

    Mock::given(method("POST"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod/scripts/[a-z0-9-]+/assets-upload-session$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "result": { "jwt": "assets-ready-jwt", "buckets": [] }
        })))
        .mount(&cf_server)
        .await;

    Mock::given(method("PUT"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod/scripts/[a-z0-9-]+$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "result": { "id": "worker-1", "etag": "etag-1" }
        })))
        .mount(&cf_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod/scripts/[a-z0-9-]+$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
        .mount(&cf_server)
        .await;

    Mock::given(method("PUT"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod/scripts/[a-z0-9-]+/secrets$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "result": { "name": "STRIPE_KEY" }
        })))
        .expect(1)
        .mount(&cf_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/workers/dispatch/namespaces/nomi-apps-prod/scripts/[a-z0-9-]+/secrets/STRIPE_KEY$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
        .expect(1)
        .mount(&cf_server)
        .await;

    Mock::given(method("PUT"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/storage/kv/namespaces/kv-routes-1/values/.*$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
        .mount(&cf_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path_regex(
            r"^/accounts/cf-acc-1/storage/kv/namespaces/kv-routes-1/values/.*$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true })))
        .mount(&cf_server)
        .await;

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "viewer": {
                    "accounts": [{
                        "current": [{
                            "dimensions": { "datetimeFiveMinutes": "2026-12-16T00:05:00Z" },
                            "sum": { "requests": 42, "errors": 0, "subrequests": 3 },
                            "quantiles": { "cpuTimeP50": 800.0, "cpuTimeP99": 2500.0 }
                        }],
                        "previous": []
                    }]
                }
            }
        })))
        .expect(1)
        .mount(&cf_server)
        .await;

    let state = test_state(pool.clone());
    let router = build_router(state.clone());
    let (token, user_id) = login_admin(router.clone(), &pool, "founder@nomi.test").await;

    // 1. Configure Admin -> Domains (existing apps_base_domain = nomiapp.wb.id), Hosting, & Build Runner
    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/domains",
        &token,
        Some(json!({ "values": { "apps_base_domain": "nomiapp.wb.id" } })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/hosting",
        &token,
        Some(json!({
            "values": {
                "provider": "cloudflare",
                "cf_account_id": "cf-acc-1",
                "cf_api_token": "cf-secret-token",
                "cf_dispatch_namespace": "nomi-apps-prod",
                "cf_kv_namespace_id": "kv-routes-1",
                "cf_api_base": cf_server.uri(),
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, test_res) = request(
        router.clone(),
        "POST",
        "/api/admin/configuration/hosting/test",
        &token,
        Some(json!({ "values": {} })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(test_res["success"], true);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/build_runner",
        &token,
        Some(json!({
            "values": {
                "primary": "shipyard",
                "boat_enabled": "off",
                "nirvana_enabled": "off",
                "shipyard_enabled": "on",
                "shipyard_builder_url": builder_server.uri(),
                "shipyard_builder_key": "builder-key-xyz",
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // 2. Seed SvelteKit project and publish to Cloudflare
    let project_id = seed_sveltekit_project(&state, user_id).await;

    let (st, pub_started) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publish"),
        &token,
        Some(json!({})),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED, "{pub_started}");
    let publish_id = pub_started["id"].as_str().unwrap().to_string();
    assert_eq!(pub_started["deploy_provider"], "cloudflare");
    assert!(pub_started["url"]
        .as_str()
        .unwrap()
        .ends_with(".nomiapp.wb.id"));

    // Poll until background build + upload finishes
    let mut final_detail = Value::Null;
    for _ in 0..80 {
        let (st, detail) = request(
            router.clone(),
            "GET",
            &format!("/api/projects/{project_id}/deploy/publishes/{publish_id}"),
            &token,
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        if detail["status"] != "running" {
            final_detail = detail;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(final_detail["status"], "succeeded", "{final_detail}");
    assert_eq!(final_detail["build_runner"], "shipyard");
    assert_eq!(final_detail["can_roll_back"], true);

    // 3. Verify Deploy Overview, Monitor Metrics, Usage, and Logs
    let (st, overview) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(overview["available"], true);
    assert_eq!(overview["live"]["provider"], "cloudflare");

    let (st, metrics) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/metrics?range=24h"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(metrics["totals"]["requests"], 42);

    let (st, usage) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/deploy/usage"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(usage["provider"], "cloudflare");

    // 4. Live Secret Sync directly to Cloudflare User Worker
    let (st, _) = request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/secrets/STRIPE_KEY"),
        &token,
        Some(json!({ "value": "sk_live_secret" })),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}/secrets/STRIPE_KEY"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // 5. Subdomain check and rename under apps_base_domain (nomiapp.wb.id)
    let (st, check_dom) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_id}/domain/check?subdomain=kopi-nusantara"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(check_dom["available"], true);

    let (st, renamed) = request(
        router.clone(),
        "PUT",
        &format!("/api/projects/{project_id}/domain"),
        &token,
        Some(json!({ "subdomain": "kopi-nusantara" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{renamed}");
    assert_eq!(renamed["url"], "https://kopi-nusantara.nomiapp.wb.id");

    // 6. Zero-rebuild 1-second Rollback from stored BuildArtifact
    let (st, rolled_back) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publishes/{publish_id}/rollback"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED, "{rolled_back}");
    assert_eq!(rolled_back["status"], "succeeded");
    assert_eq!(rolled_back["rollback_of"], publish_id);
    assert_eq!(rolled_back["url"], "https://kopi-nusantara.nomiapp.wb.id");

    // 7. Take offline & Delete project
    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}/deploy/environments/production"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _) = request(
        router.clone(),
        "DELETE",
        &format!("/api/projects/{project_id}"),
        &token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn shared_dev_relay_config_short_circuits_shipyard_and_skips_dev_idle_sleep(pool: PgPool) {
    use nomi_server::project_relays::{self, READY, SHARED_DEV_VERSION};
    use nomi_server::relay_backend::{self, Deps, DEV};
    use nomi_shipyard::ShipyardConfig;
    use std::collections::BTreeMap;

    let shipyard_server = MockServer::start().await;
    let shared_relay = MockServer::start().await;

    // Shipyard must NOT be called at all when shared_dev_url + shared_dev_control_key are set.
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&shipyard_server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&shipyard_server)
        .await;
    Mock::given(method("PATCH"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&shipyard_server)
        .await;

    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Dev') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id",
    )
    .bind(org_id)
    .bind(user_id)
    .bind(Uuid::new_v4().to_string())
    .fetch_one(&pool)
    .await
    .unwrap();
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO projects (user_id, org_id, session_id, name, backend) VALUES ($1, $2, $3, 'Dev Shop', 'relay') RETURNING id",
    )
    .bind(user_id)
    .bind(org_id)
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    Mock::given(method("PUT"))
        .and(path(format!("/control/projects/{project_id}")))
        .and(header("authorization", "Bearer shared-dev-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": project_id,
                "name": "Dev Shop",
                "environments": {
                    "dev": {
                        "url": format!("{}/p/{project_id}", shared_relay.uri()),
                        "anon_key": "dev-anon",
                        "service_key": "dev-service"
                    }
                }
            },
            "error": null
        })))
        .expect(1)
        .mount(&shared_relay)
        .await;

    let changes = BTreeMap::from([
        ("shared_dev_url".to_string(), shared_relay.uri()),
        ("shared_dev_control_key".to_string(), "shared-dev-secret".to_string()),
    ]);
    nomi_settings::config::save(
        &pool,
        &nomi_test_support::TEST_SETTINGS_KEY,
        &nomi_settings::config::RELAY,
        &changes,
        user_id,
    )
    .await
    .unwrap();

    let http = reqwest::Client::new();
    let shipyard = ShipyardConfig {
        base_url: shipyard_server.uri(),
        key: "ship_key".into(),
        reveal_key: None,
        webhook_secret: None,
    };
    let deps = Deps {
        pool: &pool,
        http: &http,
        shipyard: &shipyard,
        settings_key: &nomi_test_support::TEST_SETTINGS_KEY,
    };

    assert!(relay_backend::run(&deps, project_id, DEV, false).await);

    let view = nomi_server::shared_dev_relay::admin_view(
        &pool,
        &nomi_test_support::TEST_SETTINGS_KEY,
        true,
    )
    .await
    .unwrap();
    assert_eq!(view.state, READY);
    assert_eq!(view.url.as_deref(), Some(shared_relay.uri().as_str()));

    let stack = project_relays::stack(&pool, project_id, DEV)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stack.state, READY);
    assert_eq!(stack.version, SHARED_DEV_VERSION);
    assert_eq!(stack.url.as_deref(), Some(shared_relay.uri().as_str()));

    // Even if last_used_at is aged past DEV_IDLE_AFTER, sleep_idle must NEVER stop a shared dev Relay.
    sqlx::query("UPDATE project_relays SET last_used_at = now() - interval '10 hours' WHERE project_id = $1 AND env = 'dev'")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let stopped = relay_backend::sleep_idle(&deps, Duration::from_secs(60))
        .await
        .unwrap();
    assert_eq!(stopped, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn free_tier_prod_relay_sleeps_when_idle_while_paid_tier_stays_always_on(pool: PgPool) {
    use nomi_server::project_relays::{self, READY, SLEEPING};
    use nomi_server::relay_backend::{self, Deps, PRODUCTION};
    use nomi_shipyard::ShipyardConfig;

    let shipyard_server = MockServer::start().await;

    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Tier Org') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Free user (default plan, price_idr IS NULL / 0) vs Paid user (Pro plan with price_idr > 0)
    let free_user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let paid_user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let paid_plan_id: Uuid = sqlx::query_scalar(
        "INSERT INTO plans (slug, name, monthly_tokens, price_idr, is_default, is_active) \
         VALUES ('pro-always-on', 'Pro', 5000000, 199000, false, true) RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO user_subscriptions (user_id, plan_id) VALUES ($1, $2)",
    )
    .bind(paid_user)
    .bind(paid_plan_id)
    .execute(&pool)
    .await
    .unwrap();

    let make_prod_project = |owner: Uuid, app_slug: &'static str| {
        let pool = pool.clone();
        async move {
            let sid: Uuid = sqlx::query_scalar(
                "INSERT INTO sessions (org_id, user_id, channel, chat_id) VALUES ($1, $2, 'web', $3) RETURNING id",
            )
            .bind(org_id)
            .bind(owner)
            .bind(Uuid::new_v4().to_string())
            .fetch_one(&pool)
            .await
            .unwrap();
            let pid: Uuid = sqlx::query_scalar(
                "INSERT INTO projects (user_id, org_id, session_id, name, backend, shipyard_app) \
                 VALUES ($1, $2, $3, $4, 'relay', $4) RETURNING id",
            )
            .bind(owner)
            .bind(org_id)
            .bind(sid)
            .bind(app_slug)
            .fetch_one(&pool)
            .await
            .unwrap();
            project_relays::begin(
                &pool,
                &nomi_test_support::TEST_SETTINGS_KEY,
                pid,
                PRODUCTION,
                "ctrl-key",
                "0.1.5",
            )
            .await
            .unwrap();
            project_relays::set_url(&pool, pid, PRODUCTION, &format!("https://{app_slug}-backend.ship.test"))
                .await
                .unwrap();
            project_relays::set_state(&pool, pid, PRODUCTION, READY, None, None)
                .await
                .unwrap();
            sqlx::query(
                "UPDATE project_relays SET last_used_at = now() - interval '12 hours' WHERE project_id = $1 AND env = 'production'",
            )
            .bind(pid)
            .execute(&pool)
            .await
            .unwrap();
            pid
        }
    };

    let free_idle_project = make_prod_project(free_user, "free-idle-app").await;
    let free_visited_project = make_prod_project(free_user, "free-visited-app").await;
    let paid_idle_project = make_prod_project(paid_user, "paid-idle-app").await;

    // Record a recent visitor hit on free_visited_project so it stays awake.
    sqlx::query("INSERT INTO site_hits (project_id, kind) VALUES ($1, 'visit')")
        .bind(free_visited_project)
        .execute(&pool)
        .await
        .unwrap();

    // Only free-idle-app should receive scale_env(..., production, 0).
    Mock::given(method("PATCH"))
        .and(path(format!("/orgs/{org_id}/apps/free-idle-app/envs/production/scale")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "replicas": 0 },
            "error": null
        })))
        .expect(1)
        .mount(&shipyard_server)
        .await;

    let http = reqwest::Client::new();
    let shipyard = ShipyardConfig {
        base_url: shipyard_server.uri(),
        key: "ship_key".into(),
        reveal_key: None,
        webhook_secret: None,
    };
    let deps = Deps {
        pool: &pool,
        http: &http,
        shipyard: &shipyard,
        settings_key: &nomi_test_support::TEST_SETTINGS_KEY,
    };

    let slept = relay_backend::sleep_idle_free_production(&deps, Duration::from_secs(6 * 3600))
        .await
        .unwrap();
    assert_eq!(slept, 1);

    assert_eq!(
        project_relays::stack(&pool, free_idle_project, PRODUCTION)
            .await
            .unwrap()
            .unwrap()
            .state,
        SLEEPING
    );
    assert_eq!(
        project_relays::stack(&pool, free_visited_project, PRODUCTION)
            .await
            .unwrap()
            .unwrap()
            .state,
        READY
    );
    assert_eq!(
        project_relays::stack(&pool, paid_idle_project, PRODUCTION)
            .await
            .unwrap()
            .unwrap()
            .state,
        READY
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn cloudflare_publish_falls_back_to_shipyard_integration_when_build_runners_unavailable(
    pool: PgPool,
) {
    let shipyard_server = MockServer::start().await;
    let cf_server = MockServer::start().await;

    Mock::given(method("PUT"))
        .and(path_regex(r"^/orgs/[^/]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": "org-1", "name": "Test Org", "created": false }
        })))
        .mount(&shipyard_server)
        .await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+$"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "key": "coffee-pos", "name": "Coffee POS", "created": true }
        })))
        .mount(&shipyard_server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production$"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "data": null,
            "error": { "code": "NOT_FOUND", "message": "not published yet" }
        })))
        .mount(&shipyard_server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/orgs/[^/]+/apps/[^/]+/envs/production/publish$"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": {
                "publish_id": "ship-pub-fallback-1",
                "app": "coffee-pos",
                "environment": "production",
                "status": "running",
                "url": "https://coffee-pos.nomiapp.wb.id"
            }
        })))
        .expect(1)
        .mount(&shipyard_server)
        .await;

    let mut state = test_state(pool.clone());
    state.shipyard = Some(nomi_shipyard::ShipyardConfig {
        base_url: shipyard_server.uri(),
        key: "ship_int_test_key".to_string(),
        reveal_key: None,
        webhook_secret: None,
    });
    let router = build_router(state.clone());
    let (admin_token, admin_id) = login_admin(router.clone(), &pool, "cf-fallback@example.com").await;

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/domains",
        &admin_token,
        Some(json!({ "values": { "apps_base_domain": "nomiapp.wb.id" } })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/hosting",
        &admin_token,
        Some(json!({
            "values": {
                "provider": "cloudflare",
                "cf_account_id": "acc-1",
                "cf_api_token": "cf-tok-1",
                "cf_dispatch_namespace": "nomi-apps",
                "cf_kv_namespace_id": "kv-1",
                "cf_api_base": cf_server.uri()
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Enable Fly (no token configured -> Unavailable) and Shipyard fallback (no shipyard_builder_url).
    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/build_runner",
        &admin_token,
        Some(json!({
            "values": {
                "primary": "fly",
                "boat_enabled": "off",
                "nirvana_enabled": "off",
                "fly_enabled": "on",
                "shipyard_enabled": "on"
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let project_id = seed_sveltekit_project(&state, admin_id).await;
    // A slow write of the project's provider: the publish must not say it moved before the project does.
    sqlx::raw_sql(
        "CREATE FUNCTION slow_provider() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM pg_sleep(0.3); RETURN NEW; END $$; \
         CREATE TRIGGER slow_provider BEFORE UPDATE ON projects FOR EACH ROW WHEN (NEW.deploy_provider = 'shipyard') EXECUTE FUNCTION slow_provider()",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (st, created) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_id}/deploy/publish"),
        &admin_token,
        Some(json!({ "environment": "production" })),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED, "publish start failed: {created}");
    let publish_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();

    // Poll DB briefly until the background job falls back to Shipyard integration publish.
    let mut matched = false;
    for _ in 0..40 {
        let row: (String, Option<String>, Option<String>, String) = sqlx::query_as(
            "SELECT deploy_provider, shipyard_publish_id, build_runner, status \
             FROM project_publishes WHERE id = $1",
        )
        .bind(publish_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        if row.0 == "shipyard" && row.1.as_deref() == Some("ship-pub-fallback-1") {
            assert_eq!(row.2.as_deref(), Some("shipyard"));
            assert_eq!(row.3, "running");
            matched = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        matched,
        "expected Cloudflare publish to fall back to Shipyard integration publish"
    );

    let project_provider: String =
        sqlx::query_scalar("SELECT deploy_provider FROM projects WHERE id = $1")
            .bind(project_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(project_provider, "shipyard");
}

#[sqlx::test(migrations = "../../migrations")]
async fn opening_or_autoconfiguring_project_connects_missing_dev_database_to_shared_dev_relay(
    pool: PgPool,
) {
    let shared_relay = MockServer::start().await;
    let relay_project_id = Uuid::new_v4();

    Mock::given(method("PUT"))
        .and(path_regex(r"^/control/projects/[^/]+$"))
        .and(header("authorization", "Bearer shared-dev-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": relay_project_id,
                "name": "Coffee POS",
                "environments": {
                    "dev": {
                        "url": format!("{}/p/{relay_project_id}", shared_relay.uri()),
                        "anon_key": "anon-dev-key",
                        "service_key": "svc-dev-key"
                    }
                }
            },
            "error": null
        })))
        .mount(&shared_relay)
        .await;

    Mock::given(method("GET"))
        .and(path_regex(r"^/control/projects/[^/]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": relay_project_id,
                "name": "Coffee POS",
                "environments": {
                    "dev": {
                        "url": format!("{}/p/{relay_project_id}", shared_relay.uri()),
                        "anon_key": "anon-dev-key",
                        "service_key": "svc-dev-key"
                    }
                }
            },
            "error": null
        })))
        .mount(&shared_relay)
        .await;

    Mock::given(method("GET"))
        .and(path_regex(r"^/control/projects/[^/]+/environments/dev/schema$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "tables": [] },
            "error": null
        })))
        .mount(&shared_relay)
        .await;

    Mock::given(method("GET"))
        .and(path_regex(r"^/control/projects/[^/]+/environments/dev/auth$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "providers": ["email"] },
            "error": null
        })))
        .mount(&shared_relay)
        .await;

    let state = test_state(pool.clone());
    let router = build_router(state.clone());
    let (admin_token, admin_id) = login_admin(router.clone(), &pool, "autoconfig@example.com").await;

    let (st, _) = request(
        router.clone(),
        "PUT",
        "/api/admin/configuration/relay",
        &admin_token,
        Some(json!({
            "values": {
                "shared_dev_url": shared_relay.uri(),
                "shared_dev_control_key": "shared-dev-secret"
            }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Project 1: manually click "Connect dev database" via POST /api/projects/:id/relay/autoconfig.
    let project_1 = seed_sveltekit_project(&state, admin_id).await;
    let (st, body) = request(
        router.clone(),
        "POST",
        &format!("/api/projects/{project_1}/relay/autoconfig"),
        &admin_token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "autoconfig failed: {body}");
    assert_eq!(body["connected"], json!(true));
    assert_eq!(body["already_connected"], json!(false));

    let stack_1 = nomi_server::project_relays::stack(&pool, project_1, "dev")
        .await
        .unwrap()
        .expect("dev relay stack should be created");
    assert_eq!(stack_1.state, nomi_server::project_relays::READY);
    assert_eq!(stack_1.url.as_deref(), Some(shared_relay.uri().as_str()));

    // Project 2: project has a DB dependency in package.json but no dev relay row yet ->
    // opening GET /api/projects/:id/relay?source=development auto-configures it.
    let project_2 = seed_sveltekit_project(&state, admin_id).await;
    state
        .project_storage
        .put_bytes(
            &project_file_key(project_2, "package.json"),
            br#"{"name":"pos","dependencies":{"@nomi-relay/sdk":"^0.1.5"}}"#.to_vec(),
            "application/json",
        )
        .await
        .unwrap();

    let (st, overview) = request(
        router.clone(),
        "GET",
        &format!("/api/projects/{project_2}/relay?source=development"),
        &admin_token,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "overview auto-config failed: {overview}");
    assert_eq!(overview["backend"], json!("relay"));
    assert!(
        overview.get("setup").is_none(),
        "expected ready relay overview after auto-config, got {overview}"
    );

    let stack_2 = nomi_server::project_relays::stack(&pool, project_2, "dev")
        .await
        .unwrap()
        .expect("dev relay stack should be auto-configured on open");
    assert_eq!(stack_2.state, nomi_server::project_relays::READY);
}
