use std::time::Duration;

use nomi_realtime::MqttPublisher;
use sqlx::PgPool;
use uuid::Uuid;

const KEY: [u8; 32] = nomi_test_support::TEST_SETTINGS_KEY;

async fn database_url(pool: &PgPool) -> String {
    let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await.unwrap();
    let base = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://nomi:nomi@localhost:5432/nomi".into());
    let mut url = reqwest::Url::parse(&base).unwrap();
    url.set_path(&name);
    url.to_string()
}

fn mqtt() -> MqttPublisher {
    MqttPublisher::connect(nomi_test_support::TEST_MQTT_BROKER_HOST, nomi_test_support::TEST_MQTT_BROKER_PORT, &format!("test-workers-{}", Uuid::new_v4()))
}

async fn until(pool: &PgPool, sql: &str, id: Uuid) -> bool {
    for _ in 0..150 {
        let done: i64 = sqlx::query_scalar(sql).bind(id).fetch_one(pool).await.unwrap();
        if done > 0 {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    false
}

async fn person_with_a_chat(pool: &PgPool) -> (Uuid, Uuid, Uuid, Uuid) {
    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(pool).await.unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Acme') RETURNING id").fetch_one(pool).await.unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')").bind(org).bind(user).execute(pool).await.unwrap();
    let identity = nomi_turn::bootstrap::ensure_web_channel_identity(pool, user).await.unwrap();
    let session = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id) VALUES ($1, 'web', $2, $3) RETURNING id")
        .bind(org)
        .bind(user.to_string())
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap();
    (user, org, identity, session)
}

async fn left_by_a_dead_server(pool: &PgPool, jobs: &str, id: Uuid, attempts: i32) {
    sqlx::query(&format!("UPDATE {jobs} SET status = 'processing', claimed_at = now() - interval '2 minutes', lease_until = now() - interval '1 minute', attempts = $2 WHERE id = $1"))
        .bind(id)
        .bind(attempts)
        .execute(pool)
        .await
        .unwrap();
}

async fn delegation(pool: &PgPool, session: Uuid, user: Uuid, agent: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO agent_delegations (session_id, user_id, requesting_agent_type, target_agent_type, task) VALUES ($1, $2, 'supervisor', $3, 'Say hello') RETURNING id")
        .bind(session)
        .bind(user)
        .bind(agent)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn another_server_finishes_what_a_dead_one_left(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    std::env::set_var("EMBEDDING_PROVIDER", "fake");
    let (user, org, identity, session) = person_with_a_chat(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let turn = nomi_turn::queue::enqueue(&mut tx, session, identity, "Hi there", Some(org)).await.unwrap();
    tx.commit().await.unwrap();
    left_by_a_dead_server(&pool, "turn_jobs", turn, 1).await;
    let handed = delegation(&pool, session, user, "chitchat").await;
    left_by_a_dead_server(&pool, "agent_delegations", handed, 1).await;
    let hopeless = delegation(&pool, session, user, "coding").await;
    left_by_a_dead_server(&pool, "agent_delegations", hopeless, 3).await;

    let url = database_url(&pool).await;
    let storage = nomi_test_support::test_project_storage();
    let turns = tokio::spawn(nomi_worker::worker::run(pool.clone(), mqtt(), None, KEY, reqwest::Client::new(), url.clone(), storage.clone()));
    let delegations = tokio::spawn(nomi_worker::delegation_worker::run(pool.clone(), mqtt(), None, KEY, reqwest::Client::new(), url, storage));

    assert!(until(&pool, "SELECT count(*) FROM turn_jobs WHERE id = $1 AND status = 'completed' AND attempts = 2", turn).await);
    assert!(until(&pool, "SELECT count(*) FROM agent_delegations WHERE id = $1 AND status = 'completed' AND attempts = 2", handed).await);
    assert!(until(&pool, "SELECT count(*) FROM agent_delegations WHERE id = $1 AND status = 'failed'", hopeless).await);
    assert!(until(&pool, "SELECT count(*) FROM messages WHERE session_id = $1 AND content_blocks->0->>'failure_kind' = 'interrupted'", session).await, "the person is told, with a way to try again");
    turns.abort();
    delegations.abort();
}

fn turn_worker(pool: &PgPool, url: String) -> tokio::task::JoinHandle<()> {
    std::env::set_var("LLM_PROVIDER", "fake");
    std::env::set_var("EMBEDDING_PROVIDER", "fake");
    tokio::spawn(nomi_worker::worker::run(pool.clone(), mqtt(), None, KEY, reqwest::Client::new(), url, nomi_test_support::test_project_storage()))
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_server_that_lost_its_turn_leaves_the_answer_to_the_new_one(pool: PgPool) {
    let (_, org, identity, session) = person_with_a_chat(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let turn = nomi_turn::queue::enqueue(&mut tx, session, identity, "Hi there", Some(org)).await.unwrap();
    tx.commit().await.unwrap();
    sqlx::query("INSERT INTO chat_leases (session_id, holder, until) VALUES ($1, gen_random_uuid(), now() + interval '10 minutes')").bind(session).execute(&pool).await.unwrap();

    let worker = turn_worker(&pool, database_url(&pool).await);
    assert!(until(&pool, "SELECT count(*) FROM turn_jobs WHERE id = $1 AND status = 'processing'", turn).await);
    sqlx::query("UPDATE turn_jobs SET attempts = 2, lease_until = now() + interval '10 minutes' WHERE id = $1").bind(turn).execute(&pool).await.unwrap();
    tokio::time::sleep(Duration::from_secs(17)).await;
    sqlx::query("DELETE FROM chat_leases").execute(&pool).await.unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    worker.abort();

    let status: String = sqlx::query_scalar("SELECT status FROM turn_jobs WHERE id = $1").bind(turn).fetch_one(&pool).await.unwrap();
    assert_eq!(status, "processing", "the new server is still at it");
    let said: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE session_id = $1").bind(session).fetch_one(&pool).await.unwrap();
    assert_eq!(said, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_server_that_lost_its_hand_off_posts_no_answer(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    std::env::set_var("EMBEDDING_PROVIDER", "fake");
    let (user, _, _, session) = person_with_a_chat(&pool).await;
    let handed = delegation(&pool, session, user, "chitchat").await;
    let mut no_posting = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE messages IN SHARE MODE").execute(&mut *no_posting).await.unwrap();

    let url = database_url(&pool).await;
    let worker = tokio::spawn(nomi_worker::delegation_worker::run(pool.clone(), mqtt(), None, KEY, reqwest::Client::new(), url, nomi_test_support::test_project_storage()));
    assert!(until(&pool, "SELECT count(*) FROM agent_delegations WHERE id = $1 AND status = 'processing'", handed).await);
    sqlx::query("UPDATE agent_delegations SET attempts = 2 WHERE id = $1").bind(handed).execute(&pool).await.unwrap();
    no_posting.commit().await.unwrap();
    assert!(until(&pool, "SELECT count(*) FROM messages WHERE session_id = $1", session).await, "it said it was starting");
    tokio::time::sleep(Duration::from_secs(4)).await;
    worker.abort();

    let status: String = sqlx::query_scalar("SELECT status FROM agent_delegations WHERE id = $1").bind(handed).fetch_one(&pool).await.unwrap();
    assert_eq!(status, "processing", "the new server is still at it");
    let said: Vec<String> = sqlx::query_scalar("SELECT content FROM messages WHERE session_id = $1 AND content NOT LIKE '🧠%'").bind(session).fetch_all(&pool).await.unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
}

struct Approved {
    resume: Uuid,
    delegation: Uuid,
}

async fn approved_action(pool: &PgPool, session: Uuid, user: Uuid, identity: Uuid, state: &str) -> Approved {
    let card: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content, content_blocks) VALUES ($1, 'Send it?', '[{\"kind\": \"approval_request\", \"status\": \"approved\"}]') RETURNING id")
        .bind(session)
        .fetch_one(pool)
        .await
        .unwrap();
    let delegation = delegation(pool, session, user, "workspace").await;
    sqlx::query("UPDATE agent_delegations SET status = 'processing', claimed_at = now(), attempts = 1 WHERE id = $1").bind(delegation).execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO agent_sessions (session_id, sender_channel_identity_id, agent_type, status, current_phase, state) \
         VALUES ($1, $2, 'workspace', 'awaiting_approval', 'calling_tool', jsonb_build_object($3::text, $4::text, 'delegation_id', $5::text))",
    )
    .bind(session)
    .bind(identity)
    .bind(state)
    .bind(card.to_string())
    .bind(delegation.to_string())
    .execute(pool)
    .await
    .unwrap();
    let resume = sqlx::query_scalar("INSERT INTO approval_resumes (message_id, decision, status, claimed_at) VALUES ($1, 'approve', 'processing', now() - interval '1 hour') RETURNING id")
        .bind(card)
        .fetch_one(pool)
        .await
        .unwrap();
    Approved { resume, delegation }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_approved_action_cut_off_half_way_is_closed_and_the_person_told(pool: PgPool) {
    let (user, _, identity, session) = person_with_a_chat(&pool).await;
    let cut_off = approved_action(&pool, session, user, identity, "resumed_approval_message_id").await;

    let worker = turn_worker(&pool, database_url(&pool).await);
    assert!(until(&pool, "SELECT count(*) FROM approval_resumes WHERE id = $1 AND status = 'failed'", cut_off.resume).await);
    assert!(until(&pool, "SELECT count(*) FROM agent_delegations WHERE id = $1 AND status = 'failed'", cut_off.delegation).await);
    assert!(until(&pool, "SELECT count(*) FROM agent_sessions WHERE session_id = $1 AND status = 'completed' AND current_phase = 'waiting'", session).await);
    assert!(until(&pool, "SELECT count(*) FROM messages WHERE session_id = $1 AND content_blocks->0->>'failure_kind' = 'interrupted'", session).await);
    worker.abort();
}
