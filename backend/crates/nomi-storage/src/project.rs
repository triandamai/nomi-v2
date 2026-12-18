//! Where project code lives: the S3 bucket under `projects/` when one is configured
//! (`S3_BUCKET`, shared with avatars and attachments), otherwise the server's disk under
//! `PROJECT_FILES_DIR` (default `./data/projects`). With a bucket, a file missing from it is
//! still read from that disk folder, so projects written before the bucket was set up keep
//! working; it moves to the bucket the next time it's written.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::blob::{BlobError, BlobStore, StoredObject, UploadedPart};
use crate::{PresignError, S3Config};

const S3_PREFIX: &str = "projects/";

#[derive(Clone)]
pub struct ProjectStore {
    inner: Arc<RwLock<ProjectStoreInner>>,
}

#[derive(Clone)]
struct ProjectStoreInner {
    blob: BlobStore,
    /// The disk folder older files may still be in, when `blob` is the bucket.
    legacy_disk: Option<PathBuf>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectStoreError {
    #[error(transparent)]
    Blob(#[from] BlobError),
    #[error(transparent)]
    Presign(#[from] PresignError),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("file content was not valid utf-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}

fn disk_dir() -> PathBuf {
    std::env::var("PROJECT_FILES_DIR").unwrap_or_else(|_| "./data/projects".to_string()).into()
}

/// The bucket when one is configured, else disk.
pub fn build_project_store(s3: Option<S3Config>) -> ProjectStore {
    let inner = match s3 {
        Some(s3) => ProjectStoreInner { blob: BlobStore::S3(s3), legacy_disk: Some(disk_dir()) },
        None => ProjectStoreInner { blob: BlobStore::Disk(disk_dir()), legacy_disk: None },
    };
    ProjectStore { inner: Arc::new(RwLock::new(inner)) }
}

impl ProjectStore {
    /// On disk under `root` (tests use a temp directory).
    pub fn at(root: impl Into<PathBuf>) -> Self {
        ProjectStore {
            inner: Arc::new(RwLock::new(ProjectStoreInner {
                blob: BlobStore::Disk(root.into()),
                legacy_disk: None,
            })),
        }
    }

    /// Dynamically switches or updates the storage target across all clones of this store.
    pub fn reload(&self, s3: Option<S3Config>) {
        let mut inner = self.inner.write().unwrap_or_else(|e| e.into_inner());
        match s3 {
            Some(s3) => {
                inner.blob = BlobStore::S3(s3);
                inner.legacy_disk = Some(disk_dir());
            }
            None => {
                inner.blob = BlobStore::Disk(disk_dir());
                inner.legacy_disk = None;
            }
        }
    }

    pub fn is_s3(&self) -> bool {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        matches!(inner.blob, BlobStore::S3(_))
    }

    pub fn bucket_name(&self) -> Option<String> {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        inner.blob.bucket_name().map(str::to_string)
    }

    pub async fn list_prefix(&self, prefix: &str, max_keys: usize) -> Result<Vec<StoredObject>, ProjectStoreError> {
        let (blob, legacy_disk, is_s3) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            (inner.blob.clone(), inner.legacy_disk.clone(), inner.blob.is_s3())
        };
        let full_prefix = if is_s3 { format!("{S3_PREFIX}{prefix}") } else { prefix.to_string() };
        let mut items = blob.list_prefix(&full_prefix, max_keys).await?;
        if is_s3 {
            for item in &mut items {
                if let Some(stripped) = item.key.strip_prefix(S3_PREFIX) {
                    item.key = stripped.to_string();
                }
            }
        }
        if let Some(root) = legacy_disk {
            let mut seen: std::collections::HashSet<String> = items.iter().map(|i| i.key.clone()).collect();
            let legacy_items = BlobStore::Disk(root).list_prefix(prefix, max_keys).await?;
            for item in legacy_items {
                if seen.insert(item.key.clone()) {
                    items.push(item);
                    if items.len() >= max_keys {
                        break;
                    }
                }
            }
            items.sort_by(|a, b| a.key.cmp(&b.key));
        }
        Ok(items)
    }

    /// `key` is `{project_id}/{path}`; the caller validates the path.
    pub async fn put_object(&self, key: &str, content: &str, content_type: &str) -> Result<(), ProjectStoreError> {
        self.put_bytes(key, content.as_bytes().to_vec(), content_type).await
    }

    pub async fn put_bytes(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), ProjectStoreError> {
        let (blob, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), full_key)
        };
        blob.put_bytes(&full_key, bytes, content_type).await?;
        Ok(())
    }

    /// Returns a pre-signed GET URL for `key` when backed by S3, or `Ok(None)` when on disk.
    pub async fn presign_get(&self, key: &str, ttl: Duration) -> Result<Option<String>, ProjectStoreError> {
        let s3 = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            match &inner.blob {
                BlobStore::S3(s3) => Some(s3.clone()),
                BlobStore::Disk(_) => None,
            }
        };
        match s3 {
            Some(s3) => Ok(Some(s3.presign_get(&format!("{S3_PREFIX}{key}"), ttl).await?)),
            None => Ok(None),
        }
    }

    /// `Ok(None)` when there's no such file.
    pub async fn get_object(&self, key: &str) -> Result<Option<String>, ProjectStoreError> {
        match self.get_bytes(key).await? {
            Some(bytes) => Ok(Some(String::from_utf8(bytes)?)),
            None => Ok(None),
        }
    }

    pub async fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, ProjectStoreError> {
        let (blob, legacy_disk, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), inner.legacy_disk.clone(), full_key)
        };
        if let Some(bytes) = blob.get_bytes(&full_key).await? {
            return Ok(Some(bytes));
        }
        match &legacy_disk {
            Some(root) => read_if_exists(&root.join(key)).await,
            None => Ok(None),
        }
    }

    pub async fn head_size(&self, key: &str) -> Result<Option<u64>, ProjectStoreError> {
        let (blob, legacy_disk, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), inner.legacy_disk.clone(), full_key)
        };
        if let Some(size) = blob.head_size(&full_key).await? {
            return Ok(Some(size));
        }
        match &legacy_disk {
            Some(root) => match tokio::fs::metadata(root.join(key)).await {
                Ok(meta) if meta.is_file() => Ok(Some(meta.len())),
                Ok(_) => Ok(None),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            },
            None => Ok(None),
        }
    }

    pub async fn get_bytes_range(&self, key: &str, start: u64, end_inclusive: u64) -> Result<Option<Vec<u8>>, ProjectStoreError> {
        let (blob, legacy_disk, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), inner.legacy_disk.clone(), full_key)
        };
        if let Some(bytes) = blob.get_bytes_range(&full_key, start, end_inclusive).await? {
            return Ok(Some(bytes));
        }
        match &legacy_disk {
            Some(root) => Ok(BlobStore::Disk(root.clone()).get_bytes_range(key, start, end_inclusive).await?),
            None => Ok(None),
        }
    }

    pub async fn create_multipart_upload(&self, key: &str, content_type: &str) -> Result<String, ProjectStoreError> {
        let (blob, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), full_key)
        };
        Ok(blob.create_multipart_upload(&full_key, content_type).await?)
    }

    pub async fn upload_multipart_part(
        &self,
        key: &str,
        upload_id: &str,
        part_number: i32,
        bytes: Vec<u8>,
    ) -> Result<UploadedPart, ProjectStoreError> {
        let (blob, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), full_key)
        };
        Ok(blob.upload_multipart_part(&full_key, upload_id, part_number, bytes).await?)
    }

    pub async fn complete_multipart_upload(
        &self,
        key: &str,
        upload_id: &str,
        parts: Vec<UploadedPart>,
    ) -> Result<(), ProjectStoreError> {
        let (blob, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), full_key)
        };
        Ok(blob.complete_multipart_upload(&full_key, upload_id, parts).await?)
    }

    pub async fn abort_multipart_upload(&self, key: &str, upload_id: &str) -> Result<(), ProjectStoreError> {
        let (blob, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), full_key)
        };
        Ok(blob.abort_multipart_upload(&full_key, upload_id).await?)
    }

    pub async fn delete_object(&self, key: &str) -> Result<(), ProjectStoreError> {
        let (blob, legacy_disk, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{key}"),
                BlobStore::Disk(_) => key.to_string(),
            };
            (inner.blob.clone(), inner.legacy_disk.clone(), full_key)
        };
        blob.delete(&full_key).await?;
        if let Some(root) = &legacy_disk {
            remove_if_exists(&root.join(key)).await?;
        }
        Ok(())
    }

    /// Deletes everything under `prefix` (a whole project, keyed by its id).
    pub async fn delete_prefix(&self, prefix: &str) -> Result<(), ProjectStoreError> {
        let (blob, legacy_disk, full_key) = {
            let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
            let full_key = match &inner.blob {
                BlobStore::S3(_) => format!("{S3_PREFIX}{prefix}"),
                BlobStore::Disk(_) => prefix.to_string(),
            };
            (inner.blob.clone(), inner.legacy_disk.clone(), full_key)
        };
        blob.delete_prefix(&full_key).await?;
        if let Some(root) = &legacy_disk {
            remove_dir_if_exists(&root.join(prefix)).await?;
        }
        Ok(())
    }
}

async fn read_if_exists(path: &Path) -> Result<Option<Vec<u8>>, ProjectStoreError> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

async fn remove_if_exists(path: &Path) -> Result<(), ProjectStoreError> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

async fn remove_dir_if_exists(path: &Path) -> Result<(), ProjectStoreError> {
    match tokio::fs::remove_dir_all(path).await {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("nomi-project-store-{}", uuid::Uuid::new_v4()))
    }

    #[tokio::test]
    async fn deleting_a_prefix_removes_the_whole_project() {
        let store = ProjectStore::at(temp_root());
        store.put_object("p1/src/a.ts", "a", "text/plain").await.unwrap();
        store.put_object("p1/b.ts", "b", "text/plain").await.unwrap();
        store.put_object("p2/c.ts", "c", "text/plain").await.unwrap();
        store.delete_prefix("p1").await.unwrap();
        assert_eq!(store.get_object("p1/src/a.ts").await.unwrap(), None);
        assert_eq!(store.get_object("p2/c.ts").await.unwrap().as_deref(), Some("c"));
    }

    #[tokio::test]
    async fn files_left_on_disk_are_still_read() {
        let legacy = temp_root();
        tokio::fs::create_dir_all(legacy.join("p1")).await.unwrap();
        tokio::fs::write(legacy.join("p1/old.html"), "<h1>old</h1>").await.unwrap();
        let store = ProjectStore {
            inner: Arc::new(RwLock::new(ProjectStoreInner {
                blob: BlobStore::Disk(temp_root()),
                legacy_disk: Some(legacy),
            })),
        };
        assert_eq!(store.get_object("p1/old.html").await.unwrap().as_deref(), Some("<h1>old</h1>"));
        store.delete_object("p1/old.html").await.unwrap();
        assert_eq!(store.get_object("p1/old.html").await.unwrap(), None);
    }

    #[tokio::test]
    async fn reload_updates_shared_clones() {
        let store1 = ProjectStore::at(temp_root());
        let store2 = store1.clone();
        assert!(!store1.is_s3());
        assert!(!store2.is_s3());

        store1.reload(None);
        assert!(!store1.is_s3());
        assert!(!store2.is_s3());
    }

    #[tokio::test]
    async fn lists_project_files_under_prefix() {
        let store = ProjectStore::at(temp_root());
        store.put_object("p1/src/app.ts", "export {}", "text/typescript").await.unwrap();
        store.put_object("p1/index.html", "<h1>hi</h1>", "text/html").await.unwrap();
        store.put_object("p2/other.ts", "x", "text/typescript").await.unwrap();

        let listed = store.list_prefix("p1/", 100).await.unwrap();
        let keys: Vec<&str> = listed.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(keys, vec!["p1/index.html", "p1/src/app.ts"]);
        assert_eq!(store.bucket_name(), None);

        let legacy = temp_root();
        tokio::fs::create_dir_all(legacy.join("p1")).await.unwrap();
        tokio::fs::write(legacy.join("p1/legacy.html"), "legacy").await.unwrap();
        let primary = temp_root();
        let combined = ProjectStore {
            inner: Arc::new(RwLock::new(ProjectStoreInner {
                blob: BlobStore::Disk(primary),
                legacy_disk: Some(legacy),
            })),
        };
        combined.put_object("p1/new.html", "new", "text/html").await.unwrap();
        let merged = combined.list_prefix("p1/", 100).await.unwrap();
        let merged_keys: Vec<&str> = merged.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(merged_keys, vec!["p1/legacy.html", "p1/new.html"]);
    }

    #[tokio::test]
    async fn project_store_multipart_and_range_reads_cover_disk_and_legacy() {
        let store = ProjectStore::at(temp_root());
        let upload_id = store.create_multipart_upload("public/demo.mp4", "video/mp4").await.unwrap();
        let p1 = store.upload_multipart_part("public/demo.mp4", &upload_id, 1, b"abc".to_vec()).await.unwrap();
        let p2 = store.upload_multipart_part("public/demo.mp4", &upload_id, 2, b"defg".to_vec()).await.unwrap();
        store.complete_multipart_upload("public/demo.mp4", &upload_id, vec![p1, p2]).await.unwrap();

        assert_eq!(store.head_size("public/demo.mp4").await.unwrap(), Some(7));
        assert_eq!(store.head_size("public/missing.mp4").await.unwrap(), None);
        assert_eq!(store.get_bytes_range("public/demo.mp4", 2, 5).await.unwrap(), Some(b"cdef".to_vec()));
        assert_eq!(store.get_bytes_range("public/missing.mp4", 0, 3).await.unwrap(), None);

        let abort_id = store.create_multipart_upload("public/cancel.mp4", "video/mp4").await.unwrap();
        store.abort_multipart_upload("public/cancel.mp4", &abort_id).await.unwrap();

        let legacy = temp_root();
        tokio::fs::create_dir_all(legacy.join("public")).await.unwrap();
        tokio::fs::write(legacy.join("public/old.bin"), b"0123456789").await.unwrap();
        let with_legacy = ProjectStore {
            inner: Arc::new(RwLock::new(ProjectStoreInner {
                blob: BlobStore::Disk(temp_root()),
                legacy_disk: Some(legacy),
            })),
        };
        assert_eq!(with_legacy.head_size("public/old.bin").await.unwrap(), Some(10));
        assert_eq!(with_legacy.head_size("public/none.bin").await.unwrap(), None);
        assert_eq!(with_legacy.get_bytes_range("public/old.bin", 3, 6).await.unwrap(), Some(b"3456".to_vec()));
    }
}
