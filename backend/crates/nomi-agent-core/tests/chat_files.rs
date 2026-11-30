//! The chat's file ledger: notes written once the crew has answered a message with files, and
//! the list every agent is shown.

use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_core::chat_files::{ledger, messages_to_note, note_message, NOTE_MAX_ATTEMPTS};
use nomi_llm::{ContentBlock, LlmResponse, StopReason};
use nomi_test_support::FakeLlmProvider;

async fn person_with_chat(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    let org: Uuid = sqlx::query_scalar(
        "INSERT INTO organizations (name, is_personal) VALUES ('Home', true) RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let session_id: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', 'c', $2) RETURNING id")
        .bind(org)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let identity: Uuid = sqlx::query_scalar("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $2) RETURNING id")
        .bind(user_id)
        .bind(user_id.to_string())
        .fetch_one(pool)
        .await
        .unwrap();
    (user_id, session_id, identity)
}

async fn message(
    pool: &PgPool,
    session_id: Uuid,
    from: Option<Uuid>,
    content: &str,
    minutes_ago: i64,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, agent_display_name, content, created_at) \
         VALUES ($1, $2, CASE WHEN $2::uuid IS NULL THEN 'Dana' END, $3, now() - make_interval(mins => $4::int)) RETURNING id",
    )
    .bind(session_id)
    .bind(from)
    .bind(content)
    .bind(minutes_ago as i32)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn attach(
    pool: &PgPool,
    user_id: Uuid,
    session_id: Uuid,
    message_id: Uuid,
    name: &str,
    text: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO attachments (user_id, session_id, message_id, name, mime, kind, size_bytes, storage_key, status, extracted_text) \
         VALUES ($1, $2, $3, $4, 'application/pdf', 'pdf', 1000, 'k', 'ready', $5) RETURNING id",
    )
    .bind(user_id)
    .bind(session_id)
    .bind(message_id)
    .bind(name)
    .bind(text)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn reply(text: &str) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::Text { text: text.into() }],
        stop_reason: StopReason::EndTurn,
        input_tokens: 1,
        output_tokens: 1,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn early_files_stay_known_after_many_uploads(pool: PgPool) {
    let (user_id, session_id, me) = person_with_chat(&pool).await;
    // First upload, answered, then a second upload the crew is still answering.
    let first = message(
        &pool,
        session_id,
        Some(me),
        "[bca-sep-2026.pdf] kategorikan pengeluaran",
        30,
    )
    .await;
    let bca = attach(
        &pool,
        user_id,
        session_id,
        first,
        "bca-sep-2026.pdf",
        "REKENING KORAN BCA September 2026",
    )
    .await;
    message(
        &pool,
        session_id,
        None,
        "Total pengeluaran Rp 12.450.000; makan terbesar.",
        29,
    )
    .await;
    let second = message(&pool, session_id, Some(me), "cari duplikat", 1).await;
    let invoice = attach(
        &pool,
        user_id,
        session_id,
        second,
        "invoice.xlsx",
        "No, Tanggal, Jumlah",
    )
    .await;

    // Before anything is noted, both files are listed, without notes.
    let listed = ledger(&pool, session_id).await.unwrap().unwrap();
    assert!(
        listed.contains("1. bca-sep-2026.pdf · pdf · attached")
            && listed.contains(&format!("id {bca}")),
        "{listed}"
    );
    assert!(
        listed.contains("2. invoice.xlsx") && listed.contains(&format!("id {invoice}")),
        "{listed}"
    );

    // Only the answered message is due: the second has no reply yet.
    assert_eq!(
        messages_to_note(&pool, 10).await.unwrap(),
        vec![(first, user_id)]
    );

    let provider = FakeLlmProvider::success(reply("ASK: Kategorikan pengeluaran\nRESULT: Total Rp 12.450.000, makan terbesar.\nFILE 1: Rekening koran BCA, Sep 2026"));
    assert!(note_message(&pool, &provider, first).await.unwrap());
    let input = match &provider.received_requests.lock().unwrap()[0].messages[0].content[0] {
        ContentBlock::Text { text } => text.clone(),
        _ => panic!("text"),
    };
    assert!(
        input.contains("Person: [bca-sep-2026.pdf] kategorikan pengeluaran"),
        "{input}"
    );
    assert!(
        input.contains("FILE 1: bca-sep-2026.pdf (pdf)\nStart of its text:\nREKENING KORAN BCA"),
        "{input}"
    );
    assert!(
        input.contains("Dana: Total pengeluaran Rp 12.450.000") && !input.contains("cari duplikat"),
        "only this message's replies: {input}"
    );

    let listed = ledger(&pool, session_id).await.unwrap().unwrap();
    assert!(listed.contains("   What it is: Rekening koran BCA, Sep 2026\n   Asked: Kategorikan pengeluaran\n   Result: Total Rp 12.450.000, makan terbesar."), "{listed}");
    assert!(
        messages_to_note(&pool, 10).await.unwrap().is_empty(),
        "noted once"
    );

    // The second gets its reply and the chat goes quiet: now it is due.
    message(&pool, session_id, None, "Ada 2 duplikat.", 1).await;
    sqlx::query(
        "UPDATE messages SET created_at = created_at - interval '10 minutes' WHERE session_id = $1",
    )
    .bind(session_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        messages_to_note(&pool, 10).await.unwrap(),
        vec![(second, user_id)]
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_note_is_retried_then_given_up(pool: PgPool) {
    let (user_id, session_id, me) = person_with_chat(&pool).await;
    let msg = message(&pool, session_id, Some(me), "ringkas", 30).await;
    attach(&pool, user_id, session_id, msg, "laporan.pdf", "Laporan").await;
    message(&pool, session_id, None, "Ringkasannya: …", 29).await;

    let down = FakeLlmProvider::failure("down");
    for _ in 0..NOTE_MAX_ATTEMPTS {
        assert_eq!(
            messages_to_note(&pool, 10).await.unwrap(),
            vec![(msg, user_id)]
        );
        assert!(!note_message(&pool, &down, msg).await.unwrap());
    }
    assert!(
        messages_to_note(&pool, 10).await.unwrap().is_empty(),
        "given up after {NOTE_MAX_ATTEMPTS} tries"
    );
    let listed = ledger(&pool, session_id).await.unwrap().unwrap();
    assert!(
        listed.contains("laporan.pdf") && listed.contains("(not noted yet"),
        "still listed: {listed}"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_chat_without_files_has_no_ledger(pool: PgPool) {
    let (_, session_id, me) = person_with_chat(&pool).await;
    message(&pool, session_id, Some(me), "halo", 1).await;
    assert_eq!(ledger(&pool, session_id).await.unwrap(), None);
}
