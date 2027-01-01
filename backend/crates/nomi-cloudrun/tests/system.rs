//! What Nomi keeps at Google for itself: its own services, and the builds it runs there.

use std::time::Duration;

use nomi_cloudrun::{in_cloud, BuildEnd, BuildSpec, BuildStep, CloudRunClient, CloudRunConfig, ContainerSpec, ServiceAccountKey, SystemSpec};
use serde_json::{json, Value};
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BUILDS: &str = "/v1/projects/nomi-prod/locations/asia-southeast2/builds";

fn config(server: &MockServer) -> CloudRunConfig {
    let key = json!({
        "type": "service_account",
        "project_id": "nomi-prod",
        "private_key": nomi_test_support::rsa_private_key_pem(),
        "client_email": "deployer@nomi-prod.iam.gserviceaccount.com",
        "token_uri": format!("{}/token", server.uri()),
    });
    let mut config = CloudRunConfig::new(ServiceAccountKey::parse(&key.to_string()).unwrap(), "asia-southeast2", "asia-southeast2-docker.pkg.dev/nomi-prod/shipyard")
        .with_api_base(server.uri())
        .with_poll(Duration::from_millis(5), Duration::from_millis(400));
    config.network = Some("default".into());
    config
}

async fn signed_in() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/token")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "access_token": "t" }))).mount(&server).await;
    server
}

async fn sent(server: &MockServer, verb: &str) -> Vec<Value> {
    let seen = server.received_requests().await.unwrap();
    seen.iter().filter(|r| r.method.as_str() == verb && r.url.path() != "/token").map(|r| serde_json::from_slice(&r.body).unwrap_or(Value::Null)).collect()
}

#[tokio::test]
async fn a_service_of_nomis_own_stays_on_and_starts_its_parts_in_order() {
    let server = signed_in().await;
    Mock::given(method("PATCH"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "op", "done": true, "response": { "uri": "https://relay.a.run.app" } })))
        .mount(&server)
        .await;
    let config = config(&server);
    let http = reqwest::Client::new();
    let part = |name: &str, port: Option<u16>, after: &[&str]| ContainerSpec {
        name: name.into(),
        image: format!("docker.io/nomi/{name}:1"),
        port,
        ready_at: port.map(|_| "/health".to_string()),
        env: [("MODE".to_string(), name.to_string())].into(),
        secrets: Default::default(),
        after: after.iter().map(|s| s.to_string()).collect(),
    };
    let spec = SystemSpec {
        service: "nomi-relay".into(),
        identity: "nomi-relay@nomi-prod.iam.gserviceaccount.com".into(),
        containers: vec![part("relay", Some(8080), &[]), part("postgrest", None, &["relay"])],
        always_on: true,
        private_network: true,
        memory_mb: 512,
    };
    let client = CloudRunClient::new(&http, &config);
    assert_eq!(client.deploy_system(&spec).await.unwrap().uri, "https://relay.a.run.app");
    client.deploy_system(&SystemSpec { always_on: false, private_network: false, ..spec }).await.unwrap();

    let bodies = sent(&server, "PATCH").await;
    let template = &bodies[0]["template"];
    assert_eq!(template["scaling"], json!({ "minInstanceCount": 1, "maxInstanceCount": 1 }));
    assert_eq!(template["timeout"], "3600s", "live updates hold a request open");
    assert_eq!(template["maxInstanceRequestConcurrency"], 1000);
    assert_eq!(template["vpcAccess"], json!({ "networkInterfaces": [{ "network": "default" }], "egress": "PRIVATE_RANGES_ONLY" }));
    let (relay, postgrest) = (&template["containers"][0], &template["containers"][1]);
    assert_eq!(relay["ports"], json!([{ "containerPort": 8080 }]));
    assert_eq!(relay["startupProbe"]["httpGet"], json!({ "path": "/health", "port": 8080 }));
    assert_eq!(relay["resources"]["cpuIdle"], false);
    assert_eq!((&postgrest["dependsOn"], postgrest.get("ports")), (&json!(["relay"]), None));

    let asleep = &bodies[1]["template"];
    assert_eq!(asleep["scaling"], json!({ "minInstanceCount": 0, "maxInstanceCount": 1 }));
    assert_eq!(asleep["containers"][0]["resources"]["cpuIdle"], true);
    assert!(asleep.get("vpcAccess").is_none(), "what runs people's code doesn't see the private network");
}

#[test]
fn an_image_is_read_where_cloud_run_can_reach_it() {
    let repository = "asia-southeast2-docker.pkg.dev/nomi-prod/shipyard";
    assert_eq!(in_cloud(repository, "registry.nomi.build/nomi/relay:0.1.6"), format!("{repository}/nomi/relay:0.1.6"));
    for (given, kept) in [
        ("postgrest/postgrest:v12.2.3", "docker.io/postgrest/postgrest:v12.2.3"),
        ("docker.io/postgrest/postgrest:v12.2.3", "docker.io/postgrest/postgrest:v12.2.3"),
        ("asia-docker.pkg.dev/p/r/relay:1", "asia-docker.pkg.dev/p/r/relay:1"),
    ] {
        assert_eq!(in_cloud(repository, given), kept);
    }
}

fn build() -> BuildSpec {
    BuildSpec {
        region: None,
        identity: "nomi-builder@nomi-prod.iam.gserviceaccount.com".into(),
        timeout: Duration::from_secs(600),
        steps: vec![
            BuildStep { image: "node:22".into(), script: "curl \"$SOURCE\"".into(), env: vec![("SOURCE".into(), "https://x/y?a=%2F".into())] },
            BuildStep { image: "node:22".into(), script: "npm ci".into(), env: vec![] },
        ],
    }
}

async fn builder(ends: Value) -> MockServer {
    let server = signed_in().await;
    Mock::given(method("POST")).and(path(BUILDS)).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "metadata": { "build": { "id": "b1" } } }))).mount(&server).await;
    Mock::given(method("GET")).and(path(format!("{BUILDS}/b1"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "status": "WORKING" }))).up_to_n_times(1).mount(&server).await;
    Mock::given(method("GET")).and(path(format!("{BUILDS}/b1"))).respond_with(ResponseTemplate::new(200).set_body_json(ends)).mount(&server).await;
    Mock::given(method("POST")).and(path_regex(":cancel$")).respond_with(ResponseTemplate::new(200).set_body_json(json!({}))).mount(&server).await;
    server
}

#[tokio::test]
async fn a_build_runs_as_an_identity_of_its_own_and_says_how_it_ended() {
    let http = reqwest::Client::new();
    for (answer, end) in [
        (json!({ "status": "SUCCESS" }), BuildEnd::Done),
        (json!({ "status": "FAILURE", "failureInfo": { "detail": "step 1 failed" } }), BuildEnd::Failed("step 1 failed".into())),
        (json!({ "status": "TIMEOUT" }), BuildEnd::TookTooLong),
        (json!({ "status": "EXPIRED" }), BuildEnd::NeverRan("EXPIRED".into())),
        (json!({ "status": "INTERNAL_ERROR" }), BuildEnd::NeverRan("INTERNAL_ERROR".into())),
    ] {
        let server = builder(answer).await;
        let config = config(&server);
        assert_eq!(CloudRunClient::new(&http, &config).run_build(&build()).await.unwrap(), end);
        let body = &sent(&server, "POST").await[0];
        assert_eq!(body["serviceAccount"], "projects/nomi-prod/serviceAccounts/nomi-builder@nomi-prod.iam.gserviceaccount.com");
        assert_eq!(body["options"]["logging"], "CLOUD_LOGGING_ONLY");
        assert_eq!(body["timeout"], "600s");
        assert_eq!(body["steps"][0], json!({ "name": "node:22", "script": "curl \"$SOURCE\"", "env": ["SOURCE=https://x/y?a=%2F"] }));
    }
}

#[tokio::test]
async fn a_build_nobody_waits_for_any_more_is_cancelled() {
    let server = builder(json!({ "status": "WORKING" })).await;
    let config = config(&server);
    let mut spec = build();
    spec.timeout = Duration::ZERO;
    let http = reqwest::Client::new();
    assert_eq!(CloudRunClient::new(&http, &config).run_build(&spec).await.unwrap(), BuildEnd::TookTooLong);
    let seen = server.received_requests().await.unwrap();
    assert!(seen.iter().any(|r| r.url.path() == format!("{BUILDS}/b1:cancel")));
}

#[tokio::test]
async fn a_secret_can_be_read_back_and_one_never_kept_is_none() {
    let server = signed_in().await;
    let at = |id: &str| format!("/v1/projects/nomi-prod/secrets/{id}/versions/latest:access");
    Mock::given(method("GET")).and(path(at("kept"))).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "payload": { "data": "a29waQ==" } }))).mount(&server).await;
    Mock::given(method("GET")).and(path(at("gone"))).respond_with(ResponseTemplate::new(404).set_body_json(json!({}))).mount(&server).await;
    let config = config(&server);
    let http = reqwest::Client::new();
    let client = CloudRunClient::new(&http, &config);
    assert_eq!(client.secret_value("kept").await.unwrap().as_deref(), Some("kopi"));
    assert_eq!(client.secret_value("gone").await.unwrap(), None);
}
