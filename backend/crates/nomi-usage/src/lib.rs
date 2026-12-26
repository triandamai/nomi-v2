//! Token usage and spend, per person: every call to a language model is metered as it finishes
//! ([`MeteredProvider`]), and [`month`] / [`brief`] read it back for Billing & usage and the
//! navigation drawer.
//!
//! Spend uses the admin model's price at the time of the call. Calls made with the person's own
//! API key count as usage but never as spend, and don't use up the plan's allowance.

pub mod admin;
mod at_once;
pub mod billing;
pub mod embedding;
pub mod entitlements;
mod free;
pub mod pictures;
pub mod plans;
pub mod playground;
pub mod project;

pub use embedding::MeteredEmbeddingProvider;
pub use free::{charge_from_here, free_fixes_left, not_charged, FREE_FIXES_A_DAY};

use std::sync::Arc;

use async_trait::async_trait;
use futures_util::StreamExt;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_llm::{KeyHealth, LlmError, LlmEventStream, LlmProvider, LlmRequest, StreamEvent};

/// Whose model a provider calls, as recorded on each usage row.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelTag {
    /// The admin model, when Nomi's own model answers. `None` for the person's own key, or the
    /// environment fallback.
    pub admin_model_id: Option<Uuid>,
    /// The person's own API key: counted, never billed.
    pub own_key: bool,
    pub label: String,
    pub provider: String,
    pub model_id: String,
    /// The provider connection whose key the call is made with, when it is one: how the key
    /// fared is kept on it (see [`record_key_health`]).
    pub connection_id: Option<Uuid>,
}

/// A provider that records each finished call's tokens for `user_id`, and on Nomi's own model
/// refuses a call once their allowance is used up, unless the call belongs to work that started
/// within it ([`Self::may_finish`]).
pub struct MeteredProvider {
    inner: Arc<dyn LlmProvider>,
    pool: PgPool,
    user_id: Uuid,
    actor_user_id: Option<Uuid>,
    tag: Arc<ModelTag>,
    session_id: Option<Uuid>,
    may_finish: bool,
}

impl MeteredProvider {
    pub fn new(inner: Arc<dyn LlmProvider>, pool: PgPool, user_id: Uuid, tag: ModelTag) -> Self {
        Self { inner, pool, user_id, actor_user_id: None, tag: Arc::new(tag), session_id: None, may_finish: false }
    }

    /// Records its calls as made in chat `session_id`, so they count toward the chat's project.
    pub fn in_session(mut self, session_id: Option<Uuid>) -> Self {
        self.session_id = session_id;
        self
    }

    pub fn may_finish(mut self, may_finish: bool) -> Self {
        self.may_finish = may_finish;
        self
    }

    /// Records who initiated the call when billed to another account (e.g. a collaborator spending
    /// the project's org owner credit).
    pub fn for_actor(mut self, actor_user_id: Uuid) -> Self {
        self.actor_user_id = (actor_user_id != self.user_id).then_some(actor_user_id);
        self
    }
}

#[async_trait]
impl LlmProvider for MeteredProvider {
    async fn complete_stream(&self, request: LlmRequest) -> Result<LlmEventStream, LlmError> {
        match beta_blocks(&self.pool, self.user_id).await {
            Ok(true) => return Err(LlmError::BetaClosed),
            Ok(false) => {}
            Err(e) => tracing::warn!(error = %e, user_id = %self.user_id, "failed to check whether the beta is closed to them"),
        }
        match playground::used_up(&self.pool, self.user_id).await {
            Ok(true) => return Err(LlmError::PlaygroundUsedUp),
            Ok(false) => {}
            Err(e) => tracing::warn!(error = %e, user_id = %self.user_id, "failed to check the demo's tokens"),
        }
        let free = free::is_free();
        if !self.tag.own_key && !free && !self.may_finish {
            match allowance_used_up(&self.pool, self.user_id).await {
                Ok(true) => return Err(LlmError::QuotaExceeded),
                Ok(false) => {}
                // A failed check never stops anyone.
                Err(e) => tracing::warn!(error = %e, user_id = %self.user_id, "failed to check the token allowance"),
            }
        }
        let place = match self.tag.own_key {
            true => None,
            false => Some(at_once::place_at(&self.tag.provider).await),
        };
        let mut events = match self.inner.complete_stream(request).await {
            Ok(events) => events,
            Err(e) => {
                if place.is_some() && e.is_retryable() {
                    at_once::note_refusal(&self.pool, &self.tag.provider).await;
                }
                note_key_health(&self.pool, &self.tag, e.key_health()).await;
                return Err(e);
            }
        };
        let (pool, user_id, actor_user_id, tag, session_id) =
            (self.pool.clone(), self.user_id, self.actor_user_id, self.tag.clone(), self.session_id);
        let crew_member = nomi_llm::current_crew_member();
        Ok(Box::pin(async_stream::stream! {
            let place = place;
            let mut cached_input_tokens = 0;
            while let Some(event) = events.next().await {
                if let Ok(StreamEvent::CacheUsage { cached_input_tokens: cached }) = &event {
                    cached_input_tokens = *cached;
                }
                if let Err(e) = &event {
                    if place.is_some() && e.is_retryable() {
                        at_once::note_refusal(&pool, &tag.provider).await;
                    }
                    note_key_health(&pool, &tag, e.key_health()).await;
                }
                if let Ok(StreamEvent::Done { input_tokens, output_tokens, .. }) = &event {
                    note_key_health(&pool, &tag, Some(KeyHealth::Ok)).await;
                    // Recorded before the caller sees the end of the stream, so a finished turn's
                    // usage is always there to read. A failed write never fails the reply.
                    let tokens = Tokens { input: *input_tokens, output: *output_tokens, cached_input: cached_input_tokens };
                    if let Err(e) = record_for_crew(&pool, user_id, actor_user_id, session_id, crew_member.as_deref(), free, &tag, tokens).await {
                        tracing::warn!(error = %e, %user_id, "failed to record llm usage");
                    }
                    if let Err(e) = playground::count(&pool, user_id, tokens).await {
                        tracing::warn!(error = %e, %user_id, "failed to count the demo's tokens");
                    }
                }
                yield event;
            }
        }))
    }

    fn model_label(&self) -> Option<String> {
        Some(self.tag.label.clone())
    }
}

/// Keeps on the call's connection what its answer said about the key, when it said anything.
/// A failed write never fails the call.
async fn note_key_health(pool: &PgPool, tag: &ModelTag, health: Option<KeyHealth>) {
    let (Some(connection_id), Some(health)) = (tag.connection_id, health) else { return };
    if let Err(e) = record_key_health(pool, connection_id, health).await {
        tracing::warn!(error = %e, %connection_id, "failed to record a provider key's status");
    }
}

/// Records how connection `connection_id`'s key fared on a call just made with it.
pub async fn record_key_health(pool: &PgPool, connection_id: Uuid, health: KeyHealth) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE llm_provider_connections SET key_status = $2, key_checked_at = now() WHERE id = $1")
        .bind(connection_id)
        .bind(health.as_str())
        .execute(pool)
        .await?;
    Ok(())
}

/// How much a cached input token counts toward the monthly allowance. Providers bill input they
/// serve from their prompt cache at about a tenth of the normal price, and a long agent loop
/// resends mostly the same conversation every round: counting those tokens in full made a
/// build look far bigger than what it cost.
pub const CACHED_INPUT_WEIGHT: f64 = 0.1;

/// SQL for what one `llm_usage` row counts toward the allowance (`table` is an alias with its
/// dot, like "l.", or ""): fresh input and output in full, cached input at
/// [`CACHED_INPUT_WEIGHT`], and pictures not at all (they have their own limit). Sum it and round: `ROUND(SUM(…))::bigint`.
pub fn counted_tokens_sql(table: &str) -> String {
    format!(
        "(CASE WHEN {table}pictures > 0 THEN 0 ELSE {table}input_tokens - {table}cached_input_tokens + {table}output_tokens + {table}cached_input_tokens * {CACHED_INPUT_WEIGHT}::numeric END)"
    )
}

/// One call's tokens. `input` counts every input token; `cached_input` is the part the
/// provider served from its prompt cache.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tokens {
    pub input: u32,
    pub output: u32,
    pub cached_input: u32,
}

impl Tokens {
    pub fn counted(&self) -> i64 {
        let cached = self.cached_input.min(self.input);
        (f64::from(self.input - cached) + f64::from(self.output) + f64::from(cached) * CACHED_INPUT_WEIGHT).round() as i64
    }
}

/// Records one call. Spend comes from the admin model's current prices: cached input at its
/// cached-input price (the full input price when none is set). `session_id` is the chat it was
/// made in, when there was one.
pub async fn record(pool: &PgPool, user_id: Uuid, session_id: Option<Uuid>, tag: &ModelTag, tokens: Tokens) -> Result<(), sqlx::Error> {
    record_for_actor(pool, user_id, None, session_id, tag, tokens).await
}

/// Records one call billed to `user_id`, optionally recording `actor_user_id` when a collaborator
/// initiated the call on a shared project.
pub async fn record_for_actor(
    pool: &PgPool,
    user_id: Uuid,
    actor_user_id: Option<Uuid>,
    session_id: Option<Uuid>,
    tag: &ModelTag,
    tokens: Tokens,
) -> Result<(), sqlx::Error> {
    record_for_crew(pool, user_id, actor_user_id, session_id, None, false, tag, tokens).await
}

#[allow(clippy::too_many_arguments)]
async fn record_for_crew(
    pool: &PgPool,
    user_id: Uuid,
    actor_user_id: Option<Uuid>,
    session_id: Option<Uuid>,
    crew_member: Option<&str>,
    not_charged: bool,
    tag: &ModelTag,
    tokens: Tokens,
) -> Result<(), sqlx::Error> {
    if tokens.input == 0 && tokens.output == 0 {
        return Ok(());
    }
    let cached = tokens.cached_input.min(tokens.input);
    let actor = actor_user_id.filter(|&a| a != user_id);
    sqlx::query(
        "INSERT INTO llm_usage (user_id, actor_user_id, admin_model_id, source, model_label, provider, model_id, input_tokens, output_tokens, cached_input_tokens, cost_usd, session_id, agent_type, not_charged) \
         SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, \
                CASE WHEN $4 = 'nomi' THEN \
                    (($8 - $10)::numeric * COALESCE(m.input_usd_per_mtok, 0) \
                     + $10::numeric * COALESCE(m.cached_input_usd_per_mtok, m.input_usd_per_mtok, 0) \
                     + $9::numeric * COALESCE(m.output_usd_per_mtok, 0)) / 1000000 \
                ELSE 0 END, \
                (SELECT id FROM sessions WHERE id = $11), $12, $13 \
         FROM (SELECT 1) one LEFT JOIN admin_llm_models m ON m.id = $3",
    )
    .bind(user_id)
    .bind(actor)
    .bind(tag.admin_model_id)
    .bind(if tag.own_key { "own_key" } else { "nomi" })
    .bind(&tag.label)
    .bind(&tag.provider)
    .bind(&tag.model_id)
    .bind(tokens.input as i32)
    .bind(tokens.output as i32)
    .bind(cached as i32)
    .bind(session_id)
    .bind(crew_member)
    .bind(not_charged)
    .execute(pool)
    .await?;
    Ok(())
}

/// The plan someone is on, as the app shows it.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Plan {
    /// The plan's slug ("free", "pro"…).
    pub id: String,
    pub name: String,
    pub card_tone: String,
    /// Tokens of Nomi's own models they may use each month: an admin's override while it lasts,
    /// else the plan's.
    pub monthly_tokens: i64,
    /// Their allowance is an admin's override, not the plan's.
    pub custom_quota: bool,
}

/// The plan `user_id` is on, with their allowance (see `plans::subscription_for`).
pub async fn plan_for(pool: &PgPool, user_id: Uuid) -> Result<Plan, sqlx::Error> {
    let subscription = plans::subscription_for(pool, user_id).await?;
    Ok(Plan {
        id: subscription.plan.slug,
        name: subscription.plan.name,
        card_tone: subscription.plan.card_tone,
        monthly_tokens: subscription.monthly_tokens,
        custom_quota: subscription.quota_override.is_some(),
    })
}

/// For the navigation drawer: this month's allowance and how much of it is used.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Brief {
    pub plan: Plan,
    pub month: String,
    /// Tokens of Nomi's own models this month, cached input at [`CACHED_INPUT_WEIGHT`]
    /// (own-key usage doesn't count).
    pub tokens_used: i64,
    /// Whether a bigger plan is offered than theirs (no "Upgrade" for someone already on the
    /// top plan, or with an allowance set by an admin).
    pub can_upgrade: bool,
}

/// One month of usage, for Billing & usage.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MonthUsage {
    pub plan: Plan,
    /// `YYYY-MM`, in the person's timezone.
    pub month: String,
    pub current_month: String,
    pub timezone: String,
    /// Tokens of Nomi's own models: what the plan's allowance counts (cached input at
    /// [`CACHED_INPUT_WEIGHT`]).
    pub tokens_used: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    /// The part of `input_tokens` served from the provider's prompt cache.
    pub cached_input_tokens: i64,
    /// Tokens sent with the person's own API key.
    pub own_key_tokens: i64,
    pub calls: i64,
    pub spend_usd: f64,
    pub by_day: Vec<DayUsage>,
    pub by_model: Vec<ModelUsage>,
    pub by_crew: Vec<CrewUsage>,
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct CrewUsage {
    pub agent_type: Option<String>,
    pub tokens: i64,
    pub calls: i64,
    pub spend_usd: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct DayUsage {
    /// `YYYY-MM-DD`
    pub date: String,
    pub tokens: i64,
    pub spend_usd: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct ModelUsage {
    /// The admin model, for Nomi's own models: usage is kept together by it, so a renamed model
    /// shows its whole history under its current name.
    pub admin_model_id: Option<Uuid>,
    /// The model's current name (or, for a deleted or own-key model, the last one it was used under).
    pub label: String,
    pub provider: String,
    pub model_id: String,
    pub source: String,
    pub tokens: i64,
    pub calls: i64,
    pub spend_usd: f64,
}

pub(crate) async fn timezone_and_current_month(pool: &PgPool, user_id: Uuid) -> Result<(String, String), sqlx::Error> {
    timezone_and_current_month_in(&mut *pool.acquire().await?, user_id).await
}

async fn timezone_and_current_month_in(conn: &mut sqlx::PgConnection, user_id: Uuid) -> Result<(String, String), sqlx::Error> {
    sqlx::query_as(
        "SELECT tz, to_char(now() AT TIME ZONE tz, 'YYYY-MM') FROM \
         (SELECT COALESCE((SELECT timezone FROM user_preferences WHERE user_id = $1 \
                           AND timezone IN (SELECT name FROM pg_timezone_names)), 'UTC') AS tz) t",
    )
    .bind(user_id)
    .fetch_one(conn)
    .await
}

/// The month's bounds in the person's timezone, as a SQL fragment's parameters: `$2` is the
/// timezone and `$3` the `YYYY-MM`.
const IN_MONTH: &str = "user_id = $1 \
    AND created_at >= (($3 || '-01')::timestamp AT TIME ZONE $2) \
    AND created_at < ((($3 || '-01')::timestamp + interval '1 month') AT TIME ZONE $2)";

pub(crate) fn valid_month(month: &str) -> bool {
    month.len() == 7 && chrono::NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").is_ok()
}

pub async fn brief(pool: &PgPool, user_id: Uuid) -> Result<Brief, sqlx::Error> {
    let (month, tokens_used) = tokens_this_month(pool, user_id).await?;
    let plan = plan_for(pool, user_id).await?;
    let can_upgrade = !plan.custom_quota
        && sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM plans WHERE is_active AND slug <> $1 AND monthly_tokens > $2)",
        )
        .bind(&plan.id)
        .bind(plan.monthly_tokens)
        .fetch_one(pool)
        .await?;
    Ok(Brief { plan, month, tokens_used, can_upgrade })
}

/// This month (`YYYY-MM`, in their timezone) and the tokens of Nomi's own models used in it.
async fn tokens_this_month(pool: &PgPool, user_id: Uuid) -> Result<(String, i64), sqlx::Error> {
    tokens_this_month_in(&mut *pool.acquire().await?, user_id).await
}

async fn tokens_this_month_in(conn: &mut sqlx::PgConnection, user_id: Uuid) -> Result<(String, i64), sqlx::Error> {
    let (tz, month) = timezone_and_current_month_in(conn, user_id).await?;
    let tokens_used: i64 = sqlx::query_scalar(&format!(
        "SELECT COALESCE(ROUND(SUM({})), 0)::bigint FROM llm_usage WHERE {IN_MONTH} AND source = 'nomi' AND NOT not_charged",
        counted_tokens_sql("")
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_one(conn)
    .await?;
    Ok((month, tokens_used))
}

pub async fn beta_blocks(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT nomi_beta_blocks($1)").bind(user_id).fetch_one(pool).await
}

/// Whether `user_id` has used up this month's allowance on Nomi's own models.
pub async fn allowance_used_up(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    allowance_used_up_in(&mut *pool.acquire().await?, user_id).await
}

/// `allowance_used_up` on a connection a tool already holds.
pub async fn allowance_used_up_in(conn: &mut sqlx::PgConnection, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let (_, used) = tokens_this_month_in(conn, user_id).await?;
    let quota = plans::subscription_in(conn, user_id).await?.monthly_tokens;
    Ok(used >= quota)
}

/// Resolves which account's monthly credit/plan covers work done in `session_id`:
/// if `session_id` belongs to a project (primary chat, filed chat, or issue chat), returns the
/// project's organization owner (earliest active `'owner'` in `memberships`, falling back to
/// `projects.user_id`). Otherwise returns `actor_user_id`.
pub async fn billing_user_for_session(pool: &PgPool, session_id: Uuid, actor_user_id: Uuid) -> Uuid {
    match pool.acquire().await {
        Ok(mut conn) => billing_user_for_session_in(&mut conn, session_id, actor_user_id).await,
        Err(_) => actor_user_id,
    }
}

/// [`billing_user_for_session`] on a connection the caller already holds.
pub async fn billing_user_for_session_in(conn: &mut sqlx::PgConnection, session_id: Uuid, actor_user_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT COALESCE(
            (SELECT m.user_id FROM memberships m
             WHERE m.org_id = p.org_id AND m.role = 'owner' AND m.status = 'active'
             ORDER BY m.created_at ASC LIMIT 1),
            p.user_id
         )
         FROM projects p
         WHERE p.id = (
            SELECT COALESCE(
                (SELECT id FROM projects WHERE session_id = $1 ORDER BY created_at DESC LIMIT 1),
                (SELECT in_project_id FROM sessions WHERE id = $1),
                (SELECT project_id FROM project_issues WHERE session_id = $1 LIMIT 1)
            )
         )",
    )
    .bind(session_id)
    .fetch_optional(conn)
    .await
    .ok()
    .flatten()
    .unwrap_or(actor_user_id)
}

/// Records one image a model made for `user_id` on Nomi's key: its output tokens count toward the
/// month's allowance and `usd` (the provider's price for it) toward spend.
pub async fn record_image(
    conn: &mut sqlx::PgConnection,
    user_id: Uuid,
    session_id: Option<Uuid>,
    provider: &str,
    model_id: &str,
    output_tokens: i64,
    usd: f64,
) -> Result<(), sqlx::Error> {
    record_image_for_actor(conn, user_id, None, session_id, None, provider, model_id, output_tokens, usd).await
}

/// Records one image billed to `user_id`, preserving `actor_user_id` when a collaborator triggered it.
#[allow(clippy::too_many_arguments)]
pub async fn record_image_for_actor(
    conn: &mut sqlx::PgConnection,
    user_id: Uuid,
    actor_user_id: Option<Uuid>,
    session_id: Option<Uuid>,
    crew_member: Option<&str>,
    provider: &str,
    model_id: &str,
    output_tokens: i64,
    usd: f64,
) -> Result<(), sqlx::Error> {
    let actor = actor_user_id.filter(|&a| a != user_id);
    sqlx::query(
        "INSERT INTO llm_usage (user_id, actor_user_id, admin_model_id, source, model_label, provider, model_id, input_tokens, output_tokens, cached_input_tokens, cost_usd, session_id, agent_type, not_charged, pictures) \
         VALUES ($1, $2, NULL, 'nomi', $3, $4, $3, 0, $5, 0, $6, (SELECT id FROM sessions WHERE id = $7), $8, $9, 1)",
    )
    .bind(user_id)
    .bind(actor)
    .bind(model_id)
    .bind(provider)
    .bind(output_tokens.clamp(0, i32::MAX as i64) as i32)
    .bind(usd)
    .bind(session_id)
    .bind(crew_member)
    .bind(free::is_free())
    .execute(conn)
    .await?;
    Ok(())
}

/// `month` is `YYYY-MM`; anything else (or nothing) means this month.
pub async fn month(pool: &PgPool, user_id: Uuid, month: Option<&str>) -> Result<MonthUsage, sqlx::Error> {
    let (tz, current_month) = timezone_and_current_month(pool, user_id).await?;
    let month = month.filter(|m| valid_month(m)).unwrap_or(&current_month).to_string();

    let counted = counted_tokens_sql("");
    #[allow(clippy::type_complexity)]
    let (tokens_used, input_tokens, output_tokens, cached_input_tokens, own_key_tokens, calls, spend_usd): (i64, i64, i64, i64, i64, i64, f64) = sqlx::query_as(&format!(
        "SELECT \
            COALESCE(ROUND(SUM({counted}) FILTER (WHERE source = 'nomi')), 0)::bigint, \
            COALESCE(SUM(input_tokens), 0)::bigint, \
            COALESCE(SUM(output_tokens), 0)::bigint, \
            COALESCE(SUM(cached_input_tokens), 0)::bigint, \
            COALESCE(ROUND(SUM({counted}) FILTER (WHERE source = 'own_key')), 0)::bigint, \
            count(*), \
            COALESCE(SUM(cost_usd), 0)::float8 \
         FROM llm_usage WHERE {IN_MONTH} AND NOT not_charged"
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_one(pool)
    .await?;

    let by_day: Vec<DayUsage> = sqlx::query_as(&format!(
        "SELECT to_char((created_at AT TIME ZONE $2)::date, 'YYYY-MM-DD') AS date, \
                ROUND(SUM({counted}))::bigint AS tokens, SUM(cost_usd)::float8 AS spend_usd \
         FROM llm_usage WHERE {IN_MONTH} AND NOT not_charged GROUP BY 1 ORDER BY 1"
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_all(pool)
    .await?;

    let by_model: Vec<ModelUsage> = sqlx::query_as(&format!(
        "SELECT u.admin_model_id, COALESCE(m.label, (array_agg(u.model_label ORDER BY u.created_at DESC))[1]) AS label, \
                u.provider, u.model_id, u.source, \
                ROUND(SUM({}))::bigint AS tokens, count(*) AS calls, SUM(u.cost_usd)::float8 AS spend_usd \
         FROM (SELECT * FROM llm_usage WHERE {IN_MONTH} AND NOT not_charged) u LEFT JOIN admin_llm_models m ON m.id = u.admin_model_id \
         GROUP BY u.admin_model_id, m.id, m.label, u.provider, u.model_id, u.source ORDER BY tokens DESC",
        counted_tokens_sql("u.")
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_all(pool)
    .await?;

    let by_crew: Vec<CrewUsage> = sqlx::query_as(&format!(
        "SELECT agent_type, ROUND(SUM({counted}))::bigint AS tokens, count(*) AS calls, SUM(cost_usd)::float8 AS spend_usd \
         FROM llm_usage WHERE {IN_MONTH} AND NOT not_charged GROUP BY agent_type ORDER BY agent_type IS NULL, tokens DESC"
    ))
    .bind(user_id)
    .bind(&tz)
    .bind(&month)
    .fetch_all(pool)
    .await?;

    Ok(MonthUsage {
        plan: plan_for(pool, user_id).await?,
        month,
        current_month,
        timezone: tz,
        tokens_used,
        input_tokens,
        output_tokens,
        cached_input_tokens,
        own_key_tokens,
        calls,
        spend_usd,
        by_day,
        by_model,
        by_crew,
    })
}
