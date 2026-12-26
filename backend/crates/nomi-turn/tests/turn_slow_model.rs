use std::sync::Arc;
use std::time::Duration;

use nomi_agent_chitchat::ChitchatAgent;
use nomi_agent_core::{AgentRegistry, ToolCatalog};
use nomi_llm::{ContentBlock, LlmResponse, StopReason};
use nomi_realtime::MqttPublisher;
use nomi_test_support::{dummy_embedding, FakeEmbeddingProvider, FakeLlmProvider};
use nomi_turn::ingest::ingest_inbound_message;
use nomi_turn::process_turn;
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use sqlx::PgPool;
use uuid::Uuid;

async fn slow_phases_when_the_model_takes(pool: PgPool, wait: Duration) -> usize {
    let asked = ingest_inbound_message(&pool, "telegram", "dm", "chat-1", "tg-1", "hello", None).await.unwrap();
    let user_id: Uuid = sqlx::query_scalar("SELECT user_id FROM channel_identities WHERE id = $1").bind(asked.sender_channel_identity_id).fetch_one(&pool).await.unwrap();

    let (client, mut events) = AsyncClient::new(MqttOptions::new(format!("test-slow-{}", Uuid::new_v4()), "localhost", 1883), 64);
    client.subscribe(format!("chat/{}/stream", asked.session_id), QoS::AtLeastOnce).await.unwrap();
    while !matches!(events.poll().await.unwrap(), Event::Incoming(Packet::SubAck(_))) {}

    let answer = LlmResponse { content: vec![ContentBlock::Text { text: "Hi!".into() }], stop_reason: StopReason::EndTurn, input_tokens: 1, output_tokens: 1 };
    let turn = tokio::spawn(async move {
        let mqtt = MqttPublisher::connect("localhost", 1883, &format!("test-slow-turn-{}", Uuid::new_v4()));
        let provider = FakeLlmProvider::success(answer).with_delay(wait);
        let registry = AgentRegistry::new(vec![Box::new(ChitchatAgent)]);
        let embedder = FakeEmbeddingProvider::success(dummy_embedding());
        let catalog = Arc::new(ToolCatalog::empty());
        process_turn(&pool, &mqtt, None, &provider, &embedder, &registry, &catalog, asked.turn_job_id, asked.session_id, asked.sender_channel_identity_id, user_id, "hello").await.unwrap();
        mqtt.publish(asked.session_id, &nomi_realtime::StreamEnvelope::QueueChanged).await.unwrap();
        tokio::time::sleep(Duration::from_secs(1)).await;
    });
    let mut slow = 0;
    loop {
        let Event::Incoming(Packet::Publish(sent)) = events.poll().await.unwrap() else { continue };
        let said: serde_json::Value = serde_json::from_slice(&sent.payload).unwrap();
        match (said["kind"].as_str(), said["phase"].as_str()) {
            (Some("AgentPhaseChanged"), Some("slow")) => slow += 1,
            (Some("QueueChanged"), _) => break,
            _ => {}
        }
    }
    turn.await.unwrap();
    slow
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_slow_model_is_announced_once_after_five_seconds(pool: PgPool) {
    assert_eq!(slow_phases_when_the_model_takes(pool, Duration::from_secs(6)).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_quick_model_is_never_called_slow(pool: PgPool) {
    assert_eq!(slow_phases_when_the_model_takes(pool, Duration::from_millis(300)).await, 0);
}
