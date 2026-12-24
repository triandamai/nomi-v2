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
