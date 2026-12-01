//! The legal documents as Admin › Legal edits them: drafts, publishing, what the public reads, and
//! which version everyone is asked to accept.

use chrono::NaiveDate;
use nomi_legal::documents::{self, DocumentInput, EditError, Lang, Text, VersionInput};
use sqlx::PgPool;
use uuid::Uuid;

fn text(title: &str) -> Text {
    Text { title: title.into(), summary: format!("{title} in short"), body_md: format!("## 1. {title}\n\nBody of {title}.") }
}

fn version(v: &str, material: bool) -> VersionInput {
    VersionInput { version: v.into(), effective_at: NaiveDate::from_ymd_opt(2027, 1, 1), material, id: text("Syarat"), en: Some(text("Terms")) }
}

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

async fn terms(pool: &PgPool) {
    documents::create_document(pool, &DocumentInput { slug: "ketentuan".into(), sort: 1, consent_key: Some("terms".into()) }).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_draft_is_edited_freely_and_nothing_is_public_until_it_is_published(pool: PgPool) {
    let by = admin(&pool).await;
    terms(&pool).await;
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    let mut edited = version("1.0", false);
    edited.id = text("Syarat dan Ketentuan");
    documents::update_version(&pool, "ketentuan", "1.0", &edited, by).await.unwrap();

    assert!(documents::list_public(&pool).await.unwrap().is_empty());
    assert!(matches!(documents::get_public(&pool, "ketentuan", Lang::Id, None).await, Err(EditError::NotFound)));
    let mut conn = pool.acquire().await.unwrap();
    assert!(documents::consent_documents(&mut conn).await.unwrap().is_empty(), "nothing to accept yet");

    let doc = documents::get_admin(&pool, "ketentuan").await.unwrap();
    assert_eq!(doc.versions.len(), 1);
    assert_eq!(doc.versions[0].status, "draft");
    assert_eq!(doc.versions[0].texts["id"].title, "Syarat dan Ketentuan");
}

#[sqlx::test(migrations = "../../migrations")]
async fn publishing_makes_it_public_in_both_languages_and_freezes_it(pool: PgPool) {
    let by = admin(&pool).await;
    terms(&pool).await;
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "1.0", by).await.unwrap();

    let id = documents::get_public(&pool, "ketentuan", Lang::Id, None).await.unwrap();
    assert_eq!((id.lang.as_str(), id.version.as_str(), id.title.as_str()), ("id", "1.0", "Syarat"));
    assert!(id.body_md.contains("Body of Syarat"));
    assert_eq!(id.effective_at, NaiveDate::from_ymd_opt(2027, 1, 1));
    assert!(id.published_at.is_some());
    let en = documents::get_public(&pool, "ketentuan", Lang::En, None).await.unwrap();
    assert_eq!(en.title, "Terms");

    let listed = documents::list_public(&pool).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].slug.as_str(), listed[0].version.as_str(), listed[0].titles["en"].as_str()), ("ketentuan", "1.0", "Terms"));

    assert!(matches!(documents::update_version(&pool, "ketentuan", "1.0", &version("1.0", false), by).await, Err(EditError::Conflict(_))), "a published version never changes");
    assert!(matches!(documents::delete_version(&pool, "ketentuan", "1.0").await, Err(EditError::Conflict(_))));
    assert!(matches!(documents::publish_version(&pool, "ketentuan", "1.0", by).await, Err(EditError::Conflict(_))));
}

#[sqlx::test(migrations = "../../migrations")]
async fn english_falls_back_to_the_binding_indonesian_text(pool: PgPool) {
    let by = admin(&pool).await;
    terms(&pool).await;
    let mut only_id = version("1.0", true);
    only_id.en = None;
    documents::create_version(&pool, "ketentuan", &only_id, by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "1.0", by).await.unwrap();
    let en = documents::get_public(&pool, "ketentuan", Lang::En, None).await.unwrap();
    assert_eq!((en.lang.as_str(), en.title.as_str()), ("id", "Syarat"), "says which language it really is");
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_a_material_version_asks_everyone_again(pool: PgPool) {
    let by = admin(&pool).await;
    terms(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    // The first version published is what people accept, material or not.
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "1.0", by).await.unwrap();
    let current = documents::consent_documents(&mut conn).await.unwrap();
    assert_eq!(current.iter().map(|d| (d.document.as_str(), d.version.as_str())).collect::<Vec<_>>(), [("terms", "1.0")]);

    // A typo fix stays at 1.0 for consent; the page shows 1.1.
    documents::create_version(&pool, "ketentuan", &version("1.1", false), by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "1.1", by).await.unwrap();
    assert_eq!(documents::consent_documents(&mut conn).await.unwrap()[0].version, "1.0");
    assert_eq!(documents::get_public(&pool, "ketentuan", Lang::Id, None).await.unwrap().version, "1.1");

    // A material change moves consent to 2.0.
    documents::create_version(&pool, "ketentuan", &version("2.0", true), by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "2.0", by).await.unwrap();
    assert_eq!(documents::consent_documents(&mut conn).await.unwrap()[0].version, "2.0");

    let page = documents::get_public(&pool, "ketentuan", Lang::Id, None).await.unwrap();
    assert_eq!(page.history.iter().map(|h| (h.version.as_str(), h.material)).collect::<Vec<_>>(), [("2.0", true), ("1.1", false), ("1.0", true)], "newest first; the first is material");
    let old = documents::get_public(&pool, "ketentuan", Lang::Id, Some("1.0")).await.unwrap();
    assert_eq!(old.version, "1.0");
    assert!(matches!(documents::get_public(&pool, "ketentuan", Lang::Id, Some("9.9")).await, Err(EditError::NotFound)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_input_is_refused_with_a_reason(pool: PgPool) {
    let by = admin(&pool).await;
    assert!(matches!(documents::create_document(&pool, &DocumentInput { slug: "Bad Slug".into(), sort: 0, consent_key: None }).await, Err(EditError::Invalid(_))));
    assert!(matches!(documents::create_version(&pool, "nope", &version("1.0", false), by).await, Err(EditError::NotFound)));
    terms(&pool).await;
    assert!(matches!(documents::create_document(&pool, &DocumentInput { slug: "ketentuan".into(), sort: 0, consent_key: None }).await, Err(EditError::Conflict(_))));
    assert!(matches!(documents::create_version(&pool, "ketentuan", &version("v1", false), by).await, Err(EditError::Invalid(_))));
    let mut empty = version("1.0", false);
    empty.id.title = "  ".into();
    assert!(matches!(documents::create_version(&pool, "ketentuan", &empty, by).await, Err(EditError::Invalid(_))), "the Indonesian text is required");
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    assert!(matches!(documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await, Err(EditError::Conflict(_))));
    assert!(matches!(documents::publish_version(&pool, "ketentuan", "3.0", by).await, Err(EditError::NotFound)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_draft_is_deleted_but_a_published_document_is_only_withdrawn(pool: PgPool) {
    let by = admin(&pool).await;
    terms(&pool).await;
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    documents::delete_version(&pool, "ketentuan", "1.0").await.unwrap();
    assert!(documents::get_admin(&pool, "ketentuan").await.unwrap().versions.is_empty());
    documents::delete_document(&pool, "ketentuan").await.unwrap();
    assert!(matches!(documents::get_admin(&pool, "ketentuan").await, Err(EditError::NotFound)), "never published: gone");

    terms(&pool).await;
    documents::create_version(&pool, "ketentuan", &version("1.0", false), by).await.unwrap();
    documents::publish_version(&pool, "ketentuan", "1.0", by).await.unwrap();
    documents::delete_document(&pool, "ketentuan").await.unwrap();
    assert!(documents::list_public(&pool).await.unwrap().is_empty());
    let mut conn = pool.acquire().await.unwrap();
    assert!(documents::consent_documents(&mut conn).await.unwrap().is_empty());
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_document_versions WHERE slug = 'ketentuan'").fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 2, "what people were shown is kept");
    assert!(documents::get_admin(&pool, "ketentuan").await.unwrap().deleted);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_documents_order_and_consent_key_can_change(pool: PgPool) {
    terms(&pool).await;
    documents::update_document(&pool, "ketentuan", &DocumentInput { slug: "ketentuan".into(), sort: 5, consent_key: None }).await.unwrap();
    let all = documents::list_admin(&pool).await.unwrap();
    assert_eq!((all[0].sort, all[0].consent_key.as_deref()), (5, None));
    assert!(matches!(documents::update_document(&pool, "nope", &DocumentInput { slug: "nope".into(), sort: 0, consent_key: None }).await, Err(EditError::NotFound)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_drafts_are_seeded_once_as_drafts(pool: PgPool) {
    documents::seed(&pool).await.unwrap();
    documents::seed(&pool).await.unwrap();
    let all = documents::list_admin(&pool).await.unwrap();
    assert_eq!(all.iter().map(|d| d.slug.as_str()).collect::<Vec<_>>(), ["privasi", "ketentuan", "penggunaan", "pembayaran", "cookie", "ai", "sub-pemroses", "laporan", "penyelenggara"]);
    assert_eq!(all.iter().filter_map(|d| d.consent_key.as_deref()).collect::<Vec<_>>(), ["privacy", "terms"]);
    assert!(all.iter().all(|d| d.current_version.is_none() && d.draft_version.as_deref() == Some("1.0")), "nothing is published by seeding");
    let privasi = documents::get_admin(&pool, "privasi").await.unwrap();
    let id = &privasi.versions[0].texts["id"];
    assert_eq!(id.title, "Kebijakan Privasi");
    assert!(!id.body_md.starts_with("---"), "the front matter isn't part of the body");
    assert!(id.body_md.contains("## 1. Siapa kami"));
    assert_eq!(privasi.versions[0].texts["en"].title, "Privacy Policy");
    assert_eq!(privasi.versions[0].effective_at, None, "a placeholder date isn't a date");
}
