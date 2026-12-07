use uuid::Uuid;

use nomi_llm::{PartialBlock, StopReason, StreamEvent};
use nomi_realtime::{StreamEnvelope, TestsOutcome, UserEnvelope};

#[test]
fn a_delta_envelope_round_trips_through_json() {
    let turn_job_id = Uuid::new_v4();
    let envelope = StreamEnvelope::Delta {
        turn_job_id,
        agent_session_id: Some(Uuid::new_v4()),
        event: StreamEvent::ContentBlockStart { index: 0, block: PartialBlock::Text },
    };

    let json = serde_json::to_string(&envelope).unwrap();
    assert!(json.contains("\"kind\":\"Delta\""));

    let round_tripped: StreamEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(round_tripped, envelope);
}

#[test]
fn a_delta_from_an_older_sender_reads_without_its_agent_session_and_none_is_left_out() {
    let turn_job_id = Uuid::nil();
    let json = format!(r#"{{"kind":"Delta","turn_job_id":"{turn_job_id}","event":{{"ContentBlockDone":{{"index":0}}}}}}"#);
    let envelope: StreamEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(envelope, StreamEnvelope::Delta { turn_job_id, agent_session_id: None, event: StreamEvent::ContentBlockDone { index: 0 } });
    assert!(!serde_json::to_string(&envelope).unwrap().contains("agent_session_id"));
}

#[test]
fn the_thinking_phase_says_the_model_and_other_phases_leave_it_out() {
    let thinking = StreamEnvelope::AgentPhaseChanged {
        agent_session_id: Uuid::nil(),
        phase: "thinking".into(),
        detail: None,
        agent_display_name: Some("Sora".into()),
        subject: None,
        model: Some("gemini-2.5-pro".into()),
    };
    let json = serde_json::to_string(&thinking).unwrap();
    assert!(json.contains(r#""model":"gemini-2.5-pro""#));
    assert_eq!(serde_json::from_str::<StreamEnvelope>(&json).unwrap(), thinking);
    let waiting = StreamEnvelope::AgentPhaseChanged { agent_session_id: Uuid::nil(), phase: "waiting".into(), detail: None, agent_display_name: None, subject: None, model: None };
    assert!(!serde_json::to_string(&waiting).unwrap().contains("model"));
}

#[test]
fn a_turn_completed_envelope_round_trips_through_json() {
    let envelope = StreamEnvelope::TurnCompleted { turn_job_id: Uuid::new_v4(), message_id: Uuid::new_v4() };
    let json = serde_json::to_string(&envelope).unwrap();
    let round_tripped: StreamEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(round_tripped, envelope);
}

#[test]
fn a_turn_failed_envelope_round_trips_through_json() {
    let envelope = StreamEnvelope::TurnFailed { turn_job_id: Uuid::new_v4(), error: "boom".to_string() };
    let json = serde_json::to_string(&envelope).unwrap();
    let round_tripped: StreamEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(round_tripped, envelope);
}

#[test]
fn a_text_delta_event_carries_its_text_through_json() {
    let envelope = StreamEnvelope::Delta {
        turn_job_id: Uuid::new_v4(),
        agent_session_id: None,
        event: StreamEvent::Done { stop_reason: StopReason::EndTurn, input_tokens: 3, output_tokens: 2 },
    };
    let json = serde_json::to_string(&envelope).unwrap();
    let round_tripped: StreamEnvelope = serde_json::from_str(&json).unwrap();
    assert_eq!(round_tripped, envelope);
}

#[test]
fn deletes_go_out_in_the_shape_the_apps_read() {
    let id = Uuid::nil();
    let deleted = serde_json::to_value(StreamEnvelope::MessagesDeleted { message_ids: vec![id] }).unwrap();
    assert_eq!(deleted, serde_json::json!({ "kind": "MessagesDeleted", "message_ids": [id] }));
    assert_eq!(serde_json::to_value(StreamEnvelope::SessionDeleted).unwrap(), serde_json::json!({ "kind": "SessionDeleted" }));
    let chat = serde_json::to_value(UserEnvelope::ChatDeleted { session_id: id }).unwrap();
    assert_eq!(chat, serde_json::json!({ "kind": "ChatDeleted", "session_id": id }));
    let left = serde_json::to_value(UserEnvelope::MessagesDeleted { session_id: id, message_ids: vec![id] }).unwrap();
    assert_eq!(left, serde_json::json!({ "kind": "MessagesDeleted", "session_id": id, "message_ids": [id] }));
    let edited = serde_json::to_value(UserEnvelope::MessageUpdated { session_id: id, message_id: id }).unwrap();
    assert_eq!(edited, serde_json::json!({ "kind": "MessageUpdated", "session_id": id, "message_id": id }));
}

#[test]
fn a_built_ask_goes_out_with_its_files_and_what_the_tests_said() {
    let id = Uuid::nil();
    let files = vec!["src/menu.svelte".to_string(), "src/app.css".to_string()];
    let passed = serde_json::to_value(StreamEnvelope::AskBuilt { job_id: id, files: files.clone(), tests: Some(TestsOutcome::Passed) }).unwrap();
    assert_eq!(passed, serde_json::json!({ "kind": "AskBuilt", "job_id": id, "files": files, "tests": "passed" }));
    let failed = serde_json::to_value(StreamEnvelope::AskBuilt { job_id: id, files: vec![], tests: Some(TestsOutcome::Failed) }).unwrap();
    assert_eq!(failed["tests"], "failed");
    // No recorded test run: the key is there, null.
    let unknown = serde_json::to_value(StreamEnvelope::AskBuilt { job_id: id, files: vec![], tests: None }).unwrap();
    assert_eq!(unknown, serde_json::json!({ "kind": "AskBuilt", "job_id": id, "files": [], "tests": null }));
    let back: StreamEnvelope = serde_json::from_value(passed).unwrap();
    assert!(matches!(back, StreamEnvelope::AskBuilt { tests: Some(TestsOutcome::Passed), .. }));
}
