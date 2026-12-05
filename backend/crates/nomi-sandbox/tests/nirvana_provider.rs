use std::collections::BTreeMap;
use std::time::Duration;

use nomi_sandbox::nirvana::{NirvanaConfig, NirvanaProvider, CLIENT_USER_AGENT, EXECD_PORT, IDEMPOTENCY_LABEL, VM_EXTENSION};
use nomi_sandbox::{CreateSpec, ProcessHandle, ResumeSpec, SandboxError, SandboxId, SandboxProvider, SandboxState, Size, Ttl};
use serde_json::json;
use wiremock::matchers::{body_partial_json, body_string_contains, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "nvn_secretkey123";
const VM: &str = "vm-budi-1";
const SANDBOX: &str = "sbx-7k2m9p4q";
const PROJECT: &str = "c1a7b9e0-5d2f-4e63-9a41-0b8c2d7e6f15";
const IDEMPOTENCY_KEY: &str = "nomi-project-c1a7b9e0-5d2f-4e63-9a41-0b8c2d7e6f15-0";
const INGRESS_HEADER: &str = "opensandbox-ingress-to";

fn provider(server: &MockServer) -> NirvanaProvider {
    NirvanaProvider::new(
        NirvanaConfig {
            base_url: server.uri(),
            api_key: KEY.to_string(),
            sandbox_vm_id: VM.to_string(),
            image: "node:22-bookworm".to_string(),
        },
        reqwest::Client::new(),
    )
}

fn sid() -> SandboxId {
    SandboxId(SANDBOX.to_string())
}

fn spec() -> CreateSpec {
    CreateSpec {
        size: Size::Default,
        ttl: Ttl::Seconds(1800),
        from_snapshot: None,
        idempotency_key: IDEMPOTENCY_KEY.to_string(),
        labels: BTreeMap::from([("nomi-project".to_string(), PROJECT.to_string())]),
    }
}

fn sandbox(state: &str) -> serde_json::Value {
    json!({
        "id": SANDBOX,
        "status": {"state": state},
        "metadata": {"nomi-project": PROJECT, IDEMPOTENCY_LABEL: IDEMPOTENCY_KEY},
        "extensions": {VM_EXTENSION: VM, "nirvana.region": "us-sva-2"},
        "createdAt": "2026-01-01T00:00:00Z"
    })
}

async fn empty_list(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/sandboxes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": [], "pagination": {"page": 1, "pageSize": 100}})))
        .mount(server)
        .await;
}

async fn execd_route(server: &MockServer, headers: serde_json::Value) {
    Mock::given(method("GET"))
        .and(path(format!("/sandboxes/{SANDBOX}/endpoints/{EXECD_PORT}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "endpoint": format!("{}/execd", server.uri()),
            "headers": headers
        })))
        .mount(server)
        .await;
}

#[tokio::test]
async fn create_sends_the_vm_image_limits_and_labels() {
    let server = MockServer::start().await;
    empty_list(&server).await;
    Mock::given(method("POST"))
        .and(path("/sandboxes"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .and(header("user-agent", CLIENT_USER_AGENT))
        .and(body_partial_json(json!({
            "image": {"uri": "node:22-bookworm"},
            "resourceLimits": {"cpu": "1", "memory": "2Gi"},
            "timeout": 1800,
            "metadata": {"nomi-project": PROJECT, IDEMPOTENCY_LABEL: IDEMPOTENCY_KEY},
            "extensions": {VM_EXTENSION: VM}
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(sandbox("Pending")))
        .expect(1)
        .mount(&server)
        .await;

    let info = provider(&server).create(spec()).await.unwrap();

    assert_eq!(info.id, sid());
    assert_eq!(info.state, SandboxState::Starting);
    assert_eq!(info.labels.get("nomi-project").map(String::as_str), Some(PROJECT));
}

#[tokio::test]
async fn create_hands_back_the_sandbox_a_retried_key_already_made() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/sandboxes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": [sandbox("Running")]})))
        .mount(&server)
        .await;
    Mock::given(method("POST")).and(path("/sandboxes")).respond_with(ResponseTemplate::new(202)).expect(0).mount(&server).await;

    let info = provider(&server).create(spec()).await.unwrap();

    assert_eq!(info.id, sid());
    assert_eq!(info.state, SandboxState::Running);
}

#[tokio::test]
async fn list_keeps_only_sandboxes_on_the_configured_vm() {
    let server = MockServer::start().await;
    let mut elsewhere = sandbox("Running");
    elsewhere["id"] = json!("sbx-other");
    elsewhere["extensions"] = json!({VM_EXTENSION: "vm-someone-else"});
    Mock::given(method("GET"))
        .and(path("/sandboxes"))
        .and(query_param("page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": [sandbox("Running"), elsewhere]})))
        .mount(&server)
        .await;

    let all = provider(&server).list().await.unwrap();

    assert_eq!(all.iter().map(|s| s.id.0.as_str()).collect::<Vec<_>>(), vec![SANDBOX]);
}

#[tokio::test]
async fn states_map_onto_nomis() {
    for (state, want) in [("Terminated", SandboxState::Gone), ("Failed", SandboxState::Error), ("Running", SandboxState::Running)] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/sandboxes/{SANDBOX}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(sandbox(state)))
            .mount(&server)
            .await;
        assert_eq!(provider(&server).get(&sid()).await.unwrap().state, want, "{state}");
    }
}

#[tokio::test]
async fn errors_are_sorted_and_never_carry_the_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/sandboxes/{SANDBOX}")))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"code": "SANDBOX_NOT_FOUND", "message": "gone"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/sandboxes"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({"code": "INVALID_SANDBOX_REQUEST", "message": format!("bad key {KEY}")})))
        .mount(&server)
        .await;
    empty_list(&server).await;
    let p = provider(&server);

    assert_eq!(p.get(&sid()).await, Err(SandboxError::NotFound));
    match p.create(spec()).await {
        Err(SandboxError::Refused(m)) => assert!(!m.contains(KEY) && m.contains("INVALID_SANDBOX_REQUEST"), "{m}"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn stop_deletes_and_a_missing_sandbox_counts_as_stopped() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path(format!("/sandboxes/{SANDBOX}")))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    assert_eq!(provider(&server).stop(&sid(), false).await, Ok(()));
}

#[tokio::test]
async fn resume_asks_for_a_fresh_sandbox() {
    let server = MockServer::start().await;
    assert_eq!(provider(&server).resume(&sid(), ResumeSpec::default()).await, Err(SandboxError::SnapshotExpired));
}

#[tokio::test]
async fn exec_runs_through_execd_with_the_endpoint_headers() {
    let server = MockServer::start().await;
    execd_route(&server, json!({"OpenSandbox-Ingress-To": "sbx-44772-tok"})).await;
    Mock::given(method("POST"))
        .and(path("/execd/command"))
        .and(header(INGRESS_HEADER, "sbx-44772-tok"))
        .and(body_partial_json(json!({"command": "npm -v", "timeout": 30000})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            "data: {\"type\":\"init\",\"text\":\"c1\"}\n\ndata: {\"type\":\"stdout\",\"text\":\"10.9.0\\n\"}\n\ndata: {\"type\":\"execution_complete\"}\n\n",
            "text/event-stream",
        ))
        .expect(2)
        .mount(&server)
        .await;
    let p = provider(&server);

    let out = p.exec(&sid(), "npm -v", Duration::from_secs(30)).await.unwrap();
    p.exec(&sid(), "npm -v", Duration::from_secs(30)).await.unwrap();

    assert_eq!(out.exit_code, Some(0));
    assert_eq!(out.stdout, "10.9.0\n");
    let endpoint_calls = server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.url.path().ends_with(&format!("/endpoints/{EXECD_PORT}")))
        .count();
    assert_eq!(endpoint_calls, 1);
}

#[tokio::test]
async fn background_commands_report_status_and_logs_from_a_cursor() {
    let server = MockServer::start().await;
    execd_route(&server, json!({})).await;
    Mock::given(method("POST"))
        .and(path("/execd/command"))
        .and(body_partial_json(json!({"background": true})))
        .respond_with(ResponseTemplate::new(200).set_body_raw("data: {\"type\":\"init\",\"text\":\"cmd-9\"}\n\n", "text/event-stream"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/execd/command/status/cmd-9"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "cmd-9", "running": false, "exit_code": 1})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/execd/command/cmd-9/logs"))
        .and(query_param("cursor", "4"))
        .respond_with(ResponseTemplate::new(200).insert_header("EXECD-COMMANDS-TAIL-CURSOR", "11").set_body_string("ready\n"))
        .mount(&server)
        .await;
    let p = provider(&server);

    let handle = p.exec_detached(&sid(), "npm run dev").await.unwrap();
    let status = p.process_status(&sid(), &handle, 4, 0).await.unwrap();

    assert_eq!(handle, ProcessHandle { process_id: "cmd-9".to_string() });
    assert!(!status.running);
    assert_eq!(status.exit_code, Some(1));
    assert_eq!(status.stdout, "ready\n");
    assert_eq!(status.stdout_next, 11);
}

#[tokio::test]
async fn write_file_makes_the_parent_and_uploads_multipart() {
    let server = MockServer::start().await;
    execd_route(&server, json!({})).await;
    Mock::given(method("POST"))
        .and(path("/execd/directories"))
        .and(body_partial_json(json!({"/workspace/src": {"mode": 755}})))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/execd/files/upload"))
        .and(body_string_contains("name=\"metadata\""))
        .and(body_string_contains("\"path\":\"/workspace/src/main.ts\""))
        .and(body_string_contains("console.log('Rp 249.000')"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    provider(&server).write_file(&sid(), "/workspace/src/main.ts", b"console.log('Rp 249.000')").await.unwrap();
}

#[tokio::test]
async fn a_vm_preview_is_a_signed_url_the_browser_can_open() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/sandboxes/{SANDBOX}/endpoints/5173")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "endpoint": format!("api.nirvanalabs.io/v1/sandbox_vm_endpoints/{SANDBOX}/5173/1767225600/s1gn")
        })))
        .mount(&server)
        .await;

    let preview = provider(&server).expose_port(&sid(), 5173).await.unwrap();

    assert_eq!(preview.url, format!("https://api.nirvanalabs.io/v1/sandbox_vm_endpoints/{SANDBOX}/5173/1767225600/s1gn/"));
}

#[tokio::test]
async fn a_preview_that_needs_headers_is_refused() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/sandboxes/{SANDBOX}/endpoints/5173")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "endpoint": "gw.0123456789ab.nirvanacloud.net",
            "headers": {"OpenSandbox-Ingress-To": "sbx-5173-tok"}
        })))
        .mount(&server)
        .await;

    assert!(matches!(provider(&server).expose_port(&sid(), 5173).await, Err(SandboxError::Refused(_))));
}

#[tokio::test]
async fn extending_the_auto_stop_never_passes_the_sandbox_lifetime() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/sandboxes/{SANDBOX}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(sandbox("Running")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/sandboxes/{SANDBOX}/renew-expiration")))
        .and(body_partial_json(json!({"expiresAt": "2026-01-01T23:00:00Z"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"expiresAt": "2026-01-01T23:00:00Z"})))
        .expect(1)
        .mount(&server)
        .await;

    let deadline = provider(&server).extend_auto_stop(&sid(), Ttl::Never).await.unwrap();

    assert_eq!(deadline.as_deref(), Some("2026-01-01T23:00:00Z"));
}
