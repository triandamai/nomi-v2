//! Turns a publish's build into a container image and pushes it, without a container engine: the
//! base image's layers are copied as they are, and the app is one layer on top. The image starts
//! the way the Fly Machine does (`nomi_fly::BOOT_SCRIPT_MJS`), so any host that runs containers
//! can run it. Nothing is sent before the layer has been searched for credentials.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::time::Duration;

use bytes::Bytes;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use nomi_fly::{FlyBuildArtifact, BOOT_SCRIPT_MJS};
use reqwest::header::{ACCEPT, CONTENT_TYPE, LOCATION, WWW_AUTHENTICATE};
use reqwest::{Method, StatusCode, Url};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::oci_image::{plan, push_manifest, token_url_from_challenge, OciImageError, OciImagePlan};

const MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const CONFIG: &str = "application/vnd.oci.image.config.v1+json";
const LAYER: &str = "application/vnd.oci.image.layer.v1.tar+gzip";
const DOCKER_LAYER: &str = "application/vnd.docker.image.rootfs.diff.tar.gzip";
const MANIFEST_KINDS: &str = "application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.docker.distribution.manifest.v2+json";
const DOCKER_HUB: &str = "registry-1.docker.io";
const BOOT_PATH: &str = "nomi/boot.mjs";
/// The `node` account of the official images; a number, so a host can tell it isn't root.
const APP_USER: u64 = 1000;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The longest a registry may stay silent; a large layer may take longer as long as it moves.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(120);
/// Shorter values (`true`, a port) would be found in any app.
const SHORTEST_SECRET: usize = 12;

/// Where an app's images are pushed.
#[derive(Clone)]
pub struct RegistryTarget {
    base: Url,
    host: String,
    repository: String,
    key: String,
}

impl std::fmt::Debug for RegistryTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistryTarget").field("host", &self.host).field("repository", &self.repository).finish_non_exhaustive()
    }
}

/// `host` with its scheme: https, or http for a registry on this computer.
fn registry_base(host: &str) -> Result<(Url, String), OciImageError> {
    let bare = host.trim().trim_end_matches('/');
    let bare = bare.strip_prefix("https://").or_else(|| bare.strip_prefix("http://")).unwrap_or(bare);
    let local = matches!(bare.split(':').next(), Some("127.0.0.1" | "localhost"));
    if host.trim().starts_with("http://") && !local {
        return Err(OciImageError::RegistryMissing);
    }
    let base = Url::parse(&format!("{}://{bare}", if local { "http" } else { "https" })).map_err(|_| OciImageError::RegistryMissing)?;
    if bare.is_empty() || base.path() != "/" || base.query().is_some() || !base.username().is_empty() {
        return Err(OciImageError::RegistryMissing);
    }
    Ok((base, bare.to_string()))
}

impl RegistryTarget {
    pub fn new(host: &str, repository: &str, key: &str) -> Result<Self, OciImageError> {
        let (base, host) = registry_base(host)?;
        let repository = repository.trim().trim_matches('/');
        let clean = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b)) && !part.starts_with('.');
        if !repository.split('/').all(clean) {
            return Err(OciImageError::RepositoryInvalid);
        }
        Ok(Self { base, host, repository: repository.to_string(), key: key.to_string() })
    }

    /// The registry in Admin → Configuration; `None` when it isn't set up.
    pub fn configured(settings: &crate::configuration::BuildRunnerSettings) -> Option<Result<Self, OciImageError>> {
        let (host, repository, key) = (settings.shipyard_registry_url.as_deref()?, settings.shipyard_registry_repository.as_deref()?, settings.shipyard_registry_key.as_deref()?);
        Some(Self::new(host, repository, key))
    }

    pub fn reference(&self, digest: &str) -> String {
        format!("{}/{}@{digest}", self.host, self.repository)
    }
}

pub struct ImageRequest<'a> {
    pub base_image: String,
    pub project_id: Uuid,
    pub publish_id: Uuid,
    pub source_digest: String,
    pub artifact: &'a FlyBuildArtifact,
    /// Values that must not be in the image.
    pub secrets: &'a [String],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushedImage {
    /// `host/repository@sha256:…`: always this exact image.
    pub reference: String,
    pub digest: String,
    pub tag: String,
    pub base_image: String,
    pub base_digest: String,
}

fn digest_of(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

/// One repository of a registry. A token is asked for when the registry asks for one.
struct Repository {
    http: reqwest::Client,
    base: Url,
    name: String,
    key: Option<String>,
    token: Mutex<Option<String>>,
}

impl Repository {
    fn new(base: Url, name: String, key: Option<String>) -> Result<Self, OciImageError> {
        let http = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT).read_timeout(SILENCE_TIMEOUT).build().map_err(|_| OciImageError::Request)?;
        Ok(Self { http, base, name, key, token: Mutex::default() })
    }

    fn at(&self, path: &str) -> Result<Url, OciImageError> {
        self.base.join(&format!("/v2/{}/{path}", self.name)).map_err(|_| OciImageError::RepositoryInvalid)
    }

    async fn send(&self, method: Method, url: Url, body: Option<Bytes>) -> Result<reqwest::Response, OciImageError> {
        // An upload may be sent to another host, by an address that needs no credential of ours.
        let ours = url.origin() == self.base.origin();
        for retry in [false, true] {
            let mut request = self.http.request(method.clone(), url.clone());
            if method == Method::GET {
                request = request.header(ACCEPT, MANIFEST_KINDS);
            }
            if let Some(token) = self.token.lock().await.as_ref().filter(|_| ours) {
                request = request.bearer_auth(token);
            }
            if let Some(body) = &body {
                request = request.header(CONTENT_TYPE, "application/octet-stream").body(body.clone());
            }
            let answer = request.send().await.map_err(|_| OciImageError::Request)?;
            if answer.status() != StatusCode::UNAUTHORIZED {
                return Ok(answer);
            }
            if retry || !ours {
                break;
            }
            let challenge = answer.headers().get(WWW_AUTHENTICATE).and_then(|v| v.to_str().ok()).ok_or(OciImageError::Authentication)?;
            let token = self.ask_for_token(challenge).await?;
            *self.token.lock().await = Some(token);
        }
        Err(OciImageError::Authentication)
    }

    async fn ask_for_token(&self, challenge: &str) -> Result<String, OciImageError> {
        let mut request = self.http.get(token_url_from_challenge(challenge, self.base.as_str(), &self.name)?);
        if let Some(key) = &self.key {
            request = request.basic_auth("ci", Some(key));
        }
        let answer = request.send().await.map_err(|_| OciImageError::Request)?.error_for_status().map_err(|_| OciImageError::Authentication)?;
        let body: Value = answer.json().await.map_err(|_| OciImageError::TokenResponse)?;
        body.get("token").or_else(|| body.get("access_token")).and_then(Value::as_str).map(str::to_string).ok_or(OciImageError::TokenResponse)
    }

    async fn read(&self, path: &str) -> Result<Bytes, OciImageError> {
        let answer = accepted(self.send(Method::GET, self.at(path)?, None).await?)?;
        let bytes = answer.bytes().await.map_err(|_| OciImageError::Request)?;
        match path.rsplit('/').next() {
            Some(name) if name.starts_with("sha256:") && digest_of(&bytes) != name => Err(OciImageError::DigestMismatch),
            _ => Ok(bytes),
        }
    }

    async fn has(&self, digest: &str) -> Result<bool, OciImageError> {
        let answer = self.send(Method::HEAD, self.at(&format!("blobs/{digest}"))?, None).await?;
        Ok(answer.status().is_success())
    }

    async fn upload(&self, digest: &str, bytes: Bytes) -> Result<(), OciImageError> {
        let started = accepted(self.send(Method::POST, self.at("blobs/uploads/")?, Some(Bytes::new())).await?)?;
        let location = started.headers().get(LOCATION).and_then(|l| l.to_str().ok()).ok_or(OciImageError::Request)?;
        let mut to = started.url().join(location).map_err(|_| OciImageError::Request)?;
        to.query_pairs_mut().append_pair("digest", digest);
        accepted(self.send(Method::PUT, to, Some(bytes)).await?).map(drop)
    }
}

fn accepted(answer: reqwest::Response) -> Result<reqwest::Response, OciImageError> {
    if answer.status().is_success() {
        Ok(answer)
    } else {
        Err(OciImageError::RegistryRejected(answer.status().as_u16()))
    }
}

struct Base {
    repository: Repository,
    digest: String,
    layers: Vec<Value>,
    config: Value,
}

/// The parts of an image name: `node:22-alpine` is Docker Hub's `library/node`.
fn locate(image: &str) -> Result<(Repository, String), OciImageError> {
    let image = image.trim();
    let (host, rest) = match image.split_once('/') {
        Some((host, rest)) if host.contains(['.', ':']) || host == "localhost" => (host, rest.to_string()),
        Some(_) => (DOCKER_HUB, image.to_string()),
        None => (DOCKER_HUB, format!("library/{image}")),
    };
    let host = if host == "docker.io" { DOCKER_HUB } else { host };
    let (name, reference) = rest.split_once('@').or_else(|| rest.split_once(':')).unwrap_or((&rest, "latest"));
    let name = name.split(':').next().unwrap_or(name);
    let (base, _) = registry_base(host)?;
    Ok((Repository::new(base, name.to_string(), None)?, reference.to_string()))
}

fn parsed(bytes: &[u8]) -> Result<Value, OciImageError> {
    serde_json::from_slice(bytes).map_err(|_| OciImageError::BaseImage)
}

async fn read_base(image: &str) -> Result<Base, OciImageError> {
    let (repository, reference) = locate(image)?;
    let mut bytes = repository.read(&format!("manifests/{reference}")).await?;
    let mut manifest = parsed(&bytes)?;
    if let Some(platforms) = manifest["manifests"].as_array() {
        let wanted = platforms.iter().find(|m| m["platform"]["os"] == "linux" && m["platform"]["architecture"] == "amd64").and_then(|m| m["digest"].as_str());
        bytes = repository.read(&format!("manifests/{}", wanted.ok_or(OciImageError::BaseImage)?)).await?;
        manifest = parsed(&bytes)?;
    }
    let config = manifest["config"]["digest"].as_str().ok_or(OciImageError::BaseImage)?;
    let config = parsed(&repository.read(&format!("blobs/{config}")).await?)?;
    let layers = manifest["layers"].as_array().filter(|l| !l.is_empty()).ok_or(OciImageError::BaseImage)?;
    let layers = layers
        .iter()
        .map(|layer| {
            let kind = layer["mediaType"].as_str().map(|kind| if kind == DOCKER_LAYER { LAYER } else { kind });
            json!({ "mediaType": kind, "digest": layer["digest"], "size": layer["size"] })
        })
        .collect();
    Ok(Base { digest: digest_of(&bytes), repository, layers, config })
}

struct AppLayer {
    gzip: Bytes,
    /// The digest of the layer unpacked, which the image's config lists.
    unpacked: String,
}

fn names_a_credential(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let dotenv = (name == ".env" || name.starts_with(".env.")) && !matches!(name, ".env.example" | ".env.sample");
    dotenv
        || matches!(name, ".npmrc" | ".netrc" | ".pgpass" | "id_rsa" | "id_ecdsa" | "id_ed25519")
        || [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"].iter().any(|end| name.ends_with(end))
}

/// Packs the build as the image's own layer: in a fixed order, with no times, so the same build
/// is the same layer. Refuses one that holds a credential: a file named like one (a dependency's
/// test fixtures aside), or one of `secrets` anywhere in it.
fn app_layer(tar_gz: &[u8], secrets: &[String]) -> Result<AppLayer, OciImageError> {
    let broken = |_| OciImageError::Layer;
    let searches: Vec<_> = secrets.iter().filter(|s| s.len() >= SHORTEST_SECRET).map(|s| memchr::memmem::Finder::new(s.as_bytes())).collect();
    let mut entries = BTreeMap::new();
    let mut archive = tar::Archive::new(GzDecoder::new(tar_gz));
    for entry in archive.entries().map_err(broken)? {
        let mut entry = entry.map_err(broken)?;
        let kind = entry.header().entry_type();
        let path = entry.path().map_err(broken)?.to_string_lossy().trim_start_matches("./").trim_end_matches('/').to_string();
        if path.is_empty() || path == "." {
            continue;
        }
        if path.starts_with('/') || path.split('/').any(|part| part == "..") {
            return Err(OciImageError::Layer);
        }
        let link = entry.link_name().map_err(broken)?.map(|l| l.to_string_lossy().into_owned());
        let link = if kind.is_hard_link() { link.map(|l| format!("app/{}", l.trim_start_matches("./"))) } else { link };
        if !(kind.is_file() || kind.is_dir() || kind.is_symlink() || kind.is_hard_link()) {
            return Err(OciImageError::Layer);
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(broken)?;
        let dependency = path.split('/').any(|part| part == "node_modules");
        if kind.is_file() && ((!dependency && names_a_credential(&path)) || searches.iter().any(|s| s.find(&bytes).is_some())) {
            return Err(OciImageError::CredentialFound { path });
        }
        let runs = kind.is_dir() || entry.header().mode().map_err(broken)? & 0o111 != 0;
        entries.insert(format!("app/{path}"), (kind, runs, link, bytes));
    }

    let mut tar = tar::Builder::new(Vec::new());
    let mut add = |path: &str, kind: tar::EntryType, runs: bool, owner: u64, link: Option<&str>, bytes: &[u8]| {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_mode(if runs { 0o755 } else { 0o644 });
        header.set_uid(owner);
        header.set_gid(owner);
        header.set_mtime(0);
        header.set_size(bytes.len() as u64);
        match link {
            Some(link) => tar.append_link(&mut header, path, link),
            None => tar.append_data(&mut header, path, bytes),
        }
        .map_err(broken)
    };
    add("app/", tar::EntryType::Directory, true, APP_USER, None, &[])?;
    // A hard link can only be unpacked once the file it names is there.
    let (links, files): (Vec<_>, Vec<_>) = entries.iter().partition(|(_, (kind, ..))| kind.is_hard_link());
    for (path, (kind, runs, link, bytes)) in files.into_iter().chain(links) {
        add(path, *kind, *runs, APP_USER, link.as_deref(), bytes)?;
    }
    add("nomi/", tar::EntryType::Directory, true, 0, None, &[])?;
    add(BOOT_PATH, tar::EntryType::Regular, false, 0, None, BOOT_SCRIPT_MJS.as_bytes())?;
    let tar = tar.into_inner().map_err(broken)?;
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(&tar).map_err(broken)?;
    Ok(AppLayer { unpacked: digest_of(&tar), gzip: gzip.finish().map_err(broken)?.into() })
}

/// The image's config: the base's, with the app's layer, environment and start command.
fn image_config(base: &Value, layer: &AppLayer, plan: &OciImagePlan) -> Result<Value, OciImageError> {
    let mut layers = base["rootfs"]["diff_ids"].as_array().cloned().ok_or(OciImageError::BaseImage)?;
    layers.push(json!(layer.unpacked));
    let mut environment = base["config"]["Env"].as_array().cloned().unwrap_or_default();
    environment.extend(plan.environment.iter().map(|(name, value)| json!(format!("{name}={value}"))));
    let mut history = base["history"].as_array().cloned().unwrap_or_default();
    history.push(json!({ "created_by": "nomi publish" }));
    let labels: BTreeMap<_, _> = plan.labels.iter().cloned().collect();
    Ok(json!({
        "architecture": "amd64",
        "os": "linux",
        "created": "1970-01-01T00:00:00Z",
        "config": { "Env": environment, "Entrypoint": plan.entrypoint, "User": format!("{APP_USER}:{APP_USER}"), "WorkingDir": "/app", "Labels": labels },
        "rootfs": { "type": "layers", "diff_ids": layers },
        "history": history,
    }))
}

fn described(kind: &str, bytes: &Bytes) -> Value {
    json!({ "mediaType": kind, "digest": digest_of(bytes), "size": bytes.len() })
}

/// Builds and pushes the image of one publish, and says exactly which image the registry holds.
pub async fn publish_image(target: &RegistryTarget, request: ImageRequest<'_>) -> Result<PushedImage, OciImageError> {
    let artifact = request.artifact;
    let mut environment = vec![("NODE_ENV".to_string(), "production".to_string()), ("NOMI_STATIC_DIR".to_string(), artifact.static_dir.clone())];
    environment.extend(artifact.entrypoint.iter().map(|entry| ("NOMI_ENTRYPOINT".to_string(), entry.clone())));
    let plan = plan(request.project_id, request.publish_id, &request.source_digest, Some(&target.host), Some(&target.repository), vec!["node".into(), format!("/{BOOT_PATH}")], environment)?;
    let (tar_gz, mut secrets) = (artifact.tar_gz.clone(), request.secrets.to_vec());
    secrets.push(target.key.clone());
    let layer = tokio::task::spawn_blocking(move || app_layer(&tar_gz, &secrets)).await.map_err(|_| OciImageError::Layer)??;

    let base = read_base(&request.base_image).await?;
    let config: Bytes = image_config(&base.config, &layer, &plan)?.to_string().into();
    let repository = Repository::new(target.base.clone(), target.repository.clone(), Some(target.key.clone()))?;
    for existing in &base.layers {
        let digest = existing["digest"].as_str().ok_or(OciImageError::BaseImage)?;
        if !repository.has(digest).await? {
            repository.upload(digest, base.repository.read(&format!("blobs/{digest}")).await?).await?;
        }
    }
    for bytes in [&layer.gzip, &config] {
        let digest = digest_of(bytes);
        if !repository.has(&digest).await? {
            repository.upload(&digest, bytes.clone()).await?;
        }
    }

    let mut layers = base.layers;
    layers.push(described(LAYER, &layer.gzip));
    let manifest = json!({ "schemaVersion": 2, "mediaType": MANIFEST, "config": described(CONFIG, &config), "layers": layers }).to_string().into_bytes();
    let expected = digest_of(&manifest);
    let tag = plan.image_reference.rsplit(':').next().unwrap_or_default().to_string();
    let digest = push_manifest(&repository.http, target.base.as_str(), &target.repository, &tag, &target.key, manifest, MANIFEST).await?;
    if digest != expected {
        return Err(OciImageError::DigestMismatch);
    }
    Ok(PushedImage { reference: target.reference(&digest), digest, tag, base_image: request.base_image, base_digest: base.digest })
}
