use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;

const MAX_BODY_BYTES: usize = 16 * 1024;
const MAX_BATCH_EVENTS: usize = 30;
const MAX_EVENTS_PER_MINUTE: i64 = 120;
const MAX_PROP_VALUE_LEN: usize = 64;
const MAX_PROP_KEYS: usize = 12;

const ALLOWED_EVENTS: &[(&str, &str)] = &[
    ("home", "home.view"),
    ("home", "home.composer_submit"),
    ("home", "home.starter_click"),
    ("home", "home.community_click"),
    ("home", "home.continue_click"),
    ("home", "home.mention_select"),
    ("home", "home.palette_open"),
    ("home", "home.palette_select"),
    ("home", "home.workspace_switch"),
    ("home", "home.drawer_open"),
    ("home", "home.custom_crew_step"),
    ("chat", "chat.open"),
    ("chat", "chat.send"),
    ("chat", "chat.stream_stop"),
    ("chat", "chat.reply_action"),
    ("chat", "chat.followup_click"),
    ("chat", "chat.group_add_crew"),
    ("chat", "chat.attachment_issue"),
    ("chat", "chat.made_file_action"),
    ("chat", "chat.share_action"),
    ("chat", "chat.error_recovery"),
];

const ALLOWED_PROP_KEYS: &[&str] = &[
    "action",
    "agent",
    "agent_kind",
    "diagnostic",
    "elapsed_bucket",
    "ext",
    "file_count",
    "files_open",
    "group",
    "has_active_threads",
    "has_files",
    "has_mention",
    "kind",
    "len_bucket",
    "mask",
    "members_after",
    "mode",
    "model_changed",
    "offline_queued",
    "position",
    "reasoning",
    "resolution",
    "scope",
    "source",
    "stack",
    "starter_key",
    "step",
    "style",
    "target_kind",
    "theme",
    "thread_kind",
    "trigger",
    "used_template",
    "used_voice",
    "zero_results",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticsRange {
    Days7,
    Days30,
    Days90,
}

impl AnalyticsRange {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.unwrap_or("30d").trim() {
            "7d" => Self::Days7,
            "90d" => Self::Days90,
            _ => Self::Days30,
        }
    }

    pub fn days(self) -> i64 {
        match self {
            Self::Days7 => 7,
            Self::Days30 => 30,
            Self::Days90 => 90,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Days7 => "7d",
            Self::Days30 => "30d",
            Self::Days90 => "90d",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportFilter {
    All,
    Desktop,
    Tablet,
    Mobile,
}

impl ViewportFilter {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.unwrap_or("all").trim() {
            "desktop" => Self::Desktop,
            "tablet" => Self::Tablet,
            "mobile" => Self::Mobile,
            _ => Self::All,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Desktop => "desktop",
            Self::Tablet => "tablet",
            Self::Mobile => "mobile",
        }
    }

    pub fn as_db_opt(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Desktop => Some("desktop"),
            Self::Tablet => Some("tablet"),
            Self::Mobile => Some("mobile"),
        }
    }
}

#[derive(Deserialize)]
pub struct AnalyticsQuery {
    pub range: Option<String>,
    pub viewport: Option<String>,
}

#[derive(Deserialize)]
pub struct ExportQuery {
    pub section: Option<String>,
    pub range: Option<String>,
    pub viewport: Option<String>,
}

#[derive(Deserialize)]
pub struct IngestBatch {
    pub events: Vec<IncomingEvent>,
}

#[derive(Deserialize)]
pub struct IncomingEvent {
    pub surface: String,
    pub event_name: String,
    pub viewport: String,
    #[serde(default)]
    pub session_id: Option<Uuid>,
    #[serde(default)]
    pub org_id: Option<Uuid>,
    #[serde(default)]
    pub props: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct OverviewResponse {
    pub range: String,
    pub viewport: String,
    pub kpis: OverviewKpis,
    pub daily: Vec<DailyPoint>,
    pub funnel: Vec<FunnelStep>,
}

#[derive(Debug, Serialize)]
pub struct OverviewKpis {
    pub dau: i64,
    pub wau: i64,
    pub mau: i64,
    pub stickiness_pct: f64,
    pub home_to_prompt_pct: f64,
    pub reply_completion_pct: f64,
    pub positive_feedback_pct: Option<f64>,
    pub total_prompts: i64,
    pub total_replies: i64,
    pub shares_created: i64,
    pub shared_views: i64,
}

#[derive(Debug, Serialize)]
pub struct DailyPoint {
    pub date: String,
    pub active_users: i64,
    pub prompts: i64,
    pub replies: i64,
    pub errors: i64,
}

#[derive(Debug, Serialize)]
pub struct FunnelStep {
    pub step: String,
    pub users: i64,
    pub pct: f64,
}

#[derive(Debug, Serialize)]
pub struct HomeAnalyticsResponse {
    pub range: String,
    pub viewport: String,
    pub entry_points: Vec<NamedShare>,
    pub composer_modes: Vec<NamedShare>,
    pub top_starters: Vec<StarterStat>,
    pub community_actions: Vec<NamedShare>,
    pub palette: PaletteStats,
    pub custom_crew_funnel: CustomCrewFunnel,
    pub viewport_split: Vec<ViewportSplitRow>,
}

#[derive(Debug, Serialize)]
pub struct NamedShare {
    pub key: String,
    pub count: i64,
    pub share_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct StarterStat {
    pub starter_key: String,
    pub agent: String,
    pub clicks: i64,
}

#[derive(Debug, Serialize)]
pub struct PaletteStats {
    pub opens: i64,
    pub selections: i64,
    pub zero_result_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct CustomCrewFunnel {
    pub opened: i64,
    pub step1_done: i64,
    pub created: i64,
    pub abandoned_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct ViewportSplitRow {
    pub viewport: String,
    pub visits: i64,
    pub submits: i64,
}

#[derive(Debug, Serialize)]
pub struct ChatAnalyticsResponse {
    pub range: String,
    pub viewport: String,
    pub thread_mix: ThreadMix,
    pub crew_leaderboard: Vec<CrewStat>,
    pub feature_adoption: FeatureAdoption,
    pub feedback_reasons: Vec<NamedShare>,
    pub attachment_issues: Vec<AttachmentIssueRow>,
    pub shares: ShareStats,
}

#[derive(Debug, Serialize)]
pub struct ThreadMix {
    pub dm_sessions: i64,
    pub group_sessions: i64,
    pub project_sessions: i64,
    pub avg_turns_per_session: f64,
}

#[derive(Debug, Serialize)]
pub struct CrewStat {
    pub agent_type: String,
    pub name: String,
    pub is_custom: bool,
    pub turns: i64,
    pub unique_users: i64,
    pub group_turns: i64,
    pub positive_pct: Option<f64>,
    pub stop_pct: f64,
    pub error_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct FeatureAdoption {
    pub mentions: i64,
    pub voice_sends: i64,
    pub attachments: i64,
    pub vision_switches: i64,
    pub made_files_ready: i64,
    pub made_files_downloaded: i64,
    pub plans_started: i64,
    pub approvals_approved: i64,
    pub approvals_denied: i64,
    pub regenerates: i64,
    pub model_switches: i64,
}

#[derive(Debug, Serialize)]
pub struct AttachmentIssueRow {
    pub diagnostic: String,
    pub count: i64,
    pub recovered_count: i64,
}

#[derive(Debug, Serialize)]
pub struct ShareStats {
    pub created: i64,
    pub masked_pct: f64,
    pub files_open_pct: f64,
    pub total_views: i64,
    pub open_reports: i64,
}

pub fn is_allowed_event(surface: &str, event_name: &str) -> bool {
    ALLOWED_EVENTS
        .iter()
        .any(|(s, e)| *s == surface && *e == event_name)
}

pub fn is_allowed_viewport(viewport: &str) -> bool {
    matches!(viewport, "desktop" | "tablet" | "mobile")
}

pub fn sanitize_props(raw: Option<Value>) -> Value {
    let Some(Value::Object(obj)) = raw else {
        return Value::Object(Map::new());
    };
    let mut clean = Map::new();
    for (k, v) in obj {
        if clean.len() >= MAX_PROP_KEYS {
            break;
        }
        if !ALLOWED_PROP_KEYS.contains(&k.as_str()) {
            continue;
        }
        match v {
            Value::Bool(b) => {
                clean.insert(k, Value::Bool(b));
            }
            Value::Number(n) => {
                clean.insert(k, Value::Number(n));
            }
            Value::String(s) => {
                let trimmed = s.trim();
                if !trimmed.is_empty() && trimmed.chars().count() <= MAX_PROP_VALUE_LEN {
                    clean.insert(k, Value::String(trimmed.to_string()));
                }
            }
            _ => {}
        }
    }
    Value::Object(clean)
}

pub fn pct(part: i64, total: i64) -> f64 {
    if total <= 0 {
        return 0.0;
    }
    ((part as f64 / total as f64) * 1000.0).round() / 10.0
}

pub fn with_shares(rows: Vec<(String, i64)>) -> Vec<NamedShare> {
    let total: i64 = rows.iter().map(|(_, c)| *c).sum();
    rows.into_iter()
        .map(|(key, count)| NamedShare {
            key,
            count,
            share_pct: pct(count, total),
        })
        .collect()
}

pub fn csv_escape(field: &str) -> String {
    let neutralized = match field.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{field}"),
        _ => field.to_string(),
    };
    if neutralized.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}

fn csv_row(cells: &[String]) -> String {
    cells.iter().map(|c| csv_escape(c)).collect::<Vec<_>>().join(",")
}

fn display_agent_name(agent_type: &str) -> String {
    match agent_type {
        "chitchat" => "Nomi".to_string(),
        "coding" => "Koda".to_string(),
        "money" => "Dana".to_string(),
        "design" => "Sora".to_string(),
        "planning" => "Rena".to_string(),
        "reminders" => "Kala".to_string(),
        "files" => "Maya".to_string(),
        "health" => "Sari".to_string(),
        "workspace" => "Tara".to_string(),
        other => other.to_string(),
    }
}

pub async fn ingest_events(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    body: Bytes,
) -> Result<StatusCode, (StatusCode, &'static str)> {
    if body.is_empty() || body.len() > MAX_BODY_BYTES {
        return Err((StatusCode::BAD_REQUEST, "invalid_payload_size"));
    }
    let batch: IngestBatch =
        serde_json::from_slice(&body).map_err(|_| (StatusCode::BAD_REQUEST, "invalid_json"))?;
    if batch.events.is_empty() || batch.events.len() > MAX_BATCH_EVENTS {
        return Err((StatusCode::BAD_REQUEST, "invalid_batch_size"));
    }

    let recent: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM product_events WHERE user_id = $1 AND created_at > now() - interval '1 minute'",
    )
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to check analytics rate limit");
        (StatusCode::INTERNAL_SERVER_ERROR, "analytics_rate_check_failed")
    })?;

    if recent >= MAX_EVENTS_PER_MINUTE {
        return Err((StatusCode::TOO_MANY_REQUESTS, "rate_limited"));
    }

    let remaining = (MAX_EVENTS_PER_MINUTE - recent).max(0) as usize;
    let mut surfaces: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut viewports: Vec<String> = Vec::new();
    let mut sessions: Vec<Option<Uuid>> = Vec::new();
    let mut orgs: Vec<Option<Uuid>> = Vec::new();
    let mut props: Vec<Value> = Vec::new();

    for ev in batch.events.into_iter().take(remaining) {
        if !is_allowed_event(&ev.surface, &ev.event_name) || !is_allowed_viewport(&ev.viewport) {
            continue;
        }
        surfaces.push(ev.surface);
        names.push(ev.event_name);
        viewports.push(ev.viewport);
        sessions.push(ev.session_id);
        orgs.push(ev.org_id);
        props.push(sanitize_props(ev.props));
    }

    if surfaces.is_empty() {
        return Ok(StatusCode::NO_CONTENT);
    }

    sqlx::query(
        "INSERT INTO product_events (user_id, org_id, session_id, surface, event_name, viewport, props) \
         SELECT $1, o.id, t.session_id, t.surface, t.event_name, t.viewport, t.props \
         FROM UNNEST($2::uuid[], $3::uuid[], $4::text[], $5::text[], $6::text[], $7::jsonb[]) \
             AS t(org_id, session_id, surface, event_name, viewport, props) \
         LEFT JOIN organizations o ON o.id = t.org_id",
    )
    .bind(claims.sub)
    .bind(&orgs)
    .bind(&sessions)
    .bind(&surfaces)
    .bind(&names)
    .bind(&viewports)
    .bind(&props)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "failed to insert product events");
        (StatusCode::INTERNAL_SERVER_ERROR, "analytics_insert_failed")
    })?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn load_overview(
    pool: &PgPool,
    range: AnalyticsRange,
    viewport: ViewportFilter,
) -> Result<OverviewResponse, sqlx::Error> {
    let now = Utc::now();
    let since = now - Duration::days(range.days());
    let vp = viewport.as_db_opt();

    let (dau, wau, mau): (i64, i64, i64) = sqlx::query_as(
        "WITH active AS ( \
            SELECT s.user_id, m.created_at FROM messages m \
            JOIN sessions s ON s.id = m.session_id \
            WHERE m.sender_channel_identity_id IS NOT NULL AND s.user_id IS NOT NULL AND m.created_at >= now() - interval '30 days' \
            UNION ALL \
            SELECT user_id, created_at FROM product_events \
            WHERE created_at >= now() - interval '30 days' AND ($1::text IS NULL OR viewport = $1) \
         ) \
         SELECT \
            COUNT(DISTINCT user_id) FILTER (WHERE created_at >= now() - interval '1 day'), \
            COUNT(DISTINCT user_id) FILTER (WHERE created_at >= now() - interval '7 days'), \
            COUNT(DISTINCT user_id) \
         FROM active",
    )
    .bind(vp)
    .fetch_one(pool)
    .await?;

    let (total_prompts, total_replies): (i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE sender_channel_identity_id IS NOT NULL), \
            COUNT(*) FILTER (WHERE sender_channel_identity_id IS NULL AND NOT is_notice) \
         FROM messages WHERE created_at >= $1",
    )
    .bind(since)
    .fetch_one(pool)
    .await?;

    let (fb_up, fb_total): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE rating = 'up'), COUNT(*) FROM message_feedback WHERE created_at >= $1",
    )
    .bind(since)
    .fetch_one(pool)
    .await?;

    let (shares_created, shared_views): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(views), 0)::bigint FROM chat_shares WHERE created_at >= $1",
    )
    .bind(since)
    .fetch_one(pool)
    .await?;

    let (home_visitors, prompt_senders, reply_receivers, returned_d7): (i64, i64, i64, i64) =
        sqlx::query_as(
            "WITH hv AS ( \
                SELECT DISTINCT user_id FROM product_events \
                WHERE event_name = 'home.view' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2) \
                UNION \
                SELECT user_id FROM user_home_visits WHERE seen_at >= $1 \
             ), \
             ps AS ( \
                SELECT DISTINCT s.user_id FROM messages m \
                JOIN sessions s ON s.id = m.session_id \
                WHERE m.sender_channel_identity_id IS NOT NULL AND s.user_id IS NOT NULL AND m.created_at >= $1 \
             ), \
             rr AS ( \
                SELECT DISTINCT s.user_id FROM messages m \
                JOIN sessions s ON s.id = m.session_id \
                WHERE m.sender_channel_identity_id IS NULL AND NOT m.is_notice AND s.user_id IS NOT NULL AND m.created_at >= $1 \
             ), \
             ret AS ( \
                SELECT s.user_id FROM messages m \
                JOIN sessions s ON s.id = m.session_id \
                WHERE m.sender_channel_identity_id IS NOT NULL AND s.user_id IS NOT NULL AND m.created_at >= $1 \
                GROUP BY s.user_id \
                HAVING COUNT(DISTINCT date_trunc('day', m.created_at)) >= 2 \
             ) \
             SELECT \
                (SELECT COUNT(*) FROM hv), \
                (SELECT COUNT(*) FROM ps), \
                (SELECT COUNT(*) FROM rr), \
                (SELECT COUNT(*) FROM ret)",
        )
        .bind(since)
        .bind(vp)
        .fetch_one(pool)
        .await?;

    let daily_rows: Vec<(String, i64, i64, i64, i64)> = sqlx::query_as(
        "WITH days AS ( \
            SELECT generate_series( \
                date_trunc('day', now() AT TIME ZONE 'UTC') - (($1::int - 1) || ' days')::interval, \
                date_trunc('day', now() AT TIME ZONE 'UTC'), \
                '1 day'::interval \
            )::date AS d \
         ), \
         msg_day AS ( \
            SELECT (m.created_at AT TIME ZONE 'UTC')::date AS d, \
                COUNT(DISTINCT s.user_id) FILTER (WHERE m.sender_channel_identity_id IS NOT NULL) AS users, \
                COUNT(*) FILTER (WHERE m.sender_channel_identity_id IS NOT NULL) AS prompts, \
                COUNT(*) FILTER (WHERE m.sender_channel_identity_id IS NULL AND NOT m.is_notice) AS replies \
            FROM messages m \
            JOIN sessions s ON s.id = m.session_id \
            WHERE m.created_at >= $2 \
            GROUP BY 1 \
         ), \
         ev_day AS ( \
            SELECT (created_at AT TIME ZONE 'UTC')::date AS d, COUNT(DISTINCT user_id) AS users \
            FROM product_events \
            WHERE created_at >= $2 AND ($3::text IS NULL OR viewport = $3) \
            GROUP BY 1 \
         ), \
         err_day AS ( \
            SELECT (created_at AT TIME ZONE 'UTC')::date AS d, COUNT(*) AS errs \
            FROM agent_events \
            WHERE created_at >= $2 AND COALESCE((payload->>'is_error')::boolean, false) \
            GROUP BY 1 \
         ) \
         SELECT \
            to_char(days.d, 'YYYY-MM-DD'), \
            GREATEST(COALESCE(msg_day.users, 0), COALESCE(ev_day.users, 0))::bigint, \
            COALESCE(msg_day.prompts, 0)::bigint, \
            COALESCE(msg_day.replies, 0)::bigint, \
            COALESCE(err_day.errs, 0)::bigint \
         FROM days \
         LEFT JOIN msg_day ON msg_day.d = days.d \
         LEFT JOIN ev_day ON ev_day.d = days.d \
         LEFT JOIN err_day ON err_day.d = days.d \
         ORDER BY days.d ASC",
    )
    .bind(range.days() as i32)
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let funnel_base = home_visitors.max(prompt_senders);
    let funnel = vec![
        FunnelStep {
            step: "home_visit".to_string(),
            users: funnel_base,
            pct: if funnel_base > 0 { 100.0 } else { 0.0 },
        },
        FunnelStep {
            step: "prompt_sent".to_string(),
            users: prompt_senders,
            pct: pct(prompt_senders, funnel_base),
        },
        FunnelStep {
            step: "reply_completed".to_string(),
            users: reply_receivers,
            pct: pct(reply_receivers, funnel_base),
        },
        FunnelStep {
            step: "returned_d7".to_string(),
            users: returned_d7,
            pct: pct(returned_d7, funnel_base),
        },
    ];

    let daily = daily_rows
        .into_iter()
        .map(|(date, active_users, prompts, replies, errors)| DailyPoint {
            date,
            active_users,
            prompts,
            replies,
            errors,
        })
        .collect();

    Ok(OverviewResponse {
        range: range.as_str().to_string(),
        viewport: viewport.as_str().to_string(),
        kpis: OverviewKpis {
            dau,
            wau,
            mau,
            stickiness_pct: pct(dau, mau),
            home_to_prompt_pct: pct(prompt_senders, funnel_base),
            reply_completion_pct: pct(total_replies.min(total_prompts), total_prompts),
            positive_feedback_pct: if fb_total > 0 {
                Some(pct(fb_up, fb_total))
            } else {
                None
            },
            total_prompts,
            total_replies,
            shares_created,
            shared_views,
        },
        daily,
        funnel,
    })
}

pub async fn load_home(
    pool: &PgPool,
    range: AnalyticsRange,
    viewport: ViewportFilter,
) -> Result<HomeAnalyticsResponse, sqlx::Error> {
    let since = Utc::now() - Duration::days(range.days());
    let vp = viewport.as_db_opt();

    let entry_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT source_key, COUNT(*) FROM ( \
            SELECT CASE event_name \
                WHEN 'home.composer_submit' THEN 'composer' \
                WHEN 'home.starter_click' THEN 'starter' \
                WHEN 'home.community_click' THEN 'community' \
                WHEN 'home.continue_click' THEN 'continue' \
                ELSE 'other' \
            END AS source_key \
            FROM product_events \
            WHERE surface = 'home' \
              AND event_name IN ('home.composer_submit', 'home.starter_click', 'home.community_click', 'home.continue_click') \
              AND created_at >= $1 \
              AND ($2::text IS NULL OR viewport = $2) \
         ) t GROUP BY source_key ORDER BY COUNT(*) DESC, source_key ASC",
    )
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let mode_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(NULLIF(props->>'mode', ''), 'chat') AS mode_key, COUNT(*) \
         FROM product_events \
         WHERE event_name = 'home.composer_submit' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2) \
         GROUP BY 1 ORDER BY 2 DESC, 1 ASC",
    )
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let starter_rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT COALESCE(NULLIF(props->>'starter_key', ''), 'unknown'), \
                COALESCE(NULLIF(props->>'agent', ''), 'nomi'), \
                COUNT(*) \
         FROM product_events \
         WHERE event_name = 'home.starter_click' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2) \
         GROUP BY 1, 2 ORDER BY 3 DESC, 1 ASC LIMIT 12",
    )
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let community_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(NULLIF(props->>'action', ''), 'preview'), COUNT(*) \
         FROM product_events \
         WHERE event_name = 'home.community_click' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2) \
         GROUP BY 1 ORDER BY 2 DESC, 1 ASC",
    )
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let (palette_opens, palette_selections, palette_zero): (i64, i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE event_name = 'home.palette_open'), \
            COUNT(*) FILTER (WHERE event_name = 'home.palette_select' AND NOT COALESCE((props->>'zero_results')::boolean, false)), \
            COUNT(*) FILTER (WHERE event_name = 'home.palette_select' AND COALESCE((props->>'zero_results')::boolean, false)) \
         FROM product_events \
         WHERE event_name IN ('home.palette_open', 'home.palette_select') \
           AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2)",
    )
    .bind(since)
    .bind(vp)
    .fetch_one(pool)
    .await?;

    let (crew_opened, crew_step1, crew_created_ev, crew_abandoned): (i64, i64, i64, i64) =
        sqlx::query_as(
            "SELECT \
                COUNT(*) FILTER (WHERE props->>'step' = 'open'), \
                COUNT(*) FILTER (WHERE props->>'step' = 'step1_done'), \
                COUNT(*) FILTER (WHERE props->>'step' = 'created'), \
                COUNT(*) FILTER (WHERE props->>'step' = 'abandoned') \
             FROM product_events \
             WHERE event_name = 'home.custom_crew_step' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2)",
        )
        .bind(since)
        .bind(vp)
        .fetch_one(pool)
        .await?;

    let crew_created_db: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM dynamic_agents WHERE created_at >= $1")
            .bind(since)
            .fetch_one(pool)
            .await?;

    let crew_created = crew_created_ev.max(crew_created_db);
    let crew_opened_base = crew_opened.max(crew_step1).max(crew_created);

    let vp_rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT viewport, \
                COUNT(*) FILTER (WHERE event_name = 'home.view'), \
                COUNT(*) FILTER (WHERE event_name = 'home.composer_submit') \
         FROM product_events \
         WHERE surface = 'home' AND created_at >= $1 \
         GROUP BY viewport ORDER BY 2 DESC, 1 ASC",
    )
    .bind(since)
    .fetch_all(pool)
    .await?;

    Ok(HomeAnalyticsResponse {
        range: range.as_str().to_string(),
        viewport: viewport.as_str().to_string(),
        entry_points: with_shares(entry_rows),
        composer_modes: with_shares(mode_rows),
        top_starters: starter_rows
            .into_iter()
            .map(|(starter_key, agent, clicks)| StarterStat {
                starter_key,
                agent,
                clicks,
            })
            .collect(),
        community_actions: with_shares(community_rows),
        palette: PaletteStats {
            opens: palette_opens,
            selections: palette_selections,
            zero_result_pct: pct(palette_zero, palette_selections + palette_zero),
        },
        custom_crew_funnel: CustomCrewFunnel {
            opened: crew_opened_base,
            step1_done: crew_step1.max(crew_created),
            created: crew_created,
            abandoned_pct: if crew_abandoned > 0 {
                pct(crew_abandoned, crew_opened_base)
            } else {
                pct((crew_opened_base - crew_created).max(0), crew_opened_base)
            },
        },
        viewport_split: vp_rows
            .into_iter()
            .map(|(viewport, visits, submits)| ViewportSplitRow {
                viewport,
                visits,
                submits,
            })
            .collect(),
    })
}

pub async fn load_chat(
    pool: &PgPool,
    range: AnalyticsRange,
    viewport: ViewportFilter,
) -> Result<ChatAnalyticsResponse, sqlx::Error> {
    let since = Utc::now() - Duration::days(range.days());
    let vp = viewport.as_db_opt();

    let (dm_sessions, group_sessions, project_sessions, avg_turns): (i64, i64, i64, f64) =
        sqlx::query_as(
            "WITH active_sessions AS ( \
                SELECT s.id, \
                    (EXISTS (SELECT 1 FROM projects p WHERE p.session_id = s.id) OR s.in_project_id IS NOT NULL) AS is_project, \
                    COUNT(DISTINCT ae.agent_type) FILTER (WHERE ae.event_type = 'AgentReplied') AS crew_count, \
                    COUNT(m.id) FILTER (WHERE m.sender_channel_identity_id IS NOT NULL) AS user_turns \
                FROM sessions s \
                LEFT JOIN messages m ON m.session_id = s.id AND m.created_at >= $1 \
                LEFT JOIN agent_events ae ON ae.session_id = s.id AND ae.created_at >= $1 \
                WHERE s.created_at >= $1 OR m.id IS NOT NULL \
                GROUP BY s.id \
                HAVING COUNT(m.id) > 0 \
             ) \
             SELECT \
                COUNT(*) FILTER (WHERE NOT is_project AND crew_count <= 1), \
                COUNT(*) FILTER (WHERE NOT is_project AND crew_count >= 2), \
                COUNT(*) FILTER (WHERE is_project), \
                COALESCE(ROUND(AVG(user_turns)::numeric, 1)::double precision, 0.0) \
             FROM active_sessions",
        )
        .bind(since)
        .fetch_one(pool)
        .await?;

    let crew_rows: Vec<(String, i64, i64, i64, i64)> = sqlx::query_as(
        "WITH multi_sessions AS ( \
            SELECT session_id FROM agent_events \
            WHERE event_type = 'AgentReplied' AND created_at >= $1 AND agent_type IS NOT NULL \
            GROUP BY session_id HAVING COUNT(DISTINCT agent_type) >= 2 \
         ) \
         SELECT \
            ae.agent_type, \
            COUNT(*) FILTER (WHERE ae.event_type = 'AgentReplied') AS turns, \
            COUNT(DISTINCT s.user_id) FILTER (WHERE ae.event_type = 'AgentReplied') AS users, \
            COUNT(*) FILTER (WHERE ae.event_type = 'AgentReplied' AND ae.session_id IN (SELECT session_id FROM multi_sessions)) AS group_turns, \
            COUNT(*) FILTER (WHERE COALESCE((ae.payload->>'is_error')::boolean, false)) AS errs \
         FROM agent_events ae \
         LEFT JOIN sessions s ON s.id = ae.session_id \
         WHERE ae.created_at >= $1 AND ae.agent_type IS NOT NULL \
         GROUP BY ae.agent_type \
         HAVING COUNT(*) FILTER (WHERE ae.event_type = 'AgentReplied') > 0 \
         ORDER BY turns DESC, ae.agent_type ASC",
    )
    .bind(since)
    .fetch_all(pool)
    .await?;

    let stop_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(agent_type, 'all'), COUNT(*) FROM agent_stop_requests WHERE requested_at >= $1 GROUP BY 1",
    )
    .bind(since)
    .fetch_all(pool)
    .await?;
    let stops_map: HashMap<String, i64> = stop_rows.into_iter().collect();

    let custom_rows: Vec<(String, String)> =
        sqlx::query_as("SELECT intent_label, name FROM dynamic_agents")
            .fetch_all(pool)
            .await?;
    let custom_names: HashMap<String, String> = custom_rows.into_iter().collect();

    let fb_by_agent: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT LOWER(COALESCE(m.agent_display_name, '')), \
                COUNT(*) FILTER (WHERE mf.rating = 'up'), \
                COUNT(*) \
         FROM message_feedback mf \
         JOIN messages m ON m.id = mf.message_id \
         WHERE mf.created_at >= $1 AND m.agent_display_name IS NOT NULL \
         GROUP BY 1",
    )
    .bind(since)
    .fetch_all(pool)
    .await?;
    let fb_map: HashMap<String, (i64, i64)> = fb_by_agent
        .into_iter()
        .map(|(k, up, total)| (k, (up, total)))
        .collect();

    let crew_leaderboard = crew_rows
        .into_iter()
        .map(|(agent_type, turns, unique_users, group_turns, errs)| {
            let is_custom = custom_names.contains_key(&agent_type) || agent_type.starts_with("dyn_");
            let name = custom_names
                .get(&agent_type)
                .cloned()
                .unwrap_or_else(|| display_agent_name(&agent_type));
            let stops = stops_map.get(&agent_type).copied().unwrap_or(0);
            let fb = fb_map.get(&name.to_lowercase()).copied();
            CrewStat {
                agent_type,
                name,
                is_custom,
                turns,
                unique_users,
                group_turns,
                positive_pct: fb.and_then(|(up, tot)| if tot > 0 { Some(pct(up, tot)) } else { None }),
                stop_pct: pct(stops, turns),
                error_pct: pct(errs, turns),
            }
        })
        .collect();

    let (attachments, voice_uploads, made_files_ready): (i64, i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE made_by IS NULL), \
            COUNT(*) FILTER (WHERE made_by IS NULL AND kind IN ('voice', 'audio')), \
            COUNT(*) FILTER (WHERE made_by IS NOT NULL AND status = 'ready') \
         FROM attachments WHERE created_at >= $1",
    )
    .bind(since)
    .fetch_one(pool)
    .await?;

    let plans_started: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM agent_plans WHERE created_at >= $1")
            .bind(since)
            .fetch_one(pool)
            .await?;

    let (approvals_approved, approvals_denied): (i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE decision = 'approve'), \
            COUNT(*) FILTER (WHERE decision = 'deny') \
         FROM approval_resumes WHERE created_at >= $1",
    )
    .bind(since)
    .fetch_one(pool)
    .await?;

    let regenerates_db: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM message_versions WHERE created_at >= $1")
            .bind(since)
            .fetch_one(pool)
            .await?;

    let (mentions_ev, voice_ev, vision_switches, made_dl, regen_ev, model_switches): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE event_name IN ('home.mention_select', 'chat.group_add_crew')), \
            COUNT(*) FILTER (WHERE event_name IN ('home.composer_submit', 'chat.send') AND COALESCE((props->>'used_voice')::boolean, false)), \
            COUNT(*) FILTER (WHERE event_name = 'chat.attachment_issue' AND props->>'resolution' = 'switch_model'), \
            COUNT(*) FILTER (WHERE event_name = 'chat.made_file_action' AND props->>'action' = 'download'), \
            COUNT(*) FILTER (WHERE event_name = 'chat.reply_action' AND props->>'action' IN ('regenerate', 'regenerate_model')), \
            COUNT(*) FILTER (WHERE event_name = 'chat.reply_action' AND props->>'action' = 'regenerate_model') \
         FROM product_events WHERE created_at >= $1 AND ($2::text IS NULL OR viewport = $2)",
    )
    .bind(since)
    .bind(vp)
    .fetch_one(pool)
    .await?;

    let reason_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT r.reason, COUNT(*) \
         FROM message_feedback mf, UNNEST(mf.reasons) AS r(reason) \
         WHERE mf.created_at >= $1 AND mf.rating = 'down' \
         GROUP BY r.reason ORDER BY 2 DESC, 1 ASC",
    )
    .bind(since)
    .fetch_all(pool)
    .await?;

    let issue_rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT COALESCE(NULLIF(props->>'diagnostic', ''), 'unknown'), \
                COUNT(*), \
                COUNT(*) FILTER (WHERE props->>'resolution' IN ('switch_model', 'text_only')) \
         FROM product_events \
         WHERE event_name = 'chat.attachment_issue' AND created_at >= $1 AND ($2::text IS NULL OR viewport = $2) \
         GROUP BY 1 ORDER BY 2 DESC, 1 ASC",
    )
    .bind(since)
    .bind(vp)
    .fetch_all(pool)
    .await?;

    let (shares_created, shares_masked, shares_files_open, share_views): (i64, i64, i64, i64) =
        sqlx::query_as(
            "SELECT \
                COUNT(*), \
                COUNT(*) FILTER (WHERE mask), \
                COUNT(*) FILTER (WHERE files_open), \
                COALESCE(SUM(views), 0)::bigint \
             FROM chat_shares WHERE created_at >= $1",
        )
        .bind(since)
        .fetch_one(pool)
        .await?;

    let open_reports: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM shared_page_reports WHERE created_at >= $1")
            .bind(since)
            .fetch_one(pool)
            .await?;

    Ok(ChatAnalyticsResponse {
        range: range.as_str().to_string(),
        viewport: viewport.as_str().to_string(),
        thread_mix: ThreadMix {
            dm_sessions,
            group_sessions,
            project_sessions,
            avg_turns_per_session: avg_turns,
        },
        crew_leaderboard,
        feature_adoption: FeatureAdoption {
            mentions: mentions_ev,
            voice_sends: voice_uploads.max(voice_ev),
            attachments,
            vision_switches,
            made_files_ready,
            made_files_downloaded: made_dl,
            plans_started,
            approvals_approved,
            approvals_denied,
            regenerates: regenerates_db.max(regen_ev),
            model_switches,
        },
        feedback_reasons: with_shares(reason_rows),
        attachment_issues: issue_rows
            .into_iter()
            .map(|(diagnostic, count, recovered_count)| AttachmentIssueRow {
                diagnostic,
                count,
                recovered_count,
            })
            .collect(),
        shares: ShareStats {
            created: shares_created,
            masked_pct: pct(shares_masked, shares_created),
            files_open_pct: pct(shares_files_open, shares_created),
            total_views: share_views,
            open_reports,
        },
    })
}

pub async fn get_overview(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<AnalyticsQuery>,
) -> Result<Json<OverviewResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let range = AnalyticsRange::parse(q.range.as_deref());
    let viewport = ViewportFilter::parse(q.viewport.as_deref());
    let data = load_overview(&state.pool, range, viewport)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to load overview analytics");
            (StatusCode::INTERNAL_SERVER_ERROR, "analytics_overview_failed")
        })?;
    Ok(Json(data))
}

pub async fn get_home(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<AnalyticsQuery>,
) -> Result<Json<HomeAnalyticsResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let range = AnalyticsRange::parse(q.range.as_deref());
    let viewport = ViewportFilter::parse(q.viewport.as_deref());
    let data = load_home(&state.pool, range, viewport)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to load home analytics");
            (StatusCode::INTERNAL_SERVER_ERROR, "analytics_home_failed")
        })?;
    Ok(Json(data))
}

pub async fn get_chat(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<AnalyticsQuery>,
) -> Result<Json<ChatAnalyticsResponse>, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let range = AnalyticsRange::parse(q.range.as_deref());
    let viewport = ViewportFilter::parse(q.viewport.as_deref());
    let data = load_chat(&state.pool, range, viewport)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to load chat analytics");
            (StatusCode::INTERNAL_SERVER_ERROR, "analytics_chat_failed")
        })?;
    Ok(Json(data))
}

pub async fn export_csv(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Query(q): Query<ExportQuery>,
) -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    crate::routes::admin_access::require_admin(&claims, "dashboard", "view")?;
    let range = AnalyticsRange::parse(q.range.as_deref());
    let viewport = ViewportFilter::parse(q.viewport.as_deref());
    let section = match q.section.as_deref().unwrap_or("overview") {
        "home" => "home",
        "chat" => "chat",
        _ => "overview",
    };

    let mut lines: Vec<String> = Vec::new();
    match section {
        "home" => {
            let data = load_home(&state.pool, range, viewport).await.map_err(|e| {
                tracing::error!(error = %e, "failed to export home analytics");
                (StatusCode::INTERNAL_SERVER_ERROR, "analytics_export_failed")
            })?;
            lines.push("category,key,count,share_pct".to_string());
            for r in &data.entry_points {
                lines.push(csv_row(&["entry_point".into(), r.key.clone(), r.count.to_string(), r.share_pct.to_string()]));
            }
            for r in &data.composer_modes {
                lines.push(csv_row(&["composer_mode".into(), r.key.clone(), r.count.to_string(), r.share_pct.to_string()]));
            }
            for s in &data.top_starters {
                lines.push(csv_row(&["starter".into(), format!("{}:{}", s.agent, s.starter_key), s.clicks.to_string(), String::new()]));
            }
            for v in &data.viewport_split {
                lines.push(csv_row(&["viewport_visits".into(), v.viewport.clone(), v.visits.to_string(), v.submits.to_string()]));
            }
        }
        "chat" => {
            let data = load_chat(&state.pool, range, viewport).await.map_err(|e| {
                tracing::error!(error = %e, "failed to export chat analytics");
                (StatusCode::INTERNAL_SERVER_ERROR, "analytics_export_failed")
            })?;
            lines.push("agent_type,name,is_custom,turns,unique_users,group_turns,positive_pct,stop_pct,error_pct".to_string());
            for c in &data.crew_leaderboard {
                lines.push(csv_row(&[
                    c.agent_type.clone(),
                    c.name.clone(),
                    c.is_custom.to_string(),
                    c.turns.to_string(),
                    c.unique_users.to_string(),
                    c.group_turns.to_string(),
                    c.positive_pct.map(|v| v.to_string()).unwrap_or_default(),
                    c.stop_pct.to_string(),
                    c.error_pct.to_string(),
                ]));
            }
        }
        _ => {
            let data = load_overview(&state.pool, range, viewport).await.map_err(|e| {
                tracing::error!(error = %e, "failed to export overview analytics");
                (StatusCode::INTERNAL_SERVER_ERROR, "analytics_export_failed")
            })?;
            lines.push("date,active_users,prompts,replies,errors".to_string());
            for d in &data.daily {
                lines.push(csv_row(&[
                    d.date.clone(),
                    d.active_users.to_string(),
                    d.prompts.to_string(),
                    d.replies.to_string(),
                    d.errors.to_string(),
                ]));
            }
        }
    }

    let body = format!("{}\n", lines.join("\n"));
    let filename = format!("nomi-analytics-{section}-{}.csv", range.as_str());
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    if let Ok(cd) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, cd);
    }
    Ok((headers, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn event_and_viewport_allow_list_rejects_unknown_entries() {
        assert!(is_allowed_event("home", "home.composer_submit"));
        assert!(is_allowed_event("chat", "chat.share_action"));
        assert!(!is_allowed_event("home", "chat.send"));
        assert!(!is_allowed_event("home", "home.raw_prompt"));
        assert!(is_allowed_viewport("desktop"));
        assert!(is_allowed_viewport("tablet"));
        assert!(is_allowed_viewport("mobile"));
        assert!(!is_allowed_viewport("tv"));
    }

    #[test]
    fn sanitize_props_strips_pii_nested_objects_and_long_strings() {
        let raw = json!({
            "mode": "app",
            "has_files": true,
            "file_count": 2,
            "prompt_text": "secret prompt",
            "email": "user@example.com",
            "nested": { "a": 1 },
            "starter_key": "a".repeat(80),
            "agent": "  dana  "
        });
        let clean = sanitize_props(Some(raw));
        assert_eq!(
            clean,
            json!({
                "mode": "app",
                "has_files": true,
                "file_count": 2,
                "agent": "dana"
            })
        );
        assert_eq!(sanitize_props(None), json!({}));
    }

    #[test]
    fn range_viewport_pct_and_csv_escaping_work_cleanly() {
        assert_eq!(AnalyticsRange::parse(Some("7d")).days(), 7);
        assert_eq!(AnalyticsRange::parse(Some("90d")).days(), 90);
        assert_eq!(AnalyticsRange::parse(Some("bad")).days(), 30);
        assert_eq!(ViewportFilter::parse(Some("mobile")).as_db_opt(), Some("mobile"));
        assert_eq!(ViewportFilter::parse(None).as_db_opt(), None);
        assert_eq!(pct(1, 3), 33.3);
        assert_eq!(pct(5, 0), 0.0);
        assert_eq!(csv_escape("=SUM(A1)"), "'=SUM(A1)");
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("plain"), "plain");
        let shares = with_shares(vec![("app".into(), 3), ("chat".into(), 1)]);
        assert_eq!(shares[0].share_pct, 75.0);
        assert_eq!(shares[1].share_pct, 25.0);
    }
}
