//! Deterministic OCI image layout primitives for production build handoff.
//!
//! This module deliberately does not push to a registry: registry credentials and deployment
//! ownership belong to the future Cloud Run provider adapter. It provides the immutable config
//! and digest contract that adapter will consume.

use sha2::{Digest, Sha256};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, WWW_AUTHENTICATE};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OciImagePlan {
    pub project_id: Uuid,
    pub publish_id: Uuid,
    pub source_digest: String,
    pub image_reference: String,
    pub labels: Vec<(String, String)>,
    pub entrypoint: Vec<String>,
    pub environment: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OciImageError {
    #[error("OCI image registry is not configured")]
    RegistryMissing,
    #[error("OCI registry request failed")]
    Request,
    #[error("OCI registry authentication failed")]
    Authentication,
    #[error("OCI registry did not return the uploaded manifest digest")]
    DigestMissing,
    #[error("OCI registry rejected the push (HTTP {0})")]
    RegistryRejected(u16),
    #[error("OCI image repository is invalid")]
    RepositoryInvalid,
    #[error("OCI image entrypoint is empty")]
    EntrypointEmpty,
}

pub fn plan(
    project_id: Uuid,
    publish_id: Uuid,
    source_digest: &str,
    registry: Option<&str>,
    repository: Option<&str>,
    entrypoint: Vec<String>,
    environment: Vec<(String, String)>,
) -> Result<OciImagePlan, OciImageError> {
    if entrypoint.is_empty() || entrypoint.iter().any(|part| part.trim().is_empty()) {
        return Err(OciImageError::EntrypointEmpty);
    }
    let registry = registry
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(OciImageError::RegistryMissing)?;
    let repository = repository
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(OciImageError::RepositoryInvalid)?;
    if registry.contains(char::is_whitespace)
        || repository.contains(char::is_whitespace)
        || repository.starts_with('/')
    {
        return Err(OciImageError::RepositoryInvalid);
    }
    let source_digest = source_digest.trim().to_ascii_lowercase();
    if source_digest.len() != 64 || !source_digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(OciImageError::RepositoryInvalid);
    }
    let tag = format!("source-{}", &source_digest[..16]);
    let image_reference = format!("{registry}/{repository}:{tag}");
    let labels = vec![
        (
            "org.opencontainers.image.source".to_string(),
            source_digest.clone(),
        ),
        ("io.nomi.project".to_string(), project_id.to_string()),
        ("io.nomi.publish".to_string(), publish_id.to_string()),
    ];
    Ok(OciImagePlan {
        project_id,
        publish_id,
        source_digest,
        image_reference,
        labels,
        entrypoint,
        environment,
    })
}

/// Digest the canonical image config payload before it is sent to a registry.
pub async fn push_manifest(
    client: &reqwest::Client,
    registry: &str,
    repository: &str,
    reference: &str,
    api_key: &str,
    manifest: Vec<u8>,
    media_type: &str,
) -> Result<String, OciImageError> {
    let base = registry.trim_end_matches('/');
    let manifest_url = format!("{base}/v2/{repository}/manifests/{reference}");
    let response = client
        .put(&manifest_url)
        .header(AUTHORIZATION, format!("Basic {}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, format!("ci:{api_key}").as_bytes())))
        .header(CONTENT_TYPE, media_type)
        .body(manifest)
        .send()
        .await
        .map_err(|_| OciImageError::Request)?;
    if response.status().is_success() {
        return response
            .headers()
            .get("docker-content-digest")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string)
            .ok_or(OciImageError::DigestMissing);
    }
    let status = response.status();
    let challenge = response.headers().get(WWW_AUTHENTICATE).cloned();
    if status == reqwest::StatusCode::UNAUTHORIZED && challenge.is_some() {
        return Err(OciImageError::Authentication);
    }
    let _ = response.bytes().await;
    Err(OciImageError::RegistryRejected(status.as_u16()))
}

pub fn config_digest(plan: &OciImagePlan) -> String {
    let mut hasher = Sha256::new();
    hasher.update(plan.image_reference.as_bytes());
    hasher.update(b"\0");
    for (key, value) in &plan.labels {
        hasher.update(key.as_bytes());
        hasher.update(b"=");
        hasher.update(value.as_bytes());
        hasher.update(b"\0");
    }
    for part in &plan.entrypoint {
        hasher.update(part.as_bytes());
        hasher.update(b"\0");
    }
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pushes_manifest_with_shipyard_api_key_and_returns_registry_digest() {
        let server = wiremock::MockServer::start().await;
        let digest = format!("sha256:{}", "c".repeat(64));
        wiremock::Mock::given(wiremock::matchers::method("PUT"))
            .and(wiremock::matchers::path("/v2/acme/demo/web/manifests/source-abc"))
            .and(wiremock::matchers::header("authorization", "Basic Y2k6c2hpcF9zZWNyZXQ="))
            .and(wiremock::matchers::header("content-type", "application/vnd.oci.image.manifest.v1+json"))
            .respond_with(wiremock::ResponseTemplate::new(201).insert_header("docker-content-digest", digest.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let got = push_manifest(&reqwest::Client::new(), &server.uri(), "acme/demo/web", "source-abc", "ship_secret", b"{}".to_vec(), "application/vnd.oci.image.manifest.v1+json").await.unwrap();
        assert_eq!(got, digest);
    }

    #[test]
    fn plan_is_digest_addressed_and_labels_the_publish() {
        let digest = "a".repeat(64);
        let plan = plan(
            Uuid::nil(),
            Uuid::from_u128(1),
            &digest,
            Some("asia-docker.pkg.dev"),
            Some("nomi/apps/demo"),
            vec!["node".into(), "server.js".into()],
            vec![("NODE_ENV".into(), "production".into())],
        )
        .unwrap();
        assert_eq!(
            plan.image_reference,
            format!("asia-docker.pkg.dev/nomi/apps/demo:source-aaaaaaaaaaaaaaaa")
        );
        assert!(plan.labels.iter().any(
            |(key, value)| key == "io.nomi.publish" && value == &Uuid::from_u128(1).to_string()
        ));
        assert_eq!(config_digest(&plan).len(), 64);
    }

    #[test]
    fn plan_rejects_missing_registry_invalid_digest_and_empty_entrypoint() {
        let digest = "b".repeat(64);
        assert_eq!(
            plan(
                Uuid::nil(),
                Uuid::nil(),
                &digest,
                None,
                Some("apps/demo"),
                vec!["node".into()],
                vec![]
            ),
            Err(OciImageError::RegistryMissing)
        );
        assert_eq!(
            plan(
                Uuid::nil(),
                Uuid::nil(),
                "bad",
                Some("registry"),
                Some("apps/demo"),
                vec!["node".into()],
                vec![]
            ),
            Err(OciImageError::RepositoryInvalid)
        );
        assert_eq!(
            plan(
                Uuid::nil(),
                Uuid::nil(),
                &digest,
                Some("registry"),
                Some("apps/demo"),
                vec![],
                vec![]
            ),
            Err(OciImageError::EntrypointEmpty)
        );
    }
}
