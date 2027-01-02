//! Admin → Observability: what happened, newest first and a page at a time. Sandboxes' changes of
//! state, the crew's turns, builds (commands run in a project and the build step of a publish) and
//! deployments. Read only. A turn never says what the person wrote, and a reason or an output has
//! its keys and the secrets in its addresses removed.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use nomi_auth::extractor::AuthClaims;
use nomi_llm::redact::redacted;
use nomi_sandbox::redact::redact_urls;
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgRow, FromRow};
use uuid::Uuid;

use crate::app::AppState;
use crate::routes::admin_access::require_admin;

/// The admin area these pages belong to.
pub const AREA: &str = "observability";
const PAGE_SIZE: i64 = 25;
/// How much of the end of an output is shown.
const OUTPUT_CHARS: usize = 4000;
/// How much of it is read, so an address cut at the start is still recognised and cleaned.
const OUTPUT_READ_CHARS: i32 = 8000;
/// The parts of a publish that come before anything is deployed.
const BUILD_PHASES: &str = "('validate', 'build')";

type Refused = (StatusCode, &'static str);

#[derive(Deserialize)]
pub struct LogQuery {
    /// Part of a project's name or a person's email.
    pub q: Option<String>,
    /// Only this project's.
    pub project: Option<Uuid>,
    /// Only what went wrong.
    #[serde(default)]
    pub problems: bool,
    pub page: Option<i64>,
}

#[derive(Serialize)]
pub struct LogPage<T> {
    pub entries: Vec<T>,
    pub page: i64,
    pub more: bool,
}

/// `q` as an ILIKE pattern that finds it literally.
fn containing(q: Option<&str>) -> Option<String> {
    let q = q.map(str::trim).filter(|q| !q.is_empty())?;
    Some(format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")))
}

/// One page of `sql`, which takes the search as `$1`, problems only as `$2`, limit and offset as
/// `$3` and `$4`, and the one project as `$5`.
async fn page_of<T>(state: &AppState, query: &LogQuery, sql: &str) -> Result<LogPage<T>, Refused>
where
    T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
{
    let page = query.page.unwrap_or(1).clamp(1, 100_000);
    let mut entries: Vec<T> = sqlx::query_as(sql)
        .bind(containing(query.q.as_deref()))
        .bind(query.problems)
        .bind(PAGE_SIZE + 1)
        .bind((page - 1) * PAGE_SIZE)
        .bind(query.project)
        .fetch_all(&state.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "admin logs: failed to read");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to read the log")
        })?;
    let more = entries.len() as i64 > PAGE_SIZE;
    entries.truncate(PAGE_SIZE as usize);
    Ok(LogPage { entries, page, more })
}

fn clean(text: &mut Option<String>) {
    *text = text.take().map(|t| redacted(redact_urls(&t))).filter(|t| !t.trim().is_empty());
}

fn clean_output(text: &mut Option<String>) {
    clean(text);
    if let Some(t) = text {
        let extra = t.chars().count().saturating_sub(OUTPUT_CHARS);
        *t = t.chars().skip(extra).collect();
    }
}

const OWNER: &str = "LEFT JOIN web_credentials w ON w.user_id = p.user_id LEFT JOIN google_identities g ON g.user_id = p.user_id";
const FOUND: &str = "($1::text IS NULL OR p.name ILIKE $1 OR COALESCE(w.email, g.email) ILIKE $1) AND ($5::uuid IS NULL OR p.id = $5)";

#[derive(Serialize, FromRow)]
pub struct SandboxEntry {
    pub id: i64,
    pub project_id: Uuid,
    pub project_name: String,
    pub owner_email: Option<String>,
    pub provider: String,
    pub sandbox_id: Option<String>,
    pub from_state: String,
    pub state: String,
    pub attempts: i32,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/logs/sandboxes?q=&project=&problems=&page=`
pub async fn sandboxes(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<LogQuery>) -> Result<Json<LogPage<SandboxEntry>>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut page: LogPage<SandboxEntry> = page_of(
        &state,
        &query,
        &format!(
            "SELECT e.id, e.project_id, p.name AS project_name, COALESCE(w.email, g.email) AS owner_email, e.provider, e.sandbox_id, \
                    e.from_state, e.state, e.attempts, e.error, e.created_at \
             FROM sandbox_events e JOIN projects p ON p.id = e.project_id {OWNER} \
             WHERE {FOUND} AND (NOT $2 OR e.error IS NOT NULL) ORDER BY e.id DESC LIMIT $3 OFFSET $4"
        ),
    )
    .await?;
    page.entries.iter_mut().for_each(|e| clean(&mut e.error));
    Ok(Json(page))
}

#[derive(Serialize, FromRow)]
pub struct SandboxProject {
    pub project_id: Uuid,
    pub project_name: String,
    pub owner_email: Option<String>,
    pub provider: String,
    /// What its sandbox changed to last, and when.
    pub state: String,
    pub changed_at: DateTime<Utc>,
    pub entries: i64,
    pub problems: i64,
}

/// `GET /api/admin/logs/sandboxes/projects?q=&project=&problems=&page=`: each project in the sandbox
/// log once, the latest first.
pub async fn sandbox_projects(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<LogQuery>) -> Result<Json<LogPage<SandboxProject>>, Refused> {
    require_admin(&claims, AREA, "view")?;
    page_of(
        &state,
        &query,
        &format!(
            "SELECT p.id AS project_id, p.name AS project_name, COALESCE(w.email, g.email) AS owner_email, last.provider, last.state, \
                    last.created_at AS changed_at, n.entries, n.problems \
             FROM (SELECT project_id, count(*) AS entries, count(error) AS problems, max(id) AS last_id FROM sandbox_events GROUP BY project_id) n \
             JOIN sandbox_events last ON last.id = n.last_id JOIN projects p ON p.id = n.project_id {OWNER} \
             WHERE {FOUND} AND (NOT $2 OR n.problems > 0) ORDER BY n.last_id DESC LIMIT $3 OFFSET $4"
        ),
    )
    .await
    .map(Json)
}

/// A turn's own problems. Carrying on after an approval has no turn id to record, so its problems
/// are those the chat had without one while it ran.
const ITS_PROBLEMS: &str = "(x.turn_job_id = t.id OR t.lane = 'approval' AND x.turn_job_id IS NULL AND x.session_id = t.session_id \
     AND x.created_at BETWEEN t.claimed_at AND COALESCE(t.completed_at, now()))";

#[derive(Serialize, FromRow)]
pub struct TurnEntry {
    pub id: Uuid,
    /// `chat`, `build`, `background` for work one crew member handed to another, or `approval` for
    /// carrying on once the person allowed or refused something.
    pub lane: String,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub person_email: Option<String>,
    /// Who worked on it, as far as their steps are still kept.
    pub crew: Vec<String>,
    pub status: String,
    pub attempts: i32,
    pub waited_seconds: i64,
    /// None until someone picks it up.
    pub ran_seconds: Option<i64>,
    pub error: Option<String>,
    /// Why it went badly although it ended normally: `[{kind, agent, model, detail}]`.
    pub problems: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/logs/turns?q=&project=&problems=&page=`
pub async fn turns(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<LogQuery>) -> Result<Json<LogPage<TurnEntry>>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut page: LogPage<TurnEntry> = page_of(
        &state,
        &query,
        &format!(
            "SELECT t.id, t.lane, p.id AS project_id, p.name AS project_name, COALESCE(w.email, g.email) AS person_email, \
                    CASE WHEN t.member IS NOT NULL THEN ARRAY[t.member] \
                         ELSE ARRAY(SELECT DISTINCT a.agent_type FROM agent_steps a WHERE a.turn_job_id = t.id ORDER BY 1) END AS crew, \
                    t.status, t.attempts, \
                    EXTRACT(EPOCH FROM COALESCE(t.claimed_at, t.completed_at, now()) - t.created_at)::bigint AS waited_seconds, \
                    EXTRACT(EPOCH FROM COALESCE(t.completed_at, now()) - t.claimed_at)::bigint AS ran_seconds, \
                    t.error, t.created_at, \
                    (SELECT COALESCE(jsonb_agg(jsonb_build_object('kind', x.kind, 'agent', x.agent_type, 'model', x.model, 'detail', x.detail) ORDER BY x.id), '[]') \
                     FROM turn_problems x WHERE {ITS_PROBLEMS}) AS problems \
             FROM (SELECT j.id, j.session_id, j.lane::text AS lane, i.user_id, NULL::text AS member, j.status, j.attempts, j.claimed_at, j.completed_at, j.error, j.created_at \
                   FROM turn_jobs j LEFT JOIN channel_identities i ON i.id = j.sender_channel_identity_id \
                   UNION ALL \
                   SELECT d.id, d.session_id, 'background', d.user_id, d.target_agent_type, d.status, d.attempts, d.claimed_at, d.completed_at, d.error, d.created_at \
                   FROM agent_delegations d \
                   UNION ALL \
                   SELECT r.id, m.session_id, 'approval', s.user_id, NULL, r.status, r.attempts, r.claimed_at, r.completed_at, r.error, r.created_at \
                   FROM approval_resumes r JOIN messages m ON m.id = r.message_id JOIN sessions s ON s.id = m.session_id) t \
             LEFT JOIN LATERAL (SELECT q.id, q.name FROM projects q WHERE q.session_id = t.session_id \
                                  OR q.id = (SELECT c.in_project_id FROM sessions c WHERE c.id = t.session_id) \
                                  OR q.id IN (SELECT i.project_id FROM project_issues i WHERE i.session_id = t.session_id) \
                                ORDER BY COALESCE(q.session_id = t.session_id, false) DESC, q.created_at DESC LIMIT 1) p ON true \
             LEFT JOIN web_credentials w ON w.user_id = t.user_id LEFT JOIN google_identities g ON g.user_id = t.user_id \
             WHERE {FOUND} AND (NOT $2 OR t.status = 'failed' OR EXISTS (SELECT 1 FROM turn_problems x WHERE {ITS_PROBLEMS} AND x.kind <> 'retried')) ORDER BY t.created_at DESC, t.id LIMIT $3 OFFSET $4"
        ),
    )
    .await?;
    page.entries.iter_mut().for_each(|e| clean(&mut e.error));
    Ok(Json(page))
}

#[derive(Serialize, FromRow)]
pub struct BuildEntry {
    pub id: Uuid,
    /// `command` (run while working on the project) or `publish` (the build step of a publish).
    pub kind: String,
    pub project_id: Uuid,
    pub project_name: String,
    pub owner_email: Option<String>,
    pub command: Option<String>,
    /// `sandbox` or `browser` for a command, the build runner for a publish.
    pub runner: Option<String>,
    pub status: String,
    pub exit_code: Option<i32>,
    /// None for a publish that got past its build: only the whole publish is timed.
    pub seconds: Option<i64>,
    pub error: Option<String>,
    pub output: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/logs/builds?q=&project=&problems=&page=`
pub async fn builds(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<LogQuery>) -> Result<Json<LogPage<BuildEntry>>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut page: LogPage<BuildEntry> = page_of(
        &state,
        &query,
        &format!(
            "SELECT b.id, b.kind, b.project_id, p.name AS project_name, COALESCE(w.email, g.email) AS owner_email, b.command, b.runner, b.status, \
                    b.exit_code, b.seconds, b.error, b.output, b.created_at \
             FROM (SELECT r.id, 'command' AS kind, r.project_id, \
                          concat_ws(' ', r.command, (SELECT string_agg(a.value, ' ' ORDER BY a.ordinality) FROM jsonb_array_elements_text(r.args) WITH ORDINALITY a)) AS command, \
                          CASE WHEN r.ran_in_sandbox THEN 'sandbox' WHEN r.started_at IS NOT NULL THEN 'browser' END AS runner, \
                          r.status, r.exit_code, EXTRACT(EPOCH FROM COALESCE(r.finished_at, now()) - r.started_at)::bigint AS seconds, \
                          NULL::text AS error, right(r.output, {OUTPUT_READ_CHARS}) AS output, r.created_at \
                   FROM project_runs r \
                   UNION ALL \
                   SELECT u.id, 'publish', u.project_id, NULL, u.build_runner, \
                          CASE WHEN u.status = 'succeeded' OR u.status = 'failed' AND NOT x.broke THEN 'done' ELSE u.status END, NULL, \
                          CASE WHEN x.broke THEN EXTRACT(EPOCH FROM u.finished_at - u.created_at)::bigint END, \
                          CASE WHEN x.broke THEN u.error END, \
                          CASE WHEN x.broke THEN right(log_lines(u.failure -> 'tail'), {OUTPUT_READ_CHARS}) END, u.created_at \
                   FROM project_publishes u \
                   CROSS JOIN LATERAL (SELECT u.status = 'failed' AND COALESCE(u.failure ->> 'phase' IN {BUILD_PHASES}, true) AS broke) x \
                   WHERE u.rollback_of IS NULL AND u.build_runner IS DISTINCT FROM 'static') b \
             JOIN projects p ON p.id = b.project_id {OWNER} \
             WHERE {FOUND} AND (NOT $2 OR b.status IN ('failed', 'timed_out')) ORDER BY b.created_at DESC, b.id LIMIT $3 OFFSET $4"
        ),
    )
    .await?;
    for entry in &mut page.entries {
        clean(&mut entry.command);
        clean(&mut entry.error);
        clean_output(&mut entry.output);
    }
    Ok(Json(page))
}

#[derive(Serialize, FromRow)]
pub struct DeploymentEntry {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub owner_email: Option<String>,
    pub environment: String,
    pub provider: String,
    pub status: String,
    pub url: Option<String>,
    pub version: Option<i64>,
    pub rollback: bool,
    pub seconds: Option<i64>,
    pub phase: Option<String>,
    pub step: Option<String>,
    pub error: Option<String>,
    pub output: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// `GET /api/admin/logs/deployments?q=&project=&problems=&page=`
pub async fn deployments(State(state): State<AppState>, AuthClaims(claims): AuthClaims, Query(query): Query<LogQuery>) -> Result<Json<LogPage<DeploymentEntry>>, Refused> {
    require_admin(&claims, AREA, "view")?;
    let mut page: LogPage<DeploymentEntry> = page_of(
        &state,
        &query,
        &format!(
            "SELECT u.id, u.project_id, p.name AS project_name, COALESCE(w.email, g.email) AS owner_email, u.environment, u.deploy_provider AS provider, \
                    u.status, u.url, u.version, u.rollback_of IS NOT NULL AS rollback, \
                    EXTRACT(EPOCH FROM COALESCE(u.finished_at, now()) - u.created_at)::bigint AS seconds, \
                    u.failure ->> 'phase' AS phase, u.failure ->> 'step' AS step, u.error, \
                    right(concat_ws(E'\\n', log_lines(u.failure -> 'tail'), log_lines(u.failure -> 'runtime_logs')), {OUTPUT_READ_CHARS}) AS output, u.created_at \
             FROM project_publishes u JOIN projects p ON p.id = u.project_id {OWNER} \
             WHERE {FOUND} AND (NOT $2 OR u.status = 'failed') ORDER BY u.created_at DESC, u.id LIMIT $3 OFFSET $4"
        ),
    )
    .await?;
    for entry in &mut page.entries {
        clean(&mut entry.url);
        clean(&mut entry.error);
        clean_output(&mut entry.output);
    }
    Ok(Json(page))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_finds_its_own_characters() {
        assert_eq!(containing(Some(" 50%_a\\ ")).as_deref(), Some("%50\\%\\_a\\\\%"));
        assert_eq!(containing(Some("  ")), None);
    }

    #[test]
    fn an_output_keeps_its_end() {
        let mut output = Some(format!("{}é end", "x".repeat(OUTPUT_CHARS)));
        clean_output(&mut output);
        let kept = output.unwrap();
        assert!(kept.ends_with("é end") && kept.chars().count() == OUTPUT_CHARS);
    }
}
