use sqlx::PgPool;
use uuid::Uuid;

use nomi_turn::ingest::ingest_inbound_message;
use nomi_turn::queue::{self, Lane};

async fn seed_session(pool: &PgPool) -> Uuid {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('t', true) RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_type, chat_id) VALUES ($1, 'telegram', 'dm', 'chat-1') RETURNING id")
        .bind(org_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn enqueue_then_claim_returns_the_job(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let sender_id = Uuid::new_v4();

    let mut tx = pool.begin().await.unwrap();
    let job_id = queue::enqueue(&mut tx, session_id, sender_id, "hello", None).await.unwrap();
    tx.commit().await.unwrap();

    let claimed = queue::claim_next(&pool, Lane::Chat).await.unwrap().expect("expected a pending job");
    assert_eq!(claimed.id, job_id);
    assert_eq!(claimed.session_id, session_id);
    assert_eq!(claimed.sender_channel_identity_id, sender_id);
    assert_eq!(claimed.text, "hello");

    let status: String = sqlx::query_scalar("SELECT status FROM turn_jobs WHERE id = $1")
        .bind(job_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "processing");
}

#[sqlx::test(migrations = "../../migrations")]
async fn claim_next_returns_none_when_no_pending_jobs(pool: PgPool) {
    let claimed = queue::claim_next(&pool, Lane::Chat).await.unwrap();
    assert!(claimed.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_concurrent_claims_never_return_the_same_job(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let sender_id = Uuid::new_v4();

    let mut tx = pool.begin().await.unwrap();
    let job_id = queue::enqueue(&mut tx, session_id, sender_id, "hello", None).await.unwrap();
    tx.commit().await.unwrap();

    let (a, b) = tokio::join!(queue::claim_next(&pool, Lane::Chat), queue::claim_next(&pool, Lane::Chat));
    let (a, b) = (a.unwrap(), b.unwrap());

    // Exactly one of the two concurrent claims won the single pending job; the other found nothing.
    let winners: Vec<_> = [a, b].into_iter().flatten().collect();
    assert_eq!(winners.len(), 1);
    assert_eq!(winners[0].id, job_id);
}

#[sqlx::test(migrations = "../../migrations")]
async fn mark_completed_and_mark_failed_update_status(pool: PgPool) {
    let session_id = seed_session(&pool).await;
    let sender_id = Uuid::new_v4();

    let mut tx = pool.begin().await.unwrap();
    let job_id = queue::enqueue(&mut tx, session_id, sender_id, "hello", None).await.unwrap();
    tx.commit().await.unwrap();
    queue::claim_next(&pool, Lane::Chat).await.unwrap();

    queue::mark_completed(&pool, job_id, 1).await.unwrap();
    let (status, completed_at): (String, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT status, completed_at FROM turn_jobs WHERE id = $1")
            .bind(job_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "completed");
    assert!(completed_at.is_some());

    let mut tx = pool.begin().await.unwrap();
    let job_id_2 = queue::enqueue(&mut tx, session_id, sender_id, "hello again", None).await.unwrap();
    tx.commit().await.unwrap();
    queue::claim_next(&pool, Lane::Chat).await.unwrap();

    queue::mark_failed(&pool, job_id_2, 1, "boom").await.unwrap();
    let (status, error): (String, Option<String>) =
        sqlx::query_as("SELECT status, error FROM turn_jobs WHERE id = $1")
            .bind(job_id_2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "failed");
    assert_eq!(error.as_deref(), Some("boom"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_busy_chat_waits_its_turn_while_other_chats_go_ahead(pool: PgPool) {
    let first = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "plan my day", None).await.unwrap();
    let follow_up = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "hello?", None).await.unwrap();
    let other_chat = ingest_inbound_message(&pool, "telegram", "dm", "chat-2", "tg-2", "hi", None).await.unwrap();

    let claimed = queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap();
    assert_eq!(claimed.id, first.turn_job_id);
    // chat-1 is busy, so its follow-up waits and chat-2 goes ahead.
    let claimed = queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap();
    assert_eq!(claimed.id, other_chat.turn_job_id);
    assert!(queue::claim_next(&pool, Lane::Chat).await.unwrap().is_none());

    queue::mark_completed(&pool, first.turn_job_id, 1).await.unwrap();
    let claimed = queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap();
    assert_eq!(claimed.id, follow_up.turn_job_id);
}

async fn build_asked(pool: &PgPool, chat: usize) -> Uuid {
    let first = ingest_inbound_message(pool, "web", "dm", &format!("project-{chat}"), &format!("person-{chat}"), "hi", None).await.unwrap();
    let claimed = queue::claim_next(pool, Lane::Chat).await.unwrap().unwrap();
    queue::mark_completed(pool, claimed.id, claimed.attempt).await.unwrap();
    let session = first.session_id;
    sqlx::query("INSERT INTO projects (user_id, session_id, name) SELECT user_id, $2, 'Toko' FROM channel_identities WHERE id = $1")
        .bind(first.sender_channel_identity_id)
        .bind(session)
        .execute(pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let job = queue::enqueue(&mut tx, session, first.sender_channel_identity_id, "add a menu page", None).await.unwrap();
    tx.commit().await.unwrap();
    job
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_project_message_goes_to_the_build_lane(pool: PgPool) {
    let build = build_asked(&pool, 1).await;
    assert!(queue::claim_next(&pool, Lane::Chat).await.unwrap().is_none());
    assert_eq!(queue::claim_next(&pool, Lane::Build).await.unwrap().unwrap().id, build);
    assert_eq!(queue::lane_of(&pool, build).await.unwrap(), Lane::Build);
}

#[sqlx::test(migrations = "../../migrations")]
async fn twenty_builds_never_hold_up_a_chat(pool: PgPool) {
    for chat in 0..20 {
        build_asked(&pool, chat).await;
    }
    let hello = ingest_inbound_message(&pool, "web", "dm", "chat", "someone", "hello", None).await.unwrap();
    assert_eq!(queue::claim_next(&pool, Lane::Chat).await.unwrap().unwrap().id, hello.turn_job_id);
    assert_eq!((nomi_turn::concurrency(Lane::Chat).await, nomi_turn::concurrency(Lane::Build).await), (20, 20), "each lane has its own places");
}
