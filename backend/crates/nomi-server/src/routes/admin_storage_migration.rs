//! Temporary admin S3 storage migration tool.
//!
//! Scans an old S3 bucket (same Nomi layout), matches every user-owned object against Postgres
//! ownership records (`users`, `projects`, `sessions`, `attachments`, `project_files`,
//! `agent_plans`, `data_exports`, `design_artifacts`), and transfers files to a new S3 bucket
//! under the exact keys Nomi expects so migrated data stays linked to its owning user.
//! Safe to remove once migration from legacy S3 is complete.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use nomi_auth::catalog::{MANAGE, VIEW};
use nomi_auth::extractor::AuthClaims;
use nomi_settings::config;
use nomi_storage::blob::StoredObject;
use nomi_storage::{ObjectMeta, S3Config};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::require_admin_owned;
use crate::routes::admin_storage::{guess_content_type, is_safe_key};
use crate::routes::deploy::ApiError;

const AREA: &str = "configuration";
const MAX_SCAN_OBJECTS: usize = 100_000;
const MAX_UNMATCHED_SAMPLES: usize = 50;
const MAX_USER_SAMPLE_KEYS: usize = 5;
const MAX_ERROR_ITEMS: usize = 200;
const MIGRATION_CONCURRENCY: usize = 8;

static MANAGER: OnceLock<Arc<StorageMigrationManager>> = OnceLock::new();

fn manager() -> &'static Arc<StorageMigrationManager> {
    MANAGER.get_or_init(|| Arc::new(StorageMigrationManager::new()))
}

#[derive(Default)]
struct StorageMigrationManager {
    job: RwLock<Option<MigrationJobState>>,
}

struct MigrationJobState {
    view: MigrationJobView,
    cancel: Arc<AtomicBool>,
}

impl StorageMigrationManager {
    fn new() -> Self {
        Self::default()
    }

    fn snapshot(&self) -> Option<MigrationJobView> {
        let guard = self.job.read().unwrap_or_else(|e| e.into_inner());
        guard.as_ref().map(|s| s.view.clone())
    }

    fn clear_finished(&self) -> Result<(), ApiError> {
        let mut guard = self.job.write().unwrap_or_else(|e| e.into_inner());
        if let Some(current) = guard.as_ref() {
            if current.view.phase.is_active() {
                return Err((
                    StatusCode::CONFLICT,
                    "A migration job is still running. Cancel or wait for it to finish before clearing.".to_string(),
                ));
            }
        }
        *guard = None;
        Ok(())
    }

    fn cancel_active(&self) -> Option<MigrationJobView> {
        let mut guard = self.job.write().unwrap_or_else(|e| e.into_inner());
        let state = guard.as_mut()?;
        if state.view.phase.is_active() {
            state.cancel.store(true, Ordering::SeqCst);
        }
        Some(state.view.clone())
    }

    fn try_start(&self, initial: MigrationJobView, cancel: Arc<AtomicBool>) -> Result<(), ApiError> {
        let mut guard = self.job.write().unwrap_or_else(|e| e.into_inner());
        if let Some(current) = guard.as_ref() {
            if current.view.phase.is_active() {
                return Err((
                    StatusCode::CONFLICT,
                    "A migration job is already in progress. Wait for it to complete or cancel it first.".to_string(),
                ));
            }
        }
        *guard = Some(MigrationJobState { view: initial, cancel });
        Ok(())
    }

    fn update_if_matches<F>(&self, job_id: Uuid, f: F)
    where
        F: FnOnce(&mut MigrationJobView),
    {
        let mut guard = self.job.write().unwrap_or_else(|e| e.into_inner());
        if let Some(state) = guard.as_mut() {
            if state.view.id == job_id {
                f(&mut state.view);
            }
        }
    }
}

#[derive(Clone, Deserialize, Default)]
pub struct S3EndpointInput {
    #[serde(default)]
    pub use_current: bool,
    #[serde(default)]
    pub bucket: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub access_key_id: String,
    #[serde(default)]
    pub secret_access_key: String,
    #[serde(default)]
    pub endpoint_url: String,
    #[serde(default)]
    pub public_url_base: String,
}

impl std::fmt::Debug for S3EndpointInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3EndpointInput")
            .field("use_current", &self.use_current)
            .field("bucket", &self.bucket)
            .field("region", &self.region)
            .field("access_key_id", &"<redacted>")
            .field("secret_access_key", &"<redacted>")
            .field("endpoint_url", &self.endpoint_url)
            .field("public_url_base", &self.public_url_base)
            .finish()
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestMode {
    Read,
    Write,
}

impl Default for TestMode {
    fn default() -> Self {
        Self::Read
    }
}

#[derive(Deserialize)]
pub struct TestEndpointRequest {
    pub endpoint: S3EndpointInput,
    #[serde(default)]
    pub mode: TestMode,
}

#[derive(Serialize)]
pub struct EndpointTestResponse {
    pub success: bool,
    pub bucket: Option<String>,
    pub message: String,
}

#[derive(Deserialize)]
pub struct ScanRequest {
    pub source: S3EndpointInput,
    pub destination: S3EndpointInput,
    #[serde(default)]
    pub include_public_assets: bool,
    #[serde(default = "default_true")]
    pub skip_existing: bool,
}

#[derive(Deserialize)]
pub struct StartRequest {
    pub source: S3EndpointInput,
    pub destination: S3EndpointInput,
    #[serde(default)]
    pub include_public_assets: bool,
    #[serde(default)]
    pub delete_from_source: bool,
    #[serde(default = "default_true")]
    pub skip_existing: bool,
    #[serde(default)]
    pub user_ids: Option<Vec<Uuid>>,
}

fn default_true() -> bool {
    true
}

#[derive(Serialize)]
pub struct CurrentS3Summary {
    pub configured: bool,
    pub bucket: Option<String>,
    pub region: Option<String>,
    pub endpoint_url: Option<String>,
    pub public_url_base: Option<String>,
}

#[derive(Serialize)]
pub struct MigrationStatusResponse {
    pub can_manage: bool,
    pub current_s3: CurrentS3Summary,
    pub job: Option<MigrationJobView>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct CategoryCounts {
    pub project_file: usize,
    pub project_publish: usize,
    pub project_version: usize,
    pub project_artifact: usize,
    pub project_seo: usize,
    pub attachment: usize,
    pub avatar: usize,
    pub voice: usize,
    pub design_image: usize,
    pub design_export: usize,
    pub agent_plan: usize,
    pub data_export: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileCategory {
    ProjectFile,
    ProjectPublish,
    ProjectVersion,
    ProjectArtifact,
    ProjectSeo,
    Attachment,
    Avatar,
    Voice,
    DesignImage,
    DesignExport,
    AgentPlan,
    DataExport,
}

impl CategoryCounts {
    fn inc(&mut self, cat: FileCategory) {
        match cat {
            FileCategory::ProjectFile => self.project_file += 1,
            FileCategory::ProjectPublish => self.project_publish += 1,
            FileCategory::ProjectVersion => self.project_version += 1,
            FileCategory::ProjectArtifact => self.project_artifact += 1,
            FileCategory::ProjectSeo => self.project_seo += 1,
            FileCategory::Attachment => self.attachment += 1,
            FileCategory::Avatar => self.avatar += 1,
            FileCategory::Voice => self.voice += 1,
            FileCategory::DesignImage => self.design_image += 1,
            FileCategory::DesignExport => self.design_export += 1,
            FileCategory::AgentPlan => self.agent_plan += 1,
            FileCategory::DataExport => self.data_export += 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnmatchedReason {
    UnknownUser,
    UnknownProject,
    UnknownSession,
    UnrecognizedPrefix,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct UnmatchedReasons {
    pub unknown_user: usize,
    pub unknown_project: usize,
    pub unknown_session: usize,
    pub unrecognized_prefix: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UnmatchedSample {
    pub key: String,
    pub size_bytes: u64,
    pub reason: UnmatchedReason,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicAssetsSummary {
    pub files: usize,
    pub bytes: u64,
    pub included: bool,
    pub already_in_destination: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSoulsSummary {
    pub files: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnmatchedSummary {
    pub files: usize,
    pub bytes: u64,
    pub by_reason: UnmatchedReasons,
    pub samples: Vec<UnmatchedSample>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UserScanSummary {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    pub files: usize,
    pub bytes: u64,
    pub already_in_destination: usize,
    pub to_copy: usize,
    pub avatar_url_needs_update: bool,
    pub categories: CategoryCounts,
    pub sample_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub source_bucket: String,
    pub destination_bucket: String,
    pub source_truncated: bool,
    pub destination_truncated: bool,
    pub total_source_objects: usize,
    pub total_source_bytes: u64,
    pub matched_user_count: usize,
    pub matched_files: usize,
    pub matched_bytes: u64,
    pub already_in_destination_files: usize,
    pub to_copy_files: usize,
    pub to_copy_bytes: u64,
    pub public_assets: PublicAssetsSummary,
    pub system_souls: SystemSoulsSummary,
    pub unmatched: UnmatchedSummary,
    pub users: Vec<UserScanSummary>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MigrationPhase {
    Scanning,
    Running,
    Completed,
    Cancelled,
    Failed,
}

impl MigrationPhase {
    fn is_active(self) -> bool {
        matches!(self, Self::Scanning | Self::Running)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UserMigrationResult {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    pub total_files: usize,
    pub copied_files: usize,
    pub skipped_files: usize,
    pub deleted_source_files: usize,
    pub failed_files: usize,
    pub copied_bytes: u64,
    pub avatar_urls_updated: usize,
    pub categories: CategoryCounts,
}

#[derive(Debug, Clone, Serialize)]
pub struct MigrationErrorItem {
    pub key: String,
    pub user_id: Option<Uuid>,
    pub step: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MigrationJobView {
    pub id: Uuid,
    pub phase: MigrationPhase,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub source_label: String,
    pub destination_label: String,
    pub include_public_assets: bool,
    pub delete_from_source: bool,
    pub skip_existing: bool,
    pub total_files: usize,
    pub total_bytes: u64,
    pub processed_files: usize,
    pub processed_bytes: u64,
    pub copied_files: usize,
    pub skipped_files: usize,
    pub deleted_source_files: usize,
    pub failed_files: usize,
    pub avatar_urls_updated: usize,
    pub public_assets_copied: usize,
    pub public_assets_skipped: usize,
    pub public_assets_failed: usize,
    pub current_key: Option<String>,
    pub fatal_error: Option<String>,
    pub users: Vec<UserMigrationResult>,
    pub errors: Vec<MigrationErrorItem>,
}

#[derive(Clone)]
pub(crate) enum MigrationStore {
    S3(S3Config),
    #[cfg(test)]
    Disk {
        root: std::path::PathBuf,
        label: String,
    },
}

impl MigrationStore {
    fn label(&self) -> String {
        match self {
            Self::S3(s3) => match s3.endpoint_url() {
                Some(ep) => format!("{} ({})", s3.bucket(), ep),
                None => format!("{} ({})", s3.bucket(), s3.region()),
            },
            #[cfg(test)]
            Self::Disk { label, .. } => label.clone(),
        }
    }

    fn bucket_name(&self) -> String {
        match self {
            Self::S3(s3) => s3.bucket().to_string(),
            #[cfg(test)]
            Self::Disk { label, .. } => label.clone(),
        }
    }

    fn same_target(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::S3(a), Self::S3(b)) => a.same_target(b),
            #[cfg(test)]
            (Self::Disk { root: a, .. }, Self::Disk { root: b, .. }) => a == b,
            #[cfg(test)]
            _ => false,
        }
    }

    async fn list_objects(&self, prefix: &str, max_keys: Option<usize>) -> Result<Vec<StoredObject>, String> {
        match self {
            Self::S3(s3) => s3.list_objects(prefix, max_keys).await.map_err(|e| {
                tracing::error!(bucket = %s3.bucket(), %prefix, error = %e, "storage migration list_objects failed");
                format!("Could not list objects in bucket '{}'.", s3.bucket())
            }),
            #[cfg(test)]
            Self::Disk { root, .. } => {
                let mut items = Vec::new();
                let mut stack = vec![root.clone()];
                while let Some(dir) = stack.pop() {
                    let mut entries = match tokio::fs::read_dir(&dir).await {
                        Ok(e) => e,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(e) => return Err(e.to_string()),
                    };
                    while let Some(entry) = entries.next_entry().await.map_err(|e| e.to_string())? {
                        let path = entry.path();
                        let ft = entry.file_type().await.map_err(|e| e.to_string())?;
                        if ft.is_dir() {
                            stack.push(path);
                        } else if ft.is_file() {
                            let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
                            let key = rel.to_string_lossy().replace('\\', "/");
                            if !prefix.is_empty() && !key.starts_with(prefix) {
                                continue;
                            }
                            let meta = entry.metadata().await.map_err(|e| e.to_string())?;
                            items.push(StoredObject {
                                key,
                                size_bytes: meta.len(),
                                last_modified_secs: None,
                            });
                        }
                    }
                }
                items.sort_by(|a, b| a.key.cmp(&b.key));
                if let Some(limit) = max_keys {
                    items.truncate(limit);
                }
                Ok(items)
            }
        }
    }

    async fn head_object(&self, key: &str) -> Result<Option<ObjectMeta>, String> {
        match self {
            Self::S3(s3) => s3.head_object(key).await.map_err(|e| {
                tracing::error!(bucket = %s3.bucket(), %key, error = %e, "storage migration head_object failed");
                format!("Could not verify object '{key}' in bucket '{}'.", s3.bucket())
            }),
            #[cfg(test)]
            Self::Disk { root, .. } => {
                let path = root.join(key);
                match tokio::fs::metadata(&path).await {
                    Ok(meta) => Ok(Some(ObjectMeta { size_bytes: meta.len(), content_type: None })),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e.to_string()),
                }
            }
        }
    }

    async fn get_object_bytes(&self, key: &str) -> Result<Option<(Vec<u8>, Option<String>)>, String> {
        match self {
            Self::S3(s3) => s3.get_object_bytes(key).await.map_err(|e| {
                tracing::error!(bucket = %s3.bucket(), %key, error = %e, "storage migration get_object_bytes failed");
                format!("Could not read object '{key}' from bucket '{}'.", s3.bucket())
            }),
            #[cfg(test)]
            Self::Disk { root, .. } => match tokio::fs::read(root.join(key)).await {
                Ok(bytes) => Ok(Some((bytes, None))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.to_string()),
            },
        }
    }

    async fn put_object_bytes(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), String> {
        match self {
            Self::S3(s3) => s3.put_object_bytes(key, bytes, content_type).await.map_err(|e| {
                tracing::error!(bucket = %s3.bucket(), %key, error = %e, "storage migration put_object_bytes failed");
                format!("Could not write object '{key}' to bucket '{}'.", s3.bucket())
            }),
            #[cfg(test)]
            Self::Disk { root, .. } => {
                let path = root.join(key);
                if let Some(parent) = path.parent() {
                    tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
                }
                tokio::fs::write(&path, bytes).await.map_err(|e| e.to_string())
            }
        }
    }

    async fn delete_object(&self, key: &str) -> Result<(), String> {
        match self {
            Self::S3(s3) => s3.delete_object(key).await.map_err(|e| {
                tracing::error!(bucket = %s3.bucket(), %key, error = %e, "storage migration delete_object failed");
                format!("Could not delete object '{key}' from bucket '{}'.", s3.bucket())
            }),
            #[cfg(test)]
            Self::Disk { root, .. } => match tokio::fs::remove_file(root.join(key)).await {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            },
        }
    }

    async fn test_read(&self) -> Result<(), String> {
        self.list_objects("", Some(1)).await.map(|_| ())
    }

    async fn test_write(&self) -> Result<(), String> {
        match self {
            Self::S3(s3) => s3.test_connection().await,
            #[cfg(test)]
            Self::Disk { .. } => {
                let probe = ".nomi-migration-probe";
                self.put_object_bytes(probe, b"ok".to_vec(), "text/plain").await?;
                let _ = self.head_object(probe).await?;
                self.delete_object(probe).await
            }
        }
    }
}

#[derive(Clone, Debug)]
struct UserOwner {
    email: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
}

#[derive(Clone, Debug)]
struct ProjectOwner {
    user_id: Uuid,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct OwnershipIndex {
    users: HashMap<Uuid, UserOwner>,
    projects: HashMap<Uuid, ProjectOwner>,
    sessions: HashMap<Uuid, Uuid>,
    attachments: HashMap<String, (Uuid, Option<String>)>,
    project_files: HashMap<String, String>,
    agent_plans: HashMap<String, Uuid>,
    data_exports: HashMap<String, Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ObjectClassification {
    MatchedUser {
        user_id: Uuid,
        category: FileCategory,
        content_type_hint: Option<String>,
    },
    PublicAsset,
    SystemSoul,
    Unmatched(UnmatchedReason),
}

async fn load_current_s3(pool: &PgPool, settings_key: &[u8; 32]) -> Result<Option<S3Config>, String> {
    let saved = config::load(pool, Some(settings_key), &config::STORAGE)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "storage migration: failed to load STORAGE config");
            "Could not read the current storage configuration.".to_string()
        })?
        .with_env(|k| std::env::var(k).ok());
    Ok(nomi_storage::build_from(|field| saved.get(field)).await)
}

async fn resolve_endpoint(pool: &PgPool, settings_key: &[u8; 32], input: &S3EndpointInput) -> Result<MigrationStore, ApiError> {
    if input.use_current {
        let current = load_current_s3(pool, settings_key)
            .await
            .map_err(|msg| (StatusCode::INTERNAL_SERVER_ERROR, msg))?;
        let Some(s3) = current else {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                "Current active S3 storage is not configured in Admin → Configuration.".to_string(),
            ));
        };
        return Ok(MigrationStore::S3(s3));
    }

    let bucket = input.bucket.trim();
    let access_key = input.access_key_id.trim();
    let secret_key = input.secret_access_key.trim();
    if bucket.is_empty() || access_key.is_empty() || secret_key.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Bucket name, Access Key ID, and Secret Access Key are required.".to_string(),
        ));
    }

    let s3 = nomi_storage::build_from(|field| match field {
        "bucket" => Some(input.bucket.clone()),
        "region" => Some(input.region.clone()),
        "access_key_id" => Some(input.access_key_id.clone()),
        "secret_access_key" => Some(input.secret_access_key.clone()),
        "endpoint_url" => Some(input.endpoint_url.clone()),
        "public_url_base" => Some(input.public_url_base.clone()),
        _ => None,
    })
    .await
    .ok_or_else(|| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            "Bucket name, Access Key ID, and Secret Access Key are required.".to_string(),
        )
    })?;

    Ok(MigrationStore::S3(s3))
}

async fn load_ownership_index(pool: &PgPool) -> Result<OwnershipIndex, String> {
    let mut index = OwnershipIndex::default();

    let user_rows: Vec<(Uuid, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT DISTINCT ON (u.id) u.id, COALESCE(w.email, g.email, '') AS email, up.display_name, up.avatar_url \
         FROM users u \
         LEFT JOIN web_credentials w ON w.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id \
         LEFT JOIN user_profiles up ON up.user_id = u.id \
         WHERE u.erased_at IS NULL \
         ORDER BY u.id",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "storage migration: failed loading users");
        "Could not load users from the database.".to_string()
    })?;

    for (id, email, display_name, avatar_url) in user_rows {
        index.users.insert(
            id,
            UserOwner {
                email,
                display_name,
                avatar_url,
            },
        );
    }

    let project_rows: Vec<(Uuid, Uuid, Uuid)> = sqlx::query_as("SELECT id, user_id, session_id FROM projects")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "storage migration: failed loading projects");
            "Could not load projects from the database.".to_string()
        })?;
    for (project_id, user_id, session_id) in project_rows {
        index.projects.insert(project_id, ProjectOwner { user_id });
        index.sessions.entry(session_id).or_insert(user_id);
    }

    let session_rows: Vec<(Uuid, Uuid)> = sqlx::query_as("SELECT id, user_id FROM sessions WHERE user_id IS NOT NULL")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "storage migration: failed loading sessions");
            "Could not load chat sessions from the database.".to_string()
        })?;
    for (session_id, user_id) in session_rows {
        index.sessions.insert(session_id, user_id);
    }

    let design_sessions: Vec<(Uuid, Uuid)> =
        sqlx::query_as("SELECT DISTINCT session_id, user_id FROM design_artifacts WHERE user_id IS NOT NULL")
            .fetch_all(pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "storage migration: failed loading design artifacts");
                "Could not load design artifacts from the database.".to_string()
            })?;
    for (session_id, user_id) in design_sessions {
        index.sessions.entry(session_id).or_insert(user_id);
    }

    let attachment_rows: Vec<(Uuid, String, Option<String>, String)> =
        sqlx::query_as("SELECT user_id, storage_key, preview_key, mime FROM attachments")
            .fetch_all(pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "storage migration: failed loading attachments");
                "Could not load attachments from the database.".to_string()
            })?;
    for (user_id, storage_key, preview_key, mime) in attachment_rows {
        index.attachments.insert(storage_key, (user_id, Some(mime)));
        if let Some(pk) = preview_key {
            index.attachments.insert(pk, (user_id, Some("image/jpeg".to_string())));
        }
    }

    let pf_rows: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT project_id, path, content_type FROM project_files")
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "storage migration: failed loading project_files");
            "Could not load project files metadata from the database.".to_string()
        })?;
    for (project_id, path, content_type) in pf_rows {
        let clean = path.trim_start_matches('/');
        index.project_files.insert(format!("projects/{project_id}/{clean}"), content_type);
    }

    let plan_rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT user_id, content_s3_key FROM agent_plans WHERE content_s3_key IS NOT NULL")
            .fetch_all(pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "storage migration: failed loading agent_plans");
                "Could not load agent plans from the database.".to_string()
            })?;
    for (user_id, key) in plan_rows {
        index.agent_plans.insert(key, user_id);
    }

    let export_rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT user_id, blob_key FROM data_exports WHERE blob_key IS NOT NULL")
            .fetch_all(pool)
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "storage migration: failed loading data_exports");
                "Could not load data exports from the database.".to_string()
            })?;
    for (user_id, key) in export_rows {
        index.data_exports.insert(key, user_id);
    }

    Ok(index)
}

fn parse_leading_uuid(rest: &str) -> Option<Uuid> {
    let seg = rest.split('/').next()?;
    if seg.is_empty() {
        return None;
    }
    Uuid::parse_str(seg).ok()
}

fn match_user(index: &OwnershipIndex, user_id: Uuid, category: FileCategory, content_type_hint: Option<String>) -> ObjectClassification {
    if index.users.contains_key(&user_id) {
        ObjectClassification::MatchedUser {
            user_id,
            category,
            content_type_hint,
        }
    } else {
        ObjectClassification::Unmatched(UnmatchedReason::UnknownUser)
    }
}

fn match_project(
    index: &OwnershipIndex,
    project_id: Uuid,
    category: FileCategory,
    content_type_hint: Option<String>,
) -> ObjectClassification {
    match index.projects.get(&project_id) {
        Some(proj) => match_user(index, proj.user_id, category, content_type_hint),
        None => ObjectClassification::Unmatched(UnmatchedReason::UnknownProject),
    }
}

fn match_session(index: &OwnershipIndex, session_id: Uuid, category: FileCategory) -> ObjectClassification {
    match index.sessions.get(&session_id) {
        Some(user_id) => match_user(index, *user_id, category, None),
        None => ObjectClassification::Unmatched(UnmatchedReason::UnknownSession),
    }
}

pub(crate) fn classify_object(key: &str, index: &OwnershipIndex) -> ObjectClassification {
    if !is_safe_key(key) {
        return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
    }

    if let Some((user_id, ct)) = index.attachments.get(key) {
        return match_user(index, *user_id, FileCategory::Attachment, ct.clone());
    }
    if let Some(user_id) = index.agent_plans.get(key) {
        return match_user(index, *user_id, FileCategory::AgentPlan, Some("text/markdown".to_string()));
    }
    if let Some(user_id) = index.data_exports.get(key) {
        return match_user(index, *user_id, FileCategory::DataExport, Some("application/zip".to_string()));
    }

    if key.starts_with("projects/public/") {
        return ObjectClassification::PublicAsset;
    }
    if let Some(rest) = key.strip_prefix("projects/publishes/") {
        let Some(project_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_project(index, project_id, FileCategory::ProjectPublish, None);
    }
    if let Some(rest) = key.strip_prefix("projects/versions/") {
        let Some(project_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_project(index, project_id, FileCategory::ProjectVersion, None);
    }
    if let Some(rest) = key.strip_prefix("projects/artifacts/") {
        let Some(project_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_project(index, project_id, FileCategory::ProjectArtifact, Some("application/gzip".to_string()));
    }
    if let Some(rest) = key.strip_prefix("projects/") {
        let Some(project_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        let ct = index.project_files.get(key).cloned();
        return match_project(index, project_id, FileCategory::ProjectFile, ct);
    }
    if let Some(rest) = key.strip_prefix("project-seo/") {
        let Some(project_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_project(index, project_id, FileCategory::ProjectSeo, None);
    }
    if let Some(rest) = key.strip_prefix("attachments/") {
        let Some(user_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_user(index, user_id, FileCategory::Attachment, None);
    }
    if let Some(rest) = key.strip_prefix("avatars/") {
        let Some(user_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_user(index, user_id, FileCategory::Avatar, None);
    }
    if let Some(rest) = key.strip_prefix("voice/") {
        let Some(user_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_user(index, user_id, FileCategory::Voice, None);
    }
    if let Some(rest) = key.strip_prefix("exports/") {
        let Some(user_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_user(index, user_id, FileCategory::DataExport, Some("application/zip".to_string()));
    }
    if let Some(rest) = key.strip_prefix("design-images/") {
        let Some(session_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_session(index, session_id, FileCategory::DesignImage);
    }
    if let Some(rest) = key.strip_prefix("design-exports/") {
        let Some(session_id) = parse_leading_uuid(rest) else {
            return ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix);
        };
        return match_session(index, session_id, FileCategory::DesignExport);
    }
    if key.starts_with("souls/") {
        return ObjectClassification::SystemSoul;
    }

    ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix)
}

pub(crate) fn normalized_avatar_url(current_avatar_url: Option<&str>, user_id: Uuid, key: &str) -> Option<String> {
    let file = key.strip_prefix(&format!("avatars/{user_id}/"))?;
    if file.is_empty() || file.contains('/') {
        return None;
    }
    let current = current_avatar_url?.trim();
    if !current.starts_with("http://") && !current.starts_with("https://") {
        return None;
    }
    let without_query = current.split('?').next().unwrap_or(current);
    let expected_suffix = format!("/avatars/{user_id}/{file}");
    if without_query.ends_with(&expected_suffix) {
        Some(expected_suffix)
    } else {
        None
    }
}

struct TransferTarget {
    key: String,
    size_bytes: u64,
    already_in_destination: bool,
    owner_user_id: Option<Uuid>,
    category: Option<FileCategory>,
    content_type_hint: Option<String>,
}

struct PreparedPlan {
    report: ScanReport,
    targets: Vec<TransferTarget>,
    selected_users: Vec<(Uuid, UserOwner, CategoryCounts, usize)>,
}

fn prepare_plan(
    index: &OwnershipIndex,
    source_objects: Vec<StoredObject>,
    dest_objects: Option<Vec<StoredObject>>,
    source_bucket: String,
    destination_bucket: String,
    include_public_assets: bool,
    skip_existing: bool,
    user_filter: Option<&HashSet<Uuid>>,
) -> PreparedPlan {
    let source_truncated = source_objects.len() >= MAX_SCAN_OBJECTS;
    let destination_truncated = dest_objects.as_ref().map(|d| d.len() >= MAX_SCAN_OBJECTS).unwrap_or(false);
    let mut dest_sizes: HashMap<String, u64> = HashMap::new();
    if let Some(objs) = dest_objects {
        for obj in objs {
            dest_sizes.insert(obj.key, obj.size_bytes);
        }
    }

    let mut total_source_bytes: u64 = 0;
    let mut user_summaries: HashMap<Uuid, UserScanSummary> = HashMap::new();
    let mut public_files: usize = 0;
    let mut public_bytes: u64 = 0;
    let mut public_already: usize = 0;
    let mut soul_files: usize = 0;
    let mut soul_bytes: u64 = 0;
    let mut unmatched_files: usize = 0;
    let mut unmatched_bytes: u64 = 0;
    let mut reasons = UnmatchedReasons::default();
    let mut unmatched_samples: Vec<UnmatchedSample> = Vec::new();
    let mut targets: Vec<TransferTarget> = Vec::new();
    let mut selected_user_totals: HashMap<Uuid, (CategoryCounts, usize)> = HashMap::new();

    for obj in &source_objects {
        total_source_bytes = total_source_bytes.saturating_add(obj.size_bytes);
        let already = skip_existing && dest_sizes.get(&obj.key).copied() == Some(obj.size_bytes);

        match classify_object(&obj.key, index) {
            ObjectClassification::MatchedUser {
                user_id,
                category,
                content_type_hint,
            } => {
                let owner = index.users.get(&user_id).expect("verified user exists");
                let summary = user_summaries.entry(user_id).or_insert_with(|| UserScanSummary {
                    user_id,
                    email: owner.email.clone(),
                    display_name: owner.display_name.clone(),
                    files: 0,
                    bytes: 0,
                    already_in_destination: 0,
                    to_copy: 0,
                    avatar_url_needs_update: false,
                    categories: CategoryCounts::default(),
                    sample_keys: Vec::new(),
                });
                summary.files += 1;
                summary.bytes = summary.bytes.saturating_add(obj.size_bytes);
                if already {
                    summary.already_in_destination += 1;
                } else {
                    summary.to_copy += 1;
                }
                if category == FileCategory::Avatar
                    && normalized_avatar_url(owner.avatar_url.as_deref(), user_id, &obj.key).is_some()
                {
                    summary.avatar_url_needs_update = true;
                }
                summary.categories.inc(category);
                if summary.sample_keys.len() < MAX_USER_SAMPLE_KEYS {
                    summary.sample_keys.push(obj.key.clone());
                }

                let include_this_user = user_filter.map(|f| f.contains(&user_id)).unwrap_or(true);
                if include_this_user {
                    let entry = selected_user_totals.entry(user_id).or_insert((CategoryCounts::default(), 0));
                    entry.0.inc(category);
                    entry.1 += 1;
                    targets.push(TransferTarget {
                        key: obj.key.clone(),
                        size_bytes: obj.size_bytes,
                        already_in_destination: already,
                        owner_user_id: Some(user_id),
                        category: Some(category),
                        content_type_hint,
                    });
                }
            }
            ObjectClassification::PublicAsset => {
                public_files += 1;
                public_bytes = public_bytes.saturating_add(obj.size_bytes);
                if already {
                    public_already += 1;
                }
                if include_public_assets {
                    targets.push(TransferTarget {
                        key: obj.key.clone(),
                        size_bytes: obj.size_bytes,
                        already_in_destination: already,
                        owner_user_id: None,
                        category: None,
                        content_type_hint: None,
                    });
                }
            }
            ObjectClassification::SystemSoul => {
                soul_files += 1;
                soul_bytes = soul_bytes.saturating_add(obj.size_bytes);
            }
            ObjectClassification::Unmatched(reason) => {
                unmatched_files += 1;
                unmatched_bytes = unmatched_bytes.saturating_add(obj.size_bytes);
                match reason {
                    UnmatchedReason::UnknownUser => reasons.unknown_user += 1,
                    UnmatchedReason::UnknownProject => reasons.unknown_project += 1,
                    UnmatchedReason::UnknownSession => reasons.unknown_session += 1,
                    UnmatchedReason::UnrecognizedPrefix => reasons.unrecognized_prefix += 1,
                }
                if unmatched_samples.len() < MAX_UNMATCHED_SAMPLES {
                    unmatched_samples.push(UnmatchedSample {
                        key: obj.key.clone(),
                        size_bytes: obj.size_bytes,
                        reason,
                    });
                }
            }
        }
    }

    let mut users: Vec<UserScanSummary> = user_summaries.into_values().collect();
    users.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.email.cmp(&b.email)));

    let matched_files: usize = users.iter().map(|u| u.files).sum();
    let matched_bytes: u64 = users.iter().map(|u| u.bytes).sum();
    let already_in_destination_files: usize = users.iter().map(|u| u.already_in_destination).sum();
    let to_copy_files: usize = users.iter().map(|u| u.to_copy).sum();
    let to_copy_bytes: u64 = targets
        .iter()
        .filter(|t| t.owner_user_id.is_some() && !t.already_in_destination)
        .map(|t| t.size_bytes)
        .sum();

    let mut selected_users: Vec<(Uuid, UserOwner, CategoryCounts, usize)> = selected_user_totals
        .into_iter()
        .filter_map(|(uid, (cats, count))| index.users.get(&uid).map(|owner| (uid, owner.clone(), cats, count)))
        .collect();
    selected_users.sort_by(|a, b| a.1.email.cmp(&b.1.email));

    let report = ScanReport {
        source_bucket,
        destination_bucket,
        source_truncated,
        destination_truncated,
        total_source_objects: source_objects.len(),
        total_source_bytes,
        matched_user_count: users.len(),
        matched_files,
        matched_bytes,
        already_in_destination_files,
        to_copy_files,
        to_copy_bytes,
        public_assets: PublicAssetsSummary {
            files: public_files,
            bytes: public_bytes,
            included: include_public_assets,
            already_in_destination: public_already,
        },
        system_souls: SystemSoulsSummary {
            files: soul_files,
            bytes: soul_bytes,
        },
        unmatched: UnmatchedSummary {
            files: unmatched_files,
            bytes: unmatched_bytes,
            by_reason: reasons,
            samples: unmatched_samples,
        },
        users,
    };

    PreparedPlan {
        report,
        targets,
        selected_users,
    }
}

async fn scan_stores(
    pool: &PgPool,
    source: &MigrationStore,
    destination: &MigrationStore,
    include_public_assets: bool,
    skip_existing: bool,
    user_filter: Option<&HashSet<Uuid>>,
) -> Result<PreparedPlan, String> {
    let index = load_ownership_index(pool).await?;
    let source_objects = source.list_objects("", Some(MAX_SCAN_OBJECTS)).await?;
    let dest_objects = if skip_existing {
        Some(destination.list_objects("", Some(MAX_SCAN_OBJECTS)).await?)
    } else {
        None
    };
    Ok(prepare_plan(
        &index,
        source_objects,
        dest_objects,
        source.bucket_name(),
        destination.bucket_name(),
        include_public_assets,
        skip_existing,
        user_filter,
    ))
}

async fn process_single_target(
    pool: Option<&PgPool>,
    source: &MigrationStore,
    destination: &MigrationStore,
    index: Option<&OwnershipIndex>,
    target: &TransferTarget,
    delete_from_source: bool,
) -> TargetOutcome {
    let mut copied = false;
    let mut skipped = false;
    let mut deleted_source = false;
    let mut avatar_updated = false;
    let mut copied_bytes = 0u64;

    if target.already_in_destination {
        skipped = true;
    } else {
        let (bytes, src_ct) = match source.get_object_bytes(&target.key).await {
            Ok(Some(res)) => res,
            Ok(None) => {
                return TargetOutcome::err(&target.key, target.owner_user_id, "read", "Object was not found in source bucket.".to_string());
            }
            Err(msg) => {
                return TargetOutcome::err(&target.key, target.owner_user_id, "read", msg);
            }
        };
        let content_type = src_ct
            .filter(|ct| !ct.trim().is_empty())
            .or_else(|| target.content_type_hint.clone())
            .unwrap_or_else(|| guess_content_type(&target.key).to_string());

        let actual_len = bytes.len() as u64;
        if let Err(msg) = destination.put_object_bytes(&target.key, bytes, &content_type).await {
            return TargetOutcome::err(&target.key, target.owner_user_id, "write", msg);
        }
        copied = true;
        copied_bytes = actual_len;
    }

    if let (Some(pool), Some(index), Some(user_id), Some(FileCategory::Avatar)) =
        (pool, index, target.owner_user_id, target.category)
    {
        if let Some(owner) = index.users.get(&user_id) {
            if let Some(next_url) = normalized_avatar_url(owner.avatar_url.as_deref(), user_id, &target.key) {
                if let Err(e) = sqlx::query(
                    "UPDATE user_profiles SET avatar_url = $2, updated_at = now() WHERE user_id = $1",
                )
                .bind(user_id)
                .bind(&next_url)
                .execute(pool)
                .await
                {
                    tracing::warn!(error = %e, %user_id, key = %target.key, "failed to normalize avatar_url after migration");
                } else {
                    avatar_updated = true;
                }
            }
        }
    }

    if delete_from_source {
        let verified = match destination.head_object(&target.key).await {
            Ok(Some(meta)) if meta.size_bytes == target.size_bytes || (copied && meta.size_bytes == copied_bytes) => true,
            Ok(Some(_)) => {
                return TargetOutcome::partial_err(
                    copied,
                    skipped,
                    avatar_updated,
                    copied_bytes,
                    &target.key,
                    target.owner_user_id,
                    "verify",
                    "Destination file size did not match source size; kept original file in source bucket.".to_string(),
                );
            }
            Ok(None) => {
                return TargetOutcome::partial_err(
                    copied,
                    skipped,
                    avatar_updated,
                    copied_bytes,
                    &target.key,
                    target.owner_user_id,
                    "verify",
                    "Destination verification could not find copied file; kept original file in source bucket.".to_string(),
                );
            }
            Err(msg) => {
                return TargetOutcome::partial_err(
                    copied,
                    skipped,
                    avatar_updated,
                    copied_bytes,
                    &target.key,
                    target.owner_user_id,
                    "verify",
                    msg,
                );
            }
        };

        if verified {
            if let Err(msg) = source.delete_object(&target.key).await {
                return TargetOutcome::partial_err(
                    copied,
                    skipped,
                    avatar_updated,
                    copied_bytes,
                    &target.key,
                    target.owner_user_id,
                    "delete_source",
                    msg,
                );
            }
            deleted_source = true;
        }
    }

    TargetOutcome {
        key: target.key.clone(),
        size_bytes: target.size_bytes,
        owner_user_id: target.owner_user_id,
        copied,
        skipped,
        deleted_source,
        avatar_updated,
        copied_bytes,
        error: None,
    }
}

struct TargetOutcome {
    key: String,
    size_bytes: u64,
    owner_user_id: Option<Uuid>,
    copied: bool,
    skipped: bool,
    deleted_source: bool,
    avatar_updated: bool,
    copied_bytes: u64,
    error: Option<MigrationErrorItem>,
}

impl TargetOutcome {
    fn err(key: &str, user_id: Option<Uuid>, step: &str, message: String) -> Self {
        Self {
            key: key.to_string(),
            size_bytes: 0,
            owner_user_id: user_id,
            copied: false,
            skipped: false,
            deleted_source: false,
            avatar_updated: false,
            copied_bytes: 0,
            error: Some(MigrationErrorItem {
                key: key.to_string(),
                user_id,
                step: step.to_string(),
                message,
            }),
        }
    }

    fn partial_err(
        copied: bool,
        skipped: bool,
        avatar_updated: bool,
        copied_bytes: u64,
        key: &str,
        user_id: Option<Uuid>,
        step: &str,
        message: String,
    ) -> Self {
        Self {
            key: key.to_string(),
            size_bytes: copied_bytes,
            owner_user_id: user_id,
            copied,
            skipped,
            deleted_source: false,
            avatar_updated,
            copied_bytes,
            error: Some(MigrationErrorItem {
                key: key.to_string(),
                user_id,
                step: step.to_string(),
                message,
            }),
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn execute_migration_job(
    mgr: Arc<StorageMigrationManager>,
    job_id: Uuid,
    pool: PgPool,
    source: MigrationStore,
    destination: MigrationStore,
    include_public_assets: bool,
    delete_from_source: bool,
    skip_existing: bool,
    user_filter: Option<HashSet<Uuid>>,
    cancel: Arc<AtomicBool>,
) {
    let index = match load_ownership_index(&pool).await {
        Ok(idx) => Arc::new(idx),
        Err(msg) => {
            mgr.update_if_matches(job_id, |view| {
                view.phase = MigrationPhase::Failed;
                view.fatal_error = Some(msg);
                view.finished_at = Some(Utc::now().to_rfc3339());
            });
            return;
        }
    };

    let source_objects = match source.list_objects("", Some(MAX_SCAN_OBJECTS)).await {
        Ok(objs) => objs,
        Err(msg) => {
            mgr.update_if_matches(job_id, |view| {
                view.phase = MigrationPhase::Failed;
                view.fatal_error = Some(msg);
                view.finished_at = Some(Utc::now().to_rfc3339());
            });
            return;
        }
    };

    let dest_objects = if skip_existing {
        match destination.list_objects("", Some(MAX_SCAN_OBJECTS)).await {
            Ok(objs) => Some(objs),
            Err(msg) => {
                mgr.update_if_matches(job_id, |view| {
                    view.phase = MigrationPhase::Failed;
                    view.fatal_error = Some(msg);
                    view.finished_at = Some(Utc::now().to_rfc3339());
                });
                return;
            }
        }
    } else {
        None
    };

    let plan = prepare_plan(
        &index,
        source_objects,
        dest_objects,
        source.bucket_name(),
        destination.bucket_name(),
        include_public_assets,
        skip_existing,
        user_filter.as_ref(),
    );

    let total_files = plan.targets.len();
    let total_bytes: u64 = plan.targets.iter().map(|t| t.size_bytes).sum();
    let user_results: Vec<UserMigrationResult> = plan
        .selected_users
        .iter()
        .map(|(uid, owner, cats, count)| UserMigrationResult {
            user_id: *uid,
            email: owner.email.clone(),
            display_name: owner.display_name.clone(),
            total_files: *count,
            copied_files: 0,
            skipped_files: 0,
            deleted_source_files: 0,
            failed_files: 0,
            copied_bytes: 0,
            avatar_urls_updated: 0,
            categories: *cats,
        })
        .collect();

    mgr.update_if_matches(job_id, |view| {
        view.phase = MigrationPhase::Running;
        view.total_files = total_files;
        view.total_bytes = total_bytes;
        view.users = user_results;
    });

    if total_files == 0 {
        let phase = if cancel.load(Ordering::SeqCst) {
            MigrationPhase::Cancelled
        } else {
            MigrationPhase::Completed
        };
        mgr.update_if_matches(job_id, |view| {
            view.phase = phase;
            view.finished_at = Some(Utc::now().to_rfc3339());
        });
        return;
    }

    let semaphore = Arc::new(Semaphore::new(MIGRATION_CONCURRENCY));
    let mut handles = Vec::with_capacity(plan.targets.len());

    for target in plan.targets {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let permit = match semaphore.clone().acquire_owned().await {
            Ok(p) => p,
            Err(_) => break,
        };
        if cancel.load(Ordering::SeqCst) {
            drop(permit);
            break;
        }

        let mgr = mgr.clone();
        let pool = pool.clone();
        let source = source.clone();
        let destination = destination.clone();
        let index = index.clone();
        let cancel = cancel.clone();

        handles.push(tokio::spawn(async move {
            let _permit = permit;
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            let outcome = process_single_target(
                Some(&pool),
                &source,
                &destination,
                Some(&index),
                &target,
                delete_from_source,
            )
            .await;

            mgr.update_if_matches(job_id, |view| {
                view.current_key = Some(outcome.key.clone());
                view.processed_files += 1;
                view.processed_bytes = view.processed_bytes.saturating_add(outcome.size_bytes);
                if outcome.copied {
                    view.copied_files += 1;
                    if outcome.owner_user_id.is_none() {
                        view.public_assets_copied += 1;
                    }
                }
                if outcome.skipped {
                    view.skipped_files += 1;
                    if outcome.owner_user_id.is_none() {
                        view.public_assets_skipped += 1;
                    }
                }
                if outcome.deleted_source {
                    view.deleted_source_files += 1;
                }
                if outcome.avatar_updated {
                    view.avatar_urls_updated += 1;
                }
                let had_error = outcome.error.is_some();
                if let Some(err) = outcome.error {
                    view.failed_files += 1;
                    if outcome.owner_user_id.is_none() {
                        view.public_assets_failed += 1;
                    }
                    if view.errors.len() < MAX_ERROR_ITEMS {
                        view.errors.push(err);
                    }
                }

                if let Some(uid) = outcome.owner_user_id {
                    if let Some(user_row) = view.users.iter_mut().find(|u| u.user_id == uid) {
                        if outcome.copied {
                            user_row.copied_files += 1;
                            user_row.copied_bytes = user_row.copied_bytes.saturating_add(outcome.copied_bytes);
                        }
                        if outcome.skipped {
                            user_row.skipped_files += 1;
                        }
                        if outcome.deleted_source {
                            user_row.deleted_source_files += 1;
                        }
                        if outcome.avatar_updated {
                            user_row.avatar_urls_updated += 1;
                        }
                        if had_error {
                            user_row.failed_files += 1;
                        }
                    }
                }
            });
        }));
    }

    for h in handles {
        let _ = h.await;
    }

    let cancelled = cancel.load(Ordering::SeqCst);
    mgr.update_if_matches(job_id, |view| {
        view.current_key = None;
        view.phase = if cancelled {
            MigrationPhase::Cancelled
        } else {
            MigrationPhase::Completed
        };
        view.finished_at = Some(Utc::now().to_rfc3339());
    });
}

/// `GET /api/admin/storage/migration/status`
pub async fn get_status(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
) -> Result<Json<MigrationStatusResponse>, ApiError> {
    require_admin_owned(&claims, AREA, VIEW)?;
    let current = load_current_s3(&state.pool, &state.settings_key)
        .await
        .map_err(|msg| (StatusCode::INTERNAL_SERVER_ERROR, msg))?;

    let current_s3 = match current {
        Some(s3) => CurrentS3Summary {
            configured: true,
            bucket: Some(s3.bucket().to_string()),
            region: Some(s3.region().to_string()),
            endpoint_url: s3.endpoint_url().map(str::to_string),
            public_url_base: Some(s3.public_url_base().to_string()),
        },
        None => CurrentS3Summary {
            configured: false,
            bucket: None,
            region: None,
            endpoint_url: None,
            public_url_base: None,
        },
    };

    Ok(Json(MigrationStatusResponse {
        can_manage: claims.has_permission("admin", AREA, MANAGE),
        current_s3,
        job: manager().snapshot(),
    }))
}

pub struct RequireManageConfig(pub nomi_auth::claims::Claims);

#[axum::async_trait]
impl<S: nomi_auth::extractor::HasJwtSecret + Send + Sync> axum::extract::FromRequestParts<S>
    for RequireManageConfig
{
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let AuthClaims(claims) = AuthClaims::from_request_parts(parts, state)
            .await
            .map_err(|(code, msg)| (code, msg.to_string()))?;
        require_admin_owned(&claims, AREA, MANAGE)?;
        Ok(Self(claims))
    }
}

/// `POST /api/admin/storage/migration/test`
pub async fn test_endpoint(
    State(state): State<AppState>,
    RequireManageConfig(_): RequireManageConfig,
    Json(req): Json<TestEndpointRequest>,
) -> Result<Json<EndpointTestResponse>, ApiError> {
    let store = match resolve_endpoint(&state.pool, &state.settings_key, &req.endpoint).await {
        Ok(s) => s,
        Err((StatusCode::UNPROCESSABLE_ENTITY, msg)) => {
            return Ok(Json(EndpointTestResponse {
                success: false,
                bucket: None,
                message: msg,
            }));
        }
        Err(other) => return Err(other),
    };

    let bucket = store.bucket_name();
    let result = match req.mode {
        TestMode::Read => store.test_read().await,
        TestMode::Write => store.test_write().await,
    };

    match result {
        Ok(()) => Ok(Json(EndpointTestResponse {
            success: true,
            bucket: Some(bucket.clone()),
            message: match req.mode {
                TestMode::Read => format!("Read access verified on bucket '{bucket}'."),
                TestMode::Write => format!("Read, write, and delete access verified on bucket '{bucket}'."),
            },
        })),
        Err(err) => Ok(Json(EndpointTestResponse {
            success: false,
            bucket: Some(bucket),
            message: err,
        })),
    }
}

/// `POST /api/admin/storage/migration/scan`
pub async fn scan(
    State(state): State<AppState>,
    RequireManageConfig(_): RequireManageConfig,
    Json(req): Json<ScanRequest>,
) -> Result<Json<ScanReport>, ApiError> {
    let source = resolve_endpoint(&state.pool, &state.settings_key, &req.source).await?;
    let destination = resolve_endpoint(&state.pool, &state.settings_key, &req.destination).await?;

    if source.same_target(&destination) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Source and destination point to the same bucket and endpoint. Choose two different buckets.".to_string(),
        ));
    }

    let plan = scan_stores(
        &state.pool,
        &source,
        &destination,
        req.include_public_assets,
        req.skip_existing,
        None,
    )
    .await
    .map_err(|msg| (StatusCode::BAD_GATEWAY, msg))?;

    Ok(Json(plan.report))
}

/// `POST /api/admin/storage/migration/start`
pub async fn start(
    State(state): State<AppState>,
    RequireManageConfig(claims): RequireManageConfig,
    Json(req): Json<StartRequest>,
) -> Result<(StatusCode, Json<MigrationJobView>), ApiError> {
    let source = resolve_endpoint(&state.pool, &state.settings_key, &req.source).await?;
    let destination = resolve_endpoint(&state.pool, &state.settings_key, &req.destination).await?;

    if source.same_target(&destination) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Source and destination point to the same bucket and endpoint. Choose two different buckets.".to_string(),
        ));
    }

    let job_id = Uuid::new_v4();
    let cancel = Arc::new(AtomicBool::new(false));
    let initial = MigrationJobView {
        id: job_id,
        phase: MigrationPhase::Scanning,
        started_at: Utc::now().to_rfc3339(),
        finished_at: None,
        source_label: source.label(),
        destination_label: destination.label(),
        include_public_assets: req.include_public_assets,
        delete_from_source: req.delete_from_source,
        skip_existing: req.skip_existing,
        total_files: 0,
        total_bytes: 0,
        processed_files: 0,
        processed_bytes: 0,
        copied_files: 0,
        skipped_files: 0,
        deleted_source_files: 0,
        failed_files: 0,
        avatar_urls_updated: 0,
        public_assets_copied: 0,
        public_assets_skipped: 0,
        public_assets_failed: 0,
        current_key: None,
        fatal_error: None,
        users: Vec::new(),
        errors: Vec::new(),
    };

    let mgr = manager().clone();
    mgr.try_start(initial.clone(), cancel.clone())?;

    let user_filter = req.user_ids.map(|ids| ids.into_iter().collect::<HashSet<Uuid>>());
    let pool = state.pool.clone();
    let include_public_assets = req.include_public_assets;
    let delete_from_source = req.delete_from_source;
    let skip_existing = req.skip_existing;

    tracing::info!(
        admin_user = %claims.sub,
        %job_id,
        source = %source.label(),
        destination = %destination.label(),
        include_public_assets,
        delete_from_source,
        skip_existing,
        "admin storage migration started"
    );

    tokio::spawn(async move {
        execute_migration_job(
            mgr,
            job_id,
            pool,
            source,
            destination,
            include_public_assets,
            delete_from_source,
            skip_existing,
            user_filter,
            cancel,
        )
        .await;
    });

    Ok((StatusCode::ACCEPTED, Json(initial)))
}

/// `POST /api/admin/storage/migration/cancel`
pub async fn cancel(RequireManageConfig(_): RequireManageConfig) -> Result<Json<MigrationJobView>, ApiError> {
    let Some(view) = manager().cancel_active() else {
        return Err((StatusCode::NOT_FOUND, "No active migration job was found.".to_string()));
    };
    Ok(Json(view))
}

/// `POST /api/admin/storage/migration/clear`
pub async fn clear(RequireManageConfig(_): RequireManageConfig) -> Result<Json<serde_json::Value>, ApiError> {
    manager().clear_finished()?;
    Ok(Json(serde_json::json!({ "cleared": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample_index() -> (OwnershipIndex, Uuid, Uuid, Uuid, Uuid) {
        let user1 = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
        let user2 = Uuid::parse_str("22222222-2222-2222-2222-222222222222").unwrap();
        let proj1 = Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap();
        let sess1 = Uuid::parse_str("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb").unwrap();

        let mut index = OwnershipIndex::default();
        index.users.insert(
            user1,
            UserOwner {
                email: "sari@kopi.id".to_string(),
                display_name: Some("Sari".to_string()),
                avatar_url: Some(format!("https://old-s3.example.com/old-bucket/avatars/{user1}/pic.png")),
            },
        );
        index.users.insert(
            user2,
            UserOwner {
                email: "budi@warung.id".to_string(),
                display_name: None,
                avatar_url: Some(format!("/avatars/{user2}/keep.jpg")),
            },
        );
        index.projects.insert(proj1, ProjectOwner { user_id: user1 });
        index.sessions.insert(sess1, user2);
        index.project_files.insert(
            format!("projects/{proj1}/src/App.svelte"),
            "text/plain".to_string(),
        );
        index.attachments.insert(
            "legacy/custom/doc.pdf".to_string(),
            (user1, Some("application/pdf".to_string())),
        );
        index.attachments.insert(
            format!("attachments/{user1}/img1.preview.jpg"),
            (user1, Some("image/jpeg".to_string())),
        );
        index.agent_plans.insert(
            "plans/cccccccc-cccc-cccc-cccc-cccccccccccc/1.md".to_string(),
            user2,
        );
        index.data_exports.insert(
            format!("exports/{user1}/export1.zip"),
            user1,
        );

        (index, user1, user2, proj1, sess1)
    }

    #[test]
    fn classifies_every_nomi_prefix_and_unmatched_reason() {
        let (index, user1, user2, proj1, sess1) = sample_index();
        let missing_uuid = "99999999-9999-9999-9999-999999999999";

        assert_eq!(
            classify_object(&format!("projects/{proj1}/src/App.svelte"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::ProjectFile,
                content_type_hint: Some("text/plain".to_string()),
            }
        );
        assert_eq!(
            classify_object(&format!("projects/publishes/{proj1}/v1.zip"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::ProjectPublish,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("projects/versions/{proj1}/abc123"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::ProjectVersion,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("projects/artifacts/{proj1}/p1.cfbundle.gz"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::ProjectArtifact,
                content_type_hint: Some("application/gzip".to_string()),
            }
        );
        assert_eq!(
            classify_object("projects/public/waitlist/hero.mp4", &index),
            ObjectClassification::PublicAsset
        );
        assert_eq!(
            classify_object(&format!("project-seo/{proj1}/banner.png"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::ProjectSeo,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("attachments/{user1}/doc.pdf"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::Attachment,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object("legacy/custom/doc.pdf", &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::Attachment,
                content_type_hint: Some("application/pdf".to_string()),
            }
        );
        assert_eq!(
            classify_object(&format!("attachments/{user1}/img1.preview.jpg"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::Attachment,
                content_type_hint: Some("image/jpeg".to_string()),
            }
        );
        assert_eq!(
            classify_object(&format!("avatars/{user1}/pic.png"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::Avatar,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("voice/{user2}/note.mp3"), &index),
            ObjectClassification::MatchedUser {
                user_id: user2,
                category: FileCategory::Voice,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("exports/{user1}/export1.zip"), &index),
            ObjectClassification::MatchedUser {
                user_id: user1,
                category: FileCategory::DataExport,
                content_type_hint: Some("application/zip".to_string()),
            }
        );
        assert_eq!(
            classify_object(&format!("design-images/{sess1}/render.png"), &index),
            ObjectClassification::MatchedUser {
                user_id: user2,
                category: FileCategory::DesignImage,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object(&format!("design-exports/{sess1}/v1.pdf"), &index),
            ObjectClassification::MatchedUser {
                user_id: user2,
                category: FileCategory::DesignExport,
                content_type_hint: None,
            }
        );
        assert_eq!(
            classify_object("plans/cccccccc-cccc-cccc-cccc-cccccccccccc/1.md", &index),
            ObjectClassification::MatchedUser {
                user_id: user2,
                category: FileCategory::AgentPlan,
                content_type_hint: Some("text/markdown".to_string()),
            }
        );
        assert_eq!(
            classify_object("souls/agents/nomi/system.md", &index),
            ObjectClassification::SystemSoul
        );
        assert_eq!(
            classify_object("../escape", &index),
            ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix)
        );
        assert_eq!(
            classify_object(&format!("avatars/{missing_uuid}/a.png"), &index),
            ObjectClassification::Unmatched(UnmatchedReason::UnknownUser)
        );
        assert_eq!(
            classify_object(&format!("projects/{missing_uuid}/index.html"), &index),
            ObjectClassification::Unmatched(UnmatchedReason::UnknownProject)
        );
        assert_eq!(
            classify_object(&format!("design-images/{missing_uuid}/a.png"), &index),
            ObjectClassification::Unmatched(UnmatchedReason::UnknownSession)
        );
        assert_eq!(
            classify_object("random-unknown-dir/file.txt", &index),
            ObjectClassification::Unmatched(UnmatchedReason::UnrecognizedPrefix)
        );
    }

    #[test]
    fn normalizes_only_legacy_external_s3_avatar_urls() {
        let user_id = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
        let key = format!("avatars/{user_id}/avatar.png");

        assert_eq!(
            normalized_avatar_url(Some(&format!("https://old-s3.example.com/bucket/avatars/{user_id}/avatar.png")), user_id, &key),
            Some(format!("/avatars/{user_id}/avatar.png"))
        );
        assert_eq!(
            normalized_avatar_url(Some(&format!("http://minio.local:9000/nomi/avatars/{user_id}/avatar.png?X-Amz=1")), user_id, &key),
            Some(format!("/avatars/{user_id}/avatar.png"))
        );
        assert_eq!(
            normalized_avatar_url(Some(&format!("/avatars/{user_id}/avatar.png")), user_id, &key),
            None
        );
        assert_eq!(
            normalized_avatar_url(Some("https://lh3.googleusercontent.com/a/AAcHTte"), user_id, &key),
            None
        );
        assert_eq!(
            normalized_avatar_url(Some(&format!("https://old-s3.example.com/bucket/avatars/{user_id}/other.png")), user_id, &key),
            None
        );
    }

    fn temp_disk_store(name: &str) -> (PathBuf, MigrationStore) {
        let dir = std::env::temp_dir().join(format!("nomi-mig-test-{}-{}", name, Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = MigrationStore::Disk {
            root: dir.clone(),
            label: format!("disk-{name}"),
        };
        (dir, store)
    }

    #[tokio::test]
    async fn end_to_end_scan_copy_skip_move_and_selective_user_filter() {
        let (index, user1, _user2, proj1, sess1) = sample_index();
        let (src_dir, src) = temp_disk_store("src");
        let (dst_dir, dst) = temp_disk_store("dst");

        let k_proj = format!("projects/{proj1}/src/App.svelte");
        let k_avatar = format!("avatars/{user1}/pic.png");
        let k_design = format!("design-images/{sess1}/render.png");
        let k_public = "projects/public/hero.png".to_string();
        let k_orphan = "untracked/junk.bin".to_string();
        let k_soul = "souls/nomi.md".to_string();

        src.put_object_bytes(&k_proj, b"<h1>hi</h1>".to_vec(), "text/plain").await.unwrap();
        src.put_object_bytes(&k_avatar, vec![1, 2, 3, 4], "image/png").await.unwrap();
        src.put_object_bytes(&k_design, vec![9, 8, 7], "image/png").await.unwrap();
        src.put_object_bytes(&k_public, b"hero".to_vec(), "image/png").await.unwrap();
        src.put_object_bytes(&k_orphan, b"orphan".to_vec(), "application/octet-stream").await.unwrap();
        src.put_object_bytes(&k_soul, b"soul".to_vec(), "text/markdown").await.unwrap();

        // Pre-seed k_proj in destination with matching size to test skip_existing.
        dst.put_object_bytes(&k_proj, b"<h1>hi</h1>".to_vec(), "text/plain").await.unwrap();

        let src_objs = src.list_objects("", None).await.unwrap();
        let dst_objs = dst.list_objects("", None).await.unwrap();

        // 1. Scan dry-run
        let scan = prepare_plan(
            &index,
            src_objs.clone(),
            Some(dst_objs),
            src.bucket_name(),
            dst.bucket_name(),
            false,
            true,
            None,
        );
        assert_eq!(scan.report.matched_user_count, 2);
        assert_eq!(scan.report.matched_files, 3);
        assert_eq!(scan.report.already_in_destination_files, 1);
        assert_eq!(scan.report.to_copy_files, 2);
        assert_eq!(scan.report.public_assets.files, 1);
        assert!(!scan.report.public_assets.included);
        assert_eq!(scan.report.system_souls.files, 1);
        assert_eq!(scan.report.unmatched.files, 1);
        assert_eq!(scan.report.unmatched.by_reason.unrecognized_prefix, 1);

        let u1_summary = scan.report.users.iter().find(|u| u.user_id == user1).unwrap();
        assert_eq!(u1_summary.files, 2);
        assert_eq!(u1_summary.already_in_destination, 1);
        assert_eq!(u1_summary.to_copy, 1);
        assert!(u1_summary.avatar_url_needs_update);

        // 2. Selective copy for user1 only (delete_from_source = false)
        let mut only_u1 = HashSet::new();
        only_u1.insert(user1);
        let plan_u1 = prepare_plan(
            &index,
            src_objs,
            Some(dst.list_objects("", None).await.unwrap()),
            src.bucket_name(),
            dst.bucket_name(),
            false,
            true,
            Some(&only_u1),
        );
        assert_eq!(plan_u1.targets.len(), 2);
        for target in &plan_u1.targets {
            let out = process_single_target(None, &src, &dst, None, target, false).await;
            assert!(out.error.is_none());
            if target.key == k_proj {
                assert!(out.skipped);
                assert!(!out.copied);
            } else {
                assert!(out.copied);
                assert!(!out.deleted_source);
            }
        }
        assert_eq!(dst.get_object_bytes(&k_avatar).await.unwrap().unwrap().0, vec![1, 2, 3, 4]);
        assert_eq!(dst.get_object_bytes(&k_design).await.unwrap(), None);
        assert_eq!(dst.get_object_bytes(&k_public).await.unwrap(), None);
        assert!(src.head_object(&k_avatar).await.unwrap().is_some(), "copy mode preserves source");

        // 3. Migrate remaining + public assets with verified delete_from_source = true
        let plan_all = prepare_plan(
            &index,
            src.list_objects("", None).await.unwrap(),
            Some(dst.list_objects("", None).await.unwrap()),
            src.bucket_name(),
            dst.bucket_name(),
            true,
            true,
            None,
        );
        assert_eq!(plan_all.targets.len(), 4);
        for target in &plan_all.targets {
            let out = process_single_target(None, &src, &dst, None, target, true).await;
            assert!(out.error.is_none(), "{:?}", out.error.map(|e| e.message));
            assert!(out.deleted_source);
        }
        assert_eq!(dst.get_object_bytes(&k_design).await.unwrap().unwrap().0, vec![9, 8, 7]);
        assert_eq!(dst.get_object_bytes(&k_public).await.unwrap().unwrap().0, b"hero".to_vec());
        // Source matched files + included public assets were removed after verification, while
        // unmatched orphan & system souls stay untouched in source!
        assert_eq!(src.head_object(&k_avatar).await.unwrap(), None);
        assert_eq!(src.head_object(&k_design).await.unwrap(), None);
        assert_eq!(src.head_object(&k_public).await.unwrap(), None);
        assert!(src.head_object(&k_orphan).await.unwrap().is_some());
        assert!(src.head_object(&k_soul).await.unwrap().is_some());

        let _ = std::fs::remove_dir_all(src_dir);
        let _ = std::fs::remove_dir_all(dst_dir);
    }

    #[tokio::test]
    async fn refuses_delete_if_destination_size_mismatch() {
        let (index, user1, _, _, _) = sample_index();
        let (src_dir, src) = temp_disk_store("mismatch-src");
        let (dst_dir, dst) = temp_disk_store("mismatch-dst");

        let k_avatar = format!("avatars/{user1}/pic.png");
        src.put_object_bytes(&k_avatar, vec![1, 2, 3, 4], "image/png").await.unwrap();
        dst.put_object_bytes(&k_avatar, vec![1, 2], "image/png").await.unwrap();

        let target = TransferTarget {
            key: k_avatar.clone(),
            size_bytes: 4,
            already_in_destination: true, // simulate stale metadata claiming already present
            owner_user_id: Some(user1),
            category: Some(FileCategory::Avatar),
            content_type_hint: None,
        };
        let out = process_single_target(None, &src, &dst, Some(&index), &target, true).await;
        assert!(out.error.is_some());
        assert!(!out.deleted_source);
        assert!(src.head_object(&k_avatar).await.unwrap().is_some());

        let _ = std::fs::remove_dir_all(src_dir);
        let _ = std::fs::remove_dir_all(dst_dir);
    }

    #[test]
    fn manager_tracks_lifecycle_cancel_and_clear() {
        let mgr = StorageMigrationManager::new();
        assert!(mgr.snapshot().is_none());
        assert!(mgr.cancel_active().is_none());
        assert!(mgr.clear_finished().is_ok());

        let job_id = Uuid::new_v4();
        let cancel = Arc::new(AtomicBool::new(false));
        let initial = MigrationJobView {
            id: job_id,
            phase: MigrationPhase::Running,
            started_at: Utc::now().to_rfc3339(),
            finished_at: None,
            source_label: "old-s3".to_string(),
            destination_label: "new-s3".to_string(),
            include_public_assets: false,
            delete_from_source: false,
            skip_existing: true,
            total_files: 10,
            total_bytes: 100,
            processed_files: 0,
            processed_bytes: 0,
            copied_files: 0,
            skipped_files: 0,
            deleted_source_files: 0,
            failed_files: 0,
            avatar_urls_updated: 0,
            public_assets_copied: 0,
            public_assets_skipped: 0,
            public_assets_failed: 0,
            current_key: None,
            fatal_error: None,
            users: Vec::new(),
            errors: Vec::new(),
        };

        mgr.try_start(initial.clone(), cancel.clone()).unwrap();
        assert!(mgr.try_start(initial, cancel.clone()).is_err(), "cannot start concurrent job");
        assert!(mgr.clear_finished().is_err(), "cannot clear active job");

        assert!(mgr.cancel_active().is_some());
        assert!(cancel.load(Ordering::SeqCst));

        mgr.update_if_matches(job_id, |view| {
            view.phase = MigrationPhase::Cancelled;
            view.finished_at = Some(Utc::now().to_rfc3339());
        });
        assert_eq!(mgr.snapshot().unwrap().phase, MigrationPhase::Cancelled);
        assert!(mgr.clear_finished().is_ok());
        assert!(mgr.snapshot().is_none());
    }
}
