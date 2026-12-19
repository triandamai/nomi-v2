use std::collections::BTreeMap;

use flate2::write::GzEncoder;
use flate2::Compression;
use nomi_fly::artifact::{
    sign_artifact_token, verify_artifact_token, FlyArtifactKind, FlyBuildArtifact,
};
use nomi_fly::boot::BOOT_SCRIPT_MJS;
use nomi_fly::{
    build_machine_config, FlyAppsConfig, FlyClient, FlyError, FlyMachineSpec, DEFAULT_MEMORY_MB,
    DEFAULT_REGION, DEFAULT_RUNTIME_IMAGE, INTERNAL_PORT,
};
use serde_json::json;
use tar::{Builder, Header};
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn cfg(server: &MockServer, token: &str) -> FlyAppsConfig {
    FlyAppsConfig::new(token.to_string(), "personal".to_string()).with_api_base(server.uri())
}

fn make_tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
    let enc = GzEncoder::new(Vec::new(), Compression::default());
    let mut builder = Builder::new(enc);
    for (p, data) in files {
        let mut h = Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        builder.append_data(&mut h, p, *data).unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap()
}

#[test]
fn machine_config_uses_cheapest_scale_to_zero_shared_cpu_and_embeds_boot_script() {
    let mut env = BTreeMap::new();
    env.insert("NOMI_PUBLISH_ID".to_string(), "pub-1".to_string());
    env.insert("NOMI_ARTIFACT_URL".to_string(), "https://api.nomi.test/art".to_string());
    let config = build_machine_config(&FlyMachineSpec {
        image: DEFAULT_RUNTIME_IMAGE.to_string(),
        memory_mb: DEFAULT_MEMORY_MB,
        env,
        metadata: BTreeMap::from([("nomi_env".to_string(), "production".to_string())]),
    });

    assert_eq!(config["image"], DEFAULT_RUNTIME_IMAGE);
    assert_eq!(config["guest"]["cpu_kind"], "shared");
    assert_eq!(config["guest"]["cpus"], 1);
    assert_eq!(config["guest"]["memory_mb"], 256);
    assert_eq!(config["init"]["cmd"], json!(["node", "/nomi-boot.mjs"]));

    let svc = &config["services"][0];
    assert_eq!(svc["internal_port"], INTERNAL_PORT);
    assert_eq!(svc["autostop"], "stop");
    assert_eq!(svc["autostart"], true);
    assert_eq!(svc["min_machines_running"], 0);
    assert_eq!(svc["ports"][0]["port"], 80);
    assert_eq!(svc["ports"][0]["force_https"], true);
    assert_eq!(svc["ports"][1]["port"], 443);

    let files = config["files"].as_array().unwrap();
    assert_eq!(files[0]["guest_path"], "/nomi-boot.mjs");
    assert!(BOOT_SCRIPT_MJS.contains("NOMI_ARTIFACT_URL"));
    assert!(BOOT_SCRIPT_MJS.contains("createServer"));
    assert!(BOOT_SCRIPT_MJS.contains("candidate !== root && !candidate.startsWith(`${root}/`)"));
}

#[test]
fn artifact_detects_sveltekit_astro_static_and_signs_hmac_tokens() {
    let static_art = FlyBuildArtifact::static_only(vec![(
        "index.html".to_string(),
        b"<h1>Hello</h1>".to_vec(),
    )])
    .unwrap();
    assert_eq!(static_art.kind, FlyArtifactKind::Static);
    assert_eq!(static_art.entrypoint, None);
    assert_eq!(static_art.static_dir, ".");

    let sk_tar = make_tar_gz(&[("build/index.js", b"export {};"), ("package.json", b"{}")]);
    let sk = FlyBuildArtifact::from_tar_gz("sveltekit", sk_tar).unwrap();
    assert_eq!(sk.kind, FlyArtifactKind::NodeSsr);
    assert_eq!(sk.entrypoint.as_deref(), Some("build/index.js"));

    let astro_tar = make_tar_gz(&[("dist/server/entry.mjs", b"export {};")]);
    let astro = FlyBuildArtifact::from_tar_gz("astro", astro_tar).unwrap();
    assert_eq!(astro.kind, FlyArtifactKind::NodeSsr);
    assert_eq!(astro.entrypoint.as_deref(), Some("dist/server/entry.mjs"));

    let key = [42u8; 32];
    let tok = sign_artifact_token(&key, "proj-1", "pub-1");
    assert!(verify_artifact_token(&key, "proj-1", "pub-1", &tok));
    assert!(!verify_artifact_token(&key, "proj-1", "pub-2", &tok));
    assert!(!verify_artifact_token(&key, "proj-2", "pub-1", &tok));
    assert!(!verify_artifact_token(&[7u8; 32], "proj-1", "pub-1", &tok));
    assert!(!verify_artifact_token(&key, "proj-1", "pub-1", "bad-token"));
}

#[tokio::test]
async fn verify_access_ensure_app_and_allocate_only_free_ips() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/apps"))
        .and(query_param("org_slug", "personal"))
        .and(header("authorization", "Bearer fm2_tok"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total_apps": 1,
            "apps": [{ "id": "a1", "name": "nomi-app-1", "machine_count": 1 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps"))
        .and(body_json(json!({
            "name": "nomi-app-demo",
            "org_slug": "personal",
            "network": "nomi-app-demo"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": "app-1" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/nomi-app-demo/ip_assignments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ips": [{ "ip": "2a09::1", "shared": false }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/nomi-app-demo/ip_assignments"))
        .and(body_json(json!({ "type": "shared_v4" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ip": "66.241.125.1", "shared": true })))
        .expect(1)
        .mount(&server)
        .await;

    let http = reqwest::Client::new();
    let c = cfg(&server, "fm2_tok");
    let client = FlyClient::new(&http, &c);
    let listed = client.verify_access().await.unwrap();
    assert_eq!(listed.total_apps, 1);
    client.ensure_app("nomi-app-demo").await.unwrap();
    client.ensure_free_ips("nomi-app-demo").await.unwrap();

    let conflict_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/apps"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({ "error": "already exists" })))
        .mount(&conflict_server)
        .await;
    let c2 = cfg(&conflict_server, "FlyV1 fm2_tok");
    FlyClient::new(&http, &c2).ensure_app("nomi-app-demo").await.unwrap();
}

#[tokio::test]
async fn secrets_machines_and_acme_certs_round_trip_and_redact_tokens() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/app1/secrets/STRIPE_KEY"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "version": 4 })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/apps/app1/secrets/OLD_KEY"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/app1/machines"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "m-1",
            "name": "web",
            "state": "started",
            "region": DEFAULT_REGION,
            "instance_id": "inst-1"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/app1/machines/m-1/wait"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/app1/machines/m-1/stop"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/app1/machines/m-1/events"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{ "type": "start", "status": "started" }])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/app1/certificates/acme"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "hostname": "shop.example.com",
            "status": "pending",
            "issued": false,
            "dns_validation_hostname": "_acme-challenge.shop.example.com",
            "dns_validation_target": "shop.example.com.abc.flydns.net"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/app1/certificates/shop.example.com/check"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "hostname": "shop.example.com",
            "status": "verified",
            "issued": true
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/apps/app1/certificates/shop.example.com"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/apps/app1"))
        .and(query_param("force", "true"))
        .respond_with(ResponseTemplate::new(202))
        .mount(&server)
        .await;

    let http = reqwest::Client::new();
    let c = cfg(&server, "fm2_secret_xyz");
    let client = FlyClient::new(&http, &c);
    assert_eq!(client.set_secret("app1", "STRIPE_KEY", "sk_live").await.unwrap(), Some(4));
    client.delete_secret("app1", "OLD_KEY").await.unwrap();

    let mc = build_machine_config(&FlyMachineSpec {
        image: DEFAULT_RUNTIME_IMAGE.into(),
        memory_mb: DEFAULT_MEMORY_MB,
        env: BTreeMap::new(),
        metadata: BTreeMap::new(),
    });
    let m = client.create_machine("app1", DEFAULT_REGION, &mc, Some(4)).await.unwrap();
    assert_eq!(m.id, "m-1");
    client.wait_machine("app1", "m-1", "started", Some("inst-1"), 60).await.unwrap();
    let events = client.machine_events("app1", "m-1").await.unwrap();
    assert_eq!(events.len(), 1);
    client.stop_machine("app1", "m-1").await.unwrap();

    let cert = client.ensure_acme_cert("app1", "shop.example.com").await.unwrap();
    assert!(!cert.is_issued());
    assert_eq!(
        cert.dns_validation_hostname.as_deref(),
        Some("_acme-challenge.shop.example.com")
    );
    let checked = client.check_cert("app1", "shop.example.com").await.unwrap();
    assert!(checked.is_issued());
    client.delete_cert("app1", "shop.example.com").await.unwrap();
    client.delete_app("app1", true).await.unwrap();

    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/apps"))
        .respond_with(ResponseTemplate::new(401).set_body_string("bad token fm2_secret_xyz"))
        .mount(&err_server)
        .await;
    let ec = cfg(&err_server, "fm2_secret_xyz");
    let err = FlyClient::new(&http, &ec).verify_access().await.unwrap_err();
    assert!(matches!(err, FlyError::Unauthorized(_)));
    assert!(!err.to_string().contains("fm2_secret_xyz"));
}

#[test]
fn config_builders_debug_redaction_and_artifact_edge_cases() {
    let cfg = FlyAppsConfig::new(" fm2_secret ".into(), " acme ".into())
        .with_api_base("https://fly.test/")
        .with_region("nrt")
        .with_app_prefix("my-app")
        .with_runtime_image("node:22-slim")
        .with_memory_mb(512)
        .with_memory_mb(64)
        .with_region("   ")
        .with_app_prefix("")
        .with_runtime_image(" ");
    assert_eq!(cfg.api_token, "fm2_secret");
    assert_eq!(cfg.org_slug, "acme");
    assert_eq!(cfg.api_base, "https://fly.test");
    assert_eq!(cfg.region, "nrt");
    assert_eq!(cfg.app_prefix, "my-app");
    assert_eq!(cfg.runtime_image, "node:22-slim");
    assert_eq!(cfg.memory_mb, 512);
    let dbg = format!("{cfg:?}");
    assert!(dbg.contains("[redacted]"));
    assert!(!dbg.contains("fm2_secret"));

    assert!(FlyBuildArtifact::static_only(vec![]).is_err());
    let static_art = FlyBuildArtifact::static_only(vec![
        ("../escape.txt".into(), b"nope".to_vec()),
        ("index.html".into(), b"<h1>ok</h1>".to_vec()),
    ])
    .unwrap();
    assert_eq!(
        FlyBuildArtifact::peek_bytes(&static_art.tar_gz, "index.html"),
        Some(b"<h1>ok</h1>".to_vec())
    );
    assert_eq!(FlyBuildArtifact::peek_bytes(&static_art.tar_gz, "escape.txt"), None);
    assert_eq!(FlyBuildArtifact::peek_bytes(&static_art.tar_gz, "missing.txt"), None);

    let empty_tar = make_tar_gz(&[]);
    assert!(FlyBuildArtifact::from_tar_gz("static", empty_tar).is_err());
    assert!(FlyBuildArtifact::from_tar_gz("static", b"not-gzip".to_vec()).is_err());

    let sk_with_client = make_tar_gz(&[
        ("build/index.js".into(), b"export {};".as_slice()),
        ("build/client/app.js".into(), b"1".as_slice()),
    ]);
    assert_eq!(
        FlyBuildArtifact::from_tar_gz("sveltekit", sk_with_client)
            .unwrap()
            .static_dir,
        "build/client"
    );

    let astro_with_client = make_tar_gz(&[
        ("dist/server/entry.mjs".into(), b"export {};".as_slice()),
        ("dist/client/index.html".into(), b"1".as_slice()),
    ]);
    assert_eq!(
        FlyBuildArtifact::from_tar_gz("astro", astro_with_client)
            .unwrap()
            .static_dir,
        "dist/client"
    );

    let dist_static = make_tar_gz(&[("dist/index.html".into(), b"1".as_slice())]);
    assert_eq!(FlyBuildArtifact::from_tar_gz("vite", dist_static).unwrap().static_dir, "dist");
    let build_static = make_tar_gz(&[("build/index.html".into(), b"1".as_slice())]);
    assert_eq!(FlyBuildArtifact::from_tar_gz("vite", build_static).unwrap().static_dir, "build");
    let build_client_static = make_tar_gz(&[("build/client/index.html".into(), b"1".as_slice())]);
    assert_eq!(
        FlyBuildArtifact::from_tar_gz("vite", build_client_static)
            .unwrap()
            .static_dir,
        "build/client"
    );

    assert!(!verify_artifact_token(&[1u8; 32], "p", "b", "not-valid-hex!"));

    let issued = nomi_fly::FlyCertificate {
        hostname: "a.test".into(),
        status: Some("issued".into()),
        issued: None,
        dns_validation_hostname: None,
        dns_validation_target: None,
    };
    assert!(issued.is_issued());
    let active = nomi_fly::FlyCertificate {
        status: Some("active".into()),
        ..issued
    };
    assert!(active.is_issued());
}

#[tokio::test]
async fn covers_app_machine_ip_cert_fallbacks_and_error_variants() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/a1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "a1" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/apps/a1"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({ "message": "Name already taken" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/a1/ip_assignments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "address": "66.241.125.1" }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/a1/ip_assignments"))
        .and(body_json(json!({ "type": "v6" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ip": "2a09::1" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/a1/machines"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": "m-1", "name": "web", "state": "started", "region": "sin" }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/a1/machines/m-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "m-1", "name": "web", "state": "stopped", "region": "sin"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/a1/machines/m-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "m-1", "name": "web", "state": "started", "region": "sin"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/a1/machines/m-1/start"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/apps/a1/machines/m-1"))
        .and(query_param("force", "true"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/apps/a1/certificates/acme"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({ "error": "exists" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/a1/certificates/dup.example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "hostname": "dup.example.com",
            "status": "verified",
            "issued": true
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_string("not here"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/down"))
        .respond_with(ResponseTemplate::new(503).set_body_string("overloaded"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/bad-json"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{oops"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/apps/empty"))
        .respond_with(ResponseTemplate::new(200).set_body_string(""))
        .mount(&server)
        .await;

    let http = reqwest::Client::new();
    let c = cfg(&server, "fm2_tok");
    let client = FlyClient::new(&http, &c);
    assert_eq!(client.get_app("a1").await.unwrap()["name"], "a1");
    client.delete_app("a1", false).await.unwrap();
    client.ensure_app("dup-app").await.unwrap();
    client.ensure_free_ips("a1").await.unwrap();
    assert_eq!(client.list_machines("a1").await.unwrap().len(), 1);
    assert_eq!(client.get_machine("a1", "m-1").await.unwrap().state, "stopped");
    let mc = build_machine_config(&FlyMachineSpec {
        image: DEFAULT_RUNTIME_IMAGE.into(),
        memory_mb: DEFAULT_MEMORY_MB,
        env: BTreeMap::new(),
        metadata: BTreeMap::new(),
    });
    assert_eq!(
        client.update_machine("a1", "m-1", "sin", &mc, Some(2)).await.unwrap().state,
        "started"
    );
    client.start_machine("a1", "m-1").await.unwrap();
    client.delete_machine("a1", "m-1", true).await.unwrap();
    assert!(client.ensure_acme_cert("a1", "dup.example.com").await.unwrap().is_issued());
    assert!(matches!(client.get_app("missing").await, Err(FlyError::NotFound(_))));
    assert!(matches!(client.get_app("down").await, Err(FlyError::Unavailable(_))));
    assert!(matches!(client.get_app("bad-json").await, Err(FlyError::Unavailable(_))));
    assert_eq!(client.get_app("empty").await.unwrap(), serde_json::Value::Null);
}
