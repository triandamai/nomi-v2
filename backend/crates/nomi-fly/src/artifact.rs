use std::io::Read;

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tar::{Archive, Builder, Header};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlyArtifactKind {
    Static,
    NodeSsr,
}

#[derive(Debug, Clone)]
pub struct FlyBuildArtifact {
    pub stack: String,
    pub kind: FlyArtifactKind,
    pub entrypoint: Option<String>,
    pub static_dir: String,
    pub tar_gz: Vec<u8>,
    pub runner_used: Option<String>,
}

impl FlyBuildArtifact {
    pub fn static_only(files: Vec<(String, Vec<u8>)>) -> Result<Self, String> {
        if files.is_empty() {
            return Err("no static files to pack".to_string());
        }
        let enc = GzEncoder::new(Vec::new(), Compression::default());
        let mut builder = Builder::new(enc);
        for (raw_path, bytes) in files {
            let clean = raw_path.trim_start_matches('/').trim_start_matches("./");
            if clean.is_empty() || clean.split('/').any(|seg| seg == "..") {
                continue;
            }
            let mut header = Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append_data(&mut header, clean, bytes.as_slice())
                .map_err(|e| format!("pack {clean}: {e}"))?;
        }
        let tar_gz = builder
            .into_inner()
            .map_err(|e| format!("finish tar: {e}"))?
            .finish()
            .map_err(|e| format!("finish gzip: {e}"))?;
        Ok(Self {
            stack: "static".to_string(),
            kind: FlyArtifactKind::Static,
            entrypoint: None,
            static_dir: ".".to_string(),
            tar_gz,
            runner_used: None,
        })
    }

    pub fn from_tar_gz(stack: &str, tar_gz: Vec<u8>) -> Result<Self, String> {
        let decoder = GzDecoder::new(tar_gz.as_slice());
        let mut archive = Archive::new(decoder);
        let entries = archive
            .entries()
            .map_err(|e| format!("read tar entries: {e}"))?;

        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("invalid tar entry: {e}"))?;
            if let Ok(path) = entry.path() {
                let norm = path
                    .to_string_lossy()
                    .trim_start_matches("./")
                    .trim_start_matches('/')
                    .to_string();
                if !norm.is_empty() {
                    paths.push(norm);
                }
            }
        }
        if paths.is_empty() {
            return Err("build archive contained no files".to_string());
        }

        let (kind, entrypoint, static_dir) = detect_entrypoint(&paths);
        Ok(Self {
            stack: stack.to_string(),
            kind,
            entrypoint,
            static_dir,
            tar_gz,
            runner_used: None,
        })
    }

    pub fn peek_bytes(tar_gz: &[u8], wanted: &str) -> Option<Vec<u8>> {
        let decoder = GzDecoder::new(tar_gz);
        let mut archive = Archive::new(decoder);
        let entries = archive.entries().ok()?;
        for entry in entries.flatten() {
            let norm = entry
                .path()
                .ok()?
                .to_string_lossy()
                .trim_start_matches("./")
                .trim_start_matches('/')
                .to_string();
            if norm == wanted {
                let mut buf = Vec::new();
                let mut entry = entry;
                entry.read_to_end(&mut buf).ok()?;
                return Some(buf);
            }
        }
        None
    }
}

pub fn detect_entrypoint(paths: &[String]) -> (FlyArtifactKind, Option<String>, String) {
    let has = |target: &str| paths.iter().any(|p| p == target);
    let has_prefix = |prefix: &str| paths.iter().any(|p| p.starts_with(prefix));

    for entry in ["build/index.js", "dist/server/entry.mjs", "server/index.mjs"] {
        if has(entry) {
            let static_dir = if has_prefix("build/client/") {
                "build/client"
            } else if has_prefix("dist/client/") {
                "dist/client"
            } else {
                "."
            };
            return (
                FlyArtifactKind::NodeSsr,
                Some(entry.to_string()),
                static_dir.to_string(),
            );
        }
    }

    let static_dir = if has("dist/index.html") {
        "dist"
    } else if has("build/index.html") {
        "build"
    } else if has("build/client/index.html") {
        "build/client"
    } else {
        "."
    };
    (FlyArtifactKind::Static, None, static_dir.to_string())
}

pub fn sign_artifact_token(key: &[u8; 32], project_id: &str, publish_id: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(format!("fly-artifact:{project_id}:{publish_id}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify_artifact_token(
    key: &[u8; 32],
    project_id: &str,
    publish_id: &str,
    token: &str,
) -> bool {
    let Ok(provided) = hex::decode(token.trim()) else {
        return false;
    };
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(format!("fly-artifact:{project_id}:{publish_id}").as_bytes());
    mac.verify_slice(&provided).is_ok()
}
