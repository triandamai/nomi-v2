//! Turning a publish's build into a container image: what goes in it, that no credential does,
//! and that the digest returned is the one the registry holds.

#[path = "support/registry.rs"]
mod registry;

use std::io::Read;
use std::time::Duration;

use nomi_fly::FlyBuildArtifact;
use nomi_server::oci_build::{publish_image, ImageRequest, RegistryTarget};
use nomi_server::oci_image::OciImageError;
use serde_json::{json, Value};
use registry::{digest, Fake, KEY, REPOSITORY};
use uuid::Uuid;

fn target(fake: &Fake) -> RegistryTarget {
    RegistryTarget::new(&fake.url, REPOSITORY, KEY).unwrap()
}

fn artifact(files: &[(&str, &str)]) -> FlyBuildArtifact {
    let files: Vec<_> = files.iter().map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).collect();
    FlyBuildArtifact::from_tar_gz("sveltekit", nomi_sandbox::plan::build_archive(&files).unwrap()).unwrap()
}

const APP: &[(&str, &str)] = &[("package.json", "{}"), ("build/index.js", "export default {};"), ("build/client/app.js", "1"), ("node_modules/pkg/test/fixtures/server.key", "a dependency's own fixture")];

fn request<'a>(fake: &Fake, artifact: &'a FlyBuildArtifact, secrets: &'a [String]) -> ImageRequest<'a> {
    ImageRequest { base_image: format!("{}/library/node:22-alpine", fake.host()), project_id: Uuid::from_u128(1), publish_id: Uuid::from_u128(2), source_digest: "ab".repeat(32), artifact, secrets }
}

fn unpack(layer: &[u8]) -> Vec<(String, u64, String)> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(layer));
    let mut found = Vec::new();
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let (path, owner) = (entry.path().unwrap().display().to_string(), entry.header().uid().unwrap());
        assert_eq!(entry.header().mtime().unwrap(), 0, "{path}");
        let mut text = String::new();
        entry.read_to_string(&mut text).unwrap();
        found.push((path, owner, text));
    }
    found
}

#[tokio::test]
async fn pushes_an_image_that_starts_the_app_and_names_it_by_digest() {
    let fake = Fake::start().await;
    let built = artifact(APP);
    let pushed = publish_image(&target(&fake), request(&fake, &built, &[])).await.unwrap();

    let tag = format!("source-{}", "ab".repeat(8));
    let manifest = fake.pushed(&tag).expect("tagged by its source");
    assert_eq!(fake.pushed(&pushed.digest), Some(manifest.clone()), "the recorded digest is the registry's");
    assert_eq!(pushed.reference, format!("{}/acme/apps/web@{}", fake.host(), pushed.digest));
    assert_eq!(manifest["mediaType"], "application/vnd.oci.image.manifest.v1+json");
    let layers = manifest["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 2);
    assert!(layers.iter().all(|l| l["mediaType"] == "application/vnd.oci.image.layer.v1.tar+gzip"));

    let config: Value = serde_json::from_slice(&fake.blob(&manifest["config"]["digest"])).unwrap();
    assert_eq!((&config["os"], &config["architecture"]), (&json!("linux"), &json!("amd64")));
    assert_eq!(config["config"]["Entrypoint"], json!(["node", "/nomi/boot.mjs"]));
    assert!(config["config"]["Cmd"].is_null(), "the base's command would be passed to ours");
    assert_eq!(config["config"]["User"], "1000:1000");
    assert_eq!(config["config"]["Env"], json!(["PATH=/usr/bin", "NODE_VERSION=22", "NODE_ENV=production", "NOMI_STATIC_DIR=build/client", "NOMI_ENTRYPOINT=build/index.js"]));
    assert_eq!(config["config"]["Labels"]["io.nomi.publish"], Uuid::from_u128(2).to_string());
    let layer = fake.blob(&layers[1]["digest"]);
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(&layer[..]).read_to_end(&mut tar).unwrap();
    assert_eq!(config["rootfs"]["diff_ids"], json!(["sha256:base", digest(&tar)]));

    let files = unpack(&layer);
    let app = files.iter().find(|f| f.0 == "app/build/index.js").unwrap();
    assert_eq!((app.1, app.2.as_str()), (1000, "export default {};"));
    let boot = files.iter().find(|f| f.0 == "nomi/boot.mjs").unwrap();
    assert_eq!((boot.1, boot.2.as_str()), (0, nomi_fly::BOOT_SCRIPT_MJS));

    let uploads = fake.held.lock().unwrap().uploads;
    let again = publish_image(&target(&fake), request(&fake, &built, &[])).await.unwrap();
    assert_eq!(again, pushed, "the same build is the same image");
    assert_eq!(fake.held.lock().unwrap().uploads, uploads, "and nothing is sent twice");
}

#[tokio::test]
async fn a_hard_link_comes_after_the_file_it_names() {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
    let mut header = tar::Header::new_gnu();
    header.set_size(3);
    header.set_mode(0o755);
    tar.append_data(&mut header, "node_modules/tool/bin", &b"run"[..]).unwrap();
    for (kind, path) in [(tar::EntryType::Link, "node_modules/@tool/bin"), (tar::EntryType::Symlink, "node_modules/.bin/tool")] {
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(kind);
        link.set_size(0);
        link.set_mode(0o755);
        tar.append_link(&mut link, path, if kind == tar::EntryType::Link { "node_modules/tool/bin" } else { "../tool/bin" }).unwrap();
    }
    let built = FlyBuildArtifact::from_tar_gz("sveltekit", tar.into_inner().unwrap().finish().unwrap()).unwrap();
    let fake = Fake::start().await;
    let pushed = publish_image(&target(&fake), request(&fake, &built, &[])).await.unwrap();
    let layer = fake.blob(&fake.pushed(&pushed.digest).unwrap()["layers"][1]["digest"]);

    let to = tempfile::tempdir().unwrap();
    tar::Archive::new(flate2::read::GzDecoder::new(&layer[..])).unpack(to.path()).expect("unpacks in the order it is in");
    assert_eq!(std::fs::read(to.path().join("app/node_modules/@tool/bin")).unwrap_or_default(), b"run");
    assert_eq!(std::fs::read_link(to.path().join("app/node_modules/.bin/tool")).unwrap(), std::path::Path::new("../tool/bin"));
}

#[tokio::test]
async fn refuses_to_push_a_credential() {
    let fake = Fake::start().await;
    let service_key = "relay-service-key-value".to_string();
    let hardcoded = format!("const key = '{service_key}';");
    for (path, text) in [("build/server/.env", "A=1"), ("build/server/id_rsa", "k"), ("build/signing.pem", "k"), ("build/index.js", hardcoded.as_str()), ("node_modules/app-lib/index.js", hardcoded.as_str())] {
        let built = artifact(&[("package.json", "{}"), (path, text)]);
        let error = publish_image(&target(&fake), request(&fake, &built, std::slice::from_ref(&service_key))).await.unwrap_err();
        assert_eq!(error, OciImageError::CredentialFound { path: path.to_string() });
        assert!(!error.to_string().contains(&service_key));
    }
    assert_eq!(fake.held.lock().unwrap().uploads, 0, "checked before anything leaves");
}

#[tokio::test]
async fn a_registry_that_fails_is_a_plain_bounded_error() {
    let fake = Fake::start().await;
    let built = artifact(APP);
    let wrong = RegistryTarget::new(&fake.url, REPOSITORY, "wrong").unwrap();
    assert_eq!(publish_image(&wrong, request(&fake, &built, &[])).await.unwrap_err(), OciImageError::Authentication);
    let missing = ImageRequest { base_image: format!("{}/library/node:none", fake.host()), ..request(&fake, &built, &[]) };
    assert_eq!(publish_image(&target(&fake), missing).await.unwrap_err(), OciImageError::RegistryRejected(404));
    let closed = RegistryTarget::new("http://127.0.0.1:9", REPOSITORY, KEY).unwrap();
    assert_eq!(tokio::time::timeout(Duration::from_secs(20), publish_image(&closed, request(&fake, &built, &[]))).await.unwrap().unwrap_err(), OciImageError::Request);
}

#[test]
fn a_registry_is_reached_over_https_except_on_this_computer() {
    assert_eq!(RegistryTarget::new("registry.example.com", "a/b", "k").unwrap().reference("sha256:1"), "registry.example.com/a/b@sha256:1");
    assert!(RegistryTarget::new("http://registry.example.com", "a/b", "k").is_err());
    assert!(RegistryTarget::new("registry.example.com", "", "k").is_err());
    assert!(RegistryTarget::new("registry.example.com/path", "a/b", "k").is_err());
    let shown = format!("{:?}", RegistryTarget::new("registry.example.com", "a/b", "ship_secret").unwrap());
    assert!(!shown.contains("ship_secret"), "{shown}");
}
