use std::collections::BTreeMap;
use std::io::{Read, Write};

use base64::Engine;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const STATIC_ASSETS_WORKER: &str =
    "export default { async fetch(request, env) { return env.ASSETS.fetch(request); } };\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetsRoutingMode {
    WorkerWithAssets,
    SinglePageApp,
    StaticFiles,
}

impl AssetsRoutingMode {
    pub fn not_found_handling(self) -> &'static str {
        match self {
            Self::SinglePageApp => "single-page-application",
            Self::WorkerWithAssets | Self::StaticFiles => "none",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerModule {
    pub name: String,
    pub content_type: String,
    #[serde(with = "base64_bytes")]
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticAsset {
    pub path: String,
    pub content_type: String,
    pub hash: String,
    #[serde(with = "base64_bytes")]
    pub bytes: Vec<u8>,
}

impl StaticAsset {
    pub fn new(path: impl Into<String>, bytes: Vec<u8>) -> Self {
        let normalized = normalize_asset_path(&path.into());
        let content_type = guess_content_type(&normalized).to_string();
        let hash = compute_asset_hash(&normalized, &bytes);
        Self {
            path: normalized,
            content_type,
            hash,
            bytes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildArtifact {
    pub main_module: String,
    #[serde(with = "base64_bytes")]
    pub worker_script: Vec<u8>,
    pub additional_modules: Vec<WorkerModule>,
    pub assets: Vec<StaticAsset>,
    pub routing_mode: AssetsRoutingMode,
    pub runner_used: Option<String>,
}

impl BuildArtifact {
    pub fn static_only(files: Vec<(String, Vec<u8>)>, spa_fallback: bool) -> Result<Self, String> {
        let mut by_path: BTreeMap<String, StaticAsset> = BTreeMap::new();
        for (path, bytes) in files {
            let trimmed = path.trim().trim_start_matches("./").trim_start_matches('/');
            if trimmed.is_empty() || should_skip_static_meta(trimmed) {
                continue;
            }
            let asset = StaticAsset::new(trimmed, bytes);
            by_path.insert(asset.path.clone(), asset);
        }
        if by_path.is_empty() {
            return Err("build output contained no static files to publish".to_string());
        }
        Ok(Self {
            main_module: "index.mjs".to_string(),
            worker_script: STATIC_ASSETS_WORKER.as_bytes().to_vec(),
            additional_modules: Vec::new(),
            assets: by_path.into_values().collect(),
            routing_mode: if spa_fallback {
                AssetsRoutingMode::SinglePageApp
            } else {
                AssetsRoutingMode::StaticFiles
            },
            runner_used: None,
        })
    }

    /// Parses compiled build output files from `.svelte-kit/cloudflare`, `dist`, `build`, or root.
    pub fn from_built_files(stack: &str, files: Vec<(String, Vec<u8>)>) -> Result<Self, String> {
        let cleaned: Vec<(String, Vec<u8>)> = files
            .into_iter()
            .filter_map(|(p, b)| {
                let norm = p.trim().trim_start_matches("./").trim_start_matches('/').to_string();
                (!norm.is_empty()).then_some((norm, b))
            })
            .collect();

        if cleaned.is_empty() {
            return Err("build produced no files".to_string());
        }

        let root_prefix = detect_output_prefix(&cleaned);
        let stripped: Vec<(String, Vec<u8>)> = cleaned
            .into_iter()
            .filter_map(|(p, b)| match &root_prefix {
                Some(prefix) => p.strip_prefix(prefix).map(|rest| (rest.to_string(), b)),
                None => Some((p, b)),
            })
            .filter(|(p, _)| !p.is_empty())
            .collect();

        // Case 1: Single-file `_worker.js` or `_worker.mjs` (SvelteKit adapter-cloudflare).
        if let Some(pos) = stripped.iter().position(|(p, _)| p == "_worker.js" || p == "_worker.mjs") {
            let (worker_name, worker_bytes) = stripped[pos].clone();
            let mut assets = BTreeMap::new();
            let mut additional_modules = Vec::new();
            for (idx, (path, bytes)) in stripped.into_iter().enumerate() {
                if idx == pos || should_skip_static_meta(&path) {
                    continue;
                }
                if path.starts_with("_worker.js/") {
                    let rel = path.clone();
                    additional_modules.push(WorkerModule {
                        content_type: module_content_type(&rel).to_string(),
                        name: rel,
                        bytes,
                    });
                } else {
                    let asset = StaticAsset::new(path, bytes);
                    assets.insert(asset.path.clone(), asset);
                }
            }
            return Ok(Self {
                main_module: worker_name,
                worker_script: worker_bytes,
                additional_modules,
                assets: assets.into_values().collect(),
                routing_mode: AssetsRoutingMode::WorkerWithAssets,
                runner_used: None,
            });
        }

        // Case 2: Directory `_worker.js/index.js` or `_worker.js/index.mjs` (Astro adapter-cloudflare).
        if let Some(pos) = stripped
            .iter()
            .position(|(p, _)| p == "_worker.js/index.js" || p == "_worker.js/index.mjs")
        {
            let (main_full, worker_bytes) = stripped[pos].clone();
            let main_module = main_full
                .strip_prefix("_worker.js/")
                .unwrap_or(&main_full)
                .to_string();
            let mut additional_modules = Vec::new();
            let mut assets = BTreeMap::new();
            for (idx, (path, bytes)) in stripped.into_iter().enumerate() {
                if idx == pos || should_skip_static_meta(&path) {
                    continue;
                }
                if let Some(rel) = path.strip_prefix("_worker.js/") {
                    additional_modules.push(WorkerModule {
                        content_type: module_content_type(rel).to_string(),
                        name: rel.to_string(),
                        bytes,
                    });
                } else {
                    let asset = StaticAsset::new(path, bytes);
                    assets.insert(asset.path.clone(), asset);
                }
            }
            return Ok(Self {
                main_module,
                worker_script: worker_bytes,
                additional_modules,
                assets: assets.into_values().collect(),
                routing_mode: AssetsRoutingMode::WorkerWithAssets,
                runner_used: None,
            });
        }

        // Case 3: Pure static / SPA output (`react`, `svelte`, `vue`, `static`, static `astro`).
        let spa_fallback = matches!(stack, "react" | "svelte" | "vue");
        Self::static_only(stripped, spa_fallback)
    }

    pub fn pack(&self) -> Result<Vec<u8>, String> {
        let json = serde_json::to_vec(self).map_err(|e| format!("serialize artifact: {e}"))?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&json)
            .map_err(|e| format!("compress artifact: {e}"))?;
        encoder.finish().map_err(|e| format!("finish compressing artifact: {e}"))
    }

    pub fn unpack(bytes: &[u8]) -> Result<Self, String> {
        let mut decoder = GzDecoder::new(bytes);
        let mut json = Vec::new();
        decoder
            .read_to_end(&mut json)
            .map_err(|e| format!("decompress artifact: {e}"))?;
        serde_json::from_slice(&json).map_err(|e| format!("parse artifact: {e}"))
    }
}

fn detect_output_prefix(files: &[(String, Vec<u8>)]) -> Option<&'static str> {
    const PREFIXES: [&str; 4] = [
        ".svelte-kit/cloudflare/",
        "dist/",
        "build/client/",
        "build/",
    ];
    for prefix in PREFIXES {
        if files.iter().any(|(p, _)| p.starts_with(prefix))
            && files.iter().all(|(p, _)| p.starts_with(prefix))
        {
            return Some(prefix);
        }
    }
    if files.iter().any(|(p, _)| p.starts_with(".svelte-kit/cloudflare/")) {
        return Some(".svelte-kit/cloudflare/");
    }
    None
}

fn should_skip_static_meta(path: &str) -> bool {
    let base = path.rsplit('/').next().unwrap_or(path);
    base == ".DS_Store"
        || path == "_headers"
        || path == "_redirects"
        || path == "_routes.json"
        || path == ".assetsignore"
}

pub fn normalize_asset_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches("./").trim_start_matches('/');
    format!("/{trimmed}")
}

pub fn compute_asset_hash(path: &str, bytes: &[u8]) -> String {
    let ext = path
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let mut hasher = Sha256::new();
    hasher.update(encoded.as_bytes());
    hasher.update(ext.as_bytes());
    let digest = hex::encode(hasher.finalize());
    digest[..32].to_string()
}

pub fn module_content_type(name: &str) -> &'static str {
    if name.ends_with(".wasm") {
        "application/wasm"
    } else {
        "application/javascript+module"
    }
}

pub fn guess_content_type(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" | "map" | "webmanifest" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "txt" | "xml" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

mod base64_bytes {
    use base64::Engine;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&base64::engine::general_purpose::STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let encoded = String::deserialize(deserializer)?;
        base64::engine::general_purpose::STANDARD
            .decode(encoded.as_bytes())
            .map_err(serde::de::Error::custom)
    }
}
