//! Publishing to Google Cloud Run: image, migrations, a new revision tried before visitors get it,
//! the Cloudflare address, rollback, going offline and deletion. Google, Cloudflare, the registry
//! and the build runner are stand-ins; the app's database is each test's own.

#[path = "support/registry.rs"]
mod registry;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::Engine;
use http_body_util::BodyExt;
use nomi_agent_coding::project_file_key;
use nomi_sandbox::plan::build_archive;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{any, method, path_regex};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate};

const JWT_SECRET: &str = "test-secret-do-not-use-in-prod";
const IMAGES: &str = "asia-southeast2-docker.pkg.dev/nomi-prod/shipyard";
const ACCESS_TOKEN: &str = "ya29.google-access-token";

#[derive(Default)]
struct Cloud {
    url: String,
    /// Each PATCH of a Cloud Run service, in order: service and body.
    patches: Vec<(String, Value)>,
    services: BTreeMap<String, Value>,
    /// Secret → its versions' values.
    secrets: BTreeMap<String, Vec<String>>,
    annotations: BTreeMap<String, Value>,
    readers: BTreeMap<String, Value>,
    identities: Vec<String>,
    deleted: Vec<String>,
    /// What the app answers at its live and at its check address.
    live: u16,
    check: u16,
    refuses_to_start: bool,
    /// Google answers nothing but errors.
    down: bool,
    log_filters: Vec<String>,
    /// What the Relay at Google was asked: method, path after `/control`, body.
    relay: Vec<(String, String, Value)>,
    /// What setting Google up made: where it was asked, and the body.
    made: Vec<(String, Value)>,
}

/// The parts of Google that only setting it up talks to.
fn setup_answer(cloud: &mut Cloud, verb: &str, path: &str, body: &Value) -> Option<ResponseTemplate> {
    let ok = |body: Value| Some(ResponseTemplate::new(200).set_body_json(body));
    let missing = || Some(ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "not found" } })));
    let made = |cloud: &Cloud, at: &str| cloud.made.iter().any(|(path, _)| path == at);
    if path.contains("/operations/") {
        return ok(json!({ "name": "done", "done": true, "status": "DONE", "response": {} }));
    }
    let known = ["/storage/v1/b", "/repositories"];
    if !known.iter().any(|part| path.contains(part)) {
        return None;
    }
    if verb != "GET" {
        cloud.made.push((path.to_string(), body.clone()));
    }
    match (verb, path) {
        ("GET", path) if path.ends_with("/iam") => ok(json!({ "etag": "e1", "bindings": [{ "role": "roles/storage.legacyBucketOwner", "members": ["projectOwner:nomi-prod"] }] })),
        ("GET", path) if path.starts_with("/storage/v1/b/") => if made(cloud, "/storage/v1/b") { ok(json!({ "projectNumber": "4242" })) } else { missing() },
        ("POST", "/storage/v1/b") => ok(json!({ "projectNumber": "4242" })),
        ("GET", _) => missing(),
        _ => ok(json!({ "name": "projects/nomi-prod/locations/l/operations/1" })),
    }
}

#[derive(Clone)]
struct Google(Arc<Mutex<Cloud>>);

impl Respond for Google {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        let mut cloud = self.0.lock().unwrap();
        let path = request.url.path().to_string();
        let verb = request.method.as_str().to_string();
        let body: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        let ok = |body: Value| ResponseTemplate::new(200).set_body_json(body);
        let missing = || ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "not found" } }));
        if path == "/token" {
            return ok(json!({ "access_token": ACCESS_TOKEN, "expires_in": 3600 }));
        }
        if cloud.down {
            return ResponseTemplate::new(503).set_body_json(json!({ "error": { "message": "unavailable" } }));
        }
        if let Some(answer) = setup_answer(&mut cloud, &verb, &path, &body) {
            return answer;
        }
        if path == "/v2/entries:list" {
            cloud.log_filters.push(body["filter"].as_str().unwrap().to_string());
            return ok(json!({ "entries": [{ "textPayload": "order saved" }, { "textPayload": "listening" }] }));
        }
        if let Some(app) = path.strip_prefix("/fly/v1/apps/") {
            cloud.deleted.push(format!("fly:{app}"));
            return ResponseTemplate::new(202);
        }
        if path == "/live/health" {
            return ok(json!({}));
        }
        if let Some((_, asked)) = path.split_once("/live/control") {
            cloud.relay.push((verb.clone(), asked.to_string(), body));
            let data = match asked.strip_prefix("/projects/").filter(|rest| !rest.contains('/')) {
                Some(id) => {
                    let keys = |env: &str| json!({ "url": format!("https://relay.test/p/{env}"), "anon_key": format!("anon-{env}"), "service_key": format!("service-{env}") });
                    json!({ "id": id, "environments": { "dev": keys("dev"), "production": keys("production") } })
                }
                None if asked.ends_with("/production/schema") => json!({ "functions": { "version": 1, "functions": { "send-receipt": { "auth": "required" }, "place-order": { "auth": "public" } } } }),
                None => json!({}),
            };
            return ok(json!({ "data": data, "error": null }));
        }
        if path.starts_with("/live") {
            return ResponseTemplate::new(cloud.live);
        }
        if path.starts_with("/check") {
            return ResponseTemplate::new(cloud.check);
        }
        if let Some((_, account)) = path.split_once("/serviceAccounts") {
            if verb == "DELETE" {
                cloud.deleted.push(account.trim_start_matches('/').to_string());
                return ok(json!({}));
            }
            let id = body["accountId"].as_str().unwrap().to_string();
            if cloud.identities.contains(&id) {
                return ResponseTemplate::new(409).set_body_json(json!({ "error": { "message": "exists" } }));
            }
            cloud.identities.push(id);
            return ok(json!({}));
        }
        if let Some((_, rest)) = path.split_once("/secrets") {
            let rest = rest.trim_start_matches('/');
            if rest.is_empty() {
                let id = request.url.query_pairs().find(|(k, _)| k == "secretId").unwrap().1.to_string();
                cloud.secrets.entry(id).or_default();
                return ok(json!({}));
            }
            if let Some(id) = rest.strip_suffix(":setIamPolicy") {
                cloud.readers.insert(id.to_string(), body["policy"].clone());
                return ok(json!({}));
            }
            if let Some(id) = rest.strip_suffix(":addVersion") {
                let value = base64::engine::general_purpose::STANDARD.decode(body["payload"]["data"].as_str().unwrap()).unwrap();
                let versions = cloud.secrets.get_mut(id).unwrap();
                versions.push(String::from_utf8(value).unwrap());
                return ok(json!({ "name": format!("projects/1/secrets/{id}/versions/{}", versions.len()) }));
            }
            if let Some(id) = rest.strip_suffix("/versions/latest") {
                return match cloud.secrets.get(id).filter(|v| !v.is_empty()) {
                    Some(versions) => ok(json!({ "name": format!("projects/1/secrets/{id}/versions/{}", versions.len()) })),
                    None => missing(),
                };
            }
            if !cloud.secrets.contains_key(rest) {
                return missing();
            }
            return match verb.as_str() {
                "DELETE" => {
                    cloud.secrets.remove(rest);
                    cloud.deleted.push(rest.to_string());
                    ok(json!({}))
                }
                "PATCH" => {
                    cloud.annotations.insert(rest.to_string(), body["annotations"].clone());
                    ok(json!({}))
                }
                _ => ok(json!({ "annotations": cloud.annotations.get(rest) })),
            };
        }
        let Some((_, service)) = path.split_once("/services/") else { return missing() };
        let service = service.to_string();
        match verb.as_str() {
            "GET" => cloud.services.get(&service).cloned().map_or_else(missing, ok),
            "DELETE" => {
                cloud.services.remove(&service);
                cloud.deleted.push(service);
                ok(json!({ "name": "operations/1", "done": true, "response": {} }))
            }
            _ => {
                // Google takes a name once, whether it's a value or a secret.
                for container in body["template"]["containers"].as_array().into_iter().flatten() {
                    let names: Vec<&str> = container["env"].as_array().into_iter().flatten().filter_map(|e| e["name"].as_str()).collect();
                    if let Some(twice) = names.iter().enumerate().find_map(|(i, name)| names[..i].contains(name).then_some(name)) {
                        return ResponseTemplate::new(400).set_body_json(json!({ "error": { "code": 400, "message": format!("template.containers[0].env: Secret environment variable overlaps non secret environment variable: {twice}") } }));
                    }
                }
                cloud.patches.push((service.clone(), body.clone()));
                if body.get("template").is_some() && cloud.refuses_to_start {
                    let why = "Revision is not ready. Logs: https://console.cloud.google.com/logs?project=nomi-prod";
                    return ok(json!({ "name": "operations/1", "done": true, "error": { "code": 9, "message": why } }));
                }
                let url = cloud.url.clone();
                let mut now = cloud.services.get(&service).cloned().unwrap_or_else(|| json!({ "uri": format!("{url}/live") }));
                for (field, value) in body.as_object().unwrap() {
                    now[field] = value.clone();
                }
                if let Some(revision) = body["template"]["revision"].as_str() {
                    now["latestReadyRevision"] = json!(format!("projects/p/locations/l/services/{service}/revisions/{revision}"));
                }
                let mut statuses = now["traffic"].clone();
                for target in statuses.as_array_mut().into_iter().flatten().filter(|t| t.get("tag").is_some()) {
                    target["uri"] = json!(format!("{url}/check"));
                }
                now["trafficStatuses"] = statuses;
                cloud.services.insert(service, now.clone());
                ok(json!({ "name": "operations/1", "done": true, "response": now }))
            }
        }
    }
}

struct World {
    router: axum::Router,
    state: AppState,
    pool: PgPool,
    token: String,
    user: Uuid,
    cloud: Arc<Mutex<Cloud>>,
    cloudflare: MockServer,
    _servers: (MockServer, MockServer, registry::Fake),
}

impl World {
    async fn new(pool: PgPool) -> Self {
        let (google, builder, cloudflare, registry) =
            (MockServer::start().await, MockServer::start().await, MockServer::start().await, registry::Fake::start().await);
        let cloud = Arc::new(Mutex::new(Cloud { url: google.uri(), live: 200, check: 200, ..Cloud::default() }));
        Mock::given(any()).respond_with(Google(cloud.clone())).mount(&google).await;
        Mock::given(any()).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "success": true }))).mount(&cloudflare).await;
        let tar = build_archive(&[("build/index.js".to_string(), b"export default {};".to_vec()), ("package.json".to_string(), b"{}".to_vec())]).unwrap();
        let built = json!({ "ok": true, "artifact_tar_b64": base64::engine::general_purpose::STANDARD.encode(&tar), "log_tail": [] });
        Mock::given(method("POST")).and(path_regex("^/build$")).respond_with(ResponseTemplate::new(200).set_body_json(built)).mount(&builder).await;

        let state = AppState {
            pool: pool.clone(),
            jwt_secret: JWT_SECRET.to_string(),
            http_client: reqwest::Client::new(),
            settings_key: nomi_test_support::TEST_SETTINGS_KEY,
            mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
            mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
            s3: None,
            project_storage: nomi_test_support::test_project_storage(),
            tool_catalog: Arc::new(nomi_agent_core::ToolCatalog::empty()),
            email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
            push: Arc::new(nomi_server::push::NoopPush),
            shipyard: None,
        };
        let router = build_router(state.clone());
        let account = json!({ "email": "cloud@nomi.test", "password": "correct-password", "org": { "mode": "create", "name": "Kopi" } });
        send(&router, "POST", "/api/auth/register", "", Some(account)).await;
        let user = sqlx::query_scalar("UPDATE users SET is_platform_admin = true RETURNING id").fetch_one(&pool).await.unwrap();
        let (_, session) = send(&router, "POST", "/api/auth/login", "", Some(json!({ "email": "cloud@nomi.test", "password": "correct-password" }))).await;
        let token = session["access_token"].as_str().unwrap().to_string();

        let key = json!({
            "type": "service_account",
            "project_id": "nomi-prod",
            "private_key": nomi_test_support::rsa_private_key_pem(),
            "client_email": "deployer@nomi-prod.iam.gserviceaccount.com",
            "token_uri": format!("{}/token", google.uri()),
        });
        let hosting = json!({
            "provider": "cloud_run",
            "gcp_service_account_key": key.to_string(),
            "gcp_region": "asia-southeast2",
            "gcp_image_repository": IMAGES,
            "gcp_runtime_image": format!("{}/library/node:22-alpine", registry.host()),
            "gcp_api_base": google.uri(),
            "fly_api_token": "fly-token-value", "fly_org_slug": "nomi", "fly_api_base": format!("{}/fly", google.uri()),
            "cf_account_id": "acc", "cf_api_token": "cf-token-value", "cf_kv_namespace_id": "kv", "cf_api_base": cloudflare.uri(),
        });
        let runner = json!({
            "primary": "shipyard", "boat_enabled": "off", "fly_enabled": "off", "shipyard_enabled": "on",
            "shipyard_builder_url": builder.uri(), "shipyard_builder_key": "builder-key-value",
            "shipyard_registry_key": registry::KEY, "shipyard_registry_repository": registry::REPOSITORY,
        });
        for (section, values) in [("hosting", hosting), ("build_runner", runner), ("domains", json!({ "apps_base_domain": "apps.nomi.test" }))] {
            let (status, saved) = send(&router, "PUT", &format!("/api/admin/configuration/{section}"), &token, Some(json!({ "values": values }))).await;
            assert_eq!(status, StatusCode::OK, "{section}: {saved}");
        }
        // Kept the way the Admin page keeps it, for a registry on this computer.
        sqlx::query(
            "INSERT INTO app_config (section, field, value) VALUES ('build_runner', 'shipyard_registry_url', $1) \
             ON CONFLICT (section, field) DO UPDATE SET value = $1",
        )
        .bind(&registry.url)
        .execute(&pool)
        .await
        .unwrap();
        Self { router, state, pool, token, user, cloud, cloudflare, _servers: (google, builder, registry) }
    }

    fn with_shipyard(&mut self, url: &str) {
        self.state.shipyard = Some(nomi_shipyard::ShipyardConfig { base_url: url.into(), key: "k".into(), reveal_key: None, webhook_secret: None });
        self.router = build_router(self.state.clone());
    }

    async fn call(&self, verb: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        send(&self.router, verb, uri, &self.token, body).await
    }

    async fn project(&self, name: &str, files: &[(&str, &str)]) -> Uuid {
        let project: Uuid = sqlx::query_scalar(
            "WITH s AS (INSERT INTO sessions (org_id, user_id, channel, chat_id) \
                        SELECT org_id, user_id, 'web', gen_random_uuid()::text FROM memberships WHERE user_id = $1 LIMIT 1 RETURNING id, org_id) \
             INSERT INTO projects (user_id, org_id, session_id, name, stack, files_version, version) SELECT $1, org_id, id, $2, 'sveltekit', 1, 1 FROM s RETURNING id",
        )
        .bind(self.user)
        .bind(name)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        for (path, content) in files {
            self.write(project, path, content).await;
        }
        project
    }

    async fn write(&self, project: Uuid, path: &str, content: &str) {
        self.state.project_storage.put_bytes(&project_file_key(project, path), content.as_bytes().to_vec(), "text/plain").await.unwrap();
        sqlx::query("INSERT INTO project_files (project_id, path, size_bytes) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
            .bind(project)
            .bind(path)
            .bind(content.len() as i32)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn register_database(&self, project: Uuid) -> String {
        let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&self.pool).await.unwrap();
        let mut url = reqwest::Url::parse(&std::env::var("DATABASE_URL").unwrap()).unwrap();
        url.set_path(&name);
        let body = json!({ "resource": "db-1", "pooler_url": format!("{url}?application_name=pooler"), "direct_url": format!("{url}?application_name=direct") });
        let (status, said) = self.call("PUT", &format!("/api/admin/projects/{project}/databases/production"), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        format!("{url}?application_name=pooler")
    }

    /// Publishes and waits: status, address, error and manifest.
    async fn publish(&self, project: Uuid) -> (Uuid, String, Option<String>, Option<String>, Value) {
        let (status, started) = self.call("POST", &format!("/api/projects/{project}/deploy/publish"), Some(json!({}))).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{started}");
        let id: Uuid = started["id"].as_str().unwrap().parse().unwrap();
        for _ in 0..800 {
            let (status, url, error, manifest): (String, Option<String>, Option<String>, Value) =
                sqlx::query_as("SELECT status, url, error, manifest FROM project_publishes WHERE id = $1").bind(id).fetch_one(&self.pool).await.unwrap();
            if status != "running" {
                return (id, status, url, error, manifest);
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the publish never finished");
    }

    async fn routed(&self) -> Vec<(String, String, Value)> {
        let seen = self.cloudflare.received_requests().await.unwrap();
        seen.iter()
            .filter_map(|r| {
                let (_, key) = r.url.path().split_once("/values/")?;
                Some((r.method.to_string(), key.replace("%3A", ":"), serde_json::from_slice(&r.body).unwrap_or(Value::Null)))
            })
            .collect()
    }
}

async fn send(router: &axum::Router, verb: &str, uri: &str, token: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder().method(verb).uri(uri).header("authorization", format!("Bearer {token}")).header("content-type", "application/json");
    let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
    let answer = router.clone().oneshot(request.body(body).unwrap()).await.unwrap();
    let status = answer.status();
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_else(|_| json!(String::from_utf8_lossy(&bytes))))
}

const PACKAGE: (&str, &str) = ("package.json", r#"{"name":"kopi","scripts":{"build":"vite build"},"devDependencies":{"@sveltejs/kit":"^3.0.1"}}"#);
const DRIZZLE: (&str, &str) = ("drizzle.config.ts", "export default { dialect: 'postgresql' };");
const JOURNAL: (&str, &str) = ("drizzle/meta/_journal.json", r#"{"entries":[{"idx":0,"when":1000,"tag":"0000_orders","breakpoints":true}]}"#);
const ORDERS: (&str, &str) = ("drizzle/0000_orders.sql", "CREATE TABLE app_orders (id int);");

fn serving(revision: &str) -> Value {
    json!([{ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": revision, "percent": 100 }])
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_goes_live_moves_forward_only_when_healthy_and_goes_back(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let (status, tested) = world.call("POST", "/api/admin/configuration/hosting/test", Some(json!({ "values": {} }))).await;
    assert_eq!((status, &tested["success"]), (StatusCode::OK, &json!(false)), "there are no services to list at this stand-in: {tested}");
    let project = world.project("Kopi Senja", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    let pooler = world.register_database(project).await;
    let (status, said) = world.call("PUT", &format!("/api/projects/{project}/secrets/STRIPE_KEY"), Some(json!({ "value": "sk_live_very_secret" }))).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{said}");

    let (first, status, url, error, manifest) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let service = manifest["cloud_run"]["service"].as_str().unwrap().to_string();
    let first_revision = manifest["cloud_run"]["revision"].as_str().unwrap().to_string();
    assert_eq!(url.as_deref(), Some(format!("https://{service}.apps.nomi.test").as_str()));
    assert_eq!(manifest["database"]["migrations_run"], 1);
    sqlx::query("SELECT 1 FROM app_orders").fetch_optional(&pool).await.expect("the migration ran");
    assert!(first_revision.starts_with(&service) && service.len() <= 49 && first_revision.len() <= 63);

    {
        let cloud = world.cloud.lock().unwrap();
        let (_, sent) = &cloud.patches[0];
        let container = &sent["template"]["containers"][0];
        let digest = manifest["oci_image"]["digest"].as_str().unwrap();
        assert_eq!(container["image"], format!("{IMAGES}/{}@{digest}", registry::REPOSITORY));
        let env = container["env"].as_array().unwrap();
        let secret = |name: &str| env.iter().find(|e| e["name"] == name).unwrap_or_else(|| panic!("{name}"))["valueSource"]["secretKeyRef"].clone();
        let database = secret("DATABASE_URL");
        assert_eq!(cloud.secrets[database["secret"].as_str().unwrap()], [pooler.clone()], "the app gets the pooler's address");
        assert_eq!(database["version"], "1");
        assert_eq!(cloud.secrets[secret("STRIPE_KEY")["secret"].as_str().unwrap()], ["sk_live_very_secret"]);
        assert_eq!(cloud.identities.len(), 1);
        let reader = format!("serviceAccount:{}@nomi-prod.iam.gserviceaccount.com", cloud.identities[0]);
        assert_eq!(cloud.readers.len(), 2);
        assert!(cloud.readers.values().all(|policy| policy["bindings"][0]["members"] == json!([reader])));
        assert_eq!(sent["template"]["serviceAccount"], reader.trim_start_matches("serviceAccount:"));
        assert_eq!(cloud.services[&service]["traffic"], serving(&first_revision), "pinned, so the next one doesn't take over by itself");
        for value in [&sent.to_string(), &manifest.to_string()] {
            assert!(!value.contains("application_name") && !value.contains("sk_live"), "no secret's value outside Secret Manager");
        }
    }
    let origin = format!("{}/live", world.cloud.lock().unwrap().url);
    assert!(world.routed().await.contains(&("PUT".into(), format!("app:{service}"), json!({ "origin": origin }))));

    // A version that answers with errors never gets a visitor.
    world.cloud.lock().unwrap().check = 500;
    let (_, status, _, error, _) = world.publish(project).await;
    assert_eq!(status, "failed");
    let error = error.unwrap();
    assert!(!error.contains("500") && error.contains("still live"), "{error}");
    assert_eq!(world.cloud.lock().unwrap().services[&service]["traffic"], serving(&first_revision));

    world.cloud.lock().unwrap().check = 200;
    let (_, status, _, error, manifest) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(manifest["database"]["migrations_run"], 0);
    let newer = manifest["cloud_run"]["revision"].as_str().unwrap().to_string();
    {
        let cloud = world.cloud.lock().unwrap();
        assert_eq!(cloud.services[&service]["traffic"], serving(&newer));
        assert!(cloud.secrets.values().all(|versions| versions.len() == 1), "an unchanged secret isn't stored again");
    }

    let (status, back) = world.call("POST", &format!("/api/projects/{project}/deploy/publishes/{first}/rollback"), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{back}");
    assert_eq!(back["rollback_of"], first.to_string());
    {
        let cloud = world.cloud.lock().unwrap();
        assert_eq!(cloud.services[&service]["traffic"], serving(&first_revision));
        assert!(cloud.patches.last().unwrap().1.get("template").is_none(), "going back starts nothing new");
    }
    let (status, overview) = world.call("GET", &format!("/api/projects/{project}/deploy"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overview["app"], service);
    assert_eq!(overview["url"], format!("https://{service}.apps.nomi.test"));
    assert!(overview["publishes"][0]["can_roll_back"].as_bool().unwrap());
    let (status, usage) = world.call("GET", &format!("/api/projects/{project}/deploy/usage"), None).await;
    assert_eq!((status, &usage["services"][0]["status"]), (StatusCode::OK, &json!("running")));
    let logs = format!("/api/projects/{project}/deploy/logs?tail=20&since=nonsense%22%20OR%20true");
    let (status, logs) = world.call("GET", &logs, None).await;
    assert_eq!((status, &logs["lines"]), (StatusCode::OK, &json!(["listening", "order saved"])));
    {
        let filter = world.cloud.lock().unwrap().log_filters.pop().unwrap();
        assert!(filter.contains(&format!("service_name=\"{service}\"")) && !filter.contains("nonsense"), "{filter}");
    }
    let (status, domain) = world.call("GET", &format!("/api/projects/{project}/domain"), None).await;
    assert_eq!((status, &domain["hostname"]), (StatusCode::OK, &json!(format!("{service}.apps.nomi.test"))));

    let (status, said) = world.call("DELETE", &format!("/api/projects/{project}/deploy/environments/production"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{said}");
    assert_eq!(world.cloud.lock().unwrap().services[&service]["ingress"], "INGRESS_TRAFFIC_NONE");
    assert!(world.routed().await.contains(&("PUT".into(), format!("app:{service}"), json!({ "origin": origin, "offline": true }))));

    let (status, said) = world.call("DELETE", &format!("/api/projects/{project}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{said}");
    let cloud = world.cloud.lock().unwrap();
    assert!(cloud.services.is_empty() && cloud.secrets.is_empty(), "{:?}", cloud.deleted);
    assert!(cloud.deleted.iter().any(|gone| gone.starts_with(&cloud.identities[0])));
}

static ANNOUNCED: Mutex<Vec<(Uuid, String)>> = Mutex::new(Vec::new());

#[sqlx::test(migrations = "../../migrations")]
async fn open_pages_hear_each_step_of_a_publish(pool: PgPool) {
    nomi_server::project_events::observe_changes_for_test(|project, what| ANNOUNCED.lock().unwrap().push((project, what.to_string())));
    let world = World::new(pool).await;
    let project = world.project("Kopi Senja", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    world.register_database(project).await;
    let (_, status, _, error, _) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let heard = || ANNOUNCED.lock().unwrap().iter().filter(|(id, _)| *id == project).map(|(_, what)| what.clone()).collect::<Vec<_>>();
    for _ in 0..200 {
        if heard().iter().any(|what| what == "publish.succeeded") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(heard(), ["publish.started", "migration.completed", "publish.succeeded"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_says_which_step_its_at(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    sqlx::raw_sql(
        "CREATE TABLE steps_seen (at BIGSERIAL, step TEXT); \
         CREATE FUNCTION note_step() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN INSERT INTO steps_seen (step) VALUES (NEW.step); RETURN NEW; END $$; \
         CREATE TRIGGER note_step AFTER UPDATE OF step ON project_publishes FOR EACH ROW EXECUTE FUNCTION note_step();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let project = world.project("Kopi Senja", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    world.register_database(project).await;
    let (_, status, _, error, _) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let seen: Vec<String> = sqlx::query_scalar("SELECT step FROM steps_seen ORDER BY at").fetch_all(&pool).await.unwrap();
    assert_eq!(seen, ["cloud_run_identity", "cloud_run_secrets", "build", "image", "migrations", "cloud_run_deploy", "cloud_run_check"]);
    let (_, overview) = world.call("GET", &format!("/api/projects/{project}/deploy"), None).await;
    assert_eq!(overview["publishes"][0]["step"], "cloud_run_check", "{overview}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn hosting_shows_where_an_app_without_a_relay_runs(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Kopi Senja", &[PACKAGE]).await;
    let hosting = format!("/api/projects/{project}/hosting");
    let (status, before) = world.call("GET", &hosting, None).await;
    assert_eq!((status, &before["app"], &before["relay"]), (StatusCode::OK, &Value::Null, &Value::Null), "{before}");
    let (_, status, url, error, _) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    sqlx::query("INSERT INTO project_domains (project_id, hostname, token, verified_at, is_primary) VALUES ($1, 'kopisenja.test', 't1', now(), true), ($1, 'baru.test', 't2', NULL, false)")
        .bind(project)
        .execute(&pool)
        .await
        .unwrap();
    let (_, map) = world.call("GET", &hosting, None).await;
    assert_eq!((&map["app"]["name"], &map["app"]["host"], &map["app"]["version"]), (&json!("Kopi Senja"), &json!("cloud_run"), &json!(1)), "{map}");
    assert_eq!((map["app"]["url"].as_str(), map["app"]["region"].as_str()), (url.as_deref(), Some("asia-southeast2")), "{map}");
    assert_eq!(map["app"]["domains"], json!([{ "hostname": "kopisenja.test", "ready": true }, { "hostname": "baru.test", "ready": false }]));
    assert_eq!((&map["relay"], &map["functions"]), (&Value::Null, &Value::Null));
    let stranger = format!("/api/projects/{}/hosting", Uuid::new_v4());
    assert_eq!(world.call("GET", &stranger, None).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn open_pages_hear_when_a_secret_is_saved_or_removed(pool: PgPool) {
    nomi_server::project_events::observe_changes_for_test(|project, what| ANNOUNCED.lock().unwrap().push((project, what.to_string())));
    let world = World::new(pool).await;
    let project = world.project("Kopi Senja", &[PACKAGE]).await;
    let heard = || ANNOUNCED.lock().unwrap().iter().filter(|(id, what)| *id == project && what == "secrets.changed").count();
    let secret = format!("/api/projects/{project}/secrets/STRIPE_KEY");
    let (status, said) = world.call("PUT", &secret, Some(json!({ "value": "" }))).await;
    assert_eq!((status, heard()), (StatusCode::BAD_REQUEST, 0), "{said}");
    let (status, said) = world.call("PUT", &secret, Some(json!({ "value": "sk_live_very_secret" }))).await;
    assert_eq!((status, heard()), (StatusCode::NO_CONTENT, 1), "{said}");
    let (status, said) = world.call("DELETE", &secret, None).await;
    assert_eq!((status, heard()), (StatusCode::NO_CONTENT, 2), "{said}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_that_keeps_data_waits_for_its_own_database(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Data", &[PACKAGE, DRIZZLE]).await;
    let (status, why) = world.call("POST", &format!("/api/projects/{project}/deploy/publish"), Some(json!({}))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(why.to_string().contains("database"), "{why}");
    let publishes: i64 = sqlx::query_scalar("SELECT count(*) FROM project_publishes").fetch_one(&pool).await.unwrap();
    assert_eq!(publishes, 0);
    assert!(world.cloud.lock().unwrap().patches.is_empty());
}

/// This computer's Postgres as the shared server at Google: one address for Nomi, one for apps.
fn sql_server() -> (reqwest::Url, String) {
    let mut admin = reqwest::Url::parse(&std::env::var("DATABASE_URL").unwrap()).unwrap();
    admin.set_path("postgres");
    let inside = format!("127.0.0.1:{}", admin.port().unwrap_or(5432));
    (admin, inside)
}

impl World {
    async fn with_sql_server(&self) -> sqlx::PgPool {
        let (admin, inside) = sql_server();
        let values = json!({ "values": { "gcp_sql_admin_url": admin.as_str(), "gcp_sql_private_host": inside, "gcp_vpc_network": "nomi-net" } });
        let (status, saved) = self.call("PUT", "/api/admin/configuration/hosting", Some(values)).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        assert!(!saved.to_string().contains("postgres://"), "the address is a secret");
        sqlx::PgPool::connect(admin.as_str()).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_app_gets_a_database_of_its_own_on_the_server_at_google(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let server = world.with_sql_server().await;
    let mut kept = Vec::new();
    for name in ["Kopi", "Teh"] {
        let project = world.project(name, &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
        let (_, status, _, error, manifest) = world.publish(project).await;
        assert_eq!(status, "succeeded", "{error:?}");
        assert_eq!(manifest["database"]["migrations_run"], 1);
        kept.push((project, manifest));
    }
    let plain = world.project("Plain", &[PACKAGE]).await;
    assert_eq!(world.publish(plain).await.1, "succeeded");
    let (_, status, _, error, manifest) = world.publish(kept[0].0).await;
    assert_eq!((status.as_str(), &manifest["database"]["migrations_run"]), ("succeeded", &json!(0)), "{error:?}: the same database again");

    let urls: Vec<reqwest::Url> = {
        let cloud = world.cloud.lock().unwrap();
        let templates: Vec<&Value> = cloud.patches.iter().filter(|(_, body)| body.get("template").is_some()).map(|(_, body)| &body["template"]).collect();
        assert_eq!(templates[0]["vpcAccess"]["networkInterfaces"][0]["network"], "nomi-net");
        assert!(templates[2].get("vpcAccess").is_none(), "an app without a database stays off the private network");
        let secret = |project: Uuid| cloud.secrets[&format!("nomi-{}-database-production", project.simple())].clone();
        assert_eq!(secret(kept[0].0).len(), 1, "its password didn't change");
        kept.iter().map(|(project, _)| secret(*project)[0].parse().unwrap()).collect()
    };
    let (_, inside) = sql_server();
    assert!(urls.iter().all(|url| format!("{}:{}", url.host_str().unwrap(), url.port().unwrap()) == inside), "apps use the private address");
    assert_ne!(urls[0].path(), urls[1].path());
    let own = sqlx::PgPool::connect(urls[0].as_str()).await.unwrap();
    sqlx::query("SELECT 1 FROM app_orders").fetch_optional(&own).await.expect("its migration ran there");
    own.close().await;
    let mut others = urls[0].clone();
    others.set_path(urls[1].path());
    assert!(sqlx::PgPool::connect(others.as_str()).await.is_err(), "one app's login doesn't open another's database");

    let (_, listed) = world.call("GET", "/api/admin/databases", None).await;
    assert_eq!(listed["databases"].as_array().unwrap().len(), 2);
    assert!(!listed.to_string().contains(urls[0].password().unwrap()));
    for url in urls {
        let name = url.username();
        sqlx::query(&format!("DROP DATABASE \"{name}\" WITH (FORCE)")).execute(&server).await.unwrap();
        sqlx::query(&format!("DROP ROLE \"{name}\"")).execute(&server).await.unwrap();
    }
}

const PRODUCTION_RELAY: &str = "/api/admin/configuration/relay/production";

#[sqlx::test(migrations = "../../migrations")]
async fn published_projects_share_one_relay_at_google(pool: PgPool) {
    let _turn = relay_turn().await;
    let world = World::new(pool.clone()).await;
    let (status, view) = world.call("GET", PRODUCTION_RELAY, None).await;
    assert_eq!((status, &view["state"], &view["can_provision"]), (StatusCode::OK, &json!("not_provisioned"), &json!(false)), "{view}");
    let (status, _) = world.call("POST", &format!("{PRODUCTION_RELAY}/provision"), None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "nothing starts before its server and images are set");

    let server = world.with_sql_server().await;
    for version in ["0.1.5", "0.1.6"] {
        let (status, why) = world.call("POST", &format!("{PRODUCTION_RELAY}/provision"), None).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{why}");
        let images = json!({ "values": { "relay_image": "registry.test/nomi/relay", "functions_image": "registry.test/nomi/relay-functions", "version": version } });
        assert_eq!(world.call("PUT", "/api/admin/configuration/relay", Some(images)).await.0, StatusCode::OK);
    }
    let mut passwords = Vec::new();
    for _ in 0..2 {
        let (status, view) = world.call("POST", &format!("{PRODUCTION_RELAY}/provision"), None).await;
        assert_eq!((status, &view["state"]), (StatusCode::ACCEPTED, &json!("creating")), "{view}");
        let mut view = Value::Null;
        for _ in 0..400 {
            view = world.call("GET", PRODUCTION_RELAY, None).await.1;
            if view["state"] != "creating" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(view["state"], "ready", "{view}");
        passwords.push(world.cloud.lock().unwrap().secrets["nomi-relay-RELAY_DATABASE_URL"].clone());
    }
    assert_eq!(passwords[0], passwords[1], "setting it up again keeps its keys");

    let relay_url = {
        let cloud = world.cloud.lock().unwrap();
        let (first, functions) = &cloud.patches[0];
        let (second, relay) = &cloud.patches[1];
        assert_eq!((first.as_str(), second.as_str()), ("nomi-relay-functions", "nomi-relay"));
        let (functions, relay) = (&functions["template"], &relay["template"]);
        assert_ne!(functions["serviceAccount"], relay["serviceAccount"], "people's functions run as an identity that may do nothing");
        assert!(functions.get("vpcAccess").is_none() && !functions.to_string().contains("secretKeyRef"));
        assert_eq!(functions["containers"][0]["image"], format!("{IMAGES}/nomi/relay-functions:0.1.6"));
        assert_eq!(relay["scaling"], json!({ "minInstanceCount": 1, "maxInstanceCount": 1 }));
        let (gateway, postgrest) = (&relay["containers"][0], &relay["containers"][1]);
        assert_eq!(postgrest["dependsOn"], json!(["relay"]));
        let plain = |container: &Value, name: &str| container["env"].as_array().unwrap().iter().find(|e| e["name"] == name).unwrap()["value"].clone();
        assert_eq!((plain(gateway, "RELAY_ENV"), plain(gateway, "RELAY_ROUTING")), (json!("production"), json!("path")));
        assert_eq!(plain(postgrest, "PGRST_DB_PRE_CONFIG"), "nomi_postgrest.pre_config");
        let database: reqwest::Url = passwords[0][0].parse().unwrap();
        for secret in cloud.secrets.values().flatten() {
            assert!(!relay.to_string().contains(secret.as_str()), "no secret's value outside Secret Manager");
        }
        assert!(!relay.to_string().contains(database.password().unwrap()));
        let (_, _, settings) = cloud.relay.iter().find(|(verb, path, _)| verb == "PUT" && path == "/settings").unwrap();
        assert!(settings["preview_origins"].as_array().unwrap().contains(&json!(".apps.nomi.test")), "{settings}");
        format!("{}/live", cloud.url)
    };
    let may: (bool, bool) = sqlx::query_as("SELECT rolcreaterole, rolsuper FROM pg_roles WHERE rolname = 'nomi_relay'").fetch_one(&server).await.unwrap();
    assert_eq!(may, (true, false));

    let key = &nomi_test_support::TEST_SETTINGS_KEY;
    use nomi_server::project_relays::{stack, upsert_shared_ready};
    let on_relay = |name: &'static str| {
        let (world, pool) = (&world, &pool);
        async move {
            let project = world.project(name, &[PACKAGE]).await;
            sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project).execute(pool).await.unwrap();
            upsert_shared_ready(pool, key, project, "dev", "https://dev-relay.test", "dev-key").await.unwrap();
            project
        }
    };
    let project = on_relay("Kasir").await;
    let (_, status, _, error, _) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let production = stack(&pool, project, "production").await.unwrap().unwrap();
    assert_eq!((production.url.as_deref(), production.state.as_str()), (Some(relay_url.as_str()), "ready"));
    {
        let cloud = world.cloud.lock().unwrap();
        assert!(cloud.relay.iter().any(|(verb, path, _)| verb == "PUT" && *path == format!("/projects/{project}")));
        let kept = cloud.secrets.iter().find(|(id, _)| id.contains(&project.simple().to_string()) && id.ends_with("NOMI_SERVICE_KEY")).unwrap();
        assert_eq!(kept.1, &["service-production"]);
    }
    let (_, map) = world.call("GET", &format!("/api/projects/{project}/hosting"), None).await;
    assert_eq!(map["relay"], json!({ "url": "https://relay.test/p/production", "region": "asia-southeast2", "state": "ready" }), "{map}");
    assert_eq!(map["functions"], json!({ "url": "https://relay.test/p/production/functions", "region": "asia-southeast2", "names": ["place-order", "send-receipt"] }));
    assert!(!map.to_string().contains("anon-") && !map.to_string().contains("service-production"), "no keys on the map");
    sqlx::query("UPDATE shared_production_relay SET region = 'europe-west1'").execute(&pool).await.unwrap();
    let (_, moved) = world.call("GET", &format!("/api/projects/{project}/hosting"), None).await;
    assert_eq!(moved["relay"]["region"], "europe-west1", "where it was put, not where the next one goes");

    // One whose live data is already somewhere else stays there, even while that isn't answering.
    let elsewhere = on_relay("Lama").await;
    upsert_shared_ready(&pool, key, elsewhere, "production", "https://own-relay.test", "own-key").await.unwrap();
    sqlx::query("UPDATE project_relays SET state = 'failed', error = 'down' WHERE project_id = $1 AND env = 'production'").bind(elsewhere).execute(&pool).await.unwrap();
    world.call("POST", &format!("/api/projects/{elsewhere}/deploy/publish"), Some(json!({}))).await;
    assert_eq!(stack(&pool, elsewhere, "production").await.unwrap().unwrap().url.as_deref(), Some("https://own-relay.test"));
    let (_, map) = world.call("GET", &format!("/api/projects/{elsewhere}/hosting"), None).await;
    assert_eq!(map["relay"], json!({ "url": "https://own-relay.test", "region": null, "state": "failed" }), "{map}");
    assert_eq!(map["functions"]["names"], Value::Null);

    // A first try at Shipyard that never got an app online left only an address behind.
    let stranded = on_relay("Gagal").await;
    nomi_server::project_relays::begin(&pool, key, stranded, "production", "old-key", "0.1.5").await.unwrap();
    nomi_server::project_relays::set_url(&pool, stranded, "production", "https://never-worked.test").await.unwrap();
    nomi_server::project_relays::set_state(&pool, stranded, "production", "failed", Some("waiting"), Some("no answer")).await.unwrap();
    let (_, status, _, error, _) = world.publish(stranded).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(stack(&pool, stranded, "production").await.unwrap().unwrap().url.as_deref(), Some(relay_url.as_str()));

    // One with an app online keeps its backend, and its data, where they are.
    let online = on_relay("Jalan").await;
    nomi_server::project_relays::begin(&pool, key, online, "production", "old-key", "0.1.5").await.unwrap();
    nomi_server::project_relays::set_url(&pool, online, "production", "https://has-data.test").await.unwrap();
    nomi_server::project_relays::set_state(&pool, online, "production", "failed", None, Some("down")).await.unwrap();
    sqlx::query("INSERT INTO project_publishes (project_id, environment, status, manifest) VALUES ($1, 'production', 'succeeded', '{}')").bind(online).execute(&pool).await.unwrap();
    world.call("POST", &format!("/api/projects/{online}/deploy/publish"), Some(json!({}))).await;
    assert_eq!(stack(&pool, online, "production").await.unwrap().unwrap().url.as_deref(), Some("https://has-data.test"));

    let (status, gone) = world.call("DELETE", &format!("/api/projects/{project}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{gone}");
    assert!(world.cloud.lock().unwrap().relay.iter().any(|(verb, path, _)| verb == "DELETE" && *path == format!("/projects/{project}")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_app_for_google_never_gets_its_backend_at_shipyard(pool: PgPool) {
    let mut world = World::new(pool.clone()).await;
    let shipyard = MockServer::start().await;
    world.with_shipyard(&shipyard.uri());
    let project = world.project("Kasir", &[PACKAGE]).await;
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    nomi_server::project_relays::upsert_shared_ready(&pool, &nomi_test_support::TEST_SETTINGS_KEY, project, "dev", "https://dev-relay.test", "dev-key").await.unwrap();

    let (_, said) = world.call("POST", &format!("/api/projects/{project}/deploy/publish"), Some(json!({}))).await;
    assert!(said.to_string().contains("Admin → Configuration → Relay"), "{said}");
    assert!(nomi_server::project_relays::stack(&pool, project, "production").await.unwrap().is_none());
    assert!(shipyard.received_requests().await.unwrap().is_empty());
}

const GOOGLE_SETUP: &str = "/api/admin/configuration/hosting/google";

impl World {
    async fn saved(&self, section: &str, field: &str) -> Option<String> {
        let def = nomi_settings::config::section_named(section).unwrap();
        nomi_settings::config::load(&self.pool, Some(&nomi_test_support::TEST_SETTINGS_KEY), def).await.unwrap().with_env(|_| None).get(field)
    }

    /// Takes away what the setup is there to find out, and says where Relay's images are.
    async fn before_setup(&self) {
        sqlx::query("DELETE FROM app_config WHERE field IN ('cf_kv_namespace_id', 'gcp_image_repository', 'shipyard_registry_url', 'shipyard_registry_repository', 'shipyard_registry_key')")
            .execute(&self.pool)
            .await
            .unwrap();
        let images = json!({ "values": { "relay_image": "registry.test/nomi/relay", "functions_image": "registry.test/nomi/relay-functions" } });
        assert_eq!(self.call("PUT", "/api/admin/configuration/relay", Some(images)).await.0, StatusCode::OK);
        let bindings = json!({ "success": true, "result": { "bindings": [{ "type": "kv_namespace", "name": "APP_ROUTES", "namespace_id": "kv-of-the-router" }] } });
        Mock::given(path_regex("/workers/scripts/nomi-app-router/settings$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(bindings))
            .with_priority(1)
            .mount(&self.cloudflare)
            .await;
    }

    async fn set_up(&self, body: Value) -> Value {
        let (status, view) = self.call("POST", &format!("{GOOGLE_SETUP}/setup"), Some(body)).await;
        assert_eq!((status, &view["state"]), (StatusCode::ACCEPTED, &json!("running")), "{view}");
        for _ in 0..1600 {
            let view = self.call("GET", GOOGLE_SETUP, None).await.1;
            if view["state"] != "running" {
                return view;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the setup never ended");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn one_press_sets_google_up_and_a_second_changes_nothing(pool: PgPool) {
    let _turn = relay_turn().await;
    let world = World::new(pool.clone()).await;
    world.with_sql_server().await;
    world.before_setup().await;
    let (status, view) = world.call("GET", GOOGLE_SETUP, None).await;
    assert_eq!((status, &view["state"], &view["needs_registry_key"]), (StatusCode::OK, &json!("not_started"), &json!(true)), "{view}");
    assert!(view["allow_command"].as_str().unwrap().contains("deployer@nomi-prod.iam.gserviceaccount.com"), "{view}");
    assert!(!view.to_string().contains("projectIamAdmin") && !view.to_string().contains("roles/owner"), "Nomi never gets to hand out rights");
    let (status, why) = world.call("POST", &format!("{GOOGLE_SETUP}/setup"), Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{why}");

    let view = world.set_up(json!({ "registry_key": "registry-key-value" })).await;
    assert_eq!(view["state"], "ready", "{view}");
    assert!(!view.to_string().contains("registry-key-value"));
    for (section, field, value) in [
        ("hosting", "cf_kv_namespace_id", "kv-of-the-router"),
        ("hosting", "gcp_image_repository", "asia-southeast2-docker.pkg.dev/nomi-prod/nomi-images"),
        ("build_runner", "shipyard_registry_url", "registry.test"),
        ("build_runner", "shipyard_registry_repository", "nomi/nomi-apps"),
        ("build_runner", "shipyard_registry_key", "registry-key-value"),
        ("build_runner", "cloud_build_bucket", "nomi-prod-nomi-builds"),
        ("build_runner", "primary", "cloud_build"),
    ] {
        assert_eq!(world.saved(section, field).await.as_deref(), Some(value), "{field}");
    }
    assert_eq!(world.call("GET", PRODUCTION_RELAY, None).await.1["state"], "ready");
    {
        let cloud = world.cloud.lock().unwrap();
        let made = |part: &str| cloud.made.iter().find(|(path, _)| path.ends_with(part)).map(|(_, body)| body.clone()).unwrap_or_else(|| panic!("{part}"));
        let bucket = made("/storage/v1/b");
        assert_eq!(bucket["iamConfiguration"]["publicAccessPrevention"], "enforced");
        assert_eq!(bucket["lifecycle"]["rule"][0]["condition"]["age"], 1);
        assert_eq!(made("/iam")["bindings"].as_array().unwrap().len(), 2, "what was allowed before stays");
        let mirror = made("/repositories");
        assert_eq!(mirror["mode"], "REMOTE_REPOSITORY");
        assert_eq!(mirror["remoteRepositoryConfig"]["dockerRepository"]["customRepository"]["uri"], "https://registry.test");
        assert!(!mirror.to_string().contains("registry-key-value"), "the key is in Secret Manager");
        assert!(cloud.readers["nomi-registry-key"].to_string().contains("service-4242@gcp-sa-artifactregistry.iam.gserviceaccount.com"));
    }
    let before = world.cloud.lock().unwrap().patches.len();
    assert_eq!(world.set_up(json!({})).await["state"], "ready");
    assert_eq!(world.cloud.lock().unwrap().patches.len(), before, "a Relay that's ready isn't interrupted");
}

#[sqlx::test(migrations = "../../migrations")]
async fn setting_google_up_uses_the_shared_database_and_never_makes_a_server(pool: PgPool) {
    let _turn = relay_turn().await;
    let world = World::new(pool.clone()).await;
    world.before_setup().await;
    let key = json!({ "registry_key": "registry-key-value" });
    let (status, why) = world.call("POST", &format!("{GOOGLE_SETUP}/setup"), Some(key.clone())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(why.to_string().contains("App databases"), "{why}");

    world.with_shared_database().await;
    let (_, view) = world.call("GET", GOOGLE_SETUP, None).await;
    let command = view["allow_command"].as_str().unwrap();
    assert!(!["sql", "compute", "servicenetworking"].iter().any(|part| command.contains(part)), "no right Nomi doesn't need: {command}");
    let view = world.set_up(key).await;
    assert_eq!(view["state"], "ready", "{view}");
    assert!(!world.cloud.lock().unwrap().made.iter().any(|(path, _)| ["/instances", "/addresses", "/connections"].iter().any(|end| path.ends_with(end))));
    assert!(world.saved("hosting", "gcp_sql_admin_url").await.is_none());
}

/// Relay's login has one name on the whole server, so tests that make it take turns. Holds the turn
/// until dropped.
async fn relay_turn() -> sqlx::PgConnection {
    use sqlx::Connection;
    let mut turn = sqlx::PgConnection::connect(sql_server().0.as_str()).await.unwrap();
    sqlx::query("SELECT pg_advisory_lock(7265)").execute(&mut turn).await.unwrap();
    sqlx::query("DROP DATABASE IF EXISTS nomi_relay WITH (FORCE)").execute(&mut turn).await.unwrap();
    sqlx::query("DROP ROLE IF EXISTS nomi_relay").execute(&mut turn).await.unwrap();
    turn
}

impl World {
    /// The server an operator saved under App databases, and nothing at Google.
    async fn with_shared_database(&self) -> sqlx::PgPool {
        let (admin, _) = sql_server();
        // The stand-in has no pooler, so the pooled address is one that doesn't answer.
        let values = json!({ "values": { "dev_direct_url": admin.as_str(), "dev_transaction_pooler_url": "postgres://a:b@127.0.0.1:1/postgres" } });
        assert_eq!(self.call("PUT", "/api/admin/configuration/sumopod", Some(values)).await.0, StatusCode::OK);
        sqlx::PgPool::connect(admin.as_str()).await.unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn deploying_puts_the_app_and_relay_on_the_shared_database(pool: PgPool) {
    let _turn = relay_turn().await;
    let world = World::new(pool.clone()).await;
    let server = world.with_shared_database().await;
    let images = json!({ "values": { "relay_image": "registry.test/nomi/relay", "functions_image": "registry.test/nomi/relay-functions" } });
    assert_eq!(world.call("PUT", "/api/admin/configuration/relay", Some(images)).await.0, StatusCode::OK);

    let own = world.project("Kopi", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    let (_, status, _, error, manifest) = world.publish(own).await;
    assert_eq!((status.as_str(), &manifest["database"]["migrations_run"]), ("succeeded", &json!(1)), "{error:?}");

    let mut pooler = server_url();
    pooler.set_host(Some(if pooler.host_str() == Some("localhost") { "127.0.0.1" } else { "localhost" })).unwrap();
    let values = json!({ "values": { "dev_transaction_pooler_url": pooler.as_str() } });
    assert_eq!(world.call("PUT", "/api/admin/configuration/sumopod", Some(values)).await.0, StatusCode::OK);
    let pooled = world.project("Teh", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    assert_eq!(world.publish(pooled).await.1, "succeeded");

    let on_relay = world.project("Kasir", &[PACKAGE]).await;
    sqlx::query("UPDATE projects SET backend = 'relay' WHERE id = $1").bind(on_relay).execute(&pool).await.unwrap();
    let key = &nomi_test_support::TEST_SETTINGS_KEY;
    nomi_server::project_relays::upsert_shared_ready(&pool, key, on_relay, "dev", "https://dev-relay.test", "dev-key").await.unwrap();
    assert_eq!(world.call("GET", PRODUCTION_RELAY, None).await.1["state"], "not_provisioned", "nobody pressed Set up");
    let (_, status, _, error, _) = world.publish(on_relay).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(world.call("GET", PRODUCTION_RELAY, None).await.1["state"], "ready");

    {
        let cloud = world.cloud.lock().unwrap();
        let (_, sent) = cloud.patches.iter().rev().find(|(_, body)| body["template"]["revision"].is_string()).unwrap();
        let env = sent["template"]["containers"][0]["env"].as_array().unwrap();
        let named = |name: &str| env.iter().filter(|e| e["name"] == name).collect::<Vec<_>>();
        assert_eq!(named("PUBLIC_NOMI_KEY"), [&json!({ "name": "PUBLIC_NOMI_KEY", "value": "anon-production" })], "what every visitor gets is no secret");
        assert!(named("NOMI_SERVICE_KEY")[0]["valueSource"]["secretKeyRef"].is_object());
    }

    // Like in development, one Relay serves every app, wherever the app itself is hosted.
    let shared = nomi_server::project_relays::stack(&pool, on_relay, "production").await.unwrap().unwrap().url;
    for provider in ["fly", "cloudflare"] {
        let pinned = world.project(provider, &[PACKAGE]).await;
        sqlx::query("UPDATE projects SET backend = 'relay', deploy_provider = $2 WHERE id = $1").bind(pinned).bind(provider).execute(&pool).await.unwrap();
        nomi_server::project_relays::upsert_shared_ready(&pool, key, pinned, "dev", "https://dev-relay.test", "dev-key").await.unwrap();
        world.call("POST", &format!("/api/projects/{pinned}/deploy/publish"), Some(json!({}))).await;
        let live = nomi_server::project_relays::stack(&pool, pinned, "production").await.unwrap();
        assert_eq!(live.and_then(|stack| stack.url), shared, "an app on {provider} shares it too");
    }

    let apps: [reqwest::Url; 2] = {
        let cloud = world.cloud.lock().unwrap();
        assert!(cloud.patches.iter().all(|(_, body)| body["template"].get("vpcAccess").is_none()), "the shared database isn't on a private network");
        let relay: reqwest::Url = cloud.secrets["nomi-relay-RELAY_DATABASE_URL"][0].parse().unwrap();
        assert_eq!((relay.host_str(), relay.port(), relay.path()), (server_url().host_str(), server_url().port(), "/nomi_relay"), "Relay listens, so it takes the direct address");
        [own, pooled].map(|project| cloud.secrets[&format!("nomi-{}-database-production", project.simple())][0].parse().unwrap())
    };
    assert_eq!((apps[0].host_str(), apps[0].port()), (server_url().host_str(), server_url().port()), "a pooler that doesn't know the app's login isn't used");
    assert_eq!(apps[1].host_str(), pooler.host_str(), "one that does is");
    assert!(apps.iter().all(|app| app.username().starts_with("nomi_app_")) && apps[0].username() != apps[1].username(), "a login each");

    // Another Nomi that was given the same server must not take the Relay there over.
    sqlx::query("DELETE FROM shared_production_relay").execute(&pool).await.unwrap();
    world.call("POST", &format!("{PRODUCTION_RELAY}/provision"), None).await;
    let mut view = Value::Null;
    for _ in 0..400 {
        view = world.call("GET", PRODUCTION_RELAY, None).await.1;
        if view["state"] != "creating" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(view["state"], "failed");
    assert!(view["error"].as_str().unwrap().contains("Another Nomi"), "{view}");

    for app in &apps {
        let name = app.username();
        sqlx::query(&format!("DROP DATABASE \"{name}\" WITH (FORCE)")).execute(&server).await.unwrap();
        sqlx::query(&format!("DROP ROLE \"{name}\"")).execute(&server).await.unwrap();
    }
}

fn server_url() -> reqwest::Url {
    sql_server().0
}

#[sqlx::test(migrations = "../../migrations")]
async fn testing_the_connection_names_every_step_that_isnt_ready(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let test = || async {
        let (status, tested) = world.call("POST", "/api/admin/configuration/hosting/test", Some(json!({ "values": {} }))).await;
        assert_eq!(status, StatusCode::OK, "{tested}");
        tested
    };
    let of = |tested: &Value, part: &str| {
        let found = tested["checks"].as_array().unwrap().iter().find(|one| one["part"] == part).unwrap().clone();
        (found["ok"].as_bool().unwrap(), found["message"].as_str().unwrap().to_string())
    };
    let tested = test().await;
    assert_eq!(tested["success"], false);
    let parts: Vec<_> = tested["checks"].as_array().unwrap().iter().map(|one| one["part"].as_str().unwrap()).collect();
    assert_eq!(parts, ["run", "build", "registry", "database", "relay", "address"]);
    let (ok, why) = of(&tested, "build");
    assert!(!ok && why.contains("Shipyard builds first"), "{why}");
    assert!(of(&tested, "registry").0);
    assert!(!of(&tested, "database").0);
    let (ok, why) = of(&tested, "relay");
    assert!(!ok && why.contains("press Provision"), "{why}");
    let (ok, why) = of(&tested, "address");
    assert!(!ok && why.contains("router"), "{why}");
    let told = world.cloudflare.received_requests().await.unwrap();
    assert!(told.iter().any(|one| one.url.path().ends_with("/values/previews")), "it gets the key for shared links on the way");

    world.with_sql_server().await;
    let (ok, why) = of(&test().await, "database");
    assert!(ok, "{why}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_deploy_overview_doesnt_wait_for_a_slow_shipyard(pool: PgPool) {
    let mut world = World::new(pool.clone()).await;
    let shipyard = MockServer::start().await;
    Mock::given(any()).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {}, "error": null })).set_delay(Duration::from_secs(20))).mount(&shipyard).await;
    world.with_shipyard(&shipyard.uri());
    let project = world.project("Kasir", &[PACKAGE]).await;
    sqlx::query("UPDATE projects SET shipyard_app = 'kasir' WHERE id = $1").bind(project).execute(&pool).await.unwrap();

    let asked = std::time::Instant::now();
    let (status, overview) = world.call("GET", &format!("/api/projects/{project}/deploy"), None).await;
    assert_eq!((status, &overview["available"], &overview["live"]), (StatusCode::OK, &json!(true), &Value::Null), "{overview}");
    assert!(asked.elapsed() < Duration::from_secs(4), "the page gives up after 4 seconds; this took {:?}", asked.elapsed());
    assert_eq!(shipyard.received_requests().await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_migration_or_a_missing_secret_stops_before_anything_is_deployed(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let broken = world.project("Broken", &[PACKAGE, DRIZZLE, JOURNAL, ("drizzle/0000_orders.sql", "ALTER TABLE nowhere ADD COLUMN x int;")]).await;
    world.register_database(broken).await;
    let (_, status, url, error, _) = world.publish(broken).await;
    assert_eq!((status.as_str(), url), ("failed", None));
    assert!(error.unwrap().contains("drizzle/0000_orders.sql"));

    let moved = world.project("Moved", &[PACKAGE]).await;
    sqlx::query("INSERT INTO project_secrets (project_id, name) VALUES ($1, 'STRIPE_KEY')").bind(moved).execute(&pool).await.unwrap();
    let (_, status, _, error, _) = world.publish(moved).await;
    assert_eq!(status, "failed");
    assert!(error.unwrap().contains("STRIPE_KEY"), "it says which one to set again");
    assert!(world.cloud.lock().unwrap().patches.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_first_version_that_doesnt_work_isnt_left_online(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("First", &[PACKAGE]).await;
    world.cloud.lock().unwrap().refuses_to_start = true;
    let (_, status, url, error, _) = world.publish(project).await;
    assert_eq!((status.as_str(), url), ("failed", None));
    let error = error.unwrap();
    assert!(!error.contains("console.cloud.google.com") && !error.contains("nomi-prod"), "{error}");
    let failure: Value = sqlx::query_scalar("SELECT failure FROM project_publishes WHERE project_id = $1 ORDER BY created_at DESC LIMIT 1").bind(project).fetch_one(&pool).await.unwrap();
    assert_eq!(failure["tail"], json!(["Revision is not ready."]), "Google's reason, without the operator's links");
    assert_eq!(failure["runtime_logs"], json!(["listening", "order saved"]), "what the app printed while it started");
    assert!(world.cloud.lock().unwrap().log_filters.last().unwrap().contains("revision_name="), "only this version's");

    {
        let mut cloud = world.cloud.lock().unwrap();
        (cloud.refuses_to_start, cloud.live) = (false, 502);
    }
    let (_, status, url, _, manifest) = world.publish(project).await;
    assert_eq!((status.as_str(), url), ("failed", None));
    {
        let mut cloud = world.cloud.lock().unwrap();
        let service = manifest["cloud_run"]["service"].as_str().unwrap();
        assert_eq!(cloud.services[service]["ingress"], "INGRESS_TRAFFIC_NONE");
        cloud.live = 200;
    }
    assert!(world.routed().await.is_empty());
    let (_, status, url, error, _) = world.publish(project).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert!(url.is_some());
}

async fn drain(world: &World) -> nomi_server::app_cleanup::Pass {
    nomi_server::app_cleanup::drain(&world.pool, &world.state.http_client, &world.state.settings_key).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_deleted_projects_app_comes_down_even_when_google_was_out_of_reach(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Kopi Senja", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    world.register_database(project).await;
    let (_, status, _, error, manifest) = world.publish(project).await;
    assert_eq!((status.as_str(), error), ("succeeded", None));
    let service = manifest["cloud_run"]["service"].as_str().unwrap().to_string();
    // Stored after the publish, so no publish ever read it.
    world.call("PUT", &format!("/api/projects/{project}/secrets/LATER_KEY"), Some(json!({ "value": "later" }))).await;

    // The way closing an account does it: the row goes, and nobody calls the provider.
    sqlx::query("DELETE FROM projects WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    assert!(world.cloud.lock().unwrap().services.contains_key(&service));

    world.cloud.lock().unwrap().down = true;
    let pass = drain(&world).await;
    assert_eq!((pass.done, pass.failed), (0, 1));
    let (attempts, why): (i32, Option<String>) = sqlx::query_as("SELECT attempts, last_error FROM app_deletions WHERE project_id = $1").bind(project).fetch_one(&pool).await.unwrap();
    assert_eq!(attempts, 1);
    assert!(why.is_some());

    world.cloud.lock().unwrap().down = false;
    let pass = drain(&world).await;
    assert_eq!((pass.done, pass.failed), (0, 0), "it waits before it tries again");
    sqlx::query("UPDATE app_deletions SET retry_at = NULL").execute(&pool).await.unwrap();
    assert_eq!(drain(&world).await.done, 1);
    {
        let cloud = world.cloud.lock().unwrap();
        assert!(cloud.services.is_empty());
        assert!(cloud.secrets.is_empty(), "left behind: {:?}", cloud.secrets.keys());
        assert!(cloud.deleted.iter().any(|d| d.contains(&format!("nomi-{}", &project.simple().to_string()[..24]))), "{:?}", cloud.deleted);
    }
    assert!(world.routed().await.iter().any(|(verb, key, _)| verb == "DELETE" && *key == format!("app:{service}")));
    assert_eq!(drain(&world).await.done, 0, "nothing is taken down twice");

    // Nomi can't delete a database made by hand, so an operator is told until they say it's gone.
    let (status, now) = world.call("GET", "/api/admin/app-operations", None).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    assert_eq!(now["databases_to_delete"][0]["resources"], json!(["db-1"]));
    assert_eq!(now["cleanups"], json!([]));
    let gone = format!("/api/admin/app-operations/databases/{project}");
    assert_eq!(world.call("DELETE", &gone, None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(world.call("DELETE", &gone, None).await.0, StatusCode::NOT_FOUND);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM app_deletions").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn fly_and_cloudflare_apps_come_down_in_every_environment(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Lama", &[PACKAGE]).await;
    sqlx::query("UPDATE projects SET fly_app_name = 'nomi-lama', cf_script_name = 'lama' WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO project_publishes (project_id, environment, status, manifest, deploy_provider) VALUES ($1, 'staging', 'succeeded', '{}', 'fly')")
        .bind(project)
        .execute(&pool)
        .await
        .unwrap();
    let (status, said) = world.call("DELETE", &format!("/api/admin/projects/{project}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{said}");
    assert_eq!(drain(&world).await.done, 1);
    let deleted = world.cloud.lock().unwrap().deleted.clone();
    assert!(deleted.contains(&"fly:nomi-lama".to_string()) && deleted.contains(&"fly:nomi-lama-staging".to_string()), "{deleted:?}");
    let requests = world.cloudflare.received_requests().await.unwrap();
    assert!(requests.iter().any(|r| r.method.as_str() == "DELETE" && r.url.path().ends_with("/scripts/lama")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_that_was_never_published_leaves_nothing_to_clean(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Draf", &[PACKAGE]).await;
    sqlx::query("DELETE FROM projects WHERE id = $1").bind(project).execute(&pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM app_deletions").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_publish_cut_off_by_a_restart_is_closed_so_the_next_can_start(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Kopi", &[PACKAGE]).await;
    for (provider, age) in [("cloud_run", 31), ("fly", 5), ("shipyard", 90)] {
        sqlx::query(
            "INSERT INTO project_publishes (project_id, environment, status, manifest, deploy_provider, created_at) \
             VALUES ($1, 'production', 'running', '{}', $2, now() - make_interval(mins => $3))",
        )
        .bind(project)
        .bind(provider)
        .bind(age)
        .execute(&pool)
        .await
        .unwrap();
    }
    assert_eq!(nomi_server::app_cleanup::close_abandoned_publishes(&pool).await.unwrap(), 1);
    assert_eq!(nomi_server::app_cleanup::close_abandoned_publishes(&pool).await.unwrap(), 0);
    let rows: Vec<(String, String, bool, bool)> = sqlx::query_as(
        "SELECT deploy_provider, status, failure IS NOT NULL, finished_at IS NOT NULL FROM project_publishes ORDER BY deploy_provider",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let row = |provider: &str, status: &str, closed: bool| (provider.to_string(), status.to_string(), closed, closed);
    assert_eq!(rows, vec![row("cloud_run", "failed", true), row("fly", "running", false), row("shipyard", "running", false)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn cloud_run_publishing_stays_inside_the_operators_limits(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let limits = json!({ "values": { "gcp_max_apps": "1", "gcp_publishes_per_day": "2" } });
    let (status, said) = world.call("PUT", "/api/admin/configuration/hosting", Some(limits)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let first = world.project("Satu", &[PACKAGE]).await;
    let second = world.project("Dua", &[PACKAGE]).await;
    assert_eq!(world.publish(first).await.1, "succeeded");

    let publish = |project: Uuid| format!("/api/projects/{project}/deploy/publish");
    let (status, said) = world.call("POST", &publish(second), Some(json!({}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said.to_string().contains("no room for another app"), "{said}");
    let taken: Option<String> = sqlx::query_scalar("SELECT cloud_run_service FROM projects WHERE id = $1").bind(second).fetch_one(&pool).await.unwrap();
    assert_eq!(taken, None);

    assert_eq!(world.publish(first).await.1, "succeeded", "an app that is already there isn't a new one");
    let (status, said) = world.call("POST", &publish(first), Some(json!({}))).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{said}");

    let (_, now) = world.call("GET", "/api/admin/app-operations", None).await;
    assert_eq!(now["limits"], json!({ "max_apps": 1, "publishes_per_day": 2 }));
    assert_eq!(now["cloud_run_apps"], json!(1));
    assert_eq!(now["publishes"]["succeeded_today"], json!(2));
    assert_eq!(now["publishes"]["failed_today"], json!(0));
    assert_eq!(now["publishes"]["running"], json!(0));
    assert!(now["publishes"]["minutes_this_month"].is_i64());
    assert!(now["workspace_minutes_this_month"].is_i64());
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_a_project_in_admin_queues_its_shipyard_app_and_files(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let project = world.project("Lama", &[PACKAGE]).await;
    let org: String = sqlx::query_scalar("UPDATE projects SET shipyard_app = 'lama' WHERE id = $1 RETURNING org_id::text").bind(project).fetch_one(&pool).await.unwrap();
    let missing = Uuid::new_v4();
    assert_eq!(world.call("DELETE", &format!("/api/admin/projects/{missing}"), None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(world.call("DELETE", &format!("/api/admin/projects/{project}"), None).await.0, StatusCode::NO_CONTENT);
    let queued: Vec<(String, String, Option<String>)> = sqlx::query_as("SELECT kind, target, org_key FROM erasure_cleanups ORDER BY kind, target").fetch_all(&pool).await.unwrap();
    assert!(queued.contains(&("shipyard_app".to_string(), "lama".to_string(), Some(org))), "{queued:?}");
    for prefix in [project.to_string(), format!("publishes/{project}"), format!("artifacts/{project}")] {
        assert!(queued.iter().any(|(kind, target, _)| kind == "project_prefix" && target.trim_end_matches('/') == prefix), "{prefix} isn't in {queued:?}");
    }
}

/// Published apps and development can each have addresses of their own.
#[sqlx::test(migrations = "../../migrations")]
async fn published_apps_use_the_production_address_once_there_is_one(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let save = |values: Value| world.call("PUT", "/api/admin/configuration/sumopod", Some(json!({ "values": values })));
    let database = || async {
        let tested = world.call("POST", "/api/admin/configuration/hosting/test", Some(json!({ "values": {} }))).await.1;
        let found = tested["checks"].as_array().unwrap().iter().find(|one| one["part"] == "database").unwrap().clone();
        (found["ok"].as_bool().unwrap(), found["message"].as_str().unwrap().to_string())
    };

    // Development's answers and production's doesn't: production must not quietly use the other.
    let server = world.with_shared_database().await;
    assert!(database().await.0, "without one, it's the shared address");
    assert_eq!(save(json!({ "prod_direct_url": "postgres://a:hunter2@127.0.0.1:1/postgres" })).await.0, StatusCode::OK);
    let (ok, why) = database().await;
    assert!(!ok && why.contains("didn't answer"), "{why}");

    // And the other way around.
    let admin = server_url();
    assert_eq!(save(json!({ "prod_direct_url": admin.as_str(), "dev_direct_url": "postgres://a:b@127.0.0.1:1/postgres" })).await.0, StatusCode::OK);
    assert!(database().await.0);
    let app = world.project("Kopi", &[PACKAGE, DRIZZLE, JOURNAL, ORDERS]).await;
    let (_, status, _, error, _) = world.publish(app).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let made: reqwest::Url = world.cloud.lock().unwrap().secrets[&format!("nomi-{}-database-production", app.simple())][0].parse().unwrap();
    assert_eq!((made.host_str(), made.port()), (admin.host_str(), admin.port()));
    for what in ["DATABASE", "ROLE"] {
        sqlx::query(&format!("DROP {what} \"{}\"{}", made.username(), if what == "DATABASE" { " WITH (FORCE)" } else { "" })).execute(&server).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_production_address_that_cant_work_is_refused_when_its_saved(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let save = |values: Value| world.call("PUT", "/api/admin/configuration/sumopod", Some(json!({ "values": values })));
    for wrong in [json!({ "prod_direct_url": "db.sumopod.test:5432" }), json!({ "prod_direct_url": "mysql://u:hunter2@h/db" }), json!({ "prod_transaction_pooler_url": "postgres://u:hunter2@h:6543/db" })] {
        let (status, why) = save(wrong.clone()).await;
        assert!(status.is_client_error(), "{wrong}");
        assert!(!why.to_string().contains("hunter2"), "{why}");
    }
    let both = json!({ "prod_direct_url": "postgres://u:p@h/db", "prod_transaction_pooler_url": "postgres://u:p@h:6543/db" });
    assert_eq!(save(both).await.0, StatusCode::OK);
    assert_eq!(save(json!({ "prod_direct_url": "", "prod_transaction_pooler_url": "postgres://u:p2@h:6543/db" })).await.0, StatusCode::OK, "the direct one is saved already");
}

/// A host may let a login make databases but not logins, and every app needs a login of its own.
#[sqlx::test(migrations = "../../migrations")]
async fn a_login_is_told_exactly_which_right_it_lacks(pool: PgPool) {
    let world = World::new(pool.clone()).await;
    let server = world.with_shared_database().await;
    for (rights, lacks, has) in [("CREATEDB NOCREATEROLE", "CREATEROLE", "CREATEDB"), ("NOCREATEDB CREATEROLE", "CREATEDB", "CREATEROLE"), ("NOCREATEDB NOCREATEROLE", "CREATEDB CREATEROLE", "")] {
        let name = format!("nomi_test_{}", uuid::Uuid::new_v4().simple());
        sqlx::query(&format!("CREATE ROLE {name} LOGIN {rights} PASSWORD 'pw'")).execute(&server).await.unwrap();
        let mut address = server_url();
        address.set_username(&name).unwrap();
        address.set_password(Some("pw")).unwrap();
        world.call("PUT", "/api/admin/configuration/sumopod", Some(json!({ "values": { "prod_direct_url": address.as_str() } }))).await;
        let tested = world.call("POST", "/api/admin/configuration/hosting/test", Some(json!({ "values": {} }))).await.1;
        let why = tested["checks"].as_array().unwrap().iter().find(|one| one["part"] == "database").unwrap()["message"].as_str().unwrap().to_string();
        sqlx::query(&format!("DROP ROLE {name}")).execute(&server).await.unwrap();
        assert!(why.contains(&format!("ALTER ROLE \"{name}\" {lacks};")), "{why}");
        assert!(has.is_empty() || !why.contains(has), "{why}");
    }
}
