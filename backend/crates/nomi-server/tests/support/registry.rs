//! A small working container registry: it asks for a token, checks every digest and size it is
//! sent, and refuses a manifest whose parts it doesn't hold.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const KEY: &str = "ship_registry_key_value";
pub const REPOSITORY: &str = "acme/apps/web";
const TOKEN: &str = "short-lived";

pub fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

#[derive(Default)]
pub struct Held {
    blobs: HashMap<String, Bytes>,
    manifests: HashMap<String, Bytes>,
    pub uploads: usize,
}

#[derive(Clone)]
pub struct Fake {
    pub url: String,
    pub held: Arc<Mutex<Held>>,
}

#[allow(dead_code)]
impl Fake {
    pub async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fake = Fake { url: format!("http://{}", listener.local_addr().unwrap()), held: Arc::default() };
        let app = axum::Router::new().route("/auth/registry/token", get(token)).route("/v2/*rest", any(registry)).with_state(fake.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        fake.seed_base();
        fake
    }

    pub fn host(&self) -> &str {
        self.url.trim_start_matches("http://")
    }

    fn put_blob(&self, bytes: Vec<u8>) -> (String, usize) {
        let (name, size) = (digest(&bytes), bytes.len());
        self.held.lock().unwrap().blobs.insert(name.clone(), bytes.into());
        (name, size)
    }

    /// A base image for two platforms, as node's is.
    fn seed_base(&self) {
        let (layer, layer_size) = self.put_blob(b"base layer".to_vec());
        let config = json!({"architecture":"amd64","os":"linux","config":{"Env":["PATH=/usr/bin","NODE_VERSION=22"],"Cmd":["node"],"Entrypoint":["docker-entrypoint.sh"]},"rootfs":{"type":"layers","diff_ids":["sha256:base"]},"history":[{"created_by":"base"}]});
        let (config, config_size) = self.put_blob(config.to_string().into_bytes());
        let manifest = json!({"schemaVersion":2,"mediaType":"application/vnd.docker.distribution.manifest.v2+json",
            "config":{"mediaType":"application/vnd.docker.container.image.v1+json","digest":config,"size":config_size},
            "layers":[{"mediaType":"application/vnd.docker.image.rootfs.diff.tar.gzip","digest":layer,"size":layer_size}]}).to_string();
        let index = json!({"schemaVersion":2,"mediaType":"application/vnd.oci.image.index.v1+json","manifests":[
            {"digest":digest(b"arm"),"size":3,"mediaType":"x","platform":{"os":"linux","architecture":"arm64"}},
            {"digest":digest(manifest.as_bytes()),"size":manifest.len(),"mediaType":"x","platform":{"os":"linux","architecture":"amd64"}}]});
        let mut held = self.held.lock().unwrap();
        held.manifests.insert(format!("library/node@{}", digest(manifest.as_bytes())), manifest.into());
        held.manifests.insert("library/node@22-alpine".into(), index.to_string().into());
    }

    pub fn pushed(&self, name: &str) -> Option<Value> {
        self.held.lock().unwrap().manifests.get(&format!("acme/apps/web@{name}")).map(|m| serde_json::from_slice(m).unwrap())
    }

    pub fn blob(&self, name: &Value) -> Bytes {
        self.held.lock().unwrap().blobs[name.as_str().unwrap()].clone()
    }
}

async fn token(Query(asked): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    use base64::Engine;
    let basic = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("ci:{KEY}")));
    let scope = asked.get("scope").cloned().unwrap_or_default();
    match headers.get("authorization").and_then(|a| a.to_str().ok()) {
        Some(sent) if sent == basic => axum::Json(json!({ "token": TOKEN })).into_response(),
        None if scope == "repository:library/node:pull" => axum::Json(json!({ "token": "anonymous" })).into_response(),
        _ => StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn registry(State(fake): State<Fake>, method: Method, Path(rest): Path<String>, Query(query): Query<HashMap<String, String>>, headers: HeaderMap, body: Bytes) -> Response {
    let base = rest.starts_with("library/node/");
    let scope = if base { "repository:library/node:pull" } else { "repository:acme/apps/web:pull,push" };
    let sent = headers.get("authorization").and_then(|a| a.to_str().ok()).unwrap_or_default();
    if sent != format!("Bearer {}", if base { "anonymous" } else { TOKEN }) {
        let challenge = format!("Bearer realm=\"{}/auth/registry/token\",service=\"registry\",scope=\"{scope}\"", fake.url);
        return (StatusCode::UNAUTHORIZED, [("www-authenticate", challenge)]).into_response();
    }
    let mut held = fake.held.lock().unwrap();
    if let Some((repository, name)) = rest.split_once("/manifests/") {
        if method == Method::GET {
            return held.manifests.get(&format!("{repository}@{name}")).cloned().map_or(StatusCode::NOT_FOUND.into_response(), IntoResponse::into_response);
        }
        let manifest: Value = serde_json::from_slice(&body).unwrap();
        for part in manifest["layers"].as_array().unwrap().iter().chain([&manifest["config"]]) {
            let blob = held.blobs.get(part["digest"].as_str().unwrap());
            if blob.is_none_or(|b| b.len() as u64 != part["size"].as_u64().unwrap()) {
                return StatusCode::BAD_REQUEST.into_response();
            }
        }
        let name_of = digest(&body);
        held.manifests.insert(format!("{repository}@{name}"), body.clone());
        held.manifests.insert(format!("{repository}@{name_of}"), body);
        return (StatusCode::CREATED, [("docker-content-digest", name_of)]).into_response();
    }
    if rest.ends_with("/blobs/uploads/") && method == Method::POST {
        return (StatusCode::ACCEPTED, [("location", format!("/v2/{rest}upload-1?_state=a%2Bb"))]).into_response();
    }
    if rest.ends_with("/upload-1") && method == Method::PUT {
        if query["_state"] != "a+b" || digest(&body) != query["digest"] {
            return StatusCode::BAD_REQUEST.into_response();
        }
        held.uploads += 1;
        held.blobs.insert(query["digest"].clone(), body);
        return StatusCode::CREATED.into_response();
    }
    let name = rest.rsplit('/').next().unwrap();
    // The base's blobs aren't in the app's repository until something was pushed there.
    let there = held.blobs.contains_key(name) && (base || held.uploads >= 3);
    match (method, there) {
        (Method::HEAD, true) => StatusCode::OK.into_response(),
        (Method::GET, true) => held.blobs[name].clone().into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
