//! Where files people attach in chat are kept: the S3 bucket when one is configured
//! (`S3_BUCKET`, the same settings avatars use), otherwise the server's disk under
//! `ATTACHMENTS_DIR` (default `./data/attachments`). Files are private either way: the bucket's
//! objects are only ever read back by the server, never linked to directly.

use std::path::{Path, PathBuf};

use aws_sdk_s3::primitives::ByteStream;

use crate::S3Config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub key: String,
    pub size_bytes: u64,
    pub last_modified_secs: Option<i64>,
}

#[derive(Clone)]
pub enum BlobStore {
    S3(S3Config),
    Disk(PathBuf),
}

#[derive(Debug, thiserror::Error)]
pub enum BlobError {
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage error: {0}")]
    S3(String),
}

static ATTACHMENTS: std::sync::RwLock<Option<BlobStore>> = std::sync::RwLock::new(None);

/// Picks where attachments go, once at startup or dynamically when settings update.
pub fn init_attachment_store(s3: Option<S3Config>) {
    update_attachment_store(s3);
}

/// Updates the attachment store dynamically (e.g. after S3 settings are saved in Admin).
pub fn update_attachment_store(s3: Option<S3Config>) {
    let store = match s3 {
        Some(s3) => BlobStore::S3(s3),
        None => BlobStore::Disk(default_dir()),
    };
    let mut lock = ATTACHMENTS.write().unwrap_or_else(|e| e.into_inner());
    *lock = Some(store);
}

pub fn attachment_store() -> BlobStore {
    ATTACHMENTS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_else(|| BlobStore::Disk(default_dir()))
}

fn default_dir() -> PathBuf {
    std::env::var("ATTACHMENTS_DIR").unwrap_or_else(|_| "./data/attachments".to_string()).into()
}

impl BlobStore {
    pub fn is_s3(&self) -> bool {
        matches!(self, BlobStore::S3(_))
    }

    pub fn bucket_name(&self) -> Option<&str> {
        match self {
            BlobStore::S3(s3) => Some(s3.bucket()),
            BlobStore::Disk(_) => None,
        }
    }

    pub async fn list_prefix(&self, prefix: &str, max_keys: usize) -> Result<Vec<StoredObject>, BlobError> {
        if max_keys == 0 {
            return Ok(Vec::new());
        }
        match self {
            BlobStore::S3(s3) => list_s3_prefix(s3, prefix, max_keys).await,
            BlobStore::Disk(root) => list_disk_prefix(root, prefix, max_keys).await,
        }
    }

    /// Moves (disk) or uploads (S3) the file at `path` to `key`.
    pub async fn put_file(&self, key: &str, path: &Path, content_type: &str) -> Result<(), BlobError> {
        match self {
            BlobStore::S3(s3) => {
                let body = match ByteStream::from_path(path).await {
                    Ok(body) => body,
                    Err(e) => {
                        tracing::error!(bucket = %s3.bucket, %key, path = %path.display(), error = %e, "S3 put_file failed to read local source file");
                        return Err(BlobError::S3(format!("failed to read local file: {e}")));
                    }
                };
                if let Err(e) = s3.client
                    .put_object()
                    .bucket(&s3.bucket)
                    .key(key)
                    .content_type(content_type)
                    .body(body)
                    .send()
                    .await
                {
                    tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 put_file failed");
                    return Err(BlobError::S3(format!("S3 put_file failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                }
                Ok(())
            }
            BlobStore::Disk(root) => {
                let target = root.join(key);
                if let Some(parent) = target.parent() {
                    if let Err(e) = tokio::fs::create_dir_all(parent).await {
                        tracing::error!(path = %parent.display(), error = %e, "disk store failed to create directory");
                        return Err(e.into());
                    }
                }
                // A rename fails across filesystems (temp dir on another mount); copy then.
                if tokio::fs::rename(path, &target).await.is_err() {
                    if let Err(e) = tokio::fs::copy(path, &target).await {
                        tracing::error!(src = %path.display(), dst = %target.display(), error = %e, "disk store failed to copy file");
                        return Err(e.into());
                    }
                }
                Ok(())
            }
        }
    }

    pub async fn put_bytes(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), BlobError> {
        match self {
            BlobStore::S3(s3) => {
                let len = bytes.len();
                if let Err(e) = s3.client
                    .put_object()
                    .bucket(&s3.bucket)
                    .key(key)
                    .content_type(content_type)
                    .body(ByteStream::from(bytes))
                    .send()
                    .await
                {
                    tracing::error!(bucket = %s3.bucket, %key, bytes = len, content_type, error = ?e, "S3 put_bytes failed");
                    return Err(BlobError::S3(format!("S3 put_bytes failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                }
                Ok(())
            }
            BlobStore::Disk(root) => {
                let target = root.join(key);
                if let Some(parent) = target.parent() {
                    if let Err(e) = tokio::fs::create_dir_all(parent).await {
                        tracing::error!(path = %parent.display(), error = %e, "disk store failed to create directory");
                        return Err(e.into());
                    }
                }
                if let Err(e) = tokio::fs::write(&target, bytes).await {
                    tracing::error!(path = %target.display(), error = %e, "disk store failed to write file");
                    return Err(e.into());
                }
                Ok(())
            }
        }
    }

    /// `Ok(None)` when nothing is stored under `key`.
    pub async fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, BlobError> {
        match self {
            BlobStore::S3(s3) => {
                let result = s3.client.get_object().bucket(&s3.bucket).key(key).send().await;
                let output = match result {
                    Ok(output) => output,
                    Err(aws_sdk_s3::error::SdkError::ServiceError(e)) if e.err().is_no_such_key() => return Ok(None),
                    Err(e) => {
                        tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 get_bytes failed");
                        return Err(BlobError::S3(format!("S3 get_bytes failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                    }
                };
                let bytes = match output.body.collect().await {
                    Ok(b) => b.into_bytes(),
                    Err(e) => {
                        tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 get_bytes failed reading body stream");
                        return Err(BlobError::S3(format!("S3 get_bytes failed reading body for key '{}': {e}", key)));
                    }
                };
                Ok(Some(bytes.to_vec()))
            }
            BlobStore::Disk(root) => match tokio::fs::read(root.join(key)).await {
                Ok(bytes) => Ok(Some(bytes)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => {
                    tracing::error!(path = %root.join(key).display(), error = %e, "disk store failed to read file");
                    Err(e.into())
                }
            },
        }
    }

    pub async fn delete(&self, key: &str) -> Result<(), BlobError> {
        match self {
            BlobStore::S3(s3) => {
                if let Err(e) = s3.client.delete_object().bucket(&s3.bucket).key(key).send().await {
                    tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 delete failed");
                    return Err(BlobError::S3(format!("S3 delete failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                }
                Ok(())
            }
            BlobStore::Disk(root) => match tokio::fs::remove_file(root.join(key)).await {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => {
                    tracing::error!(path = %root.join(key).display(), error = %e, "disk store failed to remove file");
                    Err(e.into())
                }
            },
        }
    }

    /// Deletes everything stored under `prefix` (a folder: `voice/<user>/`). Nothing there is fine.
    pub async fn delete_prefix(&self, prefix: &str) -> Result<(), BlobError> {
        match self {
            BlobStore::S3(s3) => delete_s3_prefix(s3, prefix).await,
            BlobStore::Disk(root) => match tokio::fs::remove_dir_all(root.join(prefix)).await {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => {
                    tracing::error!(path = %root.join(prefix).display(), error = %e, "disk store failed to remove a folder");
                    Err(e.into())
                }
            },
        }
    }
}

async fn list_s3_prefix(s3: &S3Config, prefix: &str, max_keys: usize) -> Result<Vec<StoredObject>, BlobError> {
    let mut items = Vec::new();
    let mut token: Option<String> = None;
    loop {
        let remaining = max_keys.saturating_sub(items.len());
        if remaining == 0 {
            break;
        }
        let page_limit = remaining.min(1000) as i32;
        let page = s3
            .client
            .list_objects_v2()
            .bucket(&s3.bucket)
            .prefix(prefix)
            .max_keys(page_limit)
            .set_continuation_token(token.take())
            .send()
            .await
            .map_err(|e| BlobError::S3(e.to_string()))?;
        for obj in page.contents() {
            let Some(key) = obj.key() else { continue };
            if key.ends_with('/') {
                continue;
            }
            let size_bytes = obj.size().unwrap_or(0).max(0) as u64;
            let last_modified_secs = obj.last_modified().map(|dt| dt.secs());
            items.push(StoredObject {
                key: key.to_string(),
                size_bytes,
                last_modified_secs,
            });
            if items.len() >= max_keys {
                return Ok(items);
            }
        }
        match page.next_continuation_token() {
            Some(next) if page.is_truncated().unwrap_or(false) => token = Some(next.to_string()),
            _ => return Ok(items),
        }
    }
    Ok(items)
}

async fn list_disk_prefix(root: &Path, prefix: &str, max_keys: usize) -> Result<Vec<StoredObject>, BlobError> {
    let clean_prefix = prefix.trim_start_matches('/');
    if clean_prefix.split('/').any(|seg| seg == "..") {
        return Ok(Vec::new());
    }
    let start_dir = if clean_prefix.is_empty() {
        root.to_path_buf()
    } else {
        let trimmed = clean_prefix.trim_end_matches('/');
        root.join(trimmed)
    };
    let meta = match tokio::fs::metadata(&start_dir).await {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut items = Vec::new();
    if meta.is_file() {
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);
        items.push(StoredObject {
            key: clean_prefix.trim_end_matches('/').to_string(),
            size_bytes: meta.len(),
            last_modified_secs: modified,
        });
        return Ok(items);
    }
    let mut stack = vec![start_dir];
    while let Some(dir) = stack.pop() {
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let file_type = entry.file_type().await?;
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() {
                let Ok(rel) = path.strip_prefix(root) else { continue };
                let key = rel.to_string_lossy().replace('\\', "/");
                if !key.starts_with(clean_prefix) {
                    continue;
                }
                let entry_meta = entry.metadata().await?;
                let modified = entry_meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64);
                items.push(StoredObject {
                    key,
                    size_bytes: entry_meta.len(),
                    last_modified_secs: modified,
                });
                if items.len() >= max_keys {
                    items.sort_by(|a, b| a.key.cmp(&b.key));
                    return Ok(items);
                }
            }
        }
    }
    items.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(items)
}

async fn delete_s3_prefix(s3: &S3Config, prefix: &str) -> Result<(), BlobError> {
    use aws_sdk_s3::types::{Delete, ObjectIdentifier};
    let prefix = if prefix.ends_with('/') { prefix.to_string() } else { format!("{prefix}/") };
    let mut token: Option<String> = None;
    loop {
        let page = s3
            .client
            .list_objects_v2()
            .bucket(&s3.bucket)
            .prefix(&prefix)
            .set_continuation_token(token.take())
            .send()
            .await
            .map_err(|e| BlobError::S3(e.to_string()))?;
        let ids: Vec<ObjectIdentifier> =
            page.contents().iter().filter_map(|o| o.key()).filter_map(|k| ObjectIdentifier::builder().key(k).build().ok()).collect();
        if !ids.is_empty() {
            let delete = Delete::builder().set_objects(Some(ids)).quiet(true).build().map_err(|e| BlobError::S3(e.to_string()))?;
            s3.client.delete_objects().bucket(&s3.bucket).delete(delete).send().await.map_err(|e| BlobError::S3(e.to_string()))?;
        }
        match page.next_continuation_token() {
            Some(next) if page.is_truncated().unwrap_or(false) => token = Some(next.to_string()),
            _ => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn disk_store_round_trips_files_and_bytes() {
        let root = std::env::temp_dir().join(format!("nomi-blob-test-{}", std::process::id()));
        let store = BlobStore::Disk(root.clone());
        let source = root.join("incoming.bin");
        tokio::fs::create_dir_all(&root).await.unwrap();
        tokio::fs::write(&source, b"hello").await.unwrap();

        store.put_file("u/a.bin", &source, "application/octet-stream").await.unwrap();
        assert_eq!(store.get_bytes("u/a.bin").await.unwrap(), Some(b"hello".to_vec()));
        assert!(!source.exists(), "the upload's temp file is moved, not copied");

        store.put_bytes("u/b.bin", b"x".to_vec(), "text/plain").await.unwrap();
        store.delete("u/b.bin").await.unwrap();
        store.delete("u/b.bin").await.unwrap();
        assert_eq!(store.get_bytes("u/b.bin").await.unwrap(), None);
        let _ = tokio::fs::remove_dir_all(root).await;
    }

    #[tokio::test]
    async fn deleting_a_prefix_removes_that_folder_only() {
        let root = std::env::temp_dir().join(format!("nomi-blob-prefix-{}", std::process::id()));
        let store = BlobStore::Disk(root.clone());
        store.put_bytes("voice/u1/a.mp3", b"a".to_vec(), "audio/mpeg").await.unwrap();
        store.put_bytes("voice/u1/b/c.mp3", b"c".to_vec(), "audio/mpeg").await.unwrap();
        store.put_bytes("voice/u2/d.mp3", b"d".to_vec(), "audio/mpeg").await.unwrap();
        store.delete_prefix("voice/u1/").await.unwrap();
        store.delete_prefix("voice/nobody/").await.unwrap();
        assert_eq!(store.get_bytes("voice/u1/a.mp3").await.unwrap(), None);
        assert_eq!(store.get_bytes("voice/u1/b/c.mp3").await.unwrap(), None);
        assert_eq!(store.get_bytes("voice/u2/d.mp3").await.unwrap(), Some(b"d".to_vec()));

        // A file where the folder should be: the store can't remove under it.
        tokio::fs::write(root.join("blocked"), b"x").await.unwrap();
        let blocked = BlobStore::Disk(root.join("blocked"));
        assert!(blocked.delete_prefix("voice/u1/").await.is_err());
        assert!(blocked.delete("voice/u1/a.mp3").await.is_err());
        let _ = tokio::fs::remove_dir_all(root).await;
    }

    #[tokio::test]
    async fn listing_a_prefix_returns_matching_files_sorted() {
        let root = std::env::temp_dir().join(format!("nomi-blob-list-{}", std::process::id()));
        let store = BlobStore::Disk(root.clone());
        store.put_bytes("attachments/u1/b.txt", b"hello".to_vec(), "text/plain").await.unwrap();
        store.put_bytes("attachments/u1/sub/a.png", b"123".to_vec(), "image/png").await.unwrap();
        store.put_bytes("attachments/u2/other.txt", b"z".to_vec(), "text/plain").await.unwrap();

        let listed = store.list_prefix("attachments/u1/", 100).await.unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].key, "attachments/u1/b.txt");
        assert_eq!(listed[0].size_bytes, 5);
        assert_eq!(listed[1].key, "attachments/u1/sub/a.png");
        assert_eq!(listed[1].size_bytes, 3);

        let missing = store.list_prefix("attachments/nobody/", 100).await.unwrap();
        assert!(missing.is_empty());

        let single = store.list_prefix("attachments/u1/b.txt", 100).await.unwrap();
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].key, "attachments/u1/b.txt");
        assert!(single[0].last_modified_secs.is_some());

        let unsafe_prefix = store.list_prefix("../escape", 100).await.unwrap();
        assert!(unsafe_prefix.is_empty());

        assert!(!store.is_s3());
        assert_eq!(store.bucket_name(), None);
        let _ = tokio::fs::remove_dir_all(root).await;
    }
}
