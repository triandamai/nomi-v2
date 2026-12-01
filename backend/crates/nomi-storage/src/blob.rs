//! Where files people attach in chat are kept: the S3 bucket when one is configured
//! (`S3_BUCKET`, the same settings avatars use), otherwise the server's disk under
//! `ATTACHMENTS_DIR` (default `./data/attachments`). Files are private either way: the bucket's
//! objects are only ever read back by the server, never linked to directly.

use std::path::{Path, PathBuf};

use aws_sdk_s3::primitives::ByteStream;

use crate::S3Config;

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
}
