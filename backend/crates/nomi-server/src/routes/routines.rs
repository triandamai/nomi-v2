use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use nomi_agent_core::schedule::{at_local_time, next_run, Repeat};
use nomi_auth::extractor::AuthClaims;
use nomi_turn::bootstrap::{bootstrap_identity_and_session, ensure_web_channel_identity};

use crate::app::AppState;

const NAME_LENGTH: usize = 80;
const INSTRUCTION_LENGTH: usize = 4000;
const HISTORY_LIMIT: i64 = 30;
const LOCAL_TIME: &str = "%H:%M";

const ROUTINES: &str = "SELECT j.id, j.session_id, j.label, j.prompt, j.target_agent_type, j.status, j.quiet, j.recurrence, j.recurrence_weekday, \
            j.recurrence_day_of_month, j.run_at, r.id AS run_id, r.trigger, r.status AS run_status, r.summary, r.created_at AS run_created_at, r.finished_at \
     FROM scheduled_jobs j \
     LEFT JOIN LATERAL (SELECT * FROM shown_runs r WHERE r.job_id = j.id ORDER BY r.created_at DESC LIMIT 1) r ON true \
     WHERE j.user_id = $1";
const SHOWN_RUNS: &str = "WITH shown_runs AS NOT MATERIALIZED (\
         SELECT r.id, r.job_id, r.trigger, r.summary, r.created_at, r.finished_at, \
                CASE WHEN r.status = 'waiting' AND m.content_blocks->0->>'status' IN ('approved', 'denied') THEN 'running' ELSE r.status END AS status \
         FROM routine_runs r LEFT JOIN messages m ON m.id = r.approval_message_id)";
const KEPT: &str = "j.status IN ('active', 'paused')";
const READABLE: &str = "j.status IN ('active', 'paused', 'completed')";
const LONGEST_SCHEDULE_DAYS: i64 = 42;
const YEARS_AWAY: i32 = 10;

pub enum Refused {
    Field(&'static str, &'static str),
    NotFound,
    AlreadyRunning,
    Broken(String),
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        match self {
            Refused::Field(field, error) => (StatusCode::BAD_REQUEST, Json(json!({ "field": field, "error": error }))).into_response(),
            Refused::NotFound => (StatusCode::NOT_FOUND, "routine not found").into_response(),
            Refused::AlreadyRunning => (StatusCode::CONFLICT, "a run is already going").into_response(),
            Refused::Broken(cause) => {
                tracing::error!(error = %cause, "routines request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "routines request failed").into_response()
            }
        }
    }
}

impl From<sqlx::Error> for Refused {
    fn from(e: sqlx::Error) -> Self {
        Refused::Broken(e.to_string())
    }
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Run {
    pub id: Uuid,
    pub trigger: String,
    pub status: String,
    pub summary: Option<String>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct Routine {
    pub id: Uuid,
    pub session_id: Uuid,
    pub name: String,
    pub instruction: String,
    pub agent: String,
    pub status: String,
    pub quiet: bool,
    pub repeat: String,
    pub weekday: Option<i16>,
    pub month_day: Option<i16>,
    pub date: Option<String>,
    pub time: String,
    pub next_run_at: DateTime<Utc>,
    pub last_run: Option<Run>,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    session_id: Uuid,
    label: String,
    prompt: String,
    target_agent_type: String,
    status: String,
    quiet: bool,
    recurrence: Option<String>,
    recurrence_weekday: Option<i16>,
    recurrence_day_of_month: Option<i16>,
    run_at: DateTime<Utc>,
    run_id: Option<Uuid>,
    trigger: Option<String>,
    run_status: Option<String>,
    summary: Option<String>,
    run_created_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

impl Row {
    fn last_run(&self) -> Option<Run> {
        Some(Run {
            id: self.run_id?,
            trigger: self.trigger.clone()?,
            status: self.run_status.clone()?,
            summary: self.summary.clone(),
            created_at: self.run_created_at?,
            finished_at: self.finished_at,
        })
    }

    fn shown_in(self, zone: Tz) -> Routine {
        let local = self.run_at.with_timezone(&zone);
        Routine {
            last_run: self.last_run(),
            id: self.id,
            session_id: self.session_id,
            name: self.label,
            instruction: self.prompt,
            agent: self.target_agent_type,
            status: self.status,
            quiet: self.quiet,
            date: self.recurrence.is_none().then(|| local.date_naive().to_string()),
            repeat: self.recurrence.unwrap_or_else(|| "once".into()),
            weekday: self.recurrence_weekday,
            month_day: self.recurrence_day_of_month,
            time: local.format(LOCAL_TIME).to_string(),
            next_run_at: self.run_at,
        }
    }
}

#[derive(Serialize)]
pub struct Routines {
    pub timezone: String,
    pub routines: Vec<Routine>,
}

#[derive(Serialize)]
pub struct Opened {
    pub timezone: String,
    pub routine: Routine,
    pub runs: Vec<Run>,
}

#[derive(Deserialize)]
pub struct Wanted {
    name: String,
    instruction: String,
    agent: String,
    repeat: String,
    time: String,
    weekday: Option<i16>,
    month_day: Option<i16>,
    date: Option<String>,
    #[serde(default)]
    quiet: bool,
    timezone: Option<String>,
}

struct Plan {
    name: String,
    instruction: String,
    recurrence: Option<String>,
    weekday: Option<i16>,
    month_day: Option<i16>,
    run_at: DateTime<Utc>,
}

fn written(text: &str, longest: usize, field: &'static str) -> Result<String, Refused> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Refused::Field(field, "required"));
    }
    if text.chars().count() > longest {
        return Err(Refused::Field(field, "too_long"));
    }
    Ok(text.to_string())
}

fn day_within(day: Option<i16>, allowed: std::ops::RangeInclusive<i16>, field: &'static str) -> Result<Option<i16>, Refused> {
    day.filter(|day| allowed.contains(day)).map(Some).ok_or(Refused::Field(field, "invalid"))
}

impl Wanted {
    fn planned(&self, zone: Tz, now: DateTime<Utc>) -> Result<Plan, Refused> {
        let name = written(&self.name, NAME_LENGTH, "name")?;
        let instruction = written(&self.instruction, INSTRUCTION_LENGTH, "instruction")?;
        let time = NaiveTime::parse_from_str(&self.time, LOCAL_TIME).map_err(|_| Refused::Field("time", "invalid"))?;
        if self.repeat == "once" {
            let date = self.date.as_deref().and_then(|date| date.parse::<NaiveDate>().ok()).ok_or(Refused::Field("date", "invalid"))?;
            let run_at = at_local_time(date, time, zone);
            if run_at <= now {
                return Err(Refused::Field("date", "past"));
            }
            return Ok(Plan { name, instruction, recurrence: None, weekday: None, month_day: None, run_at });
        }
        let weekday = if self.repeat == "weekly" { day_within(self.weekday, 0..=6, "weekday")? } else { None };
        let month_day = if self.repeat == "monthly" { day_within(self.month_day, 1..=31, "month_day")? } else { None };
        let repeat = Repeat::parse(&self.repeat, weekday, month_day, now.with_timezone(&zone).date_naive()).ok_or(Refused::Field("repeat", "invalid"))?;
        Ok(Plan { name, instruction, recurrence: Some(self.repeat.clone()), weekday, month_day, run_at: next_run(now, time, repeat, zone) })
    }
}

fn known_agent(state: &AppState, agent: &str) -> Result<(), Refused> {
    let registry = crate::build_agent_registry(&state.pool, state.project_storage.clone(), state.tool_catalog.clone());
    registry.find(agent).map(|_| ()).ok_or(Refused::Field("agent", "unknown"))
}

async fn zone_of(state: &AppState, person: Uuid) -> Result<Tz, Refused> {
    let mut conn = state.pool.acquire().await?;
    Ok(nomi_agent_core::scheduled_jobs::get_user_timezone(&mut conn, person).await.parse().unwrap_or(Tz::UTC))
}

async fn zone_with_browser(state: &AppState, person: Uuid, browser: Option<&str>) -> Result<Tz, Refused> {
    let saved = zone_of(state, person).await?;
    let reported = browser.and_then(|zone| zone.parse::<Tz>().ok()).filter(|zone| *zone != Tz::UTC);
    let (Tz::UTC, Some(reported)) = (saved, reported) else { return Ok(saved) };
    sqlx::query("INSERT INTO user_preferences (user_id, timezone) VALUES ($1, $2) ON CONFLICT (user_id) DO UPDATE SET timezone = EXCLUDED.timezone")
        .bind(person)
        .bind(reported.name())
        .execute(&state.pool)
        .await?;
    Ok(reported)
}

async fn find(state: &AppState, person: Uuid, id: Uuid, zone: Tz) -> Result<Routine, Refused> {
    find_among(state, person, id, zone, KEPT).await
}

async fn find_among(state: &AppState, person: Uuid, id: Uuid, zone: Tz, among: &str) -> Result<Routine, Refused> {
    let row: Option<Row> = sqlx::query_as(&format!("{SHOWN_RUNS} {ROUTINES} AND {among} AND j.id = $2")).bind(person).bind(id).fetch_optional(&state.pool).await?;
    row.map(|row| row.shown_in(zone)).ok_or(Refused::NotFound)
}

fn changed(done: sqlx::postgres::PgQueryResult) -> Result<StatusCode, Refused> {
    if done.rows_affected() == 0 { Err(Refused::NotFound) } else { Ok(StatusCode::NO_CONTENT) }
}

pub async fn list(State(state): State<AppState>, AuthClaims(claims): AuthClaims) -> Result<Json<Routines>, Refused> {
    let zone = zone_of(&state, claims.sub).await?;
    let rows: Vec<Row> = sqlx::query_as(&format!("{SHOWN_RUNS} {ROUTINES} AND {KEPT} ORDER BY j.status, j.run_at")).bind(claims.sub).fetch_all(&state.pool).await?;
    Ok(Json(Routines { timezone: zone.name().into(), routines: rows.into_iter().map(|row| row.shown_in(zone)).collect() }))
}

pub async fn open(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<Json<Opened>, Refused> {
    let zone = zone_of(&state, claims.sub).await?;
    let routine = find_among(&state, claims.sub, id, zone, READABLE).await?;
    let runs = sqlx::query_as(&format!("{SHOWN_RUNS} SELECT id, trigger, status, summary, created_at, finished_at FROM shown_runs WHERE job_id = $1 ORDER BY created_at DESC LIMIT $2"))
        .bind(id)
        .bind(HISTORY_LIMIT)
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(Opened { timezone: zone.name().into(), routine, runs }))
}

#[derive(Deserialize)]
pub struct Days {
    from: String,
    to: String,
}

impl Days {
    fn between(&self, zone: Tz, now: DateTime<Utc>) -> Result<(DateTime<Utc>, DateTime<Utc>), Refused> {
        let this_year = now.year();
        let day = |text: &str, field: &'static str| {
            text.parse::<NaiveDate>().ok().filter(|day| (day.year() - this_year).abs() <= YEARS_AWAY).ok_or(Refused::Field(field, "invalid"))
        };
        let (from, to) = (day(&self.from, "from")?, day(&self.to, "to")?);
        if !(0..LONGEST_SCHEDULE_DAYS).contains(&(to - from).num_days()) {
            return Err(Refused::Field("to", "invalid"));
        }
        let midnight = |day| at_local_time(day, NaiveTime::MIN, zone);
        Ok((midnight(from), midnight(to + Duration::days(1))))
    }
}

#[derive(Serialize)]
pub struct Entry {
    pub routine_id: Uuid,
    pub name: String,
    pub agent: String,
    pub at: DateTime<Utc>,
    pub run: Option<Run>,
}

#[derive(Serialize)]
pub struct Schedule {
    pub timezone: String,
    pub entries: Vec<Entry>,
}

#[derive(sqlx::FromRow)]
struct PastRun {
    job_id: Uuid,
    label: String,
    target_agent_type: String,
    #[sqlx(flatten)]
    run: Run,
}

impl From<PastRun> for Entry {
    fn from(past: PastRun) -> Self {
        Entry { routine_id: past.job_id, name: past.label, agent: past.target_agent_type, at: past.run.created_at, run: Some(past.run) }
    }
}

impl Routine {
    fn planned_from(&self, start: DateTime<Utc>, zone: Tz) -> impl Iterator<Item = Entry> + '_ {
        let first = self.next_run_at.with_timezone(&zone);
        let repeat = Repeat::parse(&self.repeat, self.weekday, self.month_day, first.date_naive());
        let after = move |at| repeat.map(|repeat| next_run(at, first.time(), repeat, zone));
        let begin = if self.next_run_at >= start { Some(self.next_run_at) } else { after(start - Duration::seconds(1)) };
        std::iter::successors(begin.filter(|_| self.status == "active"), move |at| after(*at)).map(|at| Entry {
            routine_id: self.id,
            name: self.name.clone(),
            agent: self.agent.clone(),
            at,
            run: None,
        })
    }
}

pub async fn schedule(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(days): Query<Days>) -> Result<Json<Schedule>, Refused> {
    let zone = zone_of(&state, claims.sub).await?;
    let now = Utc::now();
    let (start, end) = days.between(zone, now)?;
    let past: Vec<PastRun> = sqlx::query_as(&format!(
        "{SHOWN_RUNS} SELECT r.job_id, j.label, j.target_agent_type, r.id, r.trigger, r.status, r.summary, r.created_at, r.finished_at \
         FROM shown_runs r JOIN scheduled_jobs j ON j.id = r.job_id \
         WHERE j.user_id = $1 AND {READABLE} AND r.created_at >= $2 AND r.created_at < $3"
    ))
    .bind(claims.sub)
    .bind(start)
    .bind(end)
    .fetch_all(&state.pool)
    .await?;
    let rows: Vec<Row> = sqlx::query_as(&format!("{SHOWN_RUNS} {ROUTINES} AND {KEPT}")).bind(claims.sub).fetch_all(&state.pool).await?;
    let routines: Vec<Routine> = rows.into_iter().map(|row| row.shown_in(zone)).collect();

    let planned = routines.iter().flat_map(|routine| routine.planned_from(start.max(now), zone).take_while(|entry| entry.at < end));
    let mut entries: Vec<Entry> = past.into_iter().map(Entry::from).chain(planned).collect();
    entries.sort_by_key(|entry| entry.at);
    Ok(Json(Schedule { timezone: zone.name().into(), entries }))
}

pub async fn create(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Json(wanted): Json<Wanted>) -> Result<(StatusCode, Json<Routine>), Refused> {
    let zone = zone_with_browser(&state, claims.sub, wanted.timezone.as_deref()).await?;
    let plan = wanted.planned(zone, Utc::now())?;
    known_agent(&state, &wanted.agent)?;
    ensure_web_channel_identity(&state.pool, claims.sub).await?;
    let chat = bootstrap_identity_and_session(&state.pool, "web", "dm", &Uuid::new_v4().to_string(), &claims.sub.to_string(), Some(claims.active_org_id))
        .await
        .map_err(|e| Refused::Broken(e.to_string()))?
        .session_id;
    sqlx::query("UPDATE sessions SET title = $1 WHERE id = $2").bind(&plan.name).bind(chat).execute(&state.pool).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO scheduled_jobs (session_id, user_id, created_by_agent_type, target_agent_type, label, prompt, run_at, recurrence, recurrence_weekday, recurrence_day_of_month, quiet) \
         VALUES ($1, $2, 'user', $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(chat)
    .bind(claims.sub)
    .bind(&wanted.agent)
    .bind(&plan.name)
    .bind(&plan.instruction)
    .bind(plan.run_at)
    .bind(&plan.recurrence)
    .bind(plan.weekday)
    .bind(plan.month_day)
    .bind(wanted.quiet)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(find(&state, claims.sub, id, zone).await?)))
}

pub async fn edit(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>, Json(wanted): Json<Wanted>) -> Result<Json<Routine>, Refused> {
    let zone = zone_with_browser(&state, claims.sub, wanted.timezone.as_deref()).await?;
    find(&state, claims.sub, id, zone).await?;
    let plan = wanted.planned(zone, Utc::now())?;
    known_agent(&state, &wanted.agent)?;
    sqlx::query(
        "UPDATE scheduled_jobs SET target_agent_type = $3, label = $4, prompt = $5, run_at = $6, recurrence = $7, recurrence_weekday = $8, recurrence_day_of_month = $9, quiet = $10 \
         WHERE id = $1 AND user_id = $2 AND status IN ('active', 'paused')",
    )
    .bind(id)
    .bind(claims.sub)
    .bind(&wanted.agent)
    .bind(&plan.name)
    .bind(&plan.instruction)
    .bind(plan.run_at)
    .bind(&plan.recurrence)
    .bind(plan.weekday)
    .bind(plan.month_day)
    .bind(wanted.quiet)
    .execute(&state.pool)
    .await?;
    Ok(Json(find(&state, claims.sub, id, zone).await?))
}

pub async fn pause(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, Refused> {
    changed(sqlx::query("UPDATE scheduled_jobs SET status = 'paused' WHERE id = $1 AND user_id = $2 AND status IN ('active', 'paused')").bind(id).bind(claims.sub).execute(&state.pool).await?)
}

pub async fn resume(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, Refused> {
    let zone = zone_of(&state, claims.sub).await?;
    let routine = find(&state, claims.sub, id, zone).await?;
    let now = Utc::now();
    let planned = routine.next_run_at.with_timezone(&zone);
    let next = match Repeat::parse(&routine.repeat, routine.weekday, routine.month_day, planned.date_naive()) {
        _ if routine.next_run_at > now => routine.next_run_at,
        Some(repeat) => next_run(now, planned.time(), repeat, zone),
        None => return Err(Refused::Field("date", "past")),
    };
    changed(sqlx::query("UPDATE scheduled_jobs SET status = 'active', run_at = $3 WHERE id = $1 AND user_id = $2").bind(id).bind(claims.sub).bind(next).execute(&state.pool).await?)
}

pub async fn delete(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, Refused> {
    changed(
        sqlx::query("UPDATE scheduled_jobs SET status = 'cancelled', cancelled_at = now() WHERE id = $1 AND user_id = $2 AND status IN ('active', 'paused')")
            .bind(id)
            .bind(claims.sub)
            .execute(&state.pool)
            .await?,
    )
}

pub async fn test(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Path(id): Path<Uuid>) -> Result<StatusCode, Refused> {
    let zone = zone_of(&state, claims.sub).await?;
    find(&state, claims.sub, id, zone).await?;
    let queued = sqlx::query(
        "INSERT INTO routine_runs (job_id, trigger, status) SELECT $1, 'test', 'queued' \
         WHERE NOT EXISTS (SELECT 1 FROM routine_runs WHERE job_id = $1 AND status IN ('queued', 'running'))",
    )
    .bind(id)
    .execute(&state.pool)
    .await?;
    if queued.rows_affected() == 0 {
        return Err(Refused::AlreadyRunning);
    }
    sqlx::query("SELECT pg_notify('routine_runs_channel', $1)").bind(id.to_string()).execute(&state.pool).await?;
    Ok(StatusCode::ACCEPTED)
}
