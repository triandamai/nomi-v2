//! What Nomi asks Google Cloud for, against a stand-in for its APIs.

use std::time::Duration;

use nomi_cloudrun::{image_path, CloudRunClient, CloudRunConfig, CloudRunError, ServiceAccountKey, ServiceSpec, Traffic};
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, body_string_contains, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SERVICE: &str = "/v2/projects/nomi-prod/locations/asia-southeast2/services/kopi-1a2b3c4d";
const OPERATION: &str = "projects/nomi-prod/locations/asia-southeast2/operations/op-1";

fn key_json(server: &MockServer) -> String {
    json!({
        "type": "service_account",
        "project_id": "nomi-prod",
        "private_key_id": "kid-1",
        "private_key": nomi_test_support::rsa_private_key_pem(),
        "client_email": "deployer@nomi-prod.iam.gserviceaccount.com",
        "token_uri": format!("{}/token", server.uri()),
    })
    .to_string()
}

fn config(server: &MockServer) -> CloudRunConfig {
    let key = ServiceAccountKey::parse(&key_json(server)).unwrap();
    CloudRunConfig::new(key, "asia-southeast2", "asia-southeast2-docker.pkg.dev/nomi-prod/shipyard")
        .with_api_base(server.uri())
        .with_poll(Duration::from_millis(5), Duration::from_millis(400))
}

async fn signed_in() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "access_token": "ya29.secret-token", "expires_in": 3600, "token_type": "Bearer" })))
        .expect(1)
        .mount(&server)
        .await;
    server
}

fn spec() -> ServiceSpec {
    ServiceSpec {
        service: "kopi-1a2b3c4d".into(),
        revision: "kopi-1a2b3c4d-0f0f0f0f0f0f".into(),
        image: format!("asia-southeast2-docker.pkg.dev/nomi-prod/shipyard/nomi/apps@sha256:{}", "a".repeat(64)),
        identity: "nomi-app@nomi-prod.iam.gserviceaccount.com".into(),
        env: [("NODE_ENV".to_string(), "production".to_string())].into(),
        secrets: [("DATABASE_URL".to_string(), ("nomi-db".to_string(), "7".to_string()))].into(),
        labels: [("nomi-project".to_string(), "p1".to_string())].into(),
        serving: Some("kopi-1a2b3c4d-old".into()),
    }
}

async fn requests_to(server: &MockServer, verb: &str, at: &str) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method.as_str() == verb && r.url.path() == at)
        .map(|r| serde_json::from_slice(&r.body).unwrap_or(Value::Null))
        .collect()
}

#[tokio::test]
async fn a_new_revision_waits_beside_the_one_serving() {
    let server = signed_in().await;
    Mock::given(method("PATCH"))
        .and(path(SERVICE))
        .and(query_param("allowMissing", "true"))
        .and(header("authorization", "Bearer ya29.secret-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v2/{OPERATION}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": false })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v2/{OPERATION}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": true, "response": {
            "uri": "https://kopi.a.run.app",
            "latestReadyRevision": "projects/nomi-prod/locations/asia-southeast2/services/kopi-1a2b3c4d/revisions/kopi-1a2b3c4d-0f0f0f0f0f0f",
        } })))
        .mount(&server)
        .await;

    let (http, config) = (reqwest::Client::new(), config(&server));
    let service = CloudRunClient::new(&http, &config).deploy(&spec()).await.unwrap();
    assert_eq!(service.ready_revision(), Some("kopi-1a2b3c4d-0f0f0f0f0f0f"));
    assert_eq!(service.uri, "https://kopi.a.run.app");

    let sent = &requests_to(&server, "PATCH", SERVICE).await[0];
    assert_eq!(sent["traffic"], json!([{ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": "kopi-1a2b3c4d-old", "percent": 100 }]));
    assert_eq!(sent["ingress"], "INGRESS_TRAFFIC_ALL");
    assert_eq!(sent["invokerIamDisabled"], true, "the app's visitors have no Google account");
    let template = &sent["template"];
    assert_eq!(template["revision"], "kopi-1a2b3c4d-0f0f0f0f0f0f");
    assert_eq!(template["serviceAccount"], "nomi-app@nomi-prod.iam.gserviceaccount.com");
    assert_eq!(template["scaling"], json!({ "minInstanceCount": 0, "maxInstanceCount": 3 }));
    let container = &template["containers"][0];
    assert!(container["image"].as_str().unwrap().contains("@sha256:"));
    assert_eq!(container["resources"], json!({ "limits": { "cpu": "1", "memory": "512Mi" }, "cpuIdle": true }));
    assert_eq!(
        container["env"],
        json!([
            { "name": "NODE_ENV", "value": "production" },
            { "name": "DATABASE_URL", "valueSource": { "secretKeyRef": { "secret": "nomi-db", "version": "7" } } },
        ])
    );
}

#[tokio::test]
async fn a_first_revision_takes_the_traffic_itself() {
    let server = signed_in().await;
    Mock::given(method("PATCH")).and(path(SERVICE)).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": true, "response": {} }))).mount(&server).await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    CloudRunClient::new(&http, &config).deploy(&ServiceSpec { serving: None, ..spec() }).await.unwrap();
    let sent = &requests_to(&server, "PATCH", SERVICE).await[0];
    assert_eq!(sent["traffic"], json!([{ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_LATEST", "percent": 100 }]));
}

#[tokio::test]
async fn only_an_image_named_by_its_digest_is_deployed() {
    let server = MockServer::start().await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let tagged = ServiceSpec { image: "asia-southeast2-docker.pkg.dev/nomi-prod/shipyard/nomi/apps:latest".into(), ..spec() };
    let refused = CloudRunClient::new(&http, &config).deploy(&tagged).await.unwrap_err();
    assert!(matches!(refused, CloudRunError::Rejected(_)), "{refused:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_revision_that_never_gets_ready_says_why_and_a_stuck_one_gives_up() {
    let server = signed_in().await;
    Mock::given(method("PATCH")).and(path(SERVICE)).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION }))).mount(&server).await;
    Mock::given(method("GET"))
        .and(path(format!("/v2/{OPERATION}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": true, "error": { "code": 9, "message": "The container failed to start and listen on the port." } })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path(format!("/v2/{OPERATION}"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION }))).mount(&server).await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let client = CloudRunClient::new(&http, &config);
    let failed = client.deploy(&spec()).await.unwrap_err();
    assert!(matches!(&failed, CloudRunError::Rejected(why) if why.contains("failed to start")), "{failed:?}");
    assert!(matches!(client.deploy(&spec()).await.unwrap_err(), CloudRunError::TimedOut));
}

#[tokio::test]
async fn traffic_moves_to_a_named_revision_without_a_new_one() {
    let server = signed_in().await;
    Mock::given(method("PATCH"))
        .and(path(SERVICE))
        .and(query_param("updateMask", "traffic,ingress"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": true, "response": {
            "uri": "https://kopi.a.run.app",
            "trafficStatuses": [{ "revision": "new", "tag": "check", "uri": "https://check---kopi.a.run.app" }],
        } })))
        .mount(&server)
        .await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let client = CloudRunClient::new(&http, &config);
    let checking = client.set_traffic("kopi-1a2b3c4d", &[Traffic::serve("old"), Traffic::check("new")]).await.unwrap();
    assert_eq!(checking.check_uri(), Some("https://check---kopi.a.run.app"));
    client.set_traffic("kopi-1a2b3c4d", &[Traffic::serve("new")]).await.unwrap();
    let sent = requests_to(&server, "PATCH", SERVICE).await;
    assert_eq!(
        sent[0]["traffic"],
        json!([
            { "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": "old", "percent": 100 },
            { "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": "new", "percent": 0, "tag": "check" },
        ])
    );
    assert_eq!(sent[1]["traffic"].as_array().unwrap().len(), 1);
    assert_eq!(sent[1]["ingress"], "INGRESS_TRAFFIC_ALL", "going live again undoes taking it offline");
    assert!(sent.iter().all(|s| s.get("template").is_none()));
}

#[tokio::test]
async fn a_service_reports_what_serves_and_closing_it_keeps_it() {
    let server = signed_in().await;
    Mock::given(method("GET"))
        .and(path(SERVICE))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "uri": "https://kopi.a.run.app",
            "latestReadyRevision": "projects/p/locations/l/services/s/revisions/r2",
            "ingress": "INGRESS_TRAFFIC_ALL",
            "traffic": [{ "type": "TRAFFIC_TARGET_ALLOCATION_TYPE_REVISION", "revision": "r1", "percent": 100 }],
            "terminalCondition": { "state": "CONDITION_SUCCEEDED" },
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path(SERVICE)).respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": { "code": 404, "message": "not found" } }))).mount(&server).await;
    Mock::given(method("PATCH")).and(path(SERVICE)).and(query_param("updateMask", "ingress")).and(body_partial_json(json!({ "ingress": "INGRESS_TRAFFIC_NONE" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": OPERATION, "done": true, "response": {} })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE")).and(path(SERVICE)).respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "gone" } }))).expect(1).mount(&server).await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let client = CloudRunClient::new(&http, &config);
    let service = client.service("kopi-1a2b3c4d").await.unwrap().unwrap();
    assert_eq!(service.serving_revision(), Some("r1"), "the pinned one, not the newest");
    assert_eq!(service.status(), "running");
    assert!(client.service("kopi-1a2b3c4d").await.unwrap().is_none());
    client.close("kopi-1a2b3c4d").await.unwrap();
    client.delete_service("kopi-1a2b3c4d").await.expect("deleting it twice is fine");
}

#[tokio::test]
async fn a_secret_is_kept_by_google_and_read_by_its_own_app_only() {
    let server = signed_in().await;
    let secrets = "/v1/projects/nomi-prod/secrets";
    Mock::given(method("POST")).and(path(secrets)).and(query_param("secretId", "nomi-p1-STRIPE_KEY"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({ "error": { "code": 409, "message": "already exists" } })))
        .expect(1)
        .mount(&server)
        .await;
    let secret = format!("{secrets}/nomi-p1-STRIPE_KEY");
    Mock::given(method("GET")).and(path(secret.clone())).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "annotations": { "nomi-mark": "mark-0" } }))).up_to_n_times(1).mount(&server).await;
    Mock::given(method("GET")).and(path(secret.clone())).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "annotations": { "nomi-mark": "mark-1" } }))).mount(&server).await;
    Mock::given(method("PATCH")).and(path(secret)).and(query_param("updateMask", "annotations")).and(body_partial_json(json!({ "annotations": { "nomi-mark": "mark-1" } })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let reader = json!({ "policy": { "bindings": [{ "role": "roles/secretmanager.secretAccessor", "members": ["serviceAccount:nomi-app@nomi-prod.iam.gserviceaccount.com"] }] } });
    let policy = format!("{secrets}/nomi-p1-STRIPE_KEY:setIamPolicy");
    Mock::given(method("POST")).and(path(policy.clone())).respond_with(ResponseTemplate::new(400).set_body_json(json!({ "error": { "message": "Service account does not exist." } }))).up_to_n_times(1).mount(&server).await;
    Mock::given(method("POST")).and(path(policy)).and(body_partial_json(reader)).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).expect(1).mount(&server).await;
    Mock::given(method("POST")).and(path(format!("{secrets}/nomi-p1-STRIPE_KEY:addVersion"))).and(body_partial_json(json!({ "payload": { "data": "c2tfbGl2ZQ==" } })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "projects/9/secrets/nomi-p1-STRIPE_KEY/versions/4", "state": "ENABLED" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path(format!("{secrets}/nomi-p1-STRIPE_KEY/versions/latest"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "projects/9/secrets/nomi-p1-STRIPE_KEY/versions/4", "state": "ENABLED" }))).mount(&server).await;
    Mock::given(method("GET")).and(path(format!("{secrets}/nomi-p1-NEVER_SET/versions/latest"))).respond_with(ResponseTemplate::new(404)).mount(&server).await;
    Mock::given(method("DELETE")).and(path(format!("{secrets}/nomi-p1-STRIPE_KEY"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).expect(1).mount(&server).await;

    let (http, config) = (reqwest::Client::new(), config(&server));
    let client = CloudRunClient::new(&http, &config);
    for _ in 0..2 {
        let version = client.put_secret("nomi-p1-STRIPE_KEY", "sk_live", "nomi-app@nomi-prod.iam.gserviceaccount.com", "mark-1").await.unwrap();
        assert_eq!(version, "4", "the same value isn't stored twice");
    }
    assert_eq!(client.secret_version("nomi-p1-STRIPE_KEY").await.unwrap().as_deref(), Some("4"));
    assert_eq!(client.secret_version("nomi-p1-NEVER_SET").await.unwrap(), None);
    client.delete_secret("nomi-p1-STRIPE_KEY").await.unwrap();
}

#[tokio::test]
async fn each_app_gets_an_identity_once() {
    let server = signed_in().await;
    let accounts = "/v1/projects/nomi-prod/serviceAccounts";
    Mock::given(method("POST")).and(path(accounts)).and(body_partial_json(json!({ "accountId": "nomi-1a2b3c4d" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "email": "nomi-1a2b3c4d@nomi-prod.iam.gserviceaccount.com" })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).and(path(accounts)).respond_with(ResponseTemplate::new(409).set_body_json(json!({ "error": { "message": "exists" } }))).mount(&server).await;
    Mock::given(method("DELETE")).and(path(format!("{accounts}/nomi-1a2b3c4d@nomi-prod.iam.gserviceaccount.com"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).expect(1).mount(&server).await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let client = CloudRunClient::new(&http, &config);
    for _ in 0..2 {
        assert_eq!(client.ensure_identity("nomi-1a2b3c4d", "Kopi").await.unwrap(), "nomi-1a2b3c4d@nomi-prod.iam.gserviceaccount.com");
    }
    client.delete_identity("nomi-1a2b3c4d").await.unwrap();
}

#[tokio::test]
async fn errors_and_debug_output_never_carry_a_credential() {
    let server = signed_in().await;
    Mock::given(method("GET")).and(path(SERVICE)).respond_with(ResponseTemplate::new(403).set_body_json(json!({ "error": { "code": 403, "message": "Permission denied for ya29.secret-token" } }))).mount(&server).await;
    let (http, config) = (reqwest::Client::new(), config(&server));
    let refused = CloudRunClient::new(&http, &config).service("kopi-1a2b3c4d").await.unwrap_err();
    assert!(matches!(refused, CloudRunError::Unauthorized(_)));
    assert!(!format!("{refused} {refused:?} {config:?}").contains("ya29"));
    assert!(!format!("{config:?}").contains("PRIVATE KEY"));
}

#[test]
fn a_key_that_isnt_a_service_accounts_is_refused_without_repeating_it() {
    for bad in ["", "not json", r#"{"type":"authorized_user","client_email":"a@b.c","private_key":"SECRET"}"#, r#"{"type":"service_account","project_id":"p"}"#] {
        let refused = ServiceAccountKey::parse(bad).unwrap_err();
        assert!(!refused.to_string().contains("SECRET"));
    }
}

#[test]
fn shipyards_image_is_read_through_googles_copy_of_the_registry() {
    let digest = format!("sha256:{}", "b".repeat(64));
    assert_eq!(
        image_path("asia-southeast2-docker.pkg.dev/nomi-prod/shipyard/", &format!("registry.shipyard.example/nomi/apps@{digest}")).unwrap(),
        format!("asia-southeast2-docker.pkg.dev/nomi-prod/shipyard/nomi/apps@{digest}")
    );
    assert!(image_path("repo", "registry.example/nomi/apps:latest").is_none());
}

#[tokio::test]
async fn what_an_app_printed_reads_oldest_first() {
    let server = signed_in().await;
    Mock::given(method("POST"))
        .and(path("/v2/entries:list"))
        .and(body_partial_json(json!({ "resourceNames": ["projects/nomi-prod"], "orderBy": "timestamp desc", "pageSize": 1000 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "entries": [
            { "timestamp": "2026-12-25T08:00:03Z", "httpRequest": { "requestMethod": "GET", "requestUrl": "https://kopi.run.app/", "status": 200 } },
            { "timestamp": "2026-12-25T08:00:02Z", "jsonPayload": { "message": "order saved" } },
            { "timestamp": "2026-12-25T08:00:01Z", "textPayload": "listening on 8080\n" },
            { "timestamp": "2026-12-25T08:00:00Z", "protoPayload": { "methodName": "CreateService" } },
        ] })))
        .mount(&server)
        .await;
    let config = config(&server);
    let http = reqwest::Client::new();
    let lines = CloudRunClient::new(&http, &config).logs("kopi-1a2b3c4d", 5000, Some("2026-12-25T07:00:00Z")).await.unwrap();
    assert_eq!(lines, ["listening on 8080", "order saved", "GET https://kopi.run.app/ 200"]);
    let asked = requests_to(&server, "POST", "/v2/entries:list").await;
    let filter = asked[0]["filter"].as_str().unwrap();
    for part in ["resource.labels.service_name=\"kopi-1a2b3c4d\"", "resource.labels.location=\"asia-southeast2\"", "timestamp>=\"2026-12-25T07:00:00Z\""] {
        assert!(filter.contains(part), "{filter}");
    }
}

#[tokio::test]
async fn an_app_that_printed_nothing_has_no_lines() {
    let server = signed_in().await;
    Mock::given(path("/v2/entries:list")).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).mount(&server).await;
    let config = config(&server);
    let http = reqwest::Client::new();
    assert!(CloudRunClient::new(&http, &config).logs("kopi-1a2b3c4d", 10, None).await.unwrap().is_empty());
}
