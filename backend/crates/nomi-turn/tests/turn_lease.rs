use std::time::{Duration, Instant};

use sqlx::PgPool;
use uuid::Uuid;

use nomi_turn::ingest::insert_inbound_message;
use nomi_turn::lease::ChatLease;

async fn seed_session(pool: &PgPool) -> (Uuid, Uuid) {
    let org_id: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sessions (org_id, channel, chat_id) VALUES ($1, 'telegram', 'chat-1') RETURNING id",
    )
    .bind(org_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    let identity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'telegram', 'u1') RETURNING id",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (session_id, identity_id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_turns_in_one_chat_never_overlap(pool: PgPool) {
    let (session_id, _) = seed_session(&pool).await;
    let first = ChatLease::acquire(&pool, session_id).await.unwrap();
    let started = Instant::now();
    let second_pool = pool.clone();
    let second = tokio::spawn(async move {
        let lease = ChatLease::acquire(&second_pool, session_id).await.unwrap();
        let waited = started.elapsed();
        lease.release().await;
        waited
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    first.release().await;
    assert!(second.await.unwrap() >= Duration::from_millis(400));
}

#[sqlx::test(migrations = "../../migrations")]
async fn two_chats_do_not_wait_for_each_other(pool: PgPool) {
    let (first_chat, _) = seed_session(&pool).await;
    let second_chat: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id) SELECT org_id, 'telegram', 'chat-2' FROM sessions WHERE id = $1 RETURNING id")
        .bind(first_chat)
        .fetch_one(&pool)
        .await
        .unwrap();
    let _first = ChatLease::acquire(&pool, first_chat).await.unwrap();
    tokio::time::timeout(Duration::from_secs(1), ChatLease::acquire(&pool, second_chat)).await.expect("another chat is free").unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_lease_from_a_dead_server_is_free_after_a_minute(pool: PgPool) {
    let (session_id, _) = seed_session(&pool).await;
    sqlx::query("INSERT INTO chat_leases (session_id, holder, until) VALUES ($1, $2, now() + interval '60 seconds')")
        .bind(session_id)
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await
        .unwrap();
    let still_held = tokio::time::timeout(Duration::from_millis(700), ChatLease::acquire(&pool, session_id)).await;
    assert!(still_held.is_err(), "the other server may still be working");

    sqlx::query("UPDATE chat_leases SET until = now() - interval '1 second'").execute(&pool).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), ChatLease::acquire(&pool, session_id)).await.expect("the lease ran out").unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_turn_that_is_dropped_frees_its_chat(pool: PgPool) {
    let (session_id, _) = seed_session(&pool).await;
    drop(ChatLease::acquire(&pool, session_id).await.unwrap());
    tokio::time::timeout(Duration::from_secs(2), ChatLease::acquire(&pool, session_id)).await.expect("freed on drop").unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_held_lease_takes_no_connection(pool: PgPool) {
    let (session_id, _) = seed_session(&pool).await;
    let _lease = ChatLease::acquire(&pool, session_id).await.unwrap();
    let mut held = Vec::new();
    for _ in 0..pool.options().get_max_connections() {
        held.push(tokio::time::timeout(Duration::from_secs(2), pool.acquire()).await.expect("every connection is free").unwrap());
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn insert_inbound_message_persists_a_durable_row(pool: PgPool) {
    let (session_id, identity_id) = seed_session(&pool).await;
    let message_id = insert_inbound_message(&pool, session_id, identity_id, "hello").await.unwrap();
    let content: String = sqlx::query_scalar("SELECT content FROM messages WHERE id = $1").bind(message_id).fetch_one(&pool).await.unwrap();
    assert_eq!(content, "hello");
}
