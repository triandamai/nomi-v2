use super::*;
use crate::ids;

const DESIGN_FROM_17_DECEMBER: &str = include_str!("design-2026-12-17.md");

fn seed(id: &str) -> &'static str {
    catalog::find(id).unwrap().seed_md
}

fn reworded(id: &str, body: &str) -> String {
    let doc = format::parse_markdown(seed(id)).unwrap();
    doc.raw.replace(&doc.body, body)
}

async fn started_with(dir: &Path, s3: Option<S3Config>) -> (SoulStore, SyncReport) {
    let store = SoulStore::new(dir, s3);
    let report = store.boot_sync().await;
    assert_eq!(report.errors, 0);
    (store, report)
}

async fn saved_by_an_earlier_build(store: &SoulStore, id: &str, text: &str) {
    let spec = catalog::find(id).unwrap();
    let doc = format::parse_markdown(text).unwrap();
    store.write_text(spec, store.current_s3().as_ref(), &doc.raw).await.unwrap();
    store.write_record(spec, store.current_s3().as_ref(), &SoulRecord::Defaults(vec![fingerprint(&doc.raw)])).await.unwrap();
}

#[tokio::test]
async fn a_prompt_saved_before_records_existed_moves_to_the_new_default() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("agents")).unwrap();
    std::fs::write(dir.path().join("agents/design.md"), DESIGN_FROM_17_DECEMBER).unwrap();

    let (store, report) = started_with(dir.path(), None).await;

    assert_eq!(report.updated_defaults, 1);
    let sora = store.get(ids::DESIGN).unwrap();
    assert!(!sora.customized);
    assert!(sora.doc.body.contains("anything else you need from outside"));
    let on_disk = std::fs::read_to_string(dir.path().join("agents/design.md")).unwrap();
    assert_eq!(on_disk.trim(), seed(ids::DESIGN).trim());
}

#[tokio::test]
async fn a_default_from_an_earlier_build_follows_the_code_on_every_start() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = started_with(dir.path(), None).await;
    saved_by_an_earlier_build(&store, ids::MONEY, &reworded(ids::MONEY, "You are Dana from last week.")).await;

    let (store, report) = started_with(dir.path(), None).await;
    assert_eq!(report.updated_defaults, 1);
    assert!(store.body(ids::MONEY).unwrap().contains("You are Dana, the money specialist"));

    let (_, report) = started_with(dir.path(), None).await;
    assert_eq!(report.updated_defaults, 0);
}

#[tokio::test]
async fn every_agents_prompt_follows_the_code() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = started_with(dir.path(), None).await;
    for spec in CATALOG {
        let older = format!("{}\n\nA line from an earlier build.", spec.seed_md.trim_end());
        saved_by_an_earlier_build(&store, spec.id, &older).await;
    }

    let (store, report) = started_with(dir.path(), None).await;

    assert_eq!(report.updated_defaults, CATALOG.len());
    assert!(store.list().iter().all(|soul| !soul.customized));
}

#[tokio::test]
async fn a_prompt_an_admin_edited_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = started_with(dir.path(), None).await;
    store.save(ids::MONEY, &reworded(ids::MONEY, "You are Dana, our way.")).await.unwrap();
    store.save(ids::DESIGN, DESIGN_FROM_17_DECEMBER).await.unwrap();

    let (store, report) = started_with(dir.path(), None).await;

    assert_eq!(report.updated_defaults, 0);
    assert_eq!(store.body(ids::MONEY).as_deref(), Some("You are Dana, our way."));
    assert!(!store.body(ids::DESIGN).unwrap().contains("anything else you need from outside"), "an admin chose the older text");
}

#[tokio::test]
async fn a_prompt_follows_the_code_again_after_a_reset() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = started_with(dir.path(), None).await;
    store.save(ids::MONEY, &reworded(ids::MONEY, "You are Dana, our way.")).await.unwrap();
    store.reset_to_default(ids::MONEY).await.unwrap();

    let spec = catalog::find(ids::MONEY).unwrap();
    let record = store.read_record(spec, None).await.unwrap().unwrap();
    assert_eq!(record, SoulRecord::Defaults(vec![fingerprint(spec.seed_md)]));
}

#[tokio::test]
async fn an_edit_that_became_the_default_follows_the_code_again() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = started_with(dir.path(), None).await;
    let spec = catalog::find(ids::MONEY).unwrap();
    store.write_record(spec, None, &SoulRecord::Edited).await.unwrap();

    let (store, _) = started_with(dir.path(), None).await;

    let record = store.read_record(spec, None).await.unwrap().unwrap();
    assert_eq!(record, SoulRecord::Defaults(vec![fingerprint(spec.seed_md)]));
}

mod in_shared_storage {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

    #[derive(Clone, Default)]
    struct Bucket {
        objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        unreadable: Arc<AtomicBool>,
        writes: Arc<AtomicUsize>,
    }

    impl Respond for Bucket {
        fn respond(&self, request: &Request) -> ResponseTemplate {
            let key = request.url.path().trim_start_matches('/').to_string();
            let mut objects = self.objects.lock().unwrap();
            match request.method.as_str() {
                "PUT" => {
                    self.writes.fetch_add(1, Ordering::SeqCst);
                    objects.insert(key, request.body.clone());
                    ResponseTemplate::new(200)
                }
                _ if self.unreadable.load(Ordering::SeqCst) => ResponseTemplate::new(403),
                _ => match objects.get(&key) {
                    Some(body) => ResponseTemplate::new(200).set_body_bytes(body.clone()),
                    None => ResponseTemplate::new(404).set_body_string("<Error><Code>NoSuchKey</Code></Error>"),
                },
            }
        }
    }

    impl Bucket {
        fn text(&self, name: &str) -> String {
            let objects = self.objects.lock().unwrap();
            let body = objects.iter().find(|(key, _)| key.ends_with(name)).unwrap().1.clone();
            String::from_utf8(body).unwrap()
        }
    }

    async fn bucket() -> (MockServer, Bucket, S3Config) {
        let (server, bucket) = (MockServer::start().await, Bucket::default());
        Mock::given(any()).respond_with(bucket.clone()).mount(&server).await;
        let endpoint = server.uri();
        let s3 = nomi_storage::build_from(|field| match field {
            "bucket" => Some("nomi-test".to_string()),
            "region" => Some("us-east-1".to_string()),
            "access_key_id" => Some("test-key".to_string()),
            "secret_access_key" => Some("test-secret".to_string()),
            "endpoint_url" => Some(endpoint.clone()),
            _ => None,
        })
        .await
        .unwrap();
        (server, bucket, s3)
    }

    #[tokio::test]
    async fn a_new_server_updates_untouched_prompts_and_keeps_edited_ones() {
        let (_server, bucket, s3) = bucket().await;
        let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (store, _) = started_with(first.path(), Some(s3.clone())).await;
        saved_by_an_earlier_build(&store, ids::DESIGN, DESIGN_FROM_17_DECEMBER).await;
        store.save(ids::MONEY, &reworded(ids::MONEY, "You are Dana, our way.")).await.unwrap();

        let (store, report) = started_with(second.path(), Some(s3)).await;

        assert_eq!(report.updated_defaults, 1);
        assert!(store.body(ids::DESIGN).unwrap().contains("anything else you need from outside"));
        assert!(bucket.text("souls/agents/design.md").contains("anything else you need from outside"));
        assert_eq!(store.body(ids::MONEY).as_deref(), Some("You are Dana, our way."));
    }

    #[tokio::test]
    async fn a_start_or_an_edit_writes_only_what_changed() {
        let (_server, bucket, s3) = bucket().await;
        let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (store, _) = started_with(first.path(), Some(s3.clone())).await;
        bucket.objects.lock().unwrap().retain(|key, _| !key.contains(".defaults"));

        bucket.writes.store(0, Ordering::SeqCst);
        started_with(second.path(), Some(s3)).await;
        assert_eq!(bucket.writes.load(Ordering::SeqCst), 0, "nothing changed since the prompts were saved");

        store.save(ids::MONEY, &reworded(ids::MONEY, "You are Dana, our way.")).await.unwrap();
        assert_eq!(bucket.writes.load(Ordering::SeqCst), 1, "an edit writes the prompt alone");
    }

    #[tokio::test]
    async fn prompts_moved_from_disk_keep_following_the_code() {
        let (_server, bucket, s3) = bucket().await;
        let dir = tempfile::tempdir().unwrap();
        let (store, _) = started_with(dir.path(), None).await;
        store.save(ids::DESIGN, DESIGN_FROM_17_DECEMBER).await.unwrap();
        std::fs::remove_file(dir.path().join(".defaults/agents/money.txt")).unwrap();

        started_with(dir.path(), Some(s3.clone())).await;
        let elsewhere = tempfile::tempdir().unwrap();
        let (store, report) = started_with(elsewhere.path(), Some(s3)).await;

        assert_eq!(report.updated_defaults, 0);
        assert!(!store.body(ids::DESIGN).unwrap().contains("anything else you need from outside"), "an admin chose the older text");
        assert!(!bucket.objects.lock().unwrap().keys().any(|key| key.ends_with(".defaults/agents/money.txt")));
    }

    #[tokio::test]
    async fn storage_that_cannot_be_read_is_never_written_over() {
        let (_server, bucket, s3) = bucket().await;
        let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (store, _) = started_with(first.path(), Some(s3.clone())).await;
        store.save(ids::MONEY, &reworded(ids::MONEY, "You are Dana, our way.")).await.unwrap();

        bucket.unreadable.store(true, Ordering::SeqCst);
        let (store, _) = started_with(second.path(), Some(s3)).await;

        assert!(store.body(ids::MONEY).unwrap().contains("You are Dana, the money specialist"));
        assert!(bucket.text("souls/agents/money.md").contains("You are Dana, our way."));
    }
}
