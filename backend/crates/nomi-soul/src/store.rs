use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};
use futures::StreamExt;
use nomi_storage::blob::BlobStore;
use nomi_storage::S3Config;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::catalog::{self, SoulSpec, CATALOG};
use crate::format::{self, ParseError, SoulDocument};
use crate::shipped;

const S3_PREFIX: &str = "souls/";
const SYNCED_AT_ONCE: usize = 8;

#[cfg(test)]
mod tests;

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
    pub updated_defaults: usize,
    pub uploaded_to_s3: usize,
    pub errors: usize,
}

impl SyncReport {
    fn with(self, other: Self) -> Self {
        Self {
            pulled_from_s3: self.pulled_from_s3 + other.pulled_from_s3,
            loaded_from_disk: self.loaded_from_disk + other.loaded_from_disk,
            seeded_defaults: self.seeded_defaults + other.seeded_defaults,
            updated_defaults: self.updated_defaults + other.updated_defaults,
            uploaded_to_s3: self.uploaded_to_s3 + other.uploaded_to_s3,
            errors: self.errors + other.errors,
        }
    }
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

fn fingerprint(raw_md: &str) -> String {
    format!("{:x}", Sha256::digest(format::normalise(raw_md).trim().as_bytes()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SoulRecord {
    Defaults(Vec<String>),
    Edited,
}

impl SoulRecord {
    const EDITED: &'static str = "edited";

    fn parse(text: &str) -> Self {
        match text.trim() {
            Self::EDITED => Self::Edited,
            fingerprints => Self::Defaults(fingerprints.lines().map(str::to_string).collect()),
        }
    }

    fn to_text(&self) -> String {
        match self {
            Self::Defaults(fingerprints) => fingerprints.join("\n"),
            Self::Edited => Self::EDITED.to_string(),
        }
    }
}

fn came_from_the_code(spec: &SoulSpec, record: Option<&SoulRecord>, fingerprint: &str) -> bool {
    match record {
        Some(SoulRecord::Defaults(written)) => written.iter().any(|default| default == fingerprint),
        Some(SoulRecord::Edited) => false,
        None => shipped::was_a_default(spec.id, fingerprint),
    }
}

fn record_path(spec: &SoulSpec) -> String {
    format!(".defaults/{}.txt", spec.id)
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

    async fn write_text(&self, spec: &SoulSpec, s3: Option<&S3Config>, content: &str) -> Result<(), SoulError> {
        self.write_disk(spec, content).await?;
        match s3 {
            Some(s3) => Self::upload_s3(s3, spec, content).await.map_err(SoulError::Storage),
            None => Ok(()),
        }
    }

    async fn read_record(&self, spec: &SoulSpec, s3: Option<&S3Config>) -> Result<Option<SoulRecord>, SoulError> {
        if let Some(s3) = s3 {
            let key = format!("{S3_PREFIX}{}", record_path(spec));
            let bytes = BlobStore::S3(s3.clone()).get_bytes(&key).await.map_err(|e| SoulError::Storage(e.to_string()))?;
            return Ok(bytes.map(|bytes| SoulRecord::parse(&String::from_utf8_lossy(&bytes))));
        }
        match tokio::fs::read_to_string(self.disk_dir.join(record_path(spec))).await {
            Ok(record) => Ok(Some(SoulRecord::parse(&record))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    async fn write_record(&self, spec: &SoulSpec, s3: Option<&S3Config>, record: &SoulRecord) -> Result<(), SoulError> {
        let record = record.to_text();
        let path = self.disk_dir.join(record_path(spec));
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&path, &record).await?;
        if let Some(s3) = s3 {
            let key = format!("{S3_PREFIX}{}", record_path(spec));
            BlobStore::S3(s3.clone())
                .put_bytes(&key, record.into_bytes(), "text/plain; charset=utf-8")
                .await
                .map_err(|e| SoulError::Storage(e.to_string()))?;
        }
        Ok(())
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

    pub async fn boot_sync(&self) -> SyncReport {
        let s3 = self.current_s3();
        let s3 = s3.as_ref();
        let syncs: Vec<_> = CATALOG.iter().map(|spec| self.sync_and_count(spec, s3)).collect();
        let reports: Vec<SyncReport> = futures::stream::iter(syncs).buffer_unordered(SYNCED_AT_ONCE).collect().await;
        reports.into_iter().fold(SyncReport::default(), SyncReport::with)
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

    async fn sync_and_count(&self, spec: &SoulSpec, s3: Option<&S3Config>) -> SyncReport {
        let mut report = SyncReport::default();
        if let Err(err) = self.sync_one(spec, s3, &mut report).await {
            report.errors += 1;
            tracing::warn!(soul = spec.id, error = %err, "failed to sync system soul; keeping embedded default");
        }
        report
    }

    async fn sync_one(
        &self,
        spec: &SoulSpec,
        s3: Option<&S3Config>,
        report: &mut SyncReport,
    ) -> Result<(), SoulError> {
        let in_s3 = match s3 {
            Some(s3) => Self::fetch_s3(s3, spec).await,
            None => Ok(None),
        };
        let writable_s3 = if in_s3.is_ok() { s3 } else { None };
        let in_s3 = in_s3.unwrap_or_else(|error| {
            tracing::warn!(soul = spec.id, %error, "S3 fetch failed during boot_sync; checking local disk");
            None
        });

        if let Some(raw) = in_s3 {
            if self.is_an_older_default(spec, s3, &raw).await {
                return self.update_default(spec, s3, &raw, report).await;
            }
            let doc = format::validate_for_catalog(&raw, spec.id, spec.group, spec.required_vars)?;
            if let Err(e) = self.write_disk(spec, &doc.raw).await {
                tracing::warn!(soul = spec.id, error = %e, "failed to cache S3 soul to local disk");
            }
            self.follow_again_if_current(spec, s3, &doc.raw).await;
            self.put_cache(spec, doc, SoulSource::S3);
            report.pulled_from_s3 += 1;
            return Ok(());
        }

        let path = self.disk_path(spec);
        if tokio::fs::try_exists(&path).await.unwrap_or(false) {
            let raw = tokio::fs::read_to_string(&path).await?;
            if self.is_an_older_default(spec, None, &raw).await {
                return self.update_default(spec, writable_s3, &raw, report).await;
            }
            let doc = format::validate_for_catalog(&raw, spec.id, spec.group, spec.required_vars)?;
            self.follow_again_if_current(spec, None, &doc.raw).await;
            let mut source = SoulSource::Disk;
            if writable_s3.is_some() {
                let record = self.read_record(spec, None).await?;
                let move_record = async {
                    match &record {
                        Some(record) => self.write_record(spec, writable_s3, record).await,
                        None => Ok(()),
                    }
                };
                let uploaded = futures::try_join!(move_record, self.write_text(spec, writable_s3, &doc.raw));
                if uploaded.is_ok() {
                    report.uploaded_to_s3 += 1;
                    source = SoulSource::S3;
                }
            }
            self.put_cache(spec, doc, source);
            report.loaded_from_disk += 1;
            return Ok(());
        }

        let source = self.write_default(spec, writable_s3, None, report).await?;
        self.put_cache(spec, self.default_doc(spec)?, source);
        report.seeded_defaults += 1;
        Ok(())
    }

    fn default_doc(&self, spec: &SoulSpec) -> Result<SoulDocument, SoulError> {
        Ok(format::validate_for_catalog(spec.seed_md, spec.id, spec.group, spec.required_vars)?)
    }

    async fn is_an_older_default(&self, spec: &SoulSpec, s3: Option<&S3Config>, saved: &str) -> bool {
        let saved = fingerprint(saved);
        if saved == fingerprint(spec.seed_md) {
            return false;
        }
        match self.read_record(spec, s3).await {
            Ok(record) => came_from_the_code(spec, record.as_ref(), &saved),
            Err(error) => {
                tracing::warn!(soul = spec.id, %error, "couldn't tell whether this soul was edited; leaving it as saved");
                false
            }
        }
    }

    async fn follow_again_if_current(&self, spec: &SoulSpec, s3: Option<&S3Config>, saved: &str) {
        let default = fingerprint(spec.seed_md);
        if fingerprint(saved) != default {
            return;
        }
        let recorded = match self.read_record(spec, s3).await {
            Ok(record) if came_from_the_code(spec, record.as_ref(), &default) => Ok(()),
            Ok(_) => self.write_record(spec, s3, &SoulRecord::Defaults(vec![default])).await,
            Err(error) => Err(error),
        };
        if let Err(error) = recorded {
            tracing::warn!(soul = spec.id, %error, "couldn't record this soul's default");
        }
    }

    async fn update_default(
        &self,
        spec: &SoulSpec,
        s3: Option<&S3Config>,
        replaced: &str,
        report: &mut SyncReport,
    ) -> Result<(), SoulError> {
        let source = self.write_default(spec, s3, Some(replaced), report).await?;
        self.put_cache(spec, self.default_doc(spec)?, source);
        report.updated_defaults += 1;
        tracing::info!(soul = spec.id, "updated an unedited soul to this build's default");
        Ok(())
    }

    async fn write_default(
        &self,
        spec: &SoulSpec,
        s3: Option<&S3Config>,
        replaced: Option<&str>,
        report: &mut SyncReport,
    ) -> Result<SoulSource, SoulError> {
        let doc = self.default_doc(spec)?;
        let record = SoulRecord::Defaults(replaced.into_iter().chain([spec.seed_md]).map(fingerprint).collect());
        let written = futures::try_join!(self.write_record(spec, s3, &record), self.write_text(spec, s3, &doc.raw));
        match written.map(|_| ()) {
            Ok(()) if s3.is_some() => {
                report.uploaded_to_s3 += 1;
                Ok(SoulSource::S3)
            }
            Ok(()) => Ok(SoulSource::Seed),
            Err(SoulError::Storage(error)) => {
                tracing::warn!(soul = spec.id, %error, "failed to upload default soul to S3");
                Ok(SoulSource::Seed)
            }
            Err(e) => Err(e),
        }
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
        let s3 = self.current_s3();
        let (saved, default) = (fingerprint(&doc.raw), fingerprint(spec.seed_md));
        let record = self.read_record(spec, s3.as_ref()).await?;
        let from_the_code = came_from_the_code(spec, record.as_ref(), &saved);
        let new_record = match (saved == default, from_the_code) {
            (true, false) => Some(SoulRecord::Defaults(vec![default])),
            (false, true) => Some(SoulRecord::Edited),
            _ => None,
        };
        let write_record = async {
            match &new_record {
                Some(record) => self.write_record(spec, s3.as_ref(), record).await,
                None => Ok(()),
            }
        };
        futures::try_join!(self.write_text(spec, s3.as_ref(), &doc.raw), write_record)?;
        let source = if s3.is_some() { SoulSource::S3 } else { SoulSource::Disk };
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
