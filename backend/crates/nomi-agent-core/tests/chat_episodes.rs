//! A long chat's earlier parts: folded by the memory worker, one task each, and read again in
//! full with read_chat_history.

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_core::chat_episodes::{earlier_in_chat, read_chat_history};
use nomi_agent_core::working_memory::summarize_session;
use nomi_llm::{ContentBlock, LlmResponse, StopReason};
use nomi_test_support::FakeLlmProvider;

async fn person_with_chat(pool: &PgPool) -> (Uuid, Uuid, Uuid) {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Home', true) RETURNING id").fetch_one(pool).await.unwrap();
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

async fn say(pool: &PgPool, session_id: Uuid, from: Option<Uuid>, content: &str, minutes_ago: i32) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO messages (session_id, sender_channel_identity_id, agent_display_name, content, created_at) \
         VALUES ($1, $2, CASE WHEN $2::uuid IS NULL THEN 'Dana' END, $3, now() - make_interval(mins => $4)) RETURNING id",
    )
    .bind(session_id)
    .bind(from)
    .bind(content)
    .bind(minutes_ago)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn file_tag(id: Uuid, name: &str) -> String {
    format!("<attachment id=\"{id}\" name=\"{name}\" kind=\"pdf\" mime=\"application/pdf\" size=\"1000\"/>")
}

fn part(title: &str, summary: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: format!("TITLE: {title}\nSUMMARY: {summary}") }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

/// Two uploads, each asked about and answered, then 20 newer messages that keep them out of the
/// latest ones agents see in full.
async fn two_uploads_then_a_long_talk(pool: &PgPool, session_id: Uuid, me: Uuid) -> (Uuid, Uuid) {
    let (bca, invoice) = (Uuid::new_v4(), Uuid::new_v4());
    say(pool, session_id, Some(me), &format!("{} kategorikan pengeluaran", file_tag(bca, "bca-sep-2026.pdf")), 100).await;
    say(pool, session_id, None, "Total pengeluaran Rp 12.450.000; makan paling besar.", 99).await;
    say(pool, session_id, Some(me), "makasih", 98).await;
    say(pool, session_id, None, "Sama-sama!", 97).await;
    say(pool, session_id, Some(me), &format!("{} cari duplikat", file_tag(invoice, "invoice.xlsx")), 96).await;
    say(pool, session_id, None, "Ada 2 duplikat, sudah kutandai.", 95).await;
    for i in 0..20 {
        say(pool, session_id, if i % 2 == 0 { Some(me) } else { None }, &format!("obrolan {i}"), 50 - i).await;
    }
    (bca, invoice)
}

#[sqlx::test(migrations = "../../migrations")]
async fn each_upload_becomes_its_own_part_and_can_be_read_again(pool: PgPool) {
    let (_, session_id, me) = person_with_chat(&pool).await;
    let (bca, _) = two_uploads_then_a_long_talk(&pool, session_id, me).await;

    let provider = FakeLlmProvider::sequence(vec![
        part("Kategori BCA September", "Total Rp 12.450.000, makan paling besar."),
        part("Duplikat invoice", "2 duplikat ditandai."),
    ]);
    assert!(summarize_session(&pool, &provider, session_id).await.unwrap());
    let first_input = match &provider.received_requests.lock().unwrap()[0].messages[0].content[0] {
        ContentBlock::Text { text } => text.clone(),
        _ => panic!("text"),
    };
    assert!(first_input.contains("Person: [bca-sep-2026.pdf] kategorikan") && !first_input.contains("invoice"), "{first_input}");

    let mut conn = pool.acquire().await.unwrap();
    let earlier = earlier_in_chat(&mut conn, session_id).await.unwrap().unwrap();
    assert!(earlier.contains("Part 1 · ") && earlier.contains("4 messages — Kategori BCA September\nTotal Rp 12.450.000"), "{earlier}");
    assert!(earlier.contains("2 messages — Duplikat invoice\n2 duplikat ditandai."), "{earlier}");

    let outline = read_chat_history(&mut conn, session_id, &json!({})).await.unwrap();
    assert!(outline.contains("Kategori BCA September") && outline.contains("Duplikat invoice"), "{outline}");

    let first = read_chat_history(&mut conn, session_id, &json!({ "part": 1 })).await.unwrap();
    assert!(first.starts_with("Part 1, characters 0 to "), "{first}");
    assert!(first.contains("Person · ") && first.contains(&format!("[bca-sep-2026.pdf · id {bca}] kategorikan pengeluaran")), "{first}");
    assert!(first.contains("Dana · ") && first.contains("Total pengeluaran Rp 12.450.000"), "{first}");
    assert!(!first.contains("cari duplikat") && !first.contains("obrolan"), "only part 1: {first}");

    let read_on = read_chat_history(&mut conn, session_id, &json!({ "part": 1, "offset": 1_000_000 })).await.unwrap();
    assert!(read_on.contains("there's nothing after offset 1000000"), "{read_on}");
    assert!(read_chat_history(&mut conn, session_id, &json!({ "part": 9 })).await.unwrap_err().contains("no part 9"));
    assert!(read_chat_history(&mut conn, session_id, &json!({ "part": 0 })).await.is_err(), "no part 0 without an old summary");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_part_stops_the_fold_and_keeps_what_was_saved(pool: PgPool) {
    let (_, session_id, me) = person_with_chat(&pool).await;
    two_uploads_then_a_long_talk(&pool, session_id, me).await;

    // The first part is kept; the second call's reply can't be read, so it waits for a later sweep.
    let provider = FakeLlmProvider::sequence(vec![part("Kategori BCA September", "Total Rp 12.450.000."), part("", "")]);
    assert!(summarize_session(&pool, &provider, session_id).await.unwrap());
    let (parts, through_is_4th): (i64, bool) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM chat_episodes WHERE session_id = $1), \
                summary_through = (SELECT created_at FROM messages WHERE session_id = $1 AND content = 'Sama-sama!') FROM sessions WHERE id = $1",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((parts, through_is_4th), (1, true));

    let provider = FakeLlmProvider::success(part("Duplikat invoice", "2 duplikat ditandai."));
    assert!(summarize_session(&pool, &provider, session_id).await.unwrap());
    let positions: Vec<i32> = sqlx::query_scalar("SELECT position FROM chat_episodes WHERE session_id = $1 ORDER BY position").bind(session_id).fetch_all(&pool).await.unwrap();
    assert_eq!(positions, vec![1, 2]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_chat_summarised_before_parts_keeps_its_summary_as_part_0(pool: PgPool) {
    let (_, session_id, me) = person_with_chat(&pool).await;
    say(&pool, session_id, Some(me), "rencana ke Bali bulan Mei", 300).await;
    say(&pool, session_id, None, "Siap, budget sekitar Rp 10 jt.", 299).await;
    say(&pool, session_id, Some(me), "yang baru", 1).await;
    sqlx::query("UPDATE sessions SET summary = 'Rencana ke Bali bulan Mei, budget Rp 10 jt.', summary_through = now() - interval '299 minutes' WHERE id = $1")
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(earlier_in_chat(&mut conn, session_id).await.unwrap().unwrap(), "Earlier in this chat (summary):\nRencana ke Bali bulan Mei, budget Rp 10 jt.");
    let outline = read_chat_history(&mut conn, session_id, &json!({})).await.unwrap();
    assert!(outline.contains("Part 0 · before the parts were kept\nRencana ke Bali"), "{outline}");
    let before = read_chat_history(&mut conn, session_id, &json!({ "part": 0 })).await.unwrap();
    assert!(before.contains("rencana ke Bali bulan Mei") && before.contains("Rp 10 jt.") && !before.contains("yang baru"), "{before}");
}
