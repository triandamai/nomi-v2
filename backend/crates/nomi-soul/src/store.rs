//! Disk (`.md`) + S3 sync store for system souls.
//!
//! Boot lifecycle (`boot_sync`):
//! 1. If S3 is configured and `souls/<group>/<slug>.md` exists in S3, pull it to local
//!    `<SOUL_DIR>/<group>/<slug>.md` and load into memory.
//! 2. Else if `<SOUL_DIR>/<group>/<slug>.md` exists on local disk, load it into memory and
//!    upload it to S3 (when configured) so all replicas and workers see it.
//! 3. Else (first boot, nothing found in S3 or disk), seed the embedded `.md` file from the
//!    crate's `CATALOG` to `<SOUL_DIR>/<group>/<slug>.md`, upload to S3 (when configured),
//!    and load into memory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};
use nomi_storage::blob::BlobStore;
use nomi_storage::S3Config;
use serde::{Deserialize, Serialize};

use crate::catalog::{self, SoulSpec, CATALOG};
use crate::format::{self, ParseError, SoulDocument};

const S3_PREFIX: &str = "souls/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SoulSource {
    Seed,
    Disk,
    S3,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoadedSoul {
    pub id: String,
    pub doc: SoulDocument,
    pub source: SoulSource,
    pub customized: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct SyncReport {
    pub pulled_from_s3: usize,
    pub loaded_from_disk: usize,
    pub seeded_defaults: usize,
    pub uploaded_to_s3: usize,
    pub errors: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum SoulError {
    #[error("unknown soul '{0}'")]
    NotFound(String),
    #[error(transparent)]
    Invalid(#[from] ParseError),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage sync error: {0}")]
    Storage(String),
}

#[derive(Clone)]
pub struct SoulStore {
    disk_dir: PathBuf,
    s3: Arc<RwLock<Option<S3Config>>>,
    cache: Arc<RwLock<HashMap<String, LoadedSoul>>>,
}

pub fn default_soul_dir() -> PathBuf {
    std::env::var("SOUL_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("./data/souls"))
}

impl SoulStore {
    pub fn new(disk_dir: impl Into<PathBuf>, s3: Option<S3Config>) -> Self {
        let mut initial = HashMap::with_capacity(CATALOG.len());
        let now = Utc::now();
        for spec in CATALOG {
            if let Ok(doc) = format::parse_markdown(spec.seed_md) {
                initial.insert(
                    spec.id.to_string(),
                    LoadedSoul {
                        id: spec.id.to_string(),
                        doc,
                        source: SoulSource::Seed,
                        customized: false,
                        updated_at: now,
                    },
                );
            }
        }
        Self {
            disk_dir: disk_dir.into(),
            s3: Arc::new(RwLock::new(s3)),
            cache: Arc::new(RwLock::new(initial)),
        }
    }

    pub fn disk_dir(&self) -> &Path {
        &self.disk_dir
    }

    pub fn s3_enabled(&self) -> bool {
        self.s3.read().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    pub fn reload_s3(&self, s3: Option<S3Config>) {
        let mut lock = self.s3.write().unwrap_or_else(|e| e.into_inner());
        *lock = s3;
    }

    fn current_s3(&self) -> Option<S3Config> {
        self.s3.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn disk_path(&self, spec: &SoulSpec) -> PathBuf {
        self.disk_dir.join(spec.relative_path())
    }

    fn s3_key(spec: &SoulSpec) -> String {
        format!("{S3_PREFIX}{}", spec.relative_path())
    }

    fn is_customized(spec: &SoulSpec, doc: &SoulDocument) -> bool {
        match format::parse_markdown(spec.seed_md) {
            Ok(seed) => seed.raw.trim() != doc.raw.trim(),
            Err(_) => true,
        }
    }

    async fn write_disk(&self, spec: &SoulSpec, content: &str) -> Result<(), std::io::Error> {
        let path = self.disk_path(spec);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&path, content.as_bytes()).await
    }

    async fn upload_s3(s3: &S3Config, spec: &SoulSpec, content: &str) -> Result<(), String> {
        BlobStore::S3(s3.clone())
            .put_bytes(
                &Self::s3_key(spec),
                content.as_bytes().to_vec(),
                "text/markdown; charset=utf-8",
            )
            .await
            .map_err(|e| e.to_string())
    }

    async fn fetch_s3(s3: &S3Config, spec: &SoulSpec) -> Result<Option<String>, String> {
        match BlobStore::S3(s3.clone())
            .get_bytes(&Self::s3_key(spec))
            .await
            .map_err(|e| e.to_string())?
        {
            Some(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|e| format!("invalid utf-8 in S3 soul {}: {e}", spec.id)),
            None => Ok(None),
        }
    }

    /// Runs first-boot seeding and S3/disk synchronization across every soul in `CATALOG`.
    pub async fn boot_sync(&self) -> SyncReport {
        let mut report = SyncReport::default();
        let s3 = self.current_s3();
        for spec in CATALOG {
            if let Err(err) = self.sync_one(spec, s3.as_ref(), &mut report).await {
                report.errors += 1;
                tracing::warn!(soul = spec.id, error = %err, "failed to sync system soul; keeping embedded default");
            }
        }
        report
    }

    /// Pulls any updated `.md` files from S3 (when configured) into local disk + memory cache.
    pub async fn sync_from_s3(&self) -> SyncReport {
        let mut report = SyncReport::default();
        let Some(s3) = self.current_s3() else {
            return report;
        };
        for spec in CATALOG {
            match Self::fetch_s3(&s3, spec).await {
                Ok(Some(raw)) => {
                    let unchanged = self
                        .cache
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .get(spec.id)
                        .is_some_and(|cur| cur.doc.raw == raw);
                    if unchanged {
                        continue;
                    }
                    match format::validate_for_catalog(&raw, spec.id, spec.group, spec.required_vars)
                    {
                        Ok(doc) => {
                            if let Err(e) = self.write_disk(spec, &doc.raw).await {
                                tracing::warn!(soul = spec.id, error = %e, "couldn't mirror S3 soul to local disk");
                            }
                            let entry = LoadedSoul {
                                id: spec.id.to_string(),
                                customized: Self::is_customized(spec, &doc),
                                doc,
                                source: SoulSource::S3,
                                updated_at: Utc::now(),
                            };
                            self.cache
                                .write()
                                .unwrap_or_else(|e| e.into_inner())
                                .insert(spec.id.to_string(), entry);
                            report.pulled_from_s3 += 1;
                        }
                        Err(e) => {
                            report.errors += 1;
                            tracing::warn!(soul = spec.id, error = %e, "ignoring invalid soul markdown in S3");
                        }
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    report.errors += 1;
                    tracing::warn!(soul = spec.id, error = %e, "failed to read soul from S3");
                }
            }
        }
        report
    }

    async fn sync_one(
        &self,
        spec: &SoulSpec,
        s3: Option<&S3Config>,
        report: &mut SyncReport,
    ) -> Result<(), SoulError> {
        // 1. S3 takes priority when present so all replicas & workers converge on Admin edits.
        if let Some(s3_cfg) = s3 {
            match Self::fetch_s3(s3_cfg, spec).await {
                Ok(Some(raw)) => {
                    let doc =
                        format::validate_for_catalog(&raw, spec.id, spec.group, spec.required_vars)?;
                    if let Err(e) = self.write_disk(spec, &doc.raw).await {
                        tracing::warn!(soul = spec.id, error = %e, "failed to cache S3 soul to local disk");
                    }
                    self.put_cache(spec, doc, SoulSource::S3);
                    report.pulled_from_s3 += 1;
                    return Ok(());
                }
                Ok(None) => {}
                Err(e) => {
                    tracing::warn!(soul = spec.id, error = %e, "S3 fetch failed during boot_sync; checking local disk");
                }
            }
        }

        // 2. Local disk `.md` file if already seeded or edited locally.
        let path = self.disk_path(spec);
        if tokio::fs::try_exists(&path).await.unwrap_or(false) {
            let raw = tokio::fs::read_to_string(&path).await?;
            let doc = format::validate_for_catalog(&raw, spec.id, spec.group, spec.required_vars)?;
            let mut source = SoulSource::Disk;
            if let Some(s3_cfg) = s3 {
                if Self::upload_s3(s3_cfg, spec, &doc.raw).await.is_ok() {
                    report.uploaded_to_s3 += 1;
                    source = SoulSource::S3;
                }
            }
            self.put_cache(spec, doc, source);
            report.loaded_from_disk += 1;
            return Ok(());
        }

        // 3. First boot: nothing found in S3 or disk — seed the embedded canonical `.md` file.
        let doc = format::validate_for_catalog(
            spec.seed_md,
            spec.id,
            spec.group,
            spec.required_vars,
        )?;
        self.write_disk(spec, &doc.raw).await?;
        let mut source = SoulSource::Seed;
        if let Some(s3_cfg) = s3 {
            if let Err(e) = Self::upload_s3(s3_cfg, spec, &doc.raw).await {
                tracing::warn!(soul = spec.id, error = %e, "failed to upload seeded soul to S3");
            } else {
                report.uploaded_to_s3 += 1;
                source = SoulSource::S3;
            }
        }
        self.put_cache(spec, doc, source);
        report.seeded_defaults += 1;
        Ok(())
    }

    fn put_cache(&self, spec: &SoulSpec, doc: SoulDocument, source: SoulSource) -> LoadedSoul {
        let entry = LoadedSoul {
            id: spec.id.to_string(),
            customized: Self::is_customized(spec, &doc),
            doc,
            source,
            updated_at: Utc::now(),
        };
        self.cache
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(spec.id.to_string(), entry.clone());
        entry
    }

    /// Saves an Admin-modified `.md` file to disk, syncs to S3 (when configured), and updates memory.
    pub async fn save(&self, id: &str, raw_md: &str) -> Result<LoadedSoul, SoulError> {
        let spec = catalog::find(id).ok_or_else(|| SoulError::NotFound(id.to_string()))?;
        let doc = format::validate_for_catalog(raw_md, spec.id, spec.group, spec.required_vars)?;
        self.write_disk(spec, &doc.raw).await?;
        let source = if let Some(s3_cfg) = self.current_s3() {
            Self::upload_s3(&s3_cfg, spec, &doc.raw)
                .await
                .map_err(SoulError::Storage)?;
            SoulSource::S3
        } else {
            SoulSource::Disk
        };
        Ok(self.put_cache(spec, doc, source))
    }

    /// Resets a soul back to its embedded default `.md` seed on disk, S3, and memory.
    pub async fn reset_to_default(&self, id: &str) -> Result<LoadedSoul, SoulError> {
        let spec = catalog::find(id).ok_or_else(|| SoulError::NotFound(id.to_string()))?;
        self.save(id, spec.seed_md).await
    }

    pub fn get(&self, id: &str) -> Option<LoadedSoul> {
        self.cache
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned()
    }

    pub fn body(&self, id: &str) -> Option<String> {
        self.cache
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .map(|s| s.doc.body.clone())
    }

    pub fn list(&self) -> Vec<LoadedSoul> {
        let cache = self.cache.read().unwrap_or_else(|e| e.into_inner());
        CATALOG
            .iter()
            .filter_map(|spec| cache.get(spec.id).cloned())
            .collect()
    }
}
