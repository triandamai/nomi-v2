use std::collections::BTreeMap;
use std::time::Duration;

use base64::Engine;
use nomi_sandbox::fly_sprites::{
    sprite_name_from_key, FlySpritesConfig, FlySpritesProvider, API_VERSION,
};
use nomi_sandbox::{
    CheckpointInfo, CreateSpec, NetworkPolicy, ProcessHandle, ResumeSpec, SandboxError, SandboxId,
    SandboxProvider, SandboxState, Size, Ttl,
};
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn provider(server: &MockServer, token: &str) -> FlySpritesProvider {
    FlySpritesProvider::new(
        FlySpritesConfig {
            base_url: server.uri(),
            api_token: token.to_string(),
            image: None,
        },
        reqwest::Client::new(),
    )
}

fn spec(key: &str) -> CreateSpec {
    let mut labels = BTreeMap::new();
    labels.insert("nomi-project".to_string(), "proj-123".to_string());
    labels.insert("nomi-env".to_string(), "dev".to_string());
    CreateSpec {
        size: Size::Small,
        ttl: Ttl::Seconds(1800),
        from_snapshot: None,
        idempotency_key: key.to_string(),
        labels,
    }
}

#[test]
fn sprite_names_follow_sprites_2_rules() {
    assert_eq!(sprite_name_from_key("cf-build--ABC_123"), "nomi-cf-build-abc_123");
    let long = format!("prefix-{}", "a".repeat(90));
    let name = sprite_name_from_key(&long);
    assert!(name.len() <= 64);
    assert!(!name.contains("--"));
    assert!(name.starts_with(|c: char| c.is_ascii_alphanumeric()));
    assert!(!name.ends_with(['-', '.', '_']));

    let empty = sprite_name_from_key("!!!");
    assert!(empty.starts_with("nomi-"));
    assert!(empty.len() > 5);
}

#[tokio::test]
async fn create_sends_version_header_labels_and_handles_ndjson_and_409_idempotency() {
    let server = MockServer::start().await;
    let ndjson = concat!(
        r#"{"type":"status","message":"provisioning"}"#,
        "\n",
        r#"{"id":"spr-1","name":"nomi-key-1","status":"running","labels":["nomi-project=proj-123","nomi-env=dev"],"url":"https://nomi-key-1-org.sprites.app"}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .and(header("authorization", "Bearer fm2_secret_token"))
        .and(header("sprites-api-version", API_VERSION))
        .and(wiremock::matchers::body_partial_json(json!({
            "config": { "auto_idle": false, "ephemeral_disk": false },
            "url_settings": { "auth": "sprite", "private_access": "org_users" }
        })))
        .respond_with(
            ResponseTemplate::new(201)
                .insert_header("content-type", "application/x-ndjson")
                .set_body_string(ndjson),
        )
        .expect(1)
        .mount(&server)
        .await;

    let info = provider(&server, "fm2_secret_token")
        .create(spec("key-1"))
        .await
        .expect("create succeeds");
    assert_eq!(info.id, SandboxId("nomi-key-1".to_string()));
    assert_eq!(info.state, SandboxState::Running);
    assert_eq!(info.labels.get("nomi-project").map(String::as_str), Some("proj-123"));
    assert_eq!(info.labels.get("nomi-env").map(String::as_str), Some("dev"));

    let conflict_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "error": { "code": "already_exists", "message": "sprite already exists" }
        })))
        .mount(&conflict_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites/nomi-key-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "nomi-key-2",
            "status": "warm",
            "labels": ["nomi-project=proj-123"]
        })))
        .mount(&conflict_server)
        .await;

    let existing = provider(&conflict_server, "fm2_secret_token")
        .create(spec("key-2"))
        .await
        .expect("409 resolves via GET");
    assert_eq!(existing.id, SandboxId("nomi-key-2".to_string()));
    assert_eq!(existing.state, SandboxState::Stopped);
}

#[tokio::test]
async fn create_accepts_flyv1_prefixed_token_and_surfaces_in_band_ndjson_errors() {
    let server = MockServer::start().await;
    let err_ndjson = concat!(
        r#"{"type":"status","message":"starting"}"#,
        "\n",
        r#"{"type":"error","error":{"code":"concurrent_sprite_limit_exceeded","message":"limit hit fm2_leak"}}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .and(header("authorization", "FlyV1 fm2_leak"))
        .respond_with(ResponseTemplate::new(200).set_body_string(err_ndjson))
        .mount(&server)
        .await;

    let err = provider(&server, "FlyV1 fm2_leak")
        .create(spec("key-err"))
        .await
        .expect_err("in-band error frame must fail");
    assert!(matches!(err, SandboxError::OutOfCapacity { .. }), "got {err:?}");
    assert!(!err.to_string().contains("fm2_leak"));
}

#[tokio::test]
async fn private_preview_uses_bearer_sprites_token_for_both_supported_token_forms() {
    let server = MockServer::start().await;
    let plain = provider(&server, "fm2_preview_token");
    let fly_v1 = provider(&server, "FlyV1 fm2_preview_token");

    assert_eq!(plain.preview_auth_header().unwrap(), "Bearer fm2_preview_token");
    assert_eq!(fly_v1.preview_auth_header().unwrap(), "Bearer fm2_preview_token");
}

#[tokio::test]
async fn preview_proxy_builds_only_same_sprite_https_requests_with_private_auth() {
    let server = MockServer::start().await;
    let p = provider(&server, "FlyV1 fm2_preview_token");
    let request = p
        .preview_request(
            "https://demo-org.sprites.app",
            reqwest::Method::GET,
            "/assets/app.js?v=4",
            reqwest::header::HeaderMap::new(),
            reqwest::Body::from(""),
        )
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(request.url().as_str(), "https://demo-org.sprites.app/assets/app.js?v=4");
    assert_eq!(request.headers()["authorization"], "Bearer fm2_preview_token");

    for (base, path) in [
        ("https://attacker.example", "/"),
        ("http://demo-org.sprites.app", "/"),
        ("https://demo-org.sprites.app", "//attacker.example/path"),
    ] {
        assert!(p
            .preview_request(
                base,
                reqwest::Method::GET,
                path,
                reqwest::header::HeaderMap::new(),
                reqwest::Body::from(""),
            )
            .is_err());
    }
}

#[tokio::test]
async fn get_resume_stop_delete_and_keep_awake_work() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites/demo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "demo",
            "status": "suspended",
            "labels": ["nomi-project=p1"]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/demo/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "demo",
            "status": "running",
            "labels": ["nomi-project=p1"]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/demo/stop"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "status": "warm" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/sprites/demo"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/demo/keep-awake"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "keep_awake_until_ms": 1_797_700_000_000i64
        })))
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let id = SandboxId("demo".to_string());
    assert_eq!(p.get(&id).await.unwrap().state, SandboxState::Stopped);
    assert_eq!(
        p.resume(&id, ResumeSpec { ttl: Ttl::Seconds(900) }).await.unwrap().state,
        SandboxState::Running
    );
    p.stop(&id, false).await.unwrap();
    p.delete(&id).await.unwrap();
    let until = p.extend_auto_stop(&id, Ttl::Seconds(1800)).await.unwrap();
    assert!(until.as_deref().is_some_and(|s| s.ends_with('Z')));
}

#[tokio::test]
async fn exec_parses_single_json_ndjson_and_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "exec",
            "exit_status": 0,
            "stdout": "hello\n",
            "stderr": ""
        })))
        .mount(&server)
        .await;
    let out = provider(&server, "tok")
        .exec(&SandboxId("s1".into()), "echo hello", Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.exit_code, Some(0));
    assert_eq!(out.stdout, "hello\n");

    let stream_server = MockServer::start().await;
    let stream = concat!(
        r#"{"type":"stdout","data":"part1 "}"#,
        "\n",
        r#"{"type":"stdout","data":"part2"}"#,
        "\n",
        r#"{"type":"stderr","data":"warn"}"#,
        "\n",
        r#"{"type":"exec","exit_status":7}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_string(stream))
        .mount(&stream_server)
        .await;
    let out = provider(&stream_server, "tok")
        .exec(&SandboxId("s1".into()), "cmd", Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.exit_code, Some(7));
    assert_eq!(out.stdout, "part1 part2");
    assert_eq!(out.stderr, "warn");

    let timeout_server = MockServer::start().await;
    let timeout_body = concat!(
        r#"{"type":"stdout","data":"partial"}"#,
        "\n",
        r#"{"type":"error","error":{"code":"exec_timeout","message":"timed out"}}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_string(timeout_body))
        .mount(&timeout_server)
        .await;
    let out = provider(&timeout_server, "tok")
        .exec(&SandboxId("s1".into()), "sleep 99", Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(out.exit_code, None);
    assert_eq!(out.stdout, "partial");
}

#[tokio::test]
async fn list_paginates_and_decodes_labels() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites"))
        .and(query_param("continuation_token", "tok-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sprites": [{ "name": "b", "status": "warm_stopped", "labels": { "nomi-project": "p2" } }],
            "has_more": false
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites"))
        .and(query_param("max_results", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "name": "a", "status": "running", "labels": ["nomi-project=p1"] }],
            "has_more": true,
            "next_continuation_token": "tok-2"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let all = provider(&server, "tok").list().await.unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].id.0, "a");
    assert_eq!(all[0].labels.get("nomi-project").map(String::as_str), Some("p1"));
    assert_eq!(all[1].id.0, "b");
    assert_eq!(all[1].state, SandboxState::Stopped);
    assert_eq!(all[1].labels.get("nomi-project").map(String::as_str), Some("p2"));
}

#[tokio::test]
async fn write_file_upload_archive_and_expose_port_work() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/v1/sprites/s1/fs/write"))
        .and(query_param("mkdirParents", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "exec",
            "exit_status": 0,
            "stdout": "",
            "stderr": ""
        })))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/v1/sprites/s1/services/http"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/v1/sprites/s1"))
        .and(wiremock::matchers::body_partial_json(json!({
            "url_settings": { "auth": "sprite", "private_access": "org_users" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "s1",
            "status": "running",
            "url": "https://s1-demo.sprites.app"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let id = SandboxId("s1".into());
    p.write_file(&id, "/app/index.html", b"<h1>hi</h1>").await.unwrap();
    p.upload_archive(&id, "/app", b"fake-tar-gz".to_vec()).await.unwrap();
    p.delete_file(&id, "/app/old.txt").await.unwrap();
    let preview = p.expose_port(&id, 5173).await.unwrap();
    assert_eq!(preview.url, "https://s1-demo.sprites.app");
}

/// Fly writes uploaded files as root, while a command runs as the image's own user, who can neither
/// make the project's folder nor touch those files.
#[tokio::test]
async fn commands_run_as_the_user_that_owns_uploaded_files() {
    let (server, provider, id) = sprite_with_a_real_shell().await;
    Mock::given(method("PUT")).and(path("/v1/sprites/s1/fs/write")).respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true }))).mount(&server).await;

    let _ = provider.upload_archive(&id, "/dev/null/project", vec![1, 2, 3]).await;
    provider.exec(&id, "true", Duration::from_secs(5)).await.unwrap();
    let handle = provider.exec_detached(&id, "true").await.unwrap();
    ended(&provider, &id, &handle).await;
    provider.kill_process(&id, &handle).await.unwrap();
    provider.delete_file(&id, "/tmp/nomi-no-such-file").await.unwrap();

    let ran: Vec<serde_json::Value> =
        server.received_requests().await.unwrap().iter().filter(|r| r.url.path().ends_with("/exec")).map(|r| r.body_json().unwrap()).collect();
    assert!(ran.len() >= 6, "{ran:?}");
    for body in ran {
        assert_eq!(body["user"], "root", "{body}");
    }
}

#[tokio::test]
async fn detached_process_lifecycle_parses_base64_offsets() {
    let server = MockServer::start().await;
    let out_b64 = base64::engine::general_purpose::STANDARD.encode(b"line1\n");
    let err_b64 = base64::engine::general_purpose::STANDARD.encode(b"oops\n");
    let status_stdout = format!(
        "RUNNING=0\nEXIT=0\nOUT_LEN=6\nERR_LEN=5\nOUT_B64={out_b64}\nERR_B64={err_b64}\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/exec"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "exec",
            "exit_status": 0,
            "stdout": status_stdout,
            "stderr": ""
        })))
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let id = SandboxId("s1".into());
    let handle = p.exec_detached(&id, "npm run dev").await.unwrap();
    assert!(!handle.process_id.is_empty());

    let st = p.process_status(&id, &ProcessHandle { process_id: "proc-1".into() }, 0, 0).await.unwrap();
    assert!(!st.running);
    assert_eq!(st.exit_code, Some(0));
    assert_eq!(st.stdout, "line1\n");
    assert_eq!(st.stderr, "oops\n");
    assert_eq!(st.stdout_next, 6);
    assert_eq!(st.stderr_next, 5);

    p.kill_process(&id, &handle).await.unwrap();
}

#[tokio::test]
async fn maps_http_errors_and_redacts_api_token() {
    let cases = vec![
        (402, "billing", None, "billing"),
        (404, "missing", None, "not_found"),
        (429, "rate_limited", Some("12"), "rate"),
        (429, "org_limit_exceeded", None, "capacity"),
        (503, "busy", None, "unavailable"),
    ];
    for (status, code, retry_after, expected) in cases {
        let server = MockServer::start().await;
        let mut resp = ResponseTemplate::new(status).set_body_json(json!({
            "error": { "code": code, "message": "failed fm2_secret_xyz" }
        }));
        if let Some(ra) = retry_after {
            resp = resp.insert_header("retry-after", ra);
        }
        Mock::given(method("GET"))
            .and(path("/v1/sprites/s1"))
            .respond_with(resp)
            .mount(&server)
            .await;

        let err = provider(&server, "fm2_secret_xyz")
            .get(&SandboxId("s1".into()))
            .await
            .expect_err("must fail");
        assert!(!err.to_string().contains("fm2_secret_xyz"), "leaked token in {err:?}");
        match expected {
            "billing" => assert_eq!(err, SandboxError::BillingRequired),
            "not_found" => assert_eq!(err, SandboxError::NotFound),
            "rate" => assert_eq!(
                err,
                SandboxError::RateLimited { retry_after: Duration::from_secs(12) }
            ),
            "capacity" => assert!(matches!(err, SandboxError::OutOfCapacity { .. })),
            "unavailable" => assert!(matches!(err, SandboxError::Unavailable(_))),
            _ => unreachable!(),
        }
    }
}

#[tokio::test]
async fn checkpoint_create_and_restore_require_provider_completion() {
    let server = MockServer::start().await;
    let create_response = concat!(
        r#"{"type":"info","data":"Creating checkpoint..."}"#,
        "\n",
        r#"{"type":"complete","data":"Checkpoint cp-1 created successfully"}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/checkpoint"))
        .and(header("sprites-api-version", API_VERSION))
        .and(wiremock::matchers::body_partial_json(json!({
            "id": "cp-1",
            "comment": "before edit"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_string(create_response))
        .expect(1)
        .mount(&server)
        .await;
    let restore_response = concat!(
        r#"{"type":"info","data":"Restoring checkpoint cp-1..."}"#,
        "\n",
        r#"{"type":"complete","data":"Environment restarting"}"#,
        "\n"
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/checkpoints/cp-1/restore"))
        .and(header("sprites-api-version", API_VERSION))
        .respond_with(ResponseTemplate::new(200).set_body_string(restore_response))
        .expect(1)
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let id = SandboxId("s1".into());
    let checkpoint = p
        .create_checkpoint(&id, "cp-1", Some("before edit"))
        .await
        .expect("completed checkpoint is returned");
    assert_eq!(
        checkpoint,
        CheckpointInfo {
            id: "cp-1".into(),
            comment: Some("before edit".into())
        }
    );
    p.restore_checkpoint(&id, "cp-1")
        .await
        .expect("completed restore succeeds");
}

#[tokio::test]
async fn checkpoint_creation_reuses_an_existing_stable_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/checkpoint"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "error": {
                "code": "checkpoint_already_exists",
                "message": "checkpoint id already exists"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites/s1/checkpoints/cp-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "cp-1",
            "comment": "before edit",
            "create_time": "2026-01-05T10:30:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let checkpoint = provider(&server, "tok")
        .create_checkpoint(&SandboxId("s1".into()), "cp-1", Some("before edit"))
        .await
        .expect("a confirmed existing checkpoint makes a retry idempotent");
    assert_eq!(checkpoint.id, "cp-1");
    assert_eq!(checkpoint.comment.as_deref(), Some("before edit"));
}

#[tokio::test]
async fn checkpoint_rate_limit_preserves_retry_after_and_invalid_ids_are_rejected() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/checkpoint"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "9")
                .set_body_json(json!({
                    "error": { "code": "rate_limited", "message": "too many checkpoints" }
                })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let rate_limited = p
        .create_checkpoint(&SandboxId("s1".into()), "cp-1", None)
        .await
        .expect_err("provider rate limits are not hidden");
    assert_eq!(
        rate_limited,
        SandboxError::RateLimited {
            retry_after: Duration::from_secs(9)
        }
    );

    let invalid_id = p
        .restore_checkpoint(&SandboxId("s1".into()), "../outside")
        .await
        .expect_err("checkpoint ids cannot escape the API path segment");
    assert!(matches!(invalid_id, SandboxError::Refused(_)));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn checkpoint_comments_are_limited_by_utf8_byte_length_before_request() {
    let server = MockServer::start().await;
    let comment = "é".repeat(257);
    let error = provider(&server, "tok")
        .create_checkpoint(&SandboxId("s1".into()), "cp-1", Some(&comment))
        .await
        .expect_err("provider comment limit is measured in UTF-8 bytes");
    assert!(matches!(error, SandboxError::Refused(_)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn restore_without_a_completion_frame_is_not_reported_as_success() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/checkpoints/cp-1/restore"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"type":"info","data":"Restoring checkpoint cp-1..."}"#),
        )
        .expect(1)
        .mount(&server)
        .await;

    let error = provider(&server, "tok")
        .restore_checkpoint(&SandboxId("s1".into()), "cp-1")
        .await
        .expect_err("an incomplete operation stream is not provider-confirmed success");
    assert!(matches!(error, SandboxError::Other(_)));
}

#[tokio::test]
async fn network_policy_is_readable_and_empty_policy_is_rejected() {
    let server = MockServer::start().await;
    let rules = vec![json!({ "domain": "registry.npmjs.org" })];
    let provider_rules = vec![json!({
        "action": "allow",
        "domain": "registry.npmjs.org",
        "protocol": "tcp"
    })];
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/policy/network"))
        .and(wiremock::matchers::body_partial_json(
            json!({ "rules": rules }),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "rules": provider_rules })),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites/s1/policy/network"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "rules": provider_rules })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let id = SandboxId("s1".into());
    let empty = p
        .set_network_policy(&id, NetworkPolicy { rules: vec![] })
        .await
        .expect_err("empty policy would permit unrestricted egress");
    assert!(matches!(empty, SandboxError::Refused(_)));
    let unrestricted = p
        .set_network_policy(
            &id,
            NetworkPolicy {
                rules: vec![json!({ "action": "allow", "domain": "*" })],
            },
        )
        .await
        .expect_err("wildcard allow rules would permit unrestricted egress");
    assert!(matches!(unrestricted, SandboxError::Refused(_)));
    let deny_rule = p
        .set_network_policy(
            &id,
            NetworkPolicy {
                rules: vec![json!({
                    "action": "deny",
                    "domain": "registry.npmjs.org"
                })],
            },
        )
        .await
        .expect_err("provider's allowlist API must not reinterpret deny as allow");
    assert!(matches!(deny_rule, SandboxError::Refused(_)));
    assert!(server.received_requests().await.unwrap().is_empty());

    let policy = NetworkPolicy { rules };
    p.set_network_policy(&id, policy.clone()).await.unwrap();
    assert_eq!(p.get_network_policy(&id).await.unwrap(), policy);
}

#[tokio::test]
async fn network_policy_uses_documented_request_fields_and_normalizes_response_defaults() {
    let server = MockServer::start().await;
    let requested_rules = vec![json!({
        "domain": "registry.npmjs.org",
        "port": 443
    })];
    let wire_rules = vec![json!({
        "domain": "registry.npmjs.org",
        "action": "allow"
    })];
    let provider_rules = vec![json!({
        "action": "allow",
        "domain": "registry.npmjs.org",
        "protocol": "tcp"
    })];
    Mock::given(method("POST"))
        .and(path("/v1/sprites/s1/policy/network"))
        .and(wiremock::matchers::body_partial_json(
            json!({ "rules": wire_rules }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "rules": provider_rules
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/sprites/s1/policy/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "rules": provider_rules
        })))
        .expect(1)
        .mount(&server)
        .await;

    let provider = provider(&server, "tok");
    let id = SandboxId("s1".into());
    provider
        .set_network_policy(&id, NetworkPolicy { rules: requested_rules })
        .await
        .expect("domain rules strip port and include action allow");
    assert_eq!(
        provider.get_network_policy(&id).await.unwrap(),
        NetworkPolicy {
            rules: vec![json!({ "domain": "registry.npmjs.org" })],
        },
        "provider-added action/protocol defaults normalize to the canonical domain rule"
    );

    let requests = server.received_requests().await.unwrap();
    let request_body: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
    assert_eq!(
        request_body,
        json!({
            "rules": [{
                "domain": "registry.npmjs.org",
                "action": "allow"
            }]
        })
    );
}

#[tokio::test]
async fn an_address_rule_keeps_the_protocol_it_needs() {
    let server = MockServer::start().await;
    let rules = json!([{ "address": "db.example.com", "protocol": "tcp", "port": 5432 }]);
    Mock::given(path("/v1/sprites/s1/policy/network"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "rules": rules })))
        .mount(&server)
        .await;
    let provider = provider(&server, "tok");
    let id = SandboxId("s1".into());
    let policy = NetworkPolicy { rules: rules.as_array().unwrap().clone() };
    provider.set_network_policy(&id, policy.clone()).await.unwrap();
    assert_eq!(provider.get_network_policy(&id).await.unwrap(), policy);
    let requests = server.received_requests().await.unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
    assert_eq!(sent, json!({ "rules": rules }));
}

#[tokio::test]
async fn creating_with_network_policy_applies_policy_before_start() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .and(wiremock::matchers::body_partial_json(json!({
            "start": false,
            "config": { "ephemeral_disk": false }
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "name": "nomi-policy-1",
            "status": "stopped",
            "labels": []
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/nomi-policy-1/policy/network"))
        .and(wiremock::matchers::body_partial_json(json!({
            "rules": [{ "domain": "registry.npmjs.org" }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "rules": [{
                "action": "allow",
                "domain": "registry.npmjs.org",
                "protocol": "tcp"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites/nomi-policy-1/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "name": "nomi-policy-1",
            "status": "running",
            "labels": []
        })))
        .expect(1)
        .mount(&server)
        .await;

    let p = provider(&server, "tok");
    let policy = NetworkPolicy {
        rules: vec![json!({ "domain": "registry.npmjs.org" })],
    };
    let info = p
        .create_with_network_policy(spec("policy-1"), policy)
        .await
        .expect("workspace starts after policy is applied");
    assert_eq!(info.state, SandboxState::Running);

    let requests = server.received_requests().await.expect("requests captured");
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].url.path(), "/v1/sprites");
    assert_eq!(
        requests[1].url.path(),
        "/v1/sprites/nomi-policy-1/policy/network"
    );
    assert_eq!(requests[2].url.path(), "/v1/sprites/nomi-policy-1/start");
}

#[tokio::test]
async fn create_encodes_labels_with_colon_and_normalizes_base_url() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .and(wiremock::matchers::body_partial_json(json!({
            "labels": [
                "nomi-project:550e8400-e29b-41d4-a716-446655440000",
                "nomi-role:cloudflare-build"
            ]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "spr-9",
            "name": "nomi-build-1",
            "status": "running",
            "labels": [
                "nomi-project:550e8400-e29b-41d4-a716-446655440000",
                "nomi-role:cloudflare-build"
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut labels = BTreeMap::new();
    labels.insert("nomi_role".to_string(), "cloudflare-build".to_string());
    labels.insert("nomi_project".to_string(), "550e8400-e29b-41d4-a716-446655440000".to_string());

    let p = FlySpritesProvider::new(
        FlySpritesConfig {
            base_url: format!("{}/v1/", server.uri()),
            api_token: "tok".to_string(),
            image: None,
        },
        reqwest::Client::new(),
    );
    let info = p
        .create(CreateSpec {
            size: Size::Small,
            ttl: Ttl::Seconds(1800),
            from_snapshot: None,
            idempotency_key: "build-1".to_string(),
            labels,
        })
        .await
        .expect("create succeeds with normalized base_url and colon labels");
    assert_eq!(
        info.labels.get("nomi-project").map(String::as_str),
        Some("550e8400-e29b-41d4-a716-446655440000")
    );
    assert_eq!(info.labels.get("nomi-role").map(String::as_str), Some("cloudflare-build"));
}

#[tokio::test]
async fn extracts_human_messages_from_all_sprites_2_error_shapes() {
    let cases = [
        (
            400,
            json!({ "error": "invalid private_access: org_users" }),
            "400 invalid private_access: org_users",
        ),
        (
            400,
            json!({ "error": "unknown_policy_key", "rule": 0, "key": "port" }),
            "400 unknown_policy_key: rule 0 has unknown key port",
        ),
        (
            400,
            json!({ "errors": { "url_settings": ["invalid private_access"] } }),
            "400 url_settings: invalid private_access",
        ),
        (
            400,
            json!({ "errors": ["invalid private_access type"] }),
            "400 invalid private_access type",
        ),
        (
            403,
            json!({
                "type": "https://sprites.dev/problems/compute-provider-not-enabled",
                "title": "Forbidden",
                "status": 403,
                "detail": "Sprites 2 is not enabled for this organization",
                "code": "compute_provider_not_enabled"
            }),
            "403 compute_provider_not_enabled: Sprites 2 is not enabled for this organization",
        ),
    ];

    for (status, body, expected) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/sprites"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
        let err = provider(&server, "tok")
            .create(spec("err-case"))
            .await
            .expect_err("error status must fail");
        assert_eq!(err, SandboxError::Refused(expected.to_string()));
    }
}

#[tokio::test]
async fn strips_accidental_bearer_prefix_from_api_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/sprites"))
        .and(header("authorization", "Bearer fm2_secret_token"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "name": "nomi-bearer-1",
            "status": "running",
            "labels": []
        })))
        .expect(1)
        .mount(&server)
        .await;

    let info = provider(&server, "Bearer fm2_secret_token")
        .create(spec("bearer-1"))
        .await
        .expect("Bearer prefix in token is normalized");
    assert_eq!(info.id, SandboxId("nomi-bearer-1".to_string()));
}

/// Runs each command it is sent in a real shell, the way a Sprite does, and answers when the
/// command's output closes.
struct RunsInShell;

impl wiremock::Respond for RunsInShell {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        let body: serde_json::Value = request.body_json().expect("exec body");
        let out = std::process::Command::new("/bin/sh")
            .args(["-lc", body["command"].as_str().expect("command")])
            .output()
            .expect("the shell runs");
        ResponseTemplate::new(200).set_body_json(json!({
            "type": "exec",
            "exit_status": out.status.code(),
            "stdout": String::from_utf8_lossy(&out.stdout),
            "stderr": String::from_utf8_lossy(&out.stderr),
        }))
    }
}

async fn sprite_with_a_real_shell() -> (MockServer, FlySpritesProvider, SandboxId) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/v1/sprites/s1/exec")).respond_with(RunsInShell).mount(&server).await;
    let provider = provider(&server, "tok");
    (server, provider, SandboxId("s1".into()))
}

/// Waits for the process to end. The machine's first process may take a moment to clear away one
/// that was killed.
async fn ended(provider: &FlySpritesProvider, id: &SandboxId, handle: &ProcessHandle) -> nomi_sandbox::ProcessStatus {
    for _ in 0..100 {
        let status = provider.process_status(id, handle, 0, 0).await.expect("status");
        if !status.running {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the process never ended");
}

async fn output_of(provider: &FlySpritesProvider, id: &SandboxId, handle: &ProcessHandle, wanted: &str) -> nomi_sandbox::ProcessStatus {
    for _ in 0..100 {
        let status = provider.process_status(id, handle, 0, 0).await.expect("status");
        if status.stdout.contains(wanted) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the process never printed {wanted}");
}

#[tokio::test]
async fn a_detached_command_starts_in_a_real_shell_and_the_call_returns_while_it_runs() {
    let (_server, provider, id) = sprite_with_a_real_shell().await;
    let started = std::time::Instant::now();
    let handle = provider.exec_detached(&id, "echo up; sleep 20").await.expect("the command starts");
    assert!(started.elapsed() < Duration::from_secs(10), "the call must not wait for the command to end");
    assert!(output_of(&provider, &id, &handle, "up").await.running);
    provider.kill_process(&id, &handle).await.expect("killed");
    ended(&provider, &id, &handle).await;
}

#[tokio::test]
async fn a_detached_command_that_ends_reports_its_exit_code() {
    let (_server, provider, id) = sprite_with_a_real_shell().await;
    let handle = provider.exec_detached(&id, "echo done; exit 3").await.expect("the command starts");
    output_of(&provider, &id, &handle, "done").await;
    assert_eq!(ended(&provider, &id, &handle).await.exit_code, Some(3));
}

#[tokio::test]
async fn killing_a_detached_command_also_ends_what_it_started() {
    let (_server, provider, id) = sprite_with_a_real_shell().await;
    let handle = provider
        .exec_detached(&id, "sh -c 'echo child:$$; sleep 20; :'; :")
        .await
        .expect("the command starts");
    let printed = output_of(&provider, &id, &handle, "child:").await.stdout;
    let child = printed.trim().trim_start_matches("child:").to_string();
    provider.kill_process(&id, &handle).await.expect("killed");
    let alive = provider.exec(&id, &format!("ps -o stat= -p {child} | grep -v Z"), Duration::from_secs(5)).await.unwrap();
    assert_ne!(alive.exit_code, Some(0), "the dev server a start script launched must not keep its port");
}

#[tokio::test]
async fn a_sprite_on_its_way_up_or_down_is_never_taken_for_a_broken_one() {
    for (status, expected) in [
        ("booting", SandboxState::Starting),
        ("repairing", SandboxState::Starting),
        ("resuming", SandboxState::Starting),
        ("waiting_for_image", SandboxState::Starting),
        ("suspending", SandboxState::Stopping),
        ("paused", SandboxState::Stopped),
        ("cold", SandboxState::Stopped),
        ("error", SandboxState::Error),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/sprites/demo"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "demo", "status": status })))
            .mount(&server)
            .await;
        let state = provider(&server, "tok").get(&SandboxId("demo".to_string())).await.unwrap().state;
        assert_eq!(state, expected, "{status}");
    }
}

#[tokio::test]
async fn starting_a_cold_sprite_reads_the_whole_stream() {
    let server = MockServer::start().await;
    let ndjson = concat!(
        "{\"type\":\"sprite_status\",\"accepted\":\"start\",\"name\":\"demo\",\"status\":\"stopped\"}\n",
        "{\"type\":\"sprite_status\",\"name\":\"demo\",\"status\":\"booting\"}\n",
        "{\"type\":\"vm\",\"name\":\"demo\",\"from\":\"stopped\",\"status\":\"running\"}\n",
    );
    Mock::given(method("POST"))
        .and(path("/v1/sprites/demo/start"))
        .respond_with(ResponseTemplate::new(200).set_body_string(ndjson))
        .mount(&server)
        .await;
    let started = provider(&server, "tok").resume(&SandboxId("demo".to_string()), ResumeSpec { ttl: Ttl::Seconds(900) }).await.unwrap();
    assert_eq!(started.state, SandboxState::Running);
}

/// A cold boot may first repair its disk, which takes longer than any other call may.
#[tokio::test]
async fn a_slow_cold_start_is_waited_for() {
    let server = MockServer::start().await;
    let slower_than_other_calls = nomi_sandbox::fly_sprites::REQUEST_TIMEOUT + Duration::from_secs(2);
    Mock::given(method("POST"))
        .and(path("/v1/sprites/demo/start"))
        .respond_with(ResponseTemplate::new(200).set_delay(slower_than_other_calls).set_body_json(json!({ "type": "vm", "name": "demo", "status": "running" })))
        .mount(&server)
        .await;
    let started = provider(&server, "tok").resume(&SandboxId("demo".to_string()), ResumeSpec { ttl: Ttl::Seconds(900) }).await;
    assert_eq!(started.expect("still booting is not a failure").state, SandboxState::Running);
}
