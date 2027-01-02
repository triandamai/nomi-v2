//! The S3 paths of nomi-storage against an in-memory S3 (tests/support): config building, the
//! connection probe and its errors, objects, attachments (BlobStore) and project files.

mod support;

use nomi_storage::blob::{BlobError, BlobStore};
use nomi_storage::{build_from, build_project_store, ProjectStoreError, S3Error};
use support::{FakeS3, BUCKET};

fn fields(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |field| pairs.iter().find(|(k, _)| *k == field).map(|(_, v)| v.to_string())
}

#[tokio::test]
async fn no_bucket_or_half_set_keys_mean_no_s3() {
    assert!(build_from(fields(&[])).await.is_none());
    assert!(build_from(fields(&[("bucket", "  ")])).await.is_none());
    assert!(build_from(fields(&[("bucket", "b"), ("access_key_id", "k")])).await.is_none(), "a bucket without the secret is not S3");
    assert!(build_from(fields(&[("bucket", "b"), ("access_key_id", " "), ("secret_access_key", "s")])).await.is_none());
}

#[tokio::test]
async fn public_urls_follow_the_endpoint_or_aws() {
    let aws = build_from(fields(&[("bucket", " shots "), ("access_key_id", "k"), ("secret_access_key", "s"), ("region", "ap-southeast-3")])).await.unwrap();
    assert_eq!(aws.bucket(), "shots");
    assert_eq!(aws.public_url_base(), "https://shots.s3.ap-southeast-3.amazonaws.com");

    let default_region = build_from(fields(&[("bucket", "b"), ("access_key_id", "k"), ("secret_access_key", "s"), ("region", "")])).await.unwrap();
    assert_eq!(default_region.public_url_base(), "https://b.s3.us-east-1.amazonaws.com");

    // A bare host gets https, and a trailing slash is dropped.
    let custom = build_from(fields(&[("bucket", "b"), ("access_key_id", "k"), ("secret_access_key", "s"), ("endpoint_url", "storage.example.com/")])).await.unwrap();
    assert_eq!(custom.public_url_base(), "https://storage.example.com/b");
    assert_eq!(custom.public_url("avatars/u1.png"), "https://storage.example.com/b/avatars/u1.png");

    let cdn = build_from(fields(&[("bucket", "b"), ("access_key_id", "k"), ("secret_access_key", "s"), ("public_url_base", "https://cdn.example.com/")])).await.unwrap();
    assert_eq!(cdn.public_url("a.png"), "https://cdn.example.com/a.png");
}

#[tokio::test]
async fn presigned_uploads_point_at_the_bucket_and_the_public_url() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    let upload = config.presign_put("avatars/u1/x.png", "image/png").await.unwrap();
    assert!(upload.upload_url.starts_with(&format!("{}/{BUCKET}/avatars/u1/x.png?", s3.uri())), "{}", upload.upload_url);
    assert!(upload.upload_url.contains("X-Amz-Signature"));
    assert_eq!(upload.public_url, format!("{}/{BUCKET}/avatars/u1/x.png", s3.uri()));
}

#[tokio::test]
async fn the_connection_probe_puts_reads_and_removes_its_key() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    config.test_connection().await.unwrap();
    assert!(s3.keys().is_empty(), "the probe cleans up after itself");
    let requests = s3.state.lock().unwrap().requests.clone();
    assert!(requests.iter().any(|r| r.starts_with("PUT")) && requests.iter().any(|r| r.starts_with("GET")) && requests.iter().any(|r| r.starts_with("DELETE")));
}

#[tokio::test]
async fn the_connection_probe_explains_put_failures() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    for (code, expected) in [
        ("AccessDenied", "Access denied"),
        ("NoSuchBucket", "was not found"),
        ("InvalidAccessKeyId", "does not exist in our records"),
        ("SignatureDoesNotMatch", "Signature mismatch"),
        ("SlowDownPlease", "PutObject failed (SlowDownPlease)"),
    ] {
        s3.clear_failures();
        s3.fail("PUT", code, 403);
        let error = config.test_connection().await.unwrap_err();
        assert!(error.contains(expected), "{code}: {error}");
    }
}

#[tokio::test]
async fn the_connection_probe_reports_read_and_delete_failures() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    s3.fail("GET", "AccessDenied", 403);
    let error = config.test_connection().await.unwrap_err();
    assert!(error.starts_with("GetObject failed (AccessDenied)"), "{error}");
    s3.clear_failures();
    s3.fail("DELETE", "AccessDenied", 403);
    let error = config.test_connection().await.unwrap_err();
    assert!(error.starts_with("DeleteObject failed (AccessDenied)"), "{error}");
}

#[tokio::test]
async fn objects_round_trip_and_missing_ones_are_none() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    config.put_object("pages/a.html", "<h1>a</h1>", "text/html").await.unwrap();
    config.put_object_bytes("avatars/u1.png", vec![1, 2, 3], "image/png").await.unwrap();
    assert_eq!(s3.object("avatars/u1.png"), Some(vec![1, 2, 3]));
    assert_eq!(config.get_object("pages/a.html").await.unwrap().as_deref(), Some("<h1>a</h1>"));
    assert_eq!(config.get_object("pages/missing.html").await.unwrap(), None);
    config.delete_object("pages/a.html").await.unwrap();
    assert_eq!(config.get_object("pages/a.html").await.unwrap(), None);
}

#[tokio::test]
async fn object_errors_surface_as_errors() {
    let s3 = FakeS3::start().await;
    let config = s3.config().await;
    s3.insert("bad.txt", &[0xff, 0xfe]);
    assert!(matches!(config.get_object("bad.txt").await, Err(S3Error::Utf8(_))));

    s3.fail("PUT", "AccessDenied", 403);
    s3.fail("GET", "AccessDenied", 403);
    s3.fail("DELETE", "AccessDenied", 403);
    assert!(matches!(config.put_object("a", "b", "text/plain").await, Err(S3Error::Put(_))));
    assert!(matches!(config.put_object_bytes("a", vec![], "text/plain").await, Err(S3Error::Put(_))));
    let get = config.get_object("a").await.unwrap_err();
    assert!(matches!(get, S3Error::Get(_)));
    assert!(get.to_string().starts_with("failed to get object"));
    assert!(matches!(config.delete_object("a").await, Err(S3Error::Delete(_))));
}

#[tokio::test]
async fn attachments_in_the_bucket_round_trip() {
    let s3 = FakeS3::start().await;
    let store = BlobStore::S3(s3.config().await);
    let source = std::env::temp_dir().join(format!("nomi-blob-s3-{}", uuid::Uuid::new_v4()));
    tokio::fs::write(&source, b"file body").await.unwrap();

    store.put_file("u1/a.txt", &source, "text/plain").await.unwrap();
    store.put_bytes("u1/b.bin", vec![9, 9], "application/octet-stream").await.unwrap();
    assert_eq!(store.get_bytes("u1/a.txt").await.unwrap(), Some(b"file body".to_vec()));
    assert_eq!(store.get_bytes("u1/b.bin").await.unwrap(), Some(vec![9, 9]));
    assert_eq!(store.get_bytes("u1/none").await.unwrap(), None);
    store.delete("u1/b.bin").await.unwrap();
    assert_eq!(s3.object("u1/b.bin"), None);
    let _ = tokio::fs::remove_file(source).await;

    let missing = std::env::temp_dir().join("nomi-blob-does-not-exist");
    let error = store.put_file("u1/c", &missing, "text/plain").await.unwrap_err();
    assert!(matches!(&error, BlobError::S3(message) if message.contains("failed to read local file")), "{error}");
}

#[tokio::test]
async fn attachment_bucket_errors_name_the_bucket_and_key() {
    let s3 = FakeS3::start().await;
    let store = BlobStore::S3(s3.config().await);
    let source = std::env::temp_dir().join(format!("nomi-blob-s3-{}", uuid::Uuid::new_v4()));
    tokio::fs::write(&source, b"x").await.unwrap();
    s3.fail("PUT", "AccessDenied", 403);
    s3.fail("GET", "AccessDenied", 403);
    s3.fail("DELETE", "AccessDenied", 403);
    for error in [
        store.put_file("k1", &source, "text/plain").await.unwrap_err(),
        store.put_bytes("k1", vec![1], "text/plain").await.unwrap_err(),
        store.get_bytes("k1").await.unwrap_err(),
        store.delete("k1").await.unwrap_err(),
    ] {
        let message = error.to_string();
        assert!(message.contains(BUCKET) && message.contains("k1"), "{message}");
    }
    let _ = tokio::fs::remove_file(source).await;
}

#[tokio::test]
async fn project_files_go_under_projects_in_the_bucket() {
    let s3 = FakeS3::start().await;
    let store = build_project_store(Some(s3.config().await));
    assert!(store.is_s3());
    store.put_object("p1/index.html", "<p>hi</p>", "text/html").await.unwrap();
    assert_eq!(s3.object("projects/p1/index.html"), Some(b"<p>hi</p>".to_vec()));
    assert_eq!(store.get_object("p1/index.html").await.unwrap().as_deref(), Some("<p>hi</p>"));
    assert_eq!(store.get_object("p1/missing.html").await.unwrap(), None);
    store.delete_object("p1/index.html").await.unwrap();
    assert_eq!(s3.object("projects/p1/index.html"), None);

    s3.insert("projects/p1/bad.bin", &[0xff]);
    assert!(matches!(store.get_object("p1/bad.bin").await, Err(ProjectStoreError::Utf8(_))));
}

#[tokio::test]
async fn deleting_a_project_in_the_bucket_pages_through_every_key() {
    let s3 = FakeS3::start().await;
    s3.state.lock().unwrap().page_size = 2;
    let store = build_project_store(Some(s3.config().await));
    for name in ["a", "b", "c", "d", "e"] {
        store.put_object(&format!("p1/{name}.ts"), name, "text/plain").await.unwrap();
    }
    store.put_object("p10/keep.ts", "keep", "text/plain").await.unwrap();
    store.delete_prefix("p1").await.unwrap();
    assert_eq!(s3.keys(), vec!["projects/p10/keep.ts".to_string()], "p1/ only, not p10");
    let lists = s3.state.lock().unwrap().requests.iter().filter(|r| r.contains("list-type")).count();
    assert_eq!(lists, 3, "five keys two at a time");

    // An empty project deletes nothing and is fine.
    store.delete_prefix("p2/").await.unwrap();

    s3.fail("GET", "AccessDenied", 403);
    assert!(store.delete_prefix("p10").await.is_err());
}

#[tokio::test]
async fn delete_prefix_falls_back_to_single_deletes_when_batch_delete_returns_bad_response() {
    let s3 = FakeS3::start().await;
    s3.state.lock().unwrap().batch_delete_bad_response = true;
    let store = build_project_store(Some(s3.config().await));
    store.put_object("p1/a.ts", "a", "text/plain").await.unwrap();
    store.put_object("p1/b.ts", "b", "text/plain").await.unwrap();
    store.put_object("p2/keep.ts", "keep", "text/plain").await.unwrap();

    store.delete_prefix("p1").await.unwrap();
    assert_eq!(s3.keys(), vec!["projects/p2/keep.ts".to_string()]);
}

#[tokio::test]
async fn get_bytes_retries_once_when_s3_body_stream_breaks() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        for attempt in 0..2 {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 2048];
            let _ = sock.read(&mut buf).await;
            if attempt == 0 {
                // Advertise 100 bytes then close early so ByteStream::collect() fails.
                let _ = sock.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\npartial").await;
            } else {
                let _ = sock.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello").await;
            }
            let _ = sock.shutdown().await;
        }
    });

    let uri = format!("http://{addr}");
    let cfg = build_from(move |field| match field {
        "bucket" => Some(BUCKET.to_string()),
        "access_key_id" => Some("AKIDTEST".to_string()),
        "secret_access_key" => Some("secret".to_string()),
        "endpoint_url" => Some(uri.clone()),
        "region" => Some("auto".to_string()),
        _ => None,
    })
    .await
    .unwrap();
    let store = BlobStore::S3(cfg);

    let bytes = store.get_bytes("attachments/u1/f1").await.unwrap();
    assert_eq!(bytes, Some(b"hello".to_vec()));
    server.await.unwrap();
}

#[tokio::test]
async fn reloading_moves_every_clone_to_the_bucket_and_back() {
    let s3 = FakeS3::start().await;
    let store = build_project_store(None);
    let clone = store.clone();
    assert!(!clone.is_s3());
    store.reload(Some(s3.config().await));
    assert!(clone.is_s3());
    clone.put_object("p1/a.txt", "a", "text/plain").await.unwrap();
    assert_eq!(s3.object("projects/p1/a.txt"), Some(b"a".to_vec()));
    store.reload(None);
    assert!(!clone.is_s3());
}

#[tokio::test]
async fn listing_a_prefix_in_the_bucket_pages_and_strips_project_prefix() {
    let s3 = FakeS3::start().await;
    s3.state.lock().unwrap().page_size = 2;
    let config = s3.config().await;
    let blob = BlobStore::S3(config.clone());
    assert!(blob.is_s3());
    assert_eq!(blob.bucket_name(), Some("nomi-test"));

    let store = build_project_store(Some(config));
    assert_eq!(store.bucket_name().as_deref(), Some("nomi-test"));
    for name in ["a", "b", "c"] {
        store.put_object(&format!("p1/{name}.ts"), name, "text/plain").await.unwrap();
    }
    store.put_object("p2/other.ts", "x", "text/plain").await.unwrap();

    let listed = store.list_prefix("p1/", 10).await.unwrap();
    let keys: Vec<&str> = listed.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(keys, vec!["p1/a.ts", "p1/b.ts", "p1/c.ts"]);

    let limited = blob.list_prefix("projects/p1/", 2).await.unwrap();
    assert_eq!(limited.len(), 2);
    assert!(blob.list_prefix("projects/p1/", 0).await.unwrap().is_empty());

    s3.fail("GET", "AccessDenied", 403);
    assert!(blob.list_prefix("projects/p1/", 10).await.is_err());
}

#[tokio::test]
async fn s3_multipart_uploads_and_range_reads_round_trip() {
    let s3 = FakeS3::start().await;
    let store = build_project_store(Some(s3.config().await));

    let upload_id = store.create_multipart_upload("public/videos/demo.mp4", "video/mp4").await.unwrap();
    let p1 = store.upload_multipart_part("public/videos/demo.mp4", &upload_id, 1, b"hello ".to_vec()).await.unwrap();
    let p2 = store.upload_multipart_part("public/videos/demo.mp4", &upload_id, 2, b"world!".to_vec()).await.unwrap();
    store
        .complete_multipart_upload("public/videos/demo.mp4", &upload_id, vec![p2, p1])
        .await
        .unwrap();

    assert_eq!(store.head_size("public/videos/demo.mp4").await.unwrap(), Some(12));
    assert_eq!(store.head_size("public/videos/missing.mp4").await.unwrap(), None);
    assert_eq!(store.get_bytes("public/videos/demo.mp4").await.unwrap(), Some(b"hello world!".to_vec()));
    assert_eq!(store.get_bytes_range("public/videos/demo.mp4", 6, 10).await.unwrap(), Some(b"world".to_vec()));
    assert_eq!(store.get_bytes_range("public/videos/demo.mp4", 5, 2).await.unwrap(), Some(Vec::new()));
    assert_eq!(store.get_bytes_range("public/videos/missing.mp4", 0, 5).await.unwrap(), None);

    let abort_id = store.create_multipart_upload("public/videos/cancel.mp4", "video/mp4").await.unwrap();
    store.upload_multipart_part("public/videos/cancel.mp4", &abort_id, 1, b"tmp".to_vec()).await.unwrap();
    store.abort_multipart_upload("public/videos/cancel.mp4", &abort_id).await.unwrap();

    s3.fail("HEAD", "AccessDenied", 403);
    assert!(matches!(store.head_size("public/videos/demo.mp4").await, Err(ProjectStoreError::Blob(BlobError::S3(_)))));
    s3.clear_failures();

    s3.fail("GET", "AccessDenied", 403);
    assert!(matches!(store.get_bytes_range("public/videos/demo.mp4", 0, 4).await, Err(ProjectStoreError::Blob(BlobError::S3(_)))));
    s3.clear_failures();

    s3.fail("POST", "AccessDenied", 403);
    assert!(matches!(store.create_multipart_upload("public/videos/x.mp4", "video/mp4").await, Err(ProjectStoreError::Blob(BlobError::S3(_)))));
    assert!(matches!(
        store.complete_multipart_upload("public/videos/x.mp4", "up-1", vec![nomi_storage::UploadedPart { part_number: 1, etag: "\"e\"".into() }]).await,
        Err(ProjectStoreError::Blob(BlobError::S3(_)))
    ));
    s3.clear_failures();

    s3.fail("PUT", "AccessDenied", 403);
    assert!(matches!(
        store.upload_multipart_part("public/videos/x.mp4", "up-1", 1, b"x".to_vec()).await,
        Err(ProjectStoreError::Blob(BlobError::S3(_)))
    ));
    s3.clear_failures();

    s3.fail("DELETE", "NoSuchUpload", 404);
    store.abort_multipart_upload("public/videos/x.mp4", "up-missing").await.unwrap();
}

#[tokio::test]
async fn s3_config_lists_heads_and_reads_bytes() {
    use wiremock::{matchers::method, Mock, MockServer, Request, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("HEAD"))
        .respond_with(|req: &Request| {
            if req.url.path().ends_with("/avatars/u1/a.png") {
                ResponseTemplate::new(200)
                    .insert_header("content-length", "4")
                    .insert_header("content-type", "image/png")
            } else {
                ResponseTemplate::new(404)
            }
        })
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(|req: &Request| {
            if req.url.query_pairs().any(|(k, _)| k == "list-type") {
                ResponseTemplate::new(200)
                    .insert_header("content-type", "application/xml")
                    .set_body_string("<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Name>nomi-test</Name><Prefix></Prefix><KeyCount>2</KeyCount><MaxKeys>1000</MaxKeys><IsTruncated>false</IsTruncated><Contents><Key>avatars/u1/</Key><Size>0</Size></Contents><Contents><Key>avatars/u1/a.png</Key><Size>4</Size></Contents></ListBucketResult>")
            } else if req.url.path().ends_with("/avatars/u1/a.png") {
                ResponseTemplate::new(200)
                    .insert_header("content-type", "image/png")
                    .set_body_bytes(vec![1u8, 2, 3, 4])
            } else {
                ResponseTemplate::new(404)
                    .insert_header("content-type", "application/xml")
                    .set_body_string("<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>NoSuchKey</Code><Message>missing</Message></Error>")
            }
        })
        .mount(&server)
        .await;

    let endpoint = server.uri();
    let config = build_from(|field| match field {
        "bucket" => Some("nomi-test".to_string()),
        "region" => Some("us-east-1".to_string()),
        "access_key_id" => Some("AKIAIOSFODNN7EXAMPLE".to_string()),
        "secret_access_key" => Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string()),
        "endpoint_url" => Some(endpoint.clone()),
        _ => None,
    })
    .await
    .unwrap();

    let objects = config.list_objects("", None).await.unwrap();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].key, "avatars/u1/a.png");
    assert_eq!(objects[0].size_bytes, 4);

    let meta = config.head_object("avatars/u1/a.png").await.unwrap().unwrap();
    assert_eq!(meta.size_bytes, 4);
    assert_eq!(meta.content_type.as_deref(), Some("image/png"));
    assert_eq!(config.head_object("avatars/u1/missing.png").await.unwrap(), None);

    let (bytes, ct) = config.get_object_bytes("avatars/u1/a.png").await.unwrap().unwrap();
    assert_eq!(bytes, vec![1u8, 2, 3, 4]);
    assert_eq!(ct.as_deref(), Some("image/png"));
    assert_eq!(config.get_object_bytes("avatars/u1/missing.png").await.unwrap(), None);
}

/// SumoPod (NetApp StorageGRID) answers a join with 200 at once, then sends nothing until the
/// parts are joined, which for a video takes longer than the SDK's 20 s stalled-stream limit.
#[tokio::test]
async fn joining_parts_waits_for_storage_that_goes_quiet_while_it_works() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut request = vec![0u8; 16 * 1024];
                let read = socket.read(&mut request).await.unwrap_or(0);
                if !request[..read].starts_with(b"POST ") {
                    let _ = socket.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
                    return;
                }
                let _ = socket.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/xml\r\ntransfer-encoding: chunked\r\n\r\n").await;
                tokio::time::sleep(std::time::Duration::from_secs(24)).await;
                let body = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><CompleteMultipartUploadResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Bucket>nomi-test</Bucket><Key>clip.mp4</Key><ETag>\"done\"</ETag></CompleteMultipartUploadResult>";
                let _ = socket.write_all(format!("{:x}\r\n{body}\r\n0\r\n\r\n", body.len()).as_bytes()).await;
            });
        }
    });
    let config = nomi_storage::build_from(move |field| match field {
        "bucket" => Some("nomi-test".to_string()),
        "access_key_id" => Some("AKIDTEST".to_string()),
        "secret_access_key" => Some("secret".to_string()),
        "endpoint_url" => Some(uri.clone()),
        _ => None,
    })
    .await
    .expect("a full config builds");

    BlobStore::S3(config)
        .complete_multipart_upload("clip.mp4", "up-1", vec![nomi_storage::UploadedPart { part_number: 1, etag: "\"p-1\"".into() }])
        .await
        .expect("a slow join still finishes");
}

#[tokio::test]
async fn a_new_files_join_whose_answer_was_lost_counts_as_done_when_the_file_is_there() {
    let s3 = FakeS3::start().await;
    let store = BlobStore::S3(s3.config().await);
    let parts = || vec![nomi_storage::UploadedPart { part_number: 1, etag: "\"p-1\"".into() }];
    s3.fail("POST", "NoSuchUpload", 404);

    assert!(store.complete_new_multipart_upload("clip.mp4", "up-1", parts()).await.is_err());

    s3.insert("clip.mp4", b"joined");
    store.complete_new_multipart_upload("clip.mp4", "up-1", parts()).await.expect("the file is already joined");
}

#[tokio::test]
async fn a_failed_join_over_an_older_file_is_still_a_failure() {
    let s3 = FakeS3::start().await;
    let store = BlobStore::S3(s3.config().await);
    s3.insert("public/demo.mp4", b"the older video");
    s3.fail("POST", "AccessDenied", 403);

    let parts = vec![nomi_storage::UploadedPart { part_number: 1, etag: "\"p-1\"".into() }];
    assert!(store.complete_multipart_upload("public/demo.mp4", "up-1", parts).await.is_err());
}
