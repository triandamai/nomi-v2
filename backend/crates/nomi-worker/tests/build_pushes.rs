use std::sync::{Arc, Mutex};
use std::time::Duration;

use nomi_realtime::MqttPublisher;
use nomi_server::push::{DeviceTarget, PushError, PushMessage, PushSender};
use nomi_agent_core::build::Origin;
use nomi_turn::queue::{self, Ask};
use sqlx::PgPool;
use uuid::Uuid;

const KEY: [u8; 32] = nomi_test_support::TEST_SETTINGS_KEY;

#[derive(Default)]
struct RecordingPush {
    sent: Mutex<Vec<PushMessage>>,
}

#[async_trait::async_trait]
impl PushSender for RecordingPush {
    async fn send(&self, _device: &DeviceTarget, message: &PushMessage) -> Result<(), PushError> {
        self.sent.lock().unwrap().push(message.clone());
        Ok(())
    }
}

async fn database_url(pool: &PgPool) -> String {
    let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(pool).await.unwrap();
    let base = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://nomi:nomi@localhost:5432/nomi".into());
    let mut url = reqwest::Url::parse(&base).unwrap();
    url.set_path(&name);
    url.to_string()
}

async fn finished(pool: &PgPool, job: Uuid) -> String {
    for _ in 0..150 {
        let status: String = sqlx::query_scalar("SELECT status FROM turn_jobs WHERE id = $1").bind(job).fetch_one(pool).await.unwrap();
        if !["pending", "processing"].contains(&status.as_str()) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    "still waiting".into()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_build_reaches_the_phone_once_and_its_own_repair_stays_quiet(pool: PgPool) {
    std::env::set_var("LLM_PROVIDER", "fake");
    std::env::set_var("EMBEDDING_PROVIDER", "fake");
    let phone = Arc::new(RecordingPush::default());
    nomi_server::push::init(phone.clone());

    let user: Uuid = sqlx::query_scalar("INSERT INTO users DEFAULT VALUES RETURNING id").fetch_one(&pool).await.unwrap();
    let org: Uuid = sqlx::query_scalar("INSERT INTO organizations (name) VALUES ('Kopi Teduh') RETURNING id").fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')").bind(org).bind(user).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO devices (user_id, platform, push_token, app_version) VALUES ($1, 'android', 'budi-phone', '1.0')").bind(user).execute(&pool).await.unwrap();
    let identity = nomi_turn::bootstrap::ensure_web_channel_identity(&pool, user).await.unwrap();
    let session: Uuid = sqlx::query_scalar("INSERT INTO sessions (org_id, channel, chat_id, user_id, title) VALUES ($1, 'web', $2, $3, 'Kasir') RETURNING id")
        .bind(org)
        .bind(user.to_string())
        .bind(user)
        .fetch_one(&pool)
        .await
        .unwrap();

    let mqtt = MqttPublisher::connect(nomi_test_support::TEST_MQTT_BROKER_HOST, nomi_test_support::TEST_MQTT_BROKER_PORT, &format!("test-pushes-{}", Uuid::new_v4()));
    let turns = tokio::spawn(nomi_worker::worker::run(pool.clone(), mqtt, None, KEY, reqwest::Client::new(), database_url(&pool).await, nomi_test_support::test_project_storage()));

    let mut jobs = Vec::new();
    for (text, origin) in [("Halo Nomi", Origin::Person), ("Halo lagi", Origin::SelfFix)] {
        let mut tx = pool.begin().await.unwrap();
        let job = queue::enqueue_ask(&mut tx, session, identity, text, Some(org), Ask { origin, ..Ask::default() }).await.unwrap();
        tx.commit().await.unwrap();
        jobs.push(job);
    }
    for job in jobs {
        assert_eq!(finished(&pool, job).await, "completed");
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    turns.abort();

    let titles: Vec<String> = phone.sent.lock().unwrap().iter().map(|message| message.title.clone()).collect();
    assert_eq!(titles, ["Kasir"], "one build, one push");
}
