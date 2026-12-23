use axum::{body::Body, http::{Request, StatusCode}};
use chrono::{DateTime, Datelike, Utc};
use http_body_util::BodyExt;
use nomi_server::app::{build_router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        jwt_secret: "test-secret-do-not-use-in-prod".to_string(),
        http_client: reqwest::Client::new(),
        settings_key: nomi_test_support::TEST_SETTINGS_KEY,
        mqtt_broker_host: nomi_test_support::TEST_MQTT_BROKER_HOST.to_string(),
        mqtt_broker_port: nomi_test_support::TEST_MQTT_BROKER_PORT,
        s3: None,
        project_storage: nomi_test_support::test_project_storage(),
        tool_catalog: std::sync::Arc::new(nomi_agent_core::ToolCatalog::empty()),
        email_codes: nomi_server::sign_in_codes::EmailCodes::Off,
        push: std::sync::Arc::new(nomi_server::push::NoopPush),
        shipyard: None,
    }
}

struct Api {
    router: axum::Router,
    token: String,
}

impl Api {
    async fn person(pool: &PgPool, name: &str) -> Self {
        let router = build_router(test_state(pool.clone()));
        let mut api = Api { router, token: String::new() };
        let email = format!("{name}@example.com");
        api.send("POST", "/api/auth/register", Some(json!({ "email": email, "password": "correct-password", "org": { "mode": "create", "name": name } }))).await;
        let (_, login) = api.send("POST", "/api/auth/login", Some(json!({ "email": email, "password": "correct-password" }))).await;
        api.token = login["access_token"].as_str().unwrap().to_string();
        sqlx::query("INSERT INTO user_preferences (user_id, timezone) SELECT user_id, 'Asia/Jakarta' FROM web_credentials WHERE email = $1 ON CONFLICT (user_id) DO UPDATE SET timezone = 'Asia/Jakarta'")
            .bind(&email)
            .execute(pool)
            .await
            .unwrap();
        api
    }

    async fn send(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(uri);
        if !self.token.is_empty() {
            request = request.header("authorization", format!("Bearer {}", self.token));
        }
        let body = match body {
            Some(body) => {
                request = request.header("content-type", "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let response = self.router.clone().oneshot(request.body(body).unwrap()).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned())))
    }

    async fn make(&self, routine: Value) -> Value {
        let (status, made) = self.send("POST", "/api/routines", Some(routine)).await;
        assert_eq!(status, StatusCode::CREATED, "{made}");
        made
    }

    async fn list(&self) -> Value {
        self.send("GET", "/api/routines", None).await.1
    }
}

fn weekly() -> Value {
    json!({ "name": "Unpaid invoices", "instruction": "List the invoices nobody paid yet.", "agent": "chitchat", "repeat": "weekly", "weekday": 1, "time": "06:30", "quiet": true })
}

fn in_jakarta(at: &Value) -> DateTime<chrono_tz::Tz> {
    at.as_str().unwrap().parse::<DateTime<Utc>>().unwrap().with_timezone(&chrono_tz::Asia::Jakarta)
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_routine_is_made_listed_and_opened_with_its_schedule_in_the_persons_time(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let made = ana.make(weekly()).await;

    let listed = ana.list().await;
    assert_eq!(listed["timezone"], "Asia/Jakarta");
    let routine = &listed["routines"][0];
    assert_eq!(routine["id"], made["id"]);
    assert_eq!((&routine["name"], &routine["agent"], &routine["status"]), (&json!("Unpaid invoices"), &json!("chitchat"), &json!("active")));
    assert_eq!((&routine["repeat"], &routine["weekday"], &routine["time"], &routine["quiet"]), (&json!("weekly"), &json!(1), &json!("06:30"), &json!(true)));
    assert_eq!(routine["last_run"], Value::Null);
    let next = in_jakarta(&routine["next_run_at"]);
    assert_eq!(next.format("%a %H:%M").to_string(), "Mon 06:30");
    assert!(next > Utc::now());

    let (status, opened) = ana.send("GET", &format!("/api/routines/{}", made["id"].as_str().unwrap()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(opened["routine"]["instruction"], "List the invoices nobody paid yet.");
    assert_eq!(opened["runs"], json!([]));
    let title: String = sqlx::query_scalar("SELECT title FROM sessions WHERE id = $1::uuid").bind(routine["session_id"].as_str().unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(title, "Unpaid invoices");
}

#[sqlx::test(migrations = "../../migrations")]
async fn every_repeat_lands_on_its_own_days(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let with = |extra: Value| {
        let mut routine = json!({ "name": "Sales", "instruction": "Sum up sales.", "agent": "chitchat", "time": "08:00" });
        routine.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        routine
    };
    let daily = in_jakarta(&ana.make(with(json!({ "repeat": "daily" }))).await["next_run_at"]);
    assert!(daily > Utc::now() && daily <= Utc::now() + chrono::Duration::days(1));
    let weekdays = in_jakarta(&ana.make(with(json!({ "repeat": "weekdays" }))).await["next_run_at"]);
    assert!(weekdays.weekday().number_from_monday() <= 5);
    let monthly = in_jakarta(&ana.make(with(json!({ "repeat": "monthly", "month_day": 25 }))).await["next_run_at"]);
    assert_eq!(monthly.day(), 25);
    let once = in_jakarta(&ana.make(with(json!({ "repeat": "once", "date": "2099-01-02" }))).await["next_run_at"]);
    assert_eq!(once.format("%Y-%m-%d %H:%M").to_string(), "2099-01-02 08:00");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_routine_that_makes_no_sense_is_refused_by_field(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    for (change, field) in [
        (json!({ "name": " " }), "name"),
        (json!({ "instruction": "" }), "instruction"),
        (json!({ "agent": "nobody" }), "agent"),
        (json!({ "time": "25:00" }), "time"),
        (json!({ "repeat": "hourly" }), "repeat"),
        (json!({ "weekday": 9 }), "weekday"),
        (json!({ "repeat": "monthly", "month_day": 0 }), "month_day"),
        (json!({ "repeat": "once", "date": "2020-01-01" }), "date"),
    ] {
        let mut routine = weekly();
        routine.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        let (status, body) = ana.send("POST", "/api/routines", Some(routine)).await;
        assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!(field)), "{body}");
    }
    assert_eq!(ana.list().await["routines"], json!([]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_routine_is_edited_paused_resumed_and_deleted(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let id = ana.make(weekly()).await["id"].as_str().unwrap().to_string();
    let at = format!("/api/routines/{id}");

    let mut changed = weekly();
    changed["name"] = json!("Late invoices");
    changed["repeat"] = json!("daily");
    changed["time"] = json!("09:15");
    let (status, saved) = ana.send("PUT", &at, Some(changed)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!((&saved["name"], &saved["repeat"], &saved["time"], &saved["weekday"]), (&json!("Late invoices"), &json!("daily"), &json!("09:15"), &Value::Null));

    assert_eq!(ana.send("POST", &format!("{at}/pause"), None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(ana.list().await["routines"][0]["status"], "paused");
    sqlx::query("UPDATE scheduled_jobs SET run_at = now() - interval '3 days'").execute(&pool).await.unwrap();
    assert_eq!(ana.send("POST", &format!("{at}/resume"), None).await.0, StatusCode::NO_CONTENT);
    let back = ana.list().await["routines"][0].clone();
    assert_eq!(back["status"], "active");
    assert!(in_jakarta(&back["next_run_at"]) > Utc::now(), "a resumed routine waits for its next time");

    assert_eq!(ana.send("DELETE", &at, None).await.0, StatusCode::NO_CONTENT);
    assert_eq!(ana.list().await["routines"], json!([]));
    assert_eq!(ana.send("GET", &at, None).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_test_run_is_queued_once_and_shows_in_the_history(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let id = ana.make(weekly()).await["id"].as_str().unwrap().to_string();
    let at = format!("/api/routines/{id}");

    assert_eq!(ana.send("POST", &format!("{at}/test"), None).await.0, StatusCode::ACCEPTED);
    assert_eq!(ana.send("POST", &format!("{at}/test"), None).await.0, StatusCode::CONFLICT);

    let runs = ana.send("GET", &at, None).await.1["runs"].clone();
    assert_eq!(runs.as_array().unwrap().len(), 1);
    assert_eq!((&runs[0]["trigger"], &runs[0]["status"]), (&json!("test"), &json!("queued")));
    assert_eq!(ana.list().await["routines"][0]["last_run"]["status"], "queued");
}

#[sqlx::test(migrations = "../../migrations")]
async fn nobody_reaches_someone_elses_routine(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let bo = Api::person(&pool, "bo").await;
    let at = format!("/api/routines/{}", ana.make(weekly()).await["id"].as_str().unwrap());
    for (method, uri, body) in [("GET", at.clone(), None), ("PUT", at.clone(), Some(weekly())), ("DELETE", at.clone(), None), ("POST", format!("{at}/pause"), None), ("POST", format!("{at}/resume"), None), ("POST", format!("{at}/test"), None)] {
        assert_eq!(bo.send(method, &uri, body).await.0, StatusCode::NOT_FOUND, "{method} {uri}");
    }
    assert_eq!(bo.list().await["routines"], json!([]));
    assert_eq!(ana.list().await["routines"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn work_scheduled_in_a_chat_is_a_routine_too(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    ana.make(weekly()).await;
    sqlx::query(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at, recurrence) \
         SELECT session_id, user_id, 'chitchat', 'chitchat', 'Morning news', 'Sum up the news.', '2099-01-01T01:00:00Z', 'daily' FROM scheduled_jobs LIMIT 1",
    )
    .execute(&pool)
    .await
    .unwrap();
    let routines = ana.list().await["routines"].clone();
    assert_eq!((&routines[1]["name"], &routines[1]["repeat"], &routines[1]["time"]), (&json!("Morning news"), &json!("daily"), &json!("08:00")));
    let _: Uuid = routines[1]["id"].as_str().unwrap().parse().unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_person_who_never_picked_a_zone_gets_the_one_their_browser_reports(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    sqlx::query("UPDATE user_preferences SET timezone = 'UTC'").execute(&pool).await.unwrap();
    let mut routine = weekly();
    routine["timezone"] = json!("Asia/Jakarta");
    let made = ana.make(routine.clone()).await;
    assert_eq!(in_jakarta(&made["next_run_at"]).format("%a %H:%M").to_string(), "Mon 06:30");
    assert_eq!(ana.list().await["timezone"], "Asia/Jakarta");

    routine["timezone"] = json!("America/New_York");
    ana.make(routine).await;
    assert_eq!(ana.list().await["timezone"], "Asia/Jakarta", "a zone already set stays");
}

fn day_from_now(days: i64) -> String {
    (Utc::now().with_timezone(&chrono_tz::Asia::Jakarta).date_naive() + chrono::Duration::days(days)).to_string()
}

async fn schedule(api: &Api, from: &str, to: &str) -> (StatusCode, Value) {
    api.send("GET", &format!("/api/routines/schedule?from={from}&to={to}"), None).await
}

async fn ran(pool: &PgPool, routine: &Value, status: &str, summary: &str, days_ago: i32) {
    sqlx::query("INSERT INTO routine_runs (job_id, trigger, status, summary, created_at) VALUES ($1::uuid, 'schedule', $2, $3, now() - make_interval(days => $4))")
        .bind(routine["id"].as_str().unwrap())
        .bind(status)
        .bind(summary)
        .bind(days_ago)
        .execute(pool)
        .await
        .unwrap();
}

fn daily(name: &str, time: &str) -> Value {
    json!({ "name": name, "instruction": "Sum up the sales.", "agent": "chitchat", "repeat": "daily", "time": time })
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_schedule_lists_every_planned_run_between_two_days_at_the_persons_time(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let sales = ana.make(daily("Morning sales", "06:30")).await;
    ana.make(weekly()).await;

    let (status, shown) = schedule(&ana, &day_from_now(1), &day_from_now(7)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(shown["timezone"], "Asia/Jakarta");
    let entries = shown["entries"].as_array().unwrap();
    let days: Vec<String> = entries.iter().filter(|entry| entry["routine_id"] == sales["id"]).map(|entry| in_jakarta(&entry["at"]).format("%Y-%m-%d %H:%M").to_string()).collect();
    assert_eq!(days, (1..=7).map(|day| format!("{} 06:30", day_from_now(day))).collect::<Vec<_>>());
    let invoices: Vec<&Value> = entries.iter().filter(|entry| entry["name"] == "Unpaid invoices").collect();
    assert_eq!(invoices.len(), 1);
    assert_eq!(in_jakarta(&invoices[0]["at"]).weekday(), chrono::Weekday::Mon);
    assert_eq!(invoices[0]["agent"], "chitchat");
    assert_eq!(invoices[0]["run"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_schedule_shows_what_already_ran_with_how_it_ended(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let sales = ana.make(daily("Morning sales", "06:30")).await;
    ran(&pool, &sales, "done", "Rp 1.250.000 from 9 orders.", 2).await;
    ran(&pool, &sales, "failed", "", 40).await;

    let (_, shown) = schedule(&ana, &day_from_now(-3), &day_from_now(-1)).await;
    let entries = shown["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["routine_id"], sales["id"]);
    assert_eq!(entries[0]["run"]["status"], "done");
    assert_eq!(entries[0]["run"]["summary"], "Rp 1.250.000 from 9 orders.");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_one_time_routine_stays_on_the_day_it_ran_and_can_still_be_read(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let once = ana.make(json!({ "name": "Tax reminder", "instruction": "List what I need for the tax report.", "agent": "chitchat", "repeat": "once", "date": day_from_now(2), "time": "09:00" })).await;
    ran(&pool, &once, "done", "Three documents are missing.", 1).await;
    sqlx::query("UPDATE scheduled_jobs SET status = 'completed'").execute(&pool).await.unwrap();

    let (_, shown) = schedule(&ana, &day_from_now(-2), &day_from_now(3)).await;
    assert_eq!(shown["entries"].as_array().unwrap().len(), 1);
    assert_eq!(shown["entries"][0]["name"], "Tax reminder");
    let (status, opened) = ana.send("GET", &format!("/api/routines/{}", once["id"].as_str().unwrap()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(opened["routine"]["status"], "completed");
    assert_eq!(ana.list().await["routines"], json!([]));
    let (status, _) = ana.send("POST", &format!("/api/routines/{}/test", once["id"].as_str().unwrap()), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_schedule_leaves_out_paused_work_and_other_peoples(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let bo = Api::person(&pool, "bo").await;
    let theirs = bo.make(daily("Not for Ana", "05:00")).await;
    ran(&pool, &theirs, "done", "Private.", 1).await;
    let paused = ana.make(daily("Paused one", "05:30")).await;
    ana.send("POST", &format!("/api/routines/{}/pause", paused["id"].as_str().unwrap()), None).await;
    ana.make(daily("Morning sales", "06:30")).await;

    let (_, shown) = schedule(&ana, &day_from_now(-3), &day_from_now(3)).await;
    let entries = shown["entries"].as_array().unwrap();
    assert!(entries.len() >= 3);
    assert!(entries.iter().all(|entry| entry["name"] == "Morning sales"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_schedule_refuses_days_it_cannot_show(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    for (from, to) in [("soon", "2026-12-27"), ("2026-12-27", "2026-12-21"), ("2026-01-01", "2026-12-31"), ("9999-12-01", "9999-12-31")] {
        assert_eq!(schedule(&ana, from, to).await.0, StatusCode::BAD_REQUEST, "{from} to {to}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_answered_run_is_working_again_instead_of_waiting(pool: PgPool) {
    let ana = Api::person(&pool, "ana").await;
    let made = ana.make(daily("Follow up late customers", "09:00")).await;
    let id = made["id"].as_str().unwrap().to_string();
    ran(&pool, &made, "waiting", "", 0).await;
    let session: Uuid = sqlx::query_scalar("SELECT session_id FROM scheduled_jobs").fetch_one(&pool).await.unwrap();
    let card: Uuid = sqlx::query_scalar("INSERT INTO messages (session_id, content, content_blocks) VALUES ($1, '', $2) RETURNING id")
        .bind(session)
        .bind(json!([{ "kind": "approval_request", "status": "pending" }]))
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE routine_runs SET approval_message_id = $1").bind(card).execute(&pool).await.unwrap();

    for (answer, expected) in [("pending", "waiting"), ("approved", "running"), ("denied", "running")] {
        sqlx::query("UPDATE messages SET content_blocks = jsonb_set(content_blocks, '{0,status}', to_jsonb($1::text))").bind(answer).execute(&pool).await.unwrap();
        let (_, list) = ana.send("GET", "/api/routines", None).await;
        let (_, opened) = ana.send("GET", &format!("/api/routines/{id}"), None).await;
        let (_, shown) = schedule(&ana, &day_from_now(-1), &day_from_now(0)).await;
        assert_eq!(list["routines"][0]["last_run"]["status"], expected);
        assert_eq!(opened["runs"][0]["status"], expected);
        assert_eq!(shown["entries"][0]["run"]["status"], expected);
    }
}
