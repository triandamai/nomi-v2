pub mod blob;
pub mod project;

use std::time::Duration;

use aws_sdk_s3::config::{Builder as S3ConfigBuilder, Credentials, Region};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;

const PRESIGNED_UPLOAD_TTL: Duration = Duration::from_secs(300);

#[derive(Clone)]
pub struct S3Config {
    pub(crate) client: Client,
    pub(crate) bucket: String,
    region: String,
    endpoint_url: Option<String>,
    public_url_base: String,
}

/// Optional infrastructure — a fresh install with no S3 credentials configured should boot and
/// run everything else normally, not panic at startup. Returns `None` (not an error) whenever
/// `S3_BUCKET` is unset; every other required var missing while `S3_BUCKET` IS set is treated as
/// a real misconfiguration and does panic, since that means someone intended to enable this and
/// got it wrong.
pub async fn build_from_env() -> Option<S3Config> {
    std::env::var("S3_BUCKET").ok()?;
    std::env::var("AWS_ACCESS_KEY_ID").expect("AWS_ACCESS_KEY_ID must be set when S3_BUCKET is set");
    std::env::var("AWS_SECRET_ACCESS_KEY").expect("AWS_SECRET_ACCESS_KEY must be set when S3_BUCKET is set");
    build_from(|field| {
        let name = match field {
            "bucket" => "S3_BUCKET",
            "region" => "S3_REGION",
            "access_key_id" => "AWS_ACCESS_KEY_ID",
            "secret_access_key" => "AWS_SECRET_ACCESS_KEY",
            "endpoint_url" => "S3_ENDPOINT_URL",
            _ => "S3_PUBLIC_URL_BASE",
        };
        std::env::var(name).ok()
    })
    .await
}

/// S3 from Admin → Configuration's storage fields (`bucket`, `region`, `access_key_id`,
/// `secret_access_key`, `endpoint_url`, `public_url_base`), as `get` answers them. `None` without
/// a bucket; a bucket without both keys is logged and also `None`, so a half-finished save never
/// stops Nomi from starting.
pub async fn build_from(get: impl Fn(&str) -> Option<String>) -> Option<S3Config> {
    let bucket = get("bucket").map(|s| s.trim().to_string()).filter(|b| !b.is_empty())?;
    let region = get("region").map(|s| s.trim().to_string()).filter(|r| !r.is_empty()).unwrap_or_else(|| "us-east-1".to_string());
    let access_key = get("access_key_id").map(|s| s.trim().to_string()).filter(|k| !k.is_empty());
    let secret_key = get("secret_access_key").map(|s| s.trim().to_string()).filter(|k| !k.is_empty());
    let (Some(access_key), Some(secret_key)) = (access_key, secret_key) else {
        tracing::error!(%bucket, "S3 has a bucket but no access key and secret: files stay on disk until both are set");
        return None;
    };
    let endpoint_url = get("endpoint_url").map(|s| s.trim().to_string()).filter(|e| !e.is_empty()).map(|mut endpoint| {
        if !endpoint.starts_with("http://") && !endpoint.starts_with("https://") {
            endpoint = format!("https://{endpoint}");
        }
        endpoint.trim_end_matches('/').to_string()
    });
    let public_url_base = get("public_url_base").map(|s| s.trim().to_string()).filter(|p| !p.is_empty()).unwrap_or_else(|| {
        if let Some(endpoint) = &endpoint_url {
            format!("{endpoint}/{bucket}")
        } else {
            format!("https://{bucket}.s3.{region}.amazonaws.com")
        }
    });

    let credentials = Credentials::new(access_key, secret_key, None, None, "nomi-config");
    let sdk_config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(Region::new(region.clone()))
        .credentials_provider(credentials)
        .load()
        .await;

    let mut s3_builder = S3ConfigBuilder::from(&sdk_config).stalled_stream_protection(
        aws_sdk_s3::config::StalledStreamProtectionConfig::enabled()
            .grace_period(Duration::from_secs(20))
            .build(),
    );
    if let Some(endpoint) = endpoint_url.clone() {
        // S3-compatible services (Shipyard, R2, MinIO, ...) are usually addressed with
        // path-style URLs (host/bucket/key) rather than AWS's virtual-hosted-style
        // (bucket.host/key), and many reject AWS SDK's default flexible CRC32 checksums —
        // force path-style and WhenRequired checksums whenever a custom endpoint is in play.
        s3_builder = s3_builder
            .endpoint_url(endpoint)
            .force_path_style(true)
            .request_checksum_calculation(aws_sdk_s3::config::RequestChecksumCalculation::WhenRequired)
            .response_checksum_validation(aws_sdk_s3::config::ResponseChecksumValidation::WhenRequired);
    }

    Some(S3Config {
        client: Client::from_conf(s3_builder.build()),
        bucket,
        region,
        endpoint_url,
        public_url_base,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectMeta {
    pub size_bytes: u64,
    pub content_type: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum PresignError {
    #[error("failed to presign upload url: {0}")]
    Presign(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::put_object::PutObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to presign download url: {0}")]
    PresignGet(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::get_object::GetObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error(transparent)]
    Config(#[from] aws_sdk_s3::presigning::PresigningConfigError),
}

#[derive(Debug, thiserror::Error)]
pub enum S3Error {
    #[error("failed to list objects: {0}")]
    List(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::list_objects_v2::ListObjectsV2Error, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to stat object: {0}")]
    Head(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::head_object::HeadObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to put object: {0}")]
    Put(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::put_object::PutObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to get object: {0}")]
    Get(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::get_object::GetObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to delete object: {0}")]
    Delete(#[from] aws_sdk_s3::error::SdkError<aws_sdk_s3::operation::delete_object::DeleteObjectError, aws_sdk_s3::config::http::HttpResponse>),
    #[error("failed to read object body: {0}")]
    Body(#[from] aws_sdk_s3::primitives::ByteStreamError),
    #[error("object content was not valid utf-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}

pub struct PresignedUpload {
    pub upload_url: String,
    pub public_url: String,
}

impl S3Config {
    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    pub fn region(&self) -> &str {
        &self.region
    }

    pub fn endpoint_url(&self) -> Option<&str> {
        self.endpoint_url.as_deref()
    }

    pub fn public_url_base(&self) -> &str {
        &self.public_url_base
    }

    pub fn same_target(&self, other: &S3Config) -> bool {
        if self.bucket != other.bucket {
            return false;
        }
        let norm_ep = |ep: &Option<String>| ep.as_deref().map(|s| s.trim_end_matches('/').to_ascii_lowercase());
        match (norm_ep(&self.endpoint_url), norm_ep(&other.endpoint_url)) {
            (Some(a), Some(b)) => a == b,
            (None, None) => self.region.eq_ignore_ascii_case(&other.region),
            _ => false,
        }
    }

    /// Tests the connection to the bucket by attempting a Put, Get, and Delete of a temporary probe key.
    pub async fn test_connection(&self) -> Result<(), String> {
        use aws_sdk_s3::error::ProvideErrorMetadata;

        let test_key = ".nomi-storage-probe";
        let probe_content = "nomi storage probe";

        // 1. Put
        let put_res = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(test_key)
            .content_type("text/plain")
            .body(ByteStream::from(probe_content.as_bytes().to_vec()))
            .send()
            .await;

        if let Err(e) = put_res {
            let meta = e.meta();
            let code = meta.code().unwrap_or("Unknown");
            let message = meta.message().unwrap_or("no message provided");
            tracing::warn!(bucket = %self.bucket, code, message, error = ?e, "S3 test PutObject failed");
            let reason = match code {
                "AccessDenied" => format!("Access denied: credentials lack s3:PutObject permission on bucket '{}'. Message: {message}", self.bucket),
                "NoSuchBucket" => format!("Bucket '{}' was not found. Please verify the bucket name and region.", self.bucket),
                "InvalidAccessKeyId" => "The AWS Access Key ID you provided does not exist in our records.".to_string(),
                "SignatureDoesNotMatch" => "Signature mismatch: please check your secret access key, region, and endpoint URL.".to_string(),
                _ => format!("PutObject failed ({code}): {message}"),
            };
            return Err(reason);
        }

        // 2. Get
        let get_res = self.client.get_object().bucket(&self.bucket).key(test_key).send().await;
        if let Err(e) = get_res {
            let meta = e.meta();
            let code = meta.code().unwrap_or("Unknown");
            let message = meta.message().unwrap_or("no message provided");
            tracing::warn!(bucket = %self.bucket, code, message, error = ?e, "S3 test GetObject failed");
            let _ = self.client.delete_object().bucket(&self.bucket).key(test_key).send().await;
            return Err(format!("GetObject failed ({code}): {message}"));
        }

        // 3. Delete
        let del_res = self.client.delete_object().bucket(&self.bucket).key(test_key).send().await;
        if let Err(e) = del_res {
            let meta = e.meta();
            let code = meta.code().unwrap_or("Unknown");
            let message = meta.message().unwrap_or("no message provided");
            tracing::warn!(bucket = %self.bucket, code, message, error = ?e, "S3 test DeleteObject failed");
            return Err(format!("DeleteObject failed ({code}): {message}"));
        }

        Ok(())
    }

    /// `key` is the full object key (path within the bucket) to presign a PUT for — callers
    /// build it (e.g. `avatars/{user_id}/{uuid}.{ext}`), this just talks to S3.
    pub async fn presign_put(&self, key: &str, content_type: &str) -> Result<PresignedUpload, PresignError> {
        let presigned = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .presigned(PresigningConfig::expires_in(PRESIGNED_UPLOAD_TTL)?)
            .await?;

        Ok(PresignedUpload {
            upload_url: presigned.uri().to_string(),
            public_url: format!("{}/{key}", self.public_url_base.trim_end_matches('/')),
        })
    }

    /// Generates a pre-signed GET URL for `key` valid for `ttl`, so external services like
    /// Shipyard can stream large objects directly from S3.
    pub async fn presign_get(&self, key: &str, ttl: Duration) -> Result<String, PresignError> {
        let presigned = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .presigned(PresigningConfig::expires_in(ttl)?)
            .await?;

        Ok(presigned.uri().to_string())
    }

    /// Writes `content` directly from the server — for writers that already hold the bytes
    /// in-process (an agent tool call, a browser-submitted body proxied through our own API),
    /// as opposed to `presign_put`'s browser-uploads-directly-to-S3 shape.
    pub async fn put_object(&self, key: &str, content: &str, content_type: &str) -> Result<(), S3Error> {
        if let Err(e) = self.client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .body(ByteStream::from(content.as_bytes().to_vec()))
            .send()
            .await
        {
            tracing::error!(bucket = %self.bucket, %key, error = ?e, "S3Config put_object failed");
            return Err(S3Error::Put(e));
        }
        Ok(())
    }

    /// Writes raw bytes from the server (an avatar the browser sent through Nomi).
    pub async fn put_object_bytes(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), S3Error> {
        if let Err(e) = self.client.put_object().bucket(&self.bucket).key(key).content_type(content_type).body(ByteStream::from(bytes)).send().await {
            tracing::error!(bucket = %self.bucket, %key, error = ?e, "S3Config put_object_bytes failed");
            return Err(S3Error::Put(e));
        }
        Ok(())
    }

    /// Where an object is publicly readable.
    pub fn public_url(&self, key: &str) -> String {
        format!("{}/{key}", self.public_url_base.trim_end_matches('/'))
    }

    /// Lists non-folder objects under `prefix`, paginated up to `max_keys` (or all objects if `None`).
    pub async fn list_objects(&self, prefix: &str, max_keys: Option<usize>) -> Result<Vec<blob::StoredObject>, S3Error> {
        if matches!(max_keys, Some(0)) {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let page_limit = match max_keys {
                Some(limit) => {
                    let remaining = limit.saturating_sub(items.len());
                    if remaining == 0 {
                        break;
                    }
                    remaining.min(1000) as i32
                }
                None => 1000,
            };
            let mut req = self.client.list_objects_v2().bucket(&self.bucket).max_keys(page_limit);
            if !prefix.is_empty() {
                req = req.prefix(prefix);
            }
            if let Some(tok) = token.take() {
                req = req.continuation_token(tok);
            }
            let page = req.send().await.map_err(|err| {
                tracing::error!(bucket = %self.bucket, %prefix, error = ?err, "S3Config list_objects failed");
                S3Error::List(err)
            })?;
            for obj in page.contents() {
                let Some(key) = obj.key() else { continue };
                if key.ends_with('/') {
                    continue;
                }
                items.push(blob::StoredObject {
                    key: key.to_string(),
                    size_bytes: obj.size().unwrap_or(0).max(0) as u64,
                    last_modified_secs: obj.last_modified().map(|dt| dt.secs()),
                });
                if let Some(limit) = max_keys {
                    if items.len() >= limit {
                        return Ok(items);
                    }
                }
            }
            match page.next_continuation_token() {
                Some(next) if page.is_truncated().unwrap_or(false) => token = Some(next.to_string()),
                _ => return Ok(items),
            }
        }
        Ok(items)
    }

    /// Reads object size and content type without downloading its body. `Ok(None)` on 404 / NotFound.
    pub async fn head_object(&self, key: &str) -> Result<Option<ObjectMeta>, S3Error> {
        let result = self.client.head_object().bucket(&self.bucket).key(key).send().await;
        let output = match result {
            Ok(output) => output,
            Err(err) => {
                if let aws_sdk_s3::error::SdkError::ServiceError(service_err) = &err {
                    if service_err.err().is_not_found() || service_err.raw().status().as_u16() == 404 {
                        return Ok(None);
                    }
                }
                tracing::error!(bucket = %self.bucket, %key, error = ?err, "S3Config head_object failed");
                return Err(S3Error::Head(err));
            }
        };
        Ok(Some(ObjectMeta {
            size_bytes: output.content_length().unwrap_or(0).max(0) as u64,
            content_type: output.content_type().map(str::to_string),
        }))
    }

    /// Reads raw bytes and optional `Content-Type` header. `Ok(None)` on 404 / `NoSuchKey`.
    pub async fn get_object_bytes(&self, key: &str) -> Result<Option<(Vec<u8>, Option<String>)>, S3Error> {
        let result = self.client.get_object().bucket(&self.bucket).key(key).send().await;
        let output = match result {
            Ok(output) => output,
            Err(err) => {
                if let aws_sdk_s3::error::SdkError::ServiceError(service_err) = &err {
                    if service_err.err().is_no_such_key() || service_err.raw().status().as_u16() == 404 {
                        return Ok(None);
                    }
                }
                tracing::error!(bucket = %self.bucket, %key, error = ?err, "S3Config get_object_bytes failed");
                return Err(S3Error::Get(err));
            }
        };
        let content_type = output.content_type().map(str::to_string);
        let bytes = output.body.collect().await?.into_bytes();
        Ok(Some((bytes.to_vec(), content_type)))
    }

    /// `Ok(None)` when the object doesn't exist (S3's `NoSuchKey`) — callers that want "not
    /// found" to be a normal, expected outcome rather than an error path get that for free.
    pub async fn get_object(&self, key: &str) -> Result<Option<String>, S3Error> {
        let Some((bytes, _)) = self.get_object_bytes(key).await? else {
            return Ok(None);
        };
        Ok(Some(String::from_utf8(bytes)?))
    }

    pub async fn delete_object(&self, key: &str) -> Result<(), S3Error> {
        if let Err(e) = self.client.delete_object().bucket(&self.bucket).key(key).send().await {
            tracing::error!(bucket = %self.bucket, %key, error = ?e, "S3Config delete_object failed");
            return Err(S3Error::Delete(e));
        }
        Ok(())
    }
}

pub use blob::UploadedPart;
pub use project::{build_project_store, project_media_key, ProjectStore, ProjectStoreError};

#[cfg(test)]
mod local_fs_tests {
    use super::*;

    fn store_in(dir: &std::path::Path) -> ProjectStore {
        ProjectStore::at(dir)
    }

    #[tokio::test]
    async fn round_trips_a_file() {
        let dir = tempfile_dir();
        let store = store_in(&dir);
        store.put_object("proj/index.html", "<h1>hi</h1>", "text/html").await.unwrap();
        assert_eq!(store.get_object("proj/index.html").await.unwrap(), Some("<h1>hi</h1>".to_string()));
    }

    #[tokio::test]
    async fn missing_file_is_none_not_error() {
        let dir = tempfile_dir();
        let store = store_in(&dir);
        assert_eq!(store.get_object("proj/nope.html").await.unwrap(), None);
    }

    #[tokio::test]
    async fn delete_is_idempotent() {
        let dir = tempfile_dir();
        let store = store_in(&dir);
        store.put_object("proj/a.txt", "x", "text/plain").await.unwrap();
        store.delete_object("proj/a.txt").await.unwrap();
        store.delete_object("proj/a.txt").await.unwrap();
        assert_eq!(store.get_object("proj/a.txt").await.unwrap(), None);
    }

    #[tokio::test]
    async fn disk_project_store_presign_get_returns_none() {
        let dir = tempfile_dir();
        let store = store_in(&dir);
        assert_eq!(store.presign_get("publishes/1/2.zip", Duration::from_secs(60)).await.unwrap(), None);
    }

    #[tokio::test]
    async fn s3_project_store_presign_get_signs_get_url() {
        let s3 = build_from(|field| match field {
            "bucket" => Some("nomi-test".to_string()),
            "region" => Some("us-east-1".to_string()),
            "access_key_id" => Some("AKIAIOSFODNN7EXAMPLE".to_string()),
            "secret_access_key" => Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string()),
            "endpoint_url" => Some("https://s3.example.test".to_string()),
            _ => None,
        })
        .await
        .unwrap();
        let store = build_project_store(Some(s3));
        let url = store.presign_get("publishes/1/2.zip", Duration::from_secs(900)).await.unwrap().unwrap();
        assert!(url.starts_with("https://s3.example.test/nomi-test/projects/publishes/1/2.zip?"));
        assert!(url.contains("X-Amz-Signature="));
        assert!(url.contains("X-Amz-Expires=900"));
    }

    #[tokio::test]
    async fn s3_config_metadata_and_same_target_normalization() {
        let make = |bucket: &str, region: &str, endpoint: Option<&str>, public_base: Option<&str>| {
            let b = bucket.to_string();
            let r = region.to_string();
            let e = endpoint.map(str::to_string);
            let p = public_base.map(str::to_string);
            async move {
                build_from(|field| match field {
                    "bucket" => Some(b.clone()),
                    "region" => Some(r.clone()),
                    "access_key_id" => Some("AKIAIOSFODNN7EXAMPLE".to_string()),
                    "secret_access_key" => Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string()),
                    "endpoint_url" => e.clone(),
                    "public_url_base" => p.clone(),
                    _ => None,
                })
                .await
                .unwrap()
            }
        };

        let a = make("my-bucket", "ap-southeast-1", Some("https://R2.EXAMPLE.COM/"), None).await;
        let b = make("my-bucket", "ap-southeast-1", Some("r2.example.com"), Some("https://cdn.example.com/")).await;
        let c = make("other-bucket", "ap-southeast-1", Some("https://r2.example.com"), None).await;
        let d = make("my-bucket", "us-east-1", None, None).await;
        let e = make("my-bucket", "eu-west-1", None, None).await;
        let f = make("my-bucket", "us-east-1", None, Some("https://cdn2.example.com")).await;

        assert_eq!(a.region(), "ap-southeast-1");
        assert_eq!(a.endpoint_url(), Some("https://R2.EXAMPLE.COM"));
        assert_eq!(b.endpoint_url(), Some("https://r2.example.com"));
        assert_eq!(a.public_url_base(), "https://R2.EXAMPLE.COM/my-bucket");
        assert_eq!(b.public_url_base(), "https://cdn.example.com/");

        assert!(a.same_target(&b));
        assert!(!a.same_target(&c));
        assert!(!a.same_target(&d));
        assert!(!d.same_target(&e));
        assert!(d.same_target(&f));
    }

    fn tempfile_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("nomi-storage-test-{}", uuid_like()));
        dir
    }

    fn uuid_like() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        format!("{}-{:?}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(), std::thread::current().id())
    }
}
