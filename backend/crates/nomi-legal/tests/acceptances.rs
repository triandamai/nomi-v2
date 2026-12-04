//! What a person accepted, and when it's outdated.

use nomi_legal::{accept, status, Channel, Document};
use sqlx::PgPool;
use uuid::Uuid;

/// The documents at these versions.
fn docs(pairs: &[(&str, &str)]) -> Vec<Document> {
    pairs.iter().map(|(document, version)| Document { document: document.to_string(), version: version.to_string() }).collect()
}

fn current() -> Vec<Document> {
    docs(&[("terms", "1.0"), ("privacy", "1.0")])
}

async fn person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_account_owes_acceptance_of_every_document(pool: PgPool) {
    let ada = person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let now = status(&mut conn, ada, &current()).await.unwrap();
    assert!(now.outdated);
    assert_eq!(now.documents.iter().map(|d| (d.document.as_str(), d.accepted_version.clone())).collect::<Vec<_>>(), [("terms", None), ("privacy", None)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn accepting_records_the_version_the_channel_and_a_hashed_address(pool: PgPool) {
    let ada = person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    accept(&mut conn, ada, &["terms", "privacy"], &current(), Channel::Web, Some("hash-of-address")).await.unwrap();
    let now = status(&mut conn, ada, &current()).await.unwrap();
    assert!(!now.outdated);
    assert!(now.documents.iter().all(|d| d.accepted_version.as_deref() == Some(d.current_version.as_str()) && d.accepted_at.is_some()));
    let (channel, ip): (String, Option<String>) =
        sqlx::query_as("SELECT channel, ip_hash FROM legal_acceptances WHERE user_id = $1 AND document = 'terms'").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!((channel.as_str(), ip.as_deref()), ("web", Some("hash-of-address")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_version_of_one_document_asks_for_that_one_again(pool: PgPool) {
    let ada = person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    accept(&mut conn, ada, &["terms", "privacy"], &current(), Channel::Web, None).await.unwrap();
    let bumped = docs(&[("terms", "2.0"), ("privacy", "1.0")]);
    let now = status(&mut conn, ada, &bumped).await.unwrap();
    assert!(now.outdated);
    let terms = now.documents.iter().find(|d| d.document == "terms").unwrap();
    assert_eq!((terms.current_version.as_str(), terms.accepted_version.as_deref()), ("2.0", Some("1.0")));
    accept(&mut conn, ada, &["terms"], &bumped, Channel::Web, None).await.unwrap();
    assert!(!status(&mut conn, ada, &bumped).await.unwrap().outdated);
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_acceptances WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 3, "every acceptance is kept: the record is append-only");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_unknown_document_is_refused_and_nothing_is_recorded(pool: PgPool) {
    let ada = person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let refused = accept(&mut conn, ada, &["terms", "cookies-please"], &current(), Channel::Web, None).await.unwrap_err();
    assert!(refused.to_string().contains("cookies-please"), "{refused}");
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_acceptances WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_record_outlives_the_account(pool: PgPool) {
    let ada = person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    accept(&mut conn, ada, &["terms", "privacy"], &current(), Channel::Phone, None).await.unwrap();
    sqlx::query("UPDATE users SET deleted_at = now() WHERE id = $1").bind(ada).execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM users WHERE id = $1").bind(ada).execute(&pool).await.unwrap();
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_acceptances WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert_eq!(kept, 2, "consent is evidence: erasing the account doesn't erase it");
}

#[sqlx::test(migrations = "../../migrations")]
async fn marketing_email_is_off_until_a_new_account_opts_in(pool: PgPool) {
    let ada = person(&pool).await;
    sqlx::query("INSERT INTO user_preferences (user_id) VALUES ($1)").bind(ada).execute(&pool).await.unwrap();
    let promos: bool = sqlx::query_scalar("SELECT email_promos FROM user_preferences WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert!(!promos, "news and offers are opt-in");
    let account: bool = sqlx::query_scalar("SELECT email_account FROM user_preferences WHERE user_id = $1").bind(ada).fetch_one(&pool).await.unwrap();
    assert!(account, "account email (security, billing) stays on");
}
