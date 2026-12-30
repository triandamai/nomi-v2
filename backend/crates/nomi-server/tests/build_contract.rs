mod support;

use std::path::PathBuf;

use chrono::{TimeZone, Utc};
use nomi_agent_core::content_block::{ContentBlock, Question, QuestionOption};
use nomi_server::project_events::preview_ready_envelope;
use nomi_server::routes::answers::{Answer, AnswerRequest};
use nomi_server::routes::plan::{BuildPlanRequest, EditPlanRequest};
use nomi_server::routes::plan_run::RunPlanResponse;
use nomi_server::routes::project_sandbox::SandboxResponse;
use nomi_server::routes::projects::ProjectModes;
use nomi_server::routes::sessions::{IngestMessageResponse, MessageItem, SendMessageRequest};
use nomi_server::routes::turn_queue::{Fixing, Queue, QueuedAsk};
use nomi_agent_core::build::{BuildOrder, BuiltPage, Delivery, Mode, PageStatus, PlanLook, PlanPage, PlanParts, Taken};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use support::App;

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/build").join(format!("{name}.json"))
}

fn same(name: &str, sent: &impl Serialize) {
    let sent = serde_json::to_value(sent).unwrap();
    if std::env::var("WRITE_CONTRACTS").is_ok() {
        std::fs::write(file(name), format!("{}\n", serde_json::to_string_pretty(&sent).unwrap())).unwrap();
    }
    assert_eq!(saved(name), sent, "{name}.json isn't what the server sends");
}

fn saved(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file(name)).unwrap_or_else(|_| panic!("{name}.json is missing"))).unwrap()
}

fn read<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_value(saved(name)).unwrap_or_else(|e| panic!("the server can't read {name}.json: {e}"))
}

fn id(last: u8) -> Uuid {
    Uuid::parse_str(&format!("00000000-0000-4000-8000-0000000000{last:02}")).unwrap()
}

fn parts() -> PlanParts {
    PlanParts {
        purpose: "Mencatat pesanan dan uang masuk tiap hari".into(),
        pages: vec![
            PlanPage { id: "p1".into(), name: "Menu".into(), ..PlanPage::default() },
            PlanPage { id: "p2".into(), name: "Stok".into(), detail: Some("Jumlah bahan yang tersisa".into()), status: PageStatus::LeftOut, why: Some("Butuh data bahan dulu".into()) },
        ],
        data: "Pesanan dan menu. Hanya kamu yang bisa melihat".into(),
        look: Some(PlanLook { summary: "Hangat, cokelat".into(), colors: vec!["#6B4226".into(), "#F6EFE7".into()], font: Some("Plus Jakarta Sans".into()) }),
        not_included: vec!["Stok bahan".into()],
        assumed: vec!["Bayar pakai tunai dan QRIS".into()],
        technical: "SvelteKit, satu tabel pesanan".into(),
        existing: None,
    }
}

fn questions() -> ContentBlock {
    let option = |label: &str, recommended| QuestionOption { label: label.into(), detail: None, recommended };
    ContentBlock::Questions {
        intro: None,
        blocking: false,
        questions: vec![Question {
            id: Some("q1".into()),
            question: "Bayar pakai apa?".into(),
            options: vec![option("Tunai + QRIS", true), option("Tunai saja", false)],
            multiple: false,
            helper: None,
            answer: None,
        }],
    }
}

fn person_said(text: &str) -> MessageItem {
    MessageItem::sent(id(1), text.to_string(), Vec::new(), Utc.with_ymd_and_hms(2027, 1, 12, 3, 0, 0).unwrap())
}

#[test]
fn every_contract_example_is_what_the_server_really_sends() {
    same("message-sent", &IngestMessageResponse { user_message: person_said("tombolnya lebih besar"), supervisor_reply: None, taken: Taken::Next });
    same("questions", &questions());
    let ask = |n: u8, state, when| QueuedAsk {
        id: id(n),
        message_id: Some(id(n + 10)),
        text: "tombolnya lebih besar".into(),
        who: "Budi".into(),
        mine: true,
        state,
        when,
        created_at: Utc.with_ymd_and_hms(2027, 1, 12, 3, 0, 0).unwrap(),
        started_at: None,
    };
    same("queue", &Queue { asks: vec![ask(1, "next", Delivery::Next), ask(2, "queued", Delivery::After)], ahead: Some(2), fixing: Some(Fixing { free: true }) });
    same("plan", &ContentBlock::Plan { plan_id: id(3), agent_session_id: id(4), title: "Kasir Warung Kopi".into(), version: 1, parts: Some(parts()), started: false });
    same("plan-build-answer", &RunPlanResponse { user_message_id: id(5), turn_job_id: id(6) });
    same(
        "sandbox",
        &SandboxResponse { runtime: "sandbox".into(), available: true, state: "running", phase: "running", preview_url: Some("https://preview.example".into()), preview_grant: None, error: None, preview_ready: true, starter: true, preview_version: Some(12), preview_ok: Some(true), unavailable_reason: None },
    );
    same("preview-ready", &preview_ready_envelope(12, true));
    same(
        "agent-slow",
        &nomi_realtime::StreamEnvelope::AgentPhaseChanged { agent_session_id: id(7), phase: nomi_agent_core::engine::PHASE_SLOW.into(), detail: None, agent_display_name: Some("Koda".into()), subject: None, model: None },
    );
    same(
        "build-ready",
        &ContentBlock::BuildReady { version: 12, first: true, pages: vec![BuiltPage { name: "Menu".into(), path: "/menu".into(), private: false }], left_out: vec!["Stok bahan".into()], problems: vec![] },
    );
    same("project-modes", &ProjectModes { build_order: BuildOrder::BuildFirst, chat_mode: Mode::Build });
}

#[test]
fn every_contract_example_a_person_sends_is_read() {
    let sent: SendMessageRequest = read("send-message");
    assert_eq!((sent.text.as_str(), sent.mode, sent.when), ("tombolnya lebih besar", Some(Mode::Build), Delivery::Next));
    let answered: AnswerRequest = read("answer-questions");
    assert_eq!(answered.answers, [Answer { question_id: "q1".into(), values: vec!["Tunai saja".into()] }]);
    let edit: EditPlanRequest = read("plan-edit");
    assert_eq!((edit.version, edit.title.as_str(), &edit.parts), (1, "Kasir Warung Kopi", &parts()));
    let build: BuildPlanRequest = read("plan-build");
    assert_eq!(build.version, 1);
}

#[test]
fn a_message_saved_before_today_still_loads() {
    let old = json!({ "kind": "questions", "intro": "Dua hal", "questions": [{ "question": "Bayar pakai apa?", "options": [{ "label": "Tunai" }], "multiple": false, "helper": null }] });
    let ContentBlock::Questions { blocking, questions, .. } = serde_json::from_value(old).unwrap() else { panic!() };
    assert!(blocking, "a card from before stops the crew, as it always did");
    assert_eq!((questions[0].id.as_deref(), questions[0].answer.as_deref()), (None, None));
    let old = json!({ "kind": "plan", "plan_id": id(1), "agent_session_id": id(2), "title": "Kasir", "version": 2 });
    let ContentBlock::Plan { parts, .. } = serde_json::from_value(old).unwrap() else { panic!() };
    assert_eq!(parts, None);
    let sent: SendMessageRequest = serde_json::from_value(json!({ "text": "halo" })).unwrap();
    assert_eq!((sent.mode, sent.when), (None, Delivery::Next));
}

#[sqlx::test(migrations = "../../migrations")]
async fn changing_the_switch_leaves_existing_projects_alone(pool: PgPool) {
    nomi_settings::config::install(pool.clone());
    nomi_settings::config::forget();
    let app = App::new(pool.clone());
    let root = app.admin("root@nomi.test").await;
    let budi = app.person("budi@nomi.test").await;
    let org: Uuid = sqlx::query_scalar("SELECT org_id FROM memberships WHERE user_id = $1").bind(budi.id).fetch_one(&pool).await.unwrap();
    let order = |project: Value| {
        let app = &app;
        let budi = &budi;
        async move { app.get(&format!("/api/projects/{}", project["project_id"].as_str().unwrap()), budi).await.1["build_order"].clone() }
    };

    let (_, before) = app.send("POST", "/api/projects", &budi, json!({ "org_id": org })).await;
    assert_eq!(order(before.clone()).await, "relay");
    assert_eq!(app.get("/api/projects", &budi).await.1["new_build_order"], "relay");

    let on = json!({ "values": { "build_order": "build_first" } });
    let (status, _) = app.send("PUT", "/api/admin/configuration/agent_loop", &root, on).await;
    assert_eq!(status, 200);
    let (_, after) = app.send("POST", "/api/projects", &budi, json!({ "org_id": org })).await;
    assert_eq!(order(after).await, "build_first");
    assert_eq!(app.get("/api/projects", &budi).await.1["new_build_order"], "build_first", "Home offers Build or Plan");
    assert_eq!(order(before).await, "relay", "a project keeps the order it started with");
}
