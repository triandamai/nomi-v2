//! Where files people attach in chat are kept: the S3 bucket when one is configured
//! (`S3_BUCKET`, the same settings avatars use), otherwise the server's disk under
//! `ATTACHMENTS_DIR` (default `./data/attachments`). Files are private either way: the bucket's
//! objects are only ever read back by the server, never linked to directly.

use std::path::{Path, PathBuf};

use aws_sdk_s3::primitives::ByteStream;

use crate::S3Config;

/// The longest a join may take: under the 100 s after which Cloudflare drops the request.
const JOIN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(90);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub key: String,
    pub size_bytes: u64,
    pub last_modified_secs: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedPart {
    pub part_number: i32,
    pub etag: String,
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
                for attempt in 0..2 {
                    let result = s3.client.get_object().bucket(&s3.bucket).key(key).send().await;
                    let output = match result {
                        Ok(output) => output,
                        Err(aws_sdk_s3::error::SdkError::ServiceError(e)) if e.err().is_no_such_key() => return Ok(None),
                        Err(e) => {
                            tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 get_bytes failed");
                            return Err(BlobError::S3(format!("S3 get_bytes failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                        }
                    };
                    match output.body.collect().await {
                        Ok(b) => return Ok(Some(b.into_bytes().to_vec())),
                        Err(e) if attempt == 0 => {
                            tracing::warn!(bucket = %s3.bucket, %key, error = ?e, "S3 get_bytes body stream failed; retrying once");
                            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                        }
                        Err(e) => {
                            tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 get_bytes failed reading body stream");
                            return Err(BlobError::S3(format!("S3 get_bytes failed reading body for key '{}': {e}", key)));
                        }
                    }
                }
                unreachable!()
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

    pub async fn head_size(&self, key: &str) -> Result<Option<u64>, BlobError> {
        match self {
            BlobStore::S3(s3) => {
                let res = s3.client.head_object().bucket(&s3.bucket).key(key).send().await;
                match res {
                    Ok(output) => Ok(Some(output.content_length().unwrap_or(0).max(0) as u64)),
                    Err(aws_sdk_s3::error::SdkError::ServiceError(e)) if e.err().is_not_found() => Ok(None),
                    Err(e) => {
                        tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 head_size failed");
                        Err(BlobError::S3(format!("S3 head_size failed for bucket '{}' key '{}': {e}", s3.bucket, key)))
                    }
                }
            }
            BlobStore::Disk(root) => match tokio::fs::metadata(root.join(key)).await {
                Ok(meta) if meta.is_file() => Ok(Some(meta.len())),
                Ok(_) => Ok(None),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            },
        }
    }

    pub async fn get_bytes_range(&self, key: &str, start: u64, end_inclusive: u64) -> Result<Option<Vec<u8>>, BlobError> {
        if end_inclusive < start {
            return Ok(Some(Vec::new()));
        }
        match self {
            BlobStore::S3(s3) => {
                let range_header = format!("bytes={start}-{end_inclusive}");
                let res = s3.client.get_object().bucket(&s3.bucket).key(key).range(range_header).send().await;
                let output = match res {
                    Ok(output) => output,
                    Err(aws_sdk_s3::error::SdkError::ServiceError(e)) if e.err().is_no_such_key() => return Ok(None),
                    Err(e) => {
                        tracing::error!(bucket = %s3.bucket, %key, start, end_inclusive, error = ?e, "S3 get_bytes_range failed");
                        return Err(BlobError::S3(format!("S3 get_bytes_range failed for bucket '{}' key '{}': {e}", s3.bucket, key)));
                    }
                };
                let bytes = output
                    .body
                    .collect()
                    .await
                    .map_err(|e| BlobError::S3(format!("S3 get_bytes_range body error for key '{key}': {e}")))?
                    .into_bytes();
                Ok(Some(bytes.to_vec()))
            }
            BlobStore::Disk(root) => {
                use tokio::io::{AsyncReadExt, AsyncSeekExt};
                let mut file = match tokio::fs::File::open(root.join(key)).await {
                    Ok(f) => f,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(e) => return Err(e.into()),
                };
                file.seek(std::io::SeekFrom::Start(start)).await?;
                let len = end_inclusive - start + 1;
                let mut buf = Vec::with_capacity(len.min(8 * 1024 * 1024) as usize);
                file.take(len).read_to_end(&mut buf).await?;
                Ok(Some(buf))
            }
        }
    }

    pub async fn create_multipart_upload(&self, key: &str, content_type: &str) -> Result<String, BlobError> {
        match self {
            BlobStore::S3(s3) => {
                let out = s3
                    .client
                    .create_multipart_upload()
                    .bucket(&s3.bucket)
                    .key(key)
                    .content_type(content_type)
                    .send()
                    .await
                    .map_err(|e| {
                        tracing::error!(bucket = %s3.bucket, %key, error = ?e, "S3 create_multipart_upload failed");
                        BlobError::S3(format!("S3 create_multipart_upload failed for key '{key}': {e}"))
                    })?;
                out.upload_id()
                    .map(str::to_string)
                    .ok_or_else(|| BlobError::S3(format!("S3 create_multipart_upload returned no upload_id for key '{key}'")))
            }
            BlobStore::Disk(root) => {
                let upload_id = uuid::Uuid::new_v4().to_string();
                let dir = disk_multipart_dir(root, &upload_id)?;
                tokio::fs::create_dir_all(&dir).await?;
                Ok(upload_id)
            }
        }
    }

    pub async fn upload_multipart_part(
        &self,
        key: &str,
        upload_id: &str,
        part_number: i32,
        bytes: Vec<u8>,
    ) -> Result<UploadedPart, BlobError> {
        if !(1..=10_000).contains(&part_number) {
            return Err(BlobError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid multipart part_number",
            )));
        }
        match self {
            BlobStore::S3(s3) => {
                let out = s3
                    .client
                    .upload_part()
                    .bucket(&s3.bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .part_number(part_number)
                    .body(ByteStream::from(bytes))
                    .send()
                    .await
                    .map_err(|e| {
                        tracing::error!(bucket = %s3.bucket, %key, %upload_id, part_number, error = ?e, "S3 upload_part failed");
                        BlobError::S3(format!("S3 upload_part {part_number} failed for key '{key}': {e}"))
                    })?;
                let etag = out
                    .e_tag()
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("\"part-{part_number}\""));
                Ok(UploadedPart { part_number, etag })
            }
            BlobStore::Disk(root) => {
                let dir = disk_multipart_dir(root, upload_id)?;
                tokio::fs::create_dir_all(&dir).await?;
                let len = bytes.len();
                let part_path = dir.join(format!("part-{part_number:05}"));
                tokio::fs::write(&part_path, bytes).await?;
                Ok(UploadedPart {
                    part_number,
                    etag: format!("\"disk-{part_number}-{len}\""),
                })
            }
        }
    }

    pub async fn complete_multipart_upload(
        &self,
        key: &str,
        upload_id: &str,
        mut parts: Vec<UploadedPart>,
    ) -> Result<(), BlobError> {
        if parts.is_empty() {
            return Err(BlobError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "multipart upload has no parts",
            )));
        }
        parts.sort_by_key(|p| p.part_number);
        match self {
            BlobStore::S3(s3) => {
                use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart};
                let completed_parts: Vec<CompletedPart> = parts
                    .into_iter()
                    .map(|p| CompletedPart::builder().part_number(p.part_number).e_tag(p.etag).build())
                    .collect();
                let upload = CompletedMultipartUpload::builder().set_parts(Some(completed_parts)).build();
                // Some storage answers 200 at once and sends nothing more until the parts are joined,
                // which the SDK's 20 s stalled-stream limit would cut short.
                let patient = aws_sdk_s3::config::Builder::new()
                    .stalled_stream_protection(aws_sdk_s3::config::StalledStreamProtectionConfig::disabled())
                    .timeout_config(aws_sdk_s3::config::timeout::TimeoutConfig::builder().operation_timeout(JOIN_TIMEOUT).build());
                let joined = s3
                    .client
                    .complete_multipart_upload()
                    .bucket(&s3.bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .multipart_upload(upload)
                    .customize()
                    .config_override(patient)
                    .send()
                    .await;
                if let Err(e) = joined {
                    tracing::error!(bucket = %s3.bucket, %key, %upload_id, error = ?e, "S3 complete_multipart_upload failed");
                    return Err(BlobError::S3(format!("S3 complete_multipart_upload failed for key '{key}': {e}")));
                }
                Ok(())
            }
            BlobStore::Disk(root) => {
                use tokio::io::AsyncWriteExt;
                let dir = disk_multipart_dir(root, upload_id)?;
                let target = root.join(key);
                if let Some(parent) = target.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                let staging_target = dir.join("assembled.tmp");
                let mut out = tokio::fs::File::create(&staging_target).await?;
                for part in &parts {
                    let part_path = dir.join(format!("part-{:05}", part.part_number));
                    let mut src = tokio::fs::File::open(&part_path).await?;
                    tokio::io::copy(&mut src, &mut out).await?;
                }
                out.flush().await?;
                drop(out);
                if tokio::fs::rename(&staging_target, &target).await.is_err() {
                    tokio::fs::copy(&staging_target, &target).await?;
                }
                let _ = tokio::fs::remove_dir_all(&dir).await;
                Ok(())
            }
        }
    }

    /// Joins the parts of a file whose key nothing else ever used. The answer can be lost after the
    /// parts were joined, so on an error the file being there settles it. Never for a key that may
    /// already hold an older file: that one would pass for the new upload.
    pub async fn complete_new_multipart_upload(&self, key: &str, upload_id: &str, parts: Vec<UploadedPart>) -> Result<(), BlobError> {
        let Err(e) = self.complete_multipart_upload(key, upload_id, parts).await else { return Ok(()) };
        if matches!(self.head_size(key).await, Ok(Some(_))) {
            tracing::warn!(%key, %upload_id, error = %e, "joining the parts gave an error but the file is there");
            return Ok(());
        }
        Err(e)
    }

    pub async fn abort_multipart_upload(&self, key: &str, upload_id: &str) -> Result<(), BlobError> {
        match self {
            BlobStore::S3(s3) => {
                if let Err(e) = s3
                    .client
                    .abort_multipart_upload()
                    .bucket(&s3.bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .send()
                    .await
                {
                    tracing::warn!(bucket = %s3.bucket, %key, %upload_id, error = ?e, "S3 abort_multipart_upload returned error");
                }
                Ok(())
            }
            BlobStore::Disk(root) => {
                let dir = disk_multipart_dir(root, upload_id)?;
                match tokio::fs::remove_dir_all(&dir).await {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(e.into()),
                }
            }
        }
    }
}

fn disk_multipart_dir(root: &Path, upload_id: &str) -> Result<PathBuf, BlobError> {
    if upload_id.is_empty()
        || upload_id.len() > 128
        || !upload_id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(BlobError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid upload_id",
        )));
    }
    Ok(root.join(".multipart").join(upload_id))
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
                if entry.file_name() == ".multipart" {
                    continue;
                }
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
        let keys: Vec<String> = page.contents().iter().filter_map(|o| o.key().map(str::to_string)).collect();
        if !keys.is_empty() {
            let ids: Vec<ObjectIdentifier> = keys.iter().filter_map(|k| ObjectIdentifier::builder().key(k).build().ok()).collect();
            let delete = Delete::builder().set_objects(Some(ids)).quiet(true).build().map_err(|e| BlobError::S3(e.to_string()))?;
            if let Err(e) = s3.client.delete_objects().bucket(&s3.bucket).delete(delete).send().await {
                tracing::warn!(bucket = %s3.bucket, %prefix, count = keys.len(), error = ?e, "S3 batch delete_objects failed; falling back to per-object delete");
                for key in &keys {
                    s3.client
                        .delete_object()
                        .bucket(&s3.bucket)
                        .key(key)
                        .send()
                        .await
                        .map_err(|err| BlobError::S3(err.to_string()))?;
                }
            }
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

    #[tokio::test]
    async fn disk_multipart_upload_and_range_reads_round_trip() {
        let root = std::env::temp_dir().join(format!("nomi-blob-multipart-{}", uuid::Uuid::new_v4()));
        let store = BlobStore::Disk(root.clone());

        let upload_id = store.create_multipart_upload("public-assets/videos/demo.mp4", "video/mp4").await.unwrap();
        let p2 = store.upload_multipart_part("public-assets/videos/demo.mp4", &upload_id, 2, b"world!".to_vec()).await.unwrap();
        let p1 = store.upload_multipart_part("public-assets/videos/demo.mp4", &upload_id, 1, b"hello ".to_vec()).await.unwrap();

        let listed_mid = store.list_prefix("", 100).await.unwrap();
        assert!(listed_mid.is_empty(), "in-progress .multipart files must not be listed");

        store
            .complete_multipart_upload("public-assets/videos/demo.mp4", &upload_id, vec![p2, p1])
            .await
            .unwrap();

        assert_eq!(store.head_size("public-assets/videos/demo.mp4").await.unwrap(), Some(12));
        assert_eq!(store.head_size("public-assets/videos/missing.mp4").await.unwrap(), None);
        assert_eq!(store.get_bytes("public-assets/videos/demo.mp4").await.unwrap(), Some(b"hello world!".to_vec()));
        assert_eq!(store.get_bytes_range("public-assets/videos/demo.mp4", 6, 10).await.unwrap(), Some(b"world".to_vec()));
        assert_eq!(store.get_bytes_range("public-assets/videos/missing.mp4", 0, 5).await.unwrap(), None);

        let abort_id = store.create_multipart_upload("public-assets/videos/cancel.mp4", "video/mp4").await.unwrap();
        store.upload_multipart_part("public-assets/videos/cancel.mp4", &abort_id, 1, b"temp".to_vec()).await.unwrap();
        store.abort_multipart_upload("public-assets/videos/cancel.mp4", &abort_id).await.unwrap();
        assert!(!root.join(".multipart").join(&abort_id).exists());
        store.abort_multipart_upload("public-assets/videos/cancel.mp4", &abort_id).await.unwrap();

        assert!(store.upload_multipart_part("k", &abort_id, 0, b"x".to_vec()).await.is_err());
        assert!(store.complete_multipart_upload("k", &abort_id, Vec::new()).await.is_err());
        assert!(store.abort_multipart_upload("k", "../escape").await.is_err());
        assert_eq!(store.get_bytes_range("public-assets/videos/demo.mp4", 8, 2).await.unwrap(), Some(Vec::new()));

        let _ = tokio::fs::remove_dir_all(root).await;
    }
}
