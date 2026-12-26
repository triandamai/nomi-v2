use std::sync::Arc;

use chrono::{DateTime, Duration, TimeZone, Utc};
use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::{AgentRegistry, LogOnlyDelivery, ToolCatalog};
use nomi_agent_money::MoneyAgent;
use nomi_llm::{ContentBlock, LlmResponse, StopReason};
use nomi_realtime::MqttPublisher;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_worker::scheduler_worker::{claim_next, claim_test_run, process_claimed_job, release_interrupted, ClaimedJob};
use sqlx::PgPool;
use uuid::Uuid;

struct Owner {
    id: Uuid,
    chat: Uuid,
}

async fn owner(pool: &PgPool) -> Owner {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name, is_personal) VALUES ('Personal', true) RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO channel_identities (user_id, channel, channel_user_id) VALUES ($1, 'web', $1::text)").bind(id).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO user_preferences (user_id, timezone) VALUES ($1, 'Asia/Jakarta') ON CONFLICT (user_id) DO UPDATE SET timezone = 'Asia/Jakarta'").bind(id).execute(pool).await.unwrap();
    let chat: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, user_id, channel, chat_id, title) VALUES ($1, $2, 'web', $2::text, 'Unpaid invoices') RETURNING id")
        .bind(org)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
    Owner { id, chat }
}

async fn routine(pool: &PgPool, owner: &Owner, agent: &str, run_at: DateTime<Utc>, repeat: Option<&str>, weekday: Option<i16>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at, recurrence, recurrence_weekday) \
         VALUES ($1, $2, 'user', $3, 'Unpaid invoices', 'List the unpaid invoices.', $4, $5, $6) RETURNING id",
    )
    .bind(owner.chat)
    .bind(owner.id)
    .bind(agent)
    .bind(run_at)
    .bind(repeat)
    .bind(weekday)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn says(text: &str) -> LlmResponse {
    LlmResponse { content: vec![ContentBlock::Text { text: text.into() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 }
}

fn uses(id: &str, tool: &str) -> LlmResponse {
    LlmResponse {
        content: vec![ContentBlock::ToolUse { id: id.into(), name: tool.into(), input: serde_json::json!({ "limit": 10 }), thought_signature: None }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 1,
        output_tokens: 1,
    }
}

fn crew() -> AgentRegistry {
    AgentRegistry::new(vec![Box::new(MoneyAgent), Box::new(ChitchatAgent)])
}

async fn fire(pool: &PgPool, provider: &FakeLlmProvider, job: ClaimedJob) {
    process_claimed_job(pool, None, None, provider, &FakeEmbeddingProvider::success(dummy_embedding()), &crew(), &LogOnlyDelivery, job).await;
}

async fn runs(pool: &PgPool, job: Uuid) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as("SELECT trigger, status, summary FROM routine_runs WHERE job_id = $1 ORDER BY created_at").bind(job).fetch_all(pool).await.unwrap()
}

async fn inbox(pool: &PgPool, owner: &Owner) -> Vec<(String, String, String, Option<String>)> {
    sqlx::query_as("SELECT kind, title, body, link FROM notifications WHERE user_id = $1 ORDER BY created_at").bind(owner.id).fetch_all(pool).await.unwrap()
}

async fn next_run(pool: &PgPool, job: Uuid) -> DateTime<Utc> {
    sqlx::query_scalar("SELECT run_at FROM scheduled_jobs WHERE id = $1").bind(job).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_finished_run_is_kept_and_its_result_reaches_the_inbox(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() - Duration::minutes(1), Some("daily"), None).await;

    fire(&pool, &FakeLlmProvider::sequence(vec![says("Two invoices are unpaid.")]), claim_next(&pool).await.unwrap().unwrap()).await;

    assert_eq!(runs(&pool, job).await, [("schedule".into(), "done".into(), Some("Two invoices are unpaid.".into()))]);
    assert_eq!(inbox(&pool, &ana).await, [("routine".into(), "Unpaid invoices".into(), "Two invoices are unpaid.".into(), Some(format!("/chat/{}", ana.chat)))]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_test_run_whose_model_fails_is_kept_as_failed(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() + Duration::days(1), Some("daily"), None).await;
    sqlx::query("UPDATE scheduled_jobs SET prompt = '__SIMULATE_TURN_FAILURE__' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO routine_runs (job_id, trigger, status) VALUES ($1, 'test', 'queued')").bind(job).execute(&pool).await.unwrap();

    let claimed = claim_test_run(&pool).await.unwrap().unwrap();
    process_claimed_job(&pool, None, None, &nomi_llm::fake::FakeLlmProvider, &FakeEmbeddingProvider::success(dummy_embedding()), &crew(), &LogOnlyDelivery, claimed).await;

    let kept = runs(&pool, job).await;
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].0.as_str(), kept[0].1.as_str()), ("test", "failed"));
    assert_eq!(inbox(&pool, &ana).await.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn days_missed_while_nomi_was_down_run_once(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() - Duration::hours(24 * 5 + 1), Some("daily"), None).await;

    fire(&pool, &FakeLlmProvider::sequence(vec![says("Done.")]), claim_next(&pool).await.unwrap().unwrap()).await;

    assert!(claim_next(&pool).await.unwrap().is_none());
    let next = next_run(&pool, job).await;
    assert!(next > Utc::now() && next <= Utc::now() + Duration::days(1), "{next}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_monday_morning_in_jakarta_stays_monday_morning(pool: PgPool) {
    let ana = owner(&pool).await;
    let monday_six_in_jakarta = Utc.with_ymd_and_hms(2026, 9, 20, 23, 0, 0).unwrap();
    let job = routine(&pool, &ana, "chitchat", monday_six_in_jakarta, Some("weekly"), Some(1)).await;

    fire(&pool, &FakeLlmProvider::sequence(vec![says("Done.")]), claim_next(&pool).await.unwrap().unwrap()).await;

    let local = next_run(&pool, job).await.with_timezone(&chrono_tz::Asia::Jakarta);
    assert_eq!(local.format("%a %H:%M").to_string(), "Mon 06:00");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_quiet_routine_says_nothing_when_nothing_needs_attention(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() - Duration::minutes(1), Some("daily"), None).await;
    sqlx::query("UPDATE scheduled_jobs SET quiet = true WHERE id = $1").bind(job).execute(&pool).await.unwrap();

    fire(&pool, &FakeLlmProvider::sequence(vec![says("NOTHING_TO_REPORT")]), claim_next(&pool).await.unwrap().unwrap()).await;

    assert_eq!(runs(&pool, job).await, [("schedule".into(), "quiet".into(), None)]);
    assert!(inbox(&pool, &ana).await.is_empty());
    let said: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1").bind(ana.chat).fetch_one(&pool).await.unwrap();
    assert_eq!(said, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_run_waits_for_its_approval_and_carries_on_once_approved(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "money", Utc::now() - Duration::minutes(1), Some("daily"), None).await;
    let provider = FakeLlmProvider::sequence(vec![uses("t1", "list_transactions"), says("You spent nothing this week")]);

    fire(&pool, &provider, claim_next(&pool).await.unwrap().unwrap()).await;

    assert_eq!(runs(&pool, job).await, [("schedule".into(), "waiting".into(), None)]);
    let card: Uuid = sqlx::query_scalar("SELECT approval_message_id FROM routine_runs WHERE job_id = $1").bind(job).fetch_one(&pool).await.unwrap();
    let said: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND id <> $2").bind(ana.chat).bind(card).fetch_all(&pool).await.unwrap();
    assert!(said.is_empty(), "{said:?}");

    let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-routine-{}", Uuid::new_v4()));
    nomi_turn::resume_paused_turn(&pool, &mqtt, None, &provider, &FakeEmbeddingProvider::success(dummy_embedding()), &crew(), &Arc::new(ToolCatalog::empty()), card, "approve", false)
        .await
        .unwrap();

    assert_eq!(runs(&pool, job).await, [("schedule".into(), "done".into(), Some("You spent nothing this week".into()))]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_test_run_leaves_the_schedule_alone(pool: PgPool) {
    let ana = owner(&pool).await;
    let tomorrow = Utc.with_ymd_and_hms(2099, 1, 1, 1, 0, 0).unwrap();
    let job = routine(&pool, &ana, "chitchat", tomorrow, Some("daily"), None).await;
    sqlx::query("INSERT INTO routine_runs (job_id, trigger, status) VALUES ($1, 'test', 'queued')").bind(job).execute(&pool).await.unwrap();

    fire(&pool, &FakeLlmProvider::sequence(vec![says("Two invoices are unpaid.")]), claim_test_run(&pool).await.unwrap().unwrap()).await;

    assert!(claim_test_run(&pool).await.unwrap().is_none());
    assert_eq!(runs(&pool, job).await, [("test".into(), "done".into(), Some("Two invoices are unpaid.".into()))]);
    assert_eq!(next_run(&pool, job).await, tomorrow);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_run_cut_off_by_a_restart_fails_and_the_routine_goes_on(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() - Duration::hours(3), Some("daily"), None).await;
    sqlx::query("UPDATE scheduled_jobs SET claimed_at = now() - interval '2 hours' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO routine_runs (job_id, trigger, status, started_at) VALUES ($1, 'schedule', 'running', now() - interval '2 hours')").bind(job).execute(&pool).await.unwrap();

    release_interrupted(&pool).await.unwrap();

    assert_eq!(runs(&pool, job).await, [("schedule".into(), "failed".into(), None)]);
    let claimed: Option<DateTime<Utc>> = sqlx::query_scalar("SELECT claimed_at FROM scheduled_jobs WHERE id = $1").bind(job).fetch_one(&pool).await.unwrap();
    assert!(claimed.is_none());
    assert!(next_run(&pool, job).await > Utc::now());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_paused_routine_never_runs(pool: PgPool) {
    let ana = owner(&pool).await;
    let job = routine(&pool, &ana, "chitchat", Utc::now() - Duration::minutes(1), Some("weekdays"), None).await;
    sqlx::query("UPDATE scheduled_jobs SET status = 'paused' WHERE id = $1").bind(job).execute(&pool).await.unwrap();
    assert!(claim_next(&pool).await.unwrap().is_none());
}
