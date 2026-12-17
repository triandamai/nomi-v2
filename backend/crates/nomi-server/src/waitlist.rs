use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_i18n::Locale;
use nomi_mail::layout::{Action, BrandedEmail, Sender};
use nomi_mail::Mailer;

pub const BUSINESS_TYPES: [&str; 5] = ["umkm", "small_business", "company", "freelancer", "other"];
pub const EVENT_KINDS: [&str; 6] = ["view", "manifesto_view", "cta_click", "submit", "submit_error", "playground_click"];
pub const ENTRY_STATUSES: [&str; 5] = ["pending", "waiting", "emailed", "joined", "unsubscribed"];
pub const SUBMITS_PER_ADDRESS_PER_HOUR: i64 = 5;
pub const SEND_ATTEMPTS: i32 = 3;

const SHORT_TEXT: usize = 120;
const LONG_TEXT: usize = 1_000;

fn clip(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect()
}

pub fn address_hash(address: Option<&str>) -> String {
    match address.map(str::trim).filter(|a| !a.is_empty()) {
        Some(address) => hex::encode(Sha256::digest(format!("waitlist:{address}").as_bytes())),
        None => String::new(),
    }
}

pub fn short_date(date: NaiveDate, locale: Locale) -> String {
    const ID: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
    const EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let months = if locale == Locale::Id { ID } else { EN };
    format!("{} {} {}", date.day(), months[date.month0() as usize], date.year())
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Settings {
    pub status: String,
    pub closed_message: String,
    pub launch_date: NaiveDate,
    pub hero_asset_url: String,
    pub updated_at: DateTime<Utc>,
}

pub async fn settings(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    sqlx::query_as("SELECT status, closed_message, launch_date, hero_asset_url, updated_at FROM waitlist_settings WHERE singleton").fetch_one(pool).await
}

pub async fn save_settings(
    pool: &PgPool,
    by: Uuid,
    status: &str,
    closed_message: &str,
    launch_date: NaiveDate,
    hero_asset_url: &str,
) -> Result<Settings, sqlx::Error> {
    sqlx::query_as(
        "UPDATE waitlist_settings SET status = $1, closed_message = $2, launch_date = $3, hero_asset_url = $4, updated_by = $5, updated_at = now() WHERE singleton \
         RETURNING status, closed_message, launch_date, hero_asset_url, updated_at",
    )
    .bind(status)
    .bind(clip(closed_message, 500))
    .bind(launch_date)
    .bind(clip(hero_asset_url, 500))
    .bind(by)
    .fetch_one(pool)
    .await
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Join {
    pub email: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub business_name: String,
    #[serde(default)]
    pub business_type: String,
    #[serde(default)]
    pub building: String,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub utm_source: String,
    #[serde(default)]
    pub utm_medium: String,
    #[serde(default)]
    pub utm_campaign: String,
    #[serde(default)]
    pub referrer_host: String,
    #[serde(default)]
    pub turnstile_token: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Joined {
    Added { id: Uuid, token: String },
    Resend { id: Uuid },
    AlreadyOn,
    Closed,
    TooMany,
}

pub async fn join(pool: &PgPool, input: &Join, ip_hash: &str) -> Result<Joined, sqlx::Error> {
    if settings(pool).await?.status == "closed" {
        return Ok(Joined::Closed);
    }
    if !ip_hash.is_empty() {
        let recent: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries WHERE ip_hash = $1 AND created_at > now() - interval '1 hour'")
            .bind(ip_hash)
            .fetch_one(pool)
            .await?;
        if recent >= SUBMITS_PER_ADDRESS_PER_HOUR {
            return Ok(Joined::TooMany);
        }
    }
    let email = input.email.trim().to_lowercase();
    let business_type = if BUSINESS_TYPES.contains(&input.business_type.as_str()) { input.business_type.as_str() } else { "other" };
    let locale = if input.locale == "en" { "en" } else { "id" };
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "INSERT INTO waitlist_entries (email, name, business_name, business_type, building, locale, utm_source, utm_medium, utm_campaign, referrer_host, ip_hash, status) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'pending') \
         ON CONFLICT ((lower(email))) DO NOTHING RETURNING id, unsubscribe_token",
    )
    .bind(&email)
    .bind(clip(&input.name, SHORT_TEXT))
    .bind(clip(&input.business_name, SHORT_TEXT))
    .bind(business_type)
    .bind(clip(&input.building, LONG_TEXT))
    .bind(locale)
    .bind(clip(&input.utm_source, SHORT_TEXT))
    .bind(clip(&input.utm_medium, SHORT_TEXT))
    .bind(clip(&input.utm_campaign, SHORT_TEXT))
    .bind(clip(&input.referrer_host, SHORT_TEXT))
    .bind(ip_hash)
    .fetch_optional(pool)
    .await?;
    if let Some((id, token)) = row {
        return Ok(Joined::Added { id, token });
    }
    let existing: Option<(Uuid, String)> = sqlx::query_as("SELECT id, status FROM waitlist_entries WHERE lower(email) = $1")
        .bind(&email)
        .fetch_optional(pool)
        .await?;
    Ok(match existing {
        Some((id, status)) if status == "pending" => Joined::Resend { id },
        _ => Joined::AlreadyOn,
    })
}

pub fn verification_email(to: &str, name: &str, verify_token: &str, unsubscribe_token: &str, locale: Locale, launch_date: NaiveDate) -> nomi_mail::Email {
    let date = short_date(launch_date, locale);
    let app = crate::public_url::app_url();
    let action = app.as_deref().map(|app| Action {
        label: locale.t("waitlist.verify_action"),
        url: format!("{app}/waitlist/verify/{verify_token}"),
    });
    let title = match name.trim() {
        "" => locale.t("waitlist.verify_title"),
        name => locale.tf("waitlist.verify_title_named", &[("name", name)]),
    };
    let paragraphs = vec![
        locale.t("waitlist.verify_intro"),
        locale.tf("waitlist.verify_launch", &[("date", &date)]),
        locale.t("waitlist.verify_ignore"),
    ];
    branded(to, locale.t("waitlist.verify_subject"), title, paragraphs, action, locale, Some(unsubscribe_token), app.as_deref())
}

pub fn spawn_verification(pool: PgPool, entry_id: Uuid) {
    tokio::spawn(async move {
        let row: Result<Option<(String, String, String, String, String)>, _> =
            sqlx::query_as("SELECT email, name, locale, verify_token, unsubscribe_token FROM waitlist_entries WHERE id = $1")
                .bind(entry_id)
                .fetch_optional(&pool)
                .await;
        let Ok(Some((email, name, locale, verify_token, unsubscribe_token))) = row else { return };
        let Ok(launch) = settings(&pool).await.map(|s| s.launch_date) else { return };
        let locale = Locale::from_code_or_default(Some(&locale));
        if let Err(e) = crate::notifications::mailer()
            .send(verification_email(&email, &name, &verify_token, &unsubscribe_token, locale, launch))
            .await
        {
            tracing::warn!(error = %e, %entry_id, "couldn't send the waitlist verification email");
        }
    });
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct VerifiedEntry {
    pub email: String,
    pub status: String,
    pub already_verified: bool,
}

pub async fn verify(pool: &PgPool, token: &str) -> Result<Option<VerifiedEntry>, sqlx::Error> {
    sqlx::query_as(
        "WITH existing AS ( \
             SELECT id, verified_at IS NOT NULL AS already_verified \
             FROM waitlist_entries \
             WHERE verify_token = $1 \
         ), \
         updated AS ( \
             UPDATE waitlist_entries w \
             SET status = CASE WHEN w.status = 'pending' THEN 'waiting' ELSE w.status END, \
                 verified_at = COALESCE(w.verified_at, now()) \
             FROM existing e \
             WHERE w.id = e.id \
             RETURNING w.email, w.status, e.already_verified \
         ) \
         SELECT email, status, already_verified FROM updated",
    )
    .bind(token)
    .fetch_optional(pool)
    .await
}

pub fn welcome_email(to: &str, name: &str, token: &str, locale: Locale, launch_date: NaiveDate) -> nomi_mail::Email {
    let date = short_date(launch_date, locale);
    let app = crate::public_url::app_url();
    let action = app.as_deref().map(|app| Action { label: locale.t("waitlist.welcome_action"), url: format!("{app}/manifesto") });
    let title = match name.trim() {
        "" => locale.t("waitlist.welcome_title"),
        name => locale.tf("waitlist.welcome_title_named", &[("name", name)]),
    };
    let paragraphs = vec![
        locale.t("waitlist.welcome_story"),
        locale.tf("waitlist.welcome_launch", &[("date", &date)]),
        locale.t("waitlist.welcome_manifesto"),
    ];
    branded(to, locale.t("waitlist.welcome_subject"), title, paragraphs, action, locale, Some(token), app.as_deref())
}

#[allow(clippy::too_many_arguments)]
fn branded(to: &str, subject: String, title: String, paragraphs: Vec<String>, action: Option<Action>, locale: Locale, token: Option<&str>, app: Option<&str>) -> nomi_mail::Email {
    let email = BrandedEmail {
        sender: Sender::nomi(),
        to: to.to_string(),
        preheader: paragraphs.first().map(|p| p.chars().take(120).collect()).unwrap_or_default(),
        subject,
        title,
        paragraphs,
        highlight: None,
        action,
        notes: Vec::new(),
        crew_label: locale.t("email.crew_label"),
        footer: format!("{} {}", locale.t("waitlist.reason"), locale.t("email.tagline")),
    };
    let (links, one_click) = crate::unsubscribe::footer(app, locale, token);
    let mut email = email.build_with_links(&links);
    email.list_unsubscribe = one_click;
    email
}

pub fn spawn_welcome(pool: PgPool, entry_id: Uuid) {
    tokio::spawn(async move {
        let row: Result<Option<(String, String, String, String)>, _> =
            sqlx::query_as("SELECT email, name, locale, unsubscribe_token FROM waitlist_entries WHERE id = $1").bind(entry_id).fetch_optional(&pool).await;
        let Ok(Some((email, name, locale, token))) = row else { return };
        let Ok(launch) = settings(&pool).await.map(|s| s.launch_date) else { return };
        let locale = Locale::from_code_or_default(Some(&locale));
        if let Err(e) = crate::notifications::mailer().send(welcome_email(&email, &name, &token, locale, launch)).await {
            tracing::warn!(error = %e, %entry_id, "couldn't send the waitlist welcome email");
        }
    });
}

pub async fn unsubscribe(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("UPDATE waitlist_entries SET status = 'unsubscribed' WHERE unsubscribe_token = $1").bind(token).execute(pool).await?;
    Ok(done.rows_affected() > 0)
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Event {
    pub kind: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub referrer_host: String,
    #[serde(default)]
    pub utm_source: String,
    #[serde(default)]
    pub utm_medium: String,
    #[serde(default)]
    pub utm_campaign: String,
    #[serde(default)]
    pub visitor_id: String,
}

pub async fn record_event(pool: &PgPool, event: &Event) -> Result<bool, sqlx::Error> {
    if !EVENT_KINDS.contains(&event.kind.as_str()) {
        return Ok(false);
    }
    sqlx::query(
        "INSERT INTO waitlist_events (kind, path, referrer_host, utm_source, utm_medium, utm_campaign, visitor_id) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&event.kind)
    .bind(clip(&event.path, SHORT_TEXT))
    .bind(clip(&event.referrer_host, SHORT_TEXT))
    .bind(clip(&event.utm_source, SHORT_TEXT))
    .bind(clip(&event.utm_medium, SHORT_TEXT))
    .bind(clip(&event.utm_campaign, SHORT_TEXT))
    .bind(clip(&event.visitor_id, 64))
    .execute(pool)
    .await?;
    Ok(true)
}

pub async fn forget_old_events(pool: &PgPool, days: i64) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query("DELETE FROM waitlist_events WHERE created_at < now() - make_interval(days => $1::int)").bind(days as i32).execute(pool).await?.rows_affected())
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct Count {
    pub key: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct Day {
    pub date: NaiveDate,
    pub visitors: i64,
    pub submits: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, sqlx::FromRow)]
pub struct SourceRow {
    pub key: String,
    pub visits: i64,
    pub signups: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Period {
    pub visitors: i64,
    pub submits: i64,
    pub verified: i64,
    pub campaign: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Funnel {
    pub visitors: i64,
    pub manifesto_clicks: i64,
    pub submitted: i64,
    pub verified: i64,
    pub joined: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub total: i64,
    pub by_status: Vec<Count>,
    pub by_source: Vec<Count>,
    pub by_business_type: Vec<Count>,
    pub by_locale: Vec<Count>,
    pub by_utm_source: Vec<Count>,
    pub visitors: i64,
    pub submits: i64,
    pub conversion: f64,
    pub playground_clicks: i64,
    pub days: Vec<Day>,
    pub settings: Settings,
    pub beta: BetaState,
    pub verified: i64,
    pub campaign: i64,
    pub pending: i64,
    pub previous: Period,
    pub funnel: Funnel,
    pub landing_pages: Vec<SourceRow>,
    pub referrers: Vec<SourceRow>,
    pub utm_sources: Vec<SourceRow>,
    pub utm_mediums: Vec<SourceRow>,
    pub utm_campaigns: Vec<SourceRow>,
    pub period_business_types: Vec<Count>,
}

async fn counts(pool: &PgPool, column: &str) -> Result<Vec<Count>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {column} AS key, count(*) AS count FROM waitlist_entries GROUP BY 1 ORDER BY 2 DESC, 1"))
        .fetch_all(pool)
        .await
}

const VIEWS: &str = "kind IN ('view', 'manifesto_view')";
const FORM_SIGNUPS: &str = "source = 'form' AND created_at::date BETWEEN $1 AND $2";

async fn period(pool: &PgPool, from: NaiveDate, to: NaiveDate) -> Result<Period, sqlx::Error> {
    let (visitors, submits, verified, campaign): (i64, i64, i64, i64) = sqlx::query_as(&format!(
        "SELECT (SELECT count(DISTINCT NULLIF(visitor_id, '')) FROM waitlist_events WHERE {VIEWS} AND created_at::date BETWEEN $1 AND $2), \
                count(*), count(*) FILTER (WHERE verified_at IS NOT NULL), count(*) FILTER (WHERE utm_source <> '') \
         FROM waitlist_entries WHERE {FORM_SIGNUPS}"
    ))
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await?;
    Ok(Period { visitors, submits, verified, campaign })
}

async fn funnel(pool: &PgPool, from: NaiveDate, to: NaiveDate) -> Result<Funnel, sqlx::Error> {
    let (visitors, manifesto_clicks, submitted, verified, joined): (i64, i64, i64, i64, i64) = sqlx::query_as(&format!(
        "SELECT count(DISTINCT NULLIF(visitor_id, '')) FILTER (WHERE {VIEWS}), count(DISTINCT NULLIF(visitor_id, '')) FILTER (WHERE kind = 'cta_click'), \
                (SELECT count(*) FROM waitlist_entries WHERE {FORM_SIGNUPS}), \
                (SELECT count(*) FROM waitlist_entries WHERE {FORM_SIGNUPS} AND verified_at IS NOT NULL), \
                (SELECT count(*) FROM waitlist_entries WHERE {FORM_SIGNUPS} AND status = 'joined') \
         FROM waitlist_events WHERE created_at::date BETWEEN $1 AND $2"
    ))
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await?;
    Ok(Funnel { visitors, manifesto_clicks, submitted, verified, joined })
}

async fn source_rows(pool: &PgPool, from: NaiveDate, to: NaiveDate, visit_key: &str, signups: &str) -> Result<Vec<SourceRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "WITH v AS (SELECT {visit_key} AS key, count(DISTINCT NULLIF(visitor_id, '')) AS visits FROM waitlist_events \
                    WHERE {VIEWS} AND created_at::date BETWEEN $1 AND $2 GROUP BY 1), \
              s AS ({signups} GROUP BY 1) \
         SELECT COALESCE(v.key, s.key) AS key, COALESCE(v.visits, 0) AS visits, COALESCE(s.signups, 0) AS signups \
         FROM v FULL OUTER JOIN s ON v.key = s.key WHERE COALESCE(v.key, s.key) <> '' \
         ORDER BY 3 DESC, 2 DESC, 1 LIMIT 10"
    ))
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await
}

async fn signup_sources(pool: &PgPool, from: NaiveDate, to: NaiveDate, key: &str) -> Result<Vec<SourceRow>, sqlx::Error> {
    source_rows(pool, from, to, key, &format!("SELECT {key} AS key, count(*) AS signups FROM waitlist_entries WHERE {FORM_SIGNUPS}")).await
}

pub async fn summary(pool: &PgPool, from: NaiveDate, to: NaiveDate) -> Result<Summary, sqlx::Error> {
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries").fetch_one(pool).await?;
    let by_utm_source: Vec<Count> = sqlx::query_as(
        "SELECT COALESCE(NULLIF(utm_source, ''), NULLIF(referrer_host, ''), 'direct') AS key, count(*) AS count FROM waitlist_entries \
         WHERE source = 'form' GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 12",
    )
    .fetch_all(pool)
    .await?;
    let days: Vec<Day> = sqlx::query_as(
        "SELECT d::date AS date, \
                (SELECT count(DISTINCT NULLIF(visitor_id, '')) FROM waitlist_events e WHERE e.kind IN ('view', 'manifesto_view') AND e.created_at::date = d::date) AS visitors, \
                (SELECT count(*) FROM waitlist_entries w WHERE w.source = 'form' AND w.created_at::date = d::date) AS submits \
         FROM generate_series($1::date, $2::date, interval '1 day') d ORDER BY 1",
    )
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    let visitors: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT NULLIF(visitor_id, '')) FROM waitlist_events WHERE kind IN ('view', 'manifesto_view') AND created_at::date BETWEEN $1 AND $2",
    )
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await?;
    let submits: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries WHERE source = 'form' AND created_at::date BETWEEN $1 AND $2")
        .bind(from)
        .bind(to)
        .fetch_one(pool)
        .await?;
    let playground_clicks: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_events WHERE kind = 'playground_click' AND created_at::date BETWEEN $1 AND $2")
        .bind(from)
        .bind(to)
        .fetch_one(pool)
        .await?;
    let current = period(pool, from, to).await?;
    let span = (to - from).num_days() + 1;
    let previous = period(pool, from - chrono::Duration::days(span), from - chrono::Duration::days(1)).await?;
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM waitlist_entries WHERE status = 'pending'").fetch_one(pool).await?;
    let period_business_types: Vec<Count> = sqlx::query_as(&format!("SELECT business_type AS key, count(*) AS count FROM waitlist_entries WHERE {FORM_SIGNUPS} GROUP BY 1 ORDER BY 2 DESC, 1"))
        .bind(from)
        .bind(to)
        .fetch_all(pool)
        .await?;
    let referrer = "COALESCE(NULLIF(referrer_host, ''), 'direct')";
    Ok(Summary {
        from,
        to,
        total,
        by_status: counts(pool, "status").await?,
        by_source: counts(pool, "source").await?,
        by_business_type: counts(pool, "business_type").await?,
        by_locale: counts(pool, "locale").await?,
        by_utm_source,
        visitors,
        submits,
        conversion: if visitors > 0 { submits as f64 / visitors as f64 } else { 0.0 },
        playground_clicks,
        days,
        settings: settings(pool).await?,
        beta: beta_state(pool).await?,
        verified: current.verified,
        campaign: current.campaign,
        pending,
        previous,
        funnel: funnel(pool, from, to).await?,
        landing_pages: source_rows(pool, from, to, "path", "SELECT path AS key, count(*) AS signups FROM waitlist_events WHERE kind = 'submit' AND created_at::date BETWEEN $1 AND $2").await?,
        referrers: signup_sources(pool, from, to, referrer).await?,
        utm_sources: signup_sources(pool, from, to, "utm_source").await?,
        utm_mediums: signup_sources(pool, from, to, "utm_medium").await?,
        utm_campaigns: signup_sources(pool, from, to, "utm_campaign").await?,
        period_business_types,
    })
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct Filter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl Filter {
    fn cleaned(&self) -> Filter {
        let pick = |value: &Option<String>, allowed: &[&str]| value.as_deref().map(str::trim).filter(|v| allowed.contains(v)).map(str::to_string);
        Filter {
            q: self.q.as_deref().map(str::trim).filter(|q| !q.is_empty()).map(|q| clip(q, SHORT_TEXT)),
            status: pick(&self.status, &ENTRY_STATUSES),
            source: pick(&self.source, &["form", "beta"]),
            business_type: pick(&self.business_type, &BUSINESS_TYPES),
            limit: self.limit.filter(|n| *n > 0).map(|n| n.min(100_000)),
        }
    }
}

const FILTER_SQL: &str = "($1::text IS NULL OR email ILIKE '%' || $1 || '%' OR name ILIKE '%' || $1 || '%' OR business_name ILIKE '%' || $1 || '%') \
     AND ($2::text IS NULL OR status = $2) AND ($3::text IS NULL OR source = $3) AND ($4::text IS NULL OR business_type = $4)";

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Entry {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub business_name: String,
    pub business_type: String,
    pub building: String,
    pub locale: String,
    pub source: String,
    pub priority: bool,
    pub status: String,
    pub utm_source: String,
    pub utm_campaign: String,
    pub referrer_host: String,
    pub created_at: DateTime<Utc>,
    pub verified_at: Option<DateTime<Utc>>,
    pub last_emailed_at: Option<DateTime<Utc>>,
}

const ENTRY_COLUMNS: &str =
    "id, email, name, business_name, business_type, building, locale, source, priority, status, utm_source, utm_campaign, referrer_host, created_at, verified_at, last_emailed_at";

#[derive(Debug, Clone, Serialize)]
pub struct EntryPage {
    pub entries: Vec<Entry>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

pub async fn entries(pool: &PgPool, filter: &Filter, page: i64, per_page: i64) -> Result<EntryPage, sqlx::Error> {
    let f = filter.cleaned();
    let per_page = per_page.clamp(1, 200);
    let page = page.max(1);
    let total: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM waitlist_entries WHERE {FILTER_SQL}"))
        .bind(&f.q)
        .bind(&f.status)
        .bind(&f.source)
        .bind(&f.business_type)
        .fetch_one(pool)
        .await?;
    let entries = sqlx::query_as(&format!(
        "SELECT {ENTRY_COLUMNS} FROM waitlist_entries WHERE {FILTER_SQL} ORDER BY priority DESC, created_at LIMIT $5 OFFSET $6"
    ))
    .bind(&f.q)
    .bind(&f.status)
    .bind(&f.source)
    .bind(&f.business_type)
    .bind(per_page)
    .bind((page - 1) * per_page)
    .fetch_all(pool)
    .await?;
    Ok(EntryPage { entries, total, page, per_page })
}

pub async fn all_entries(pool: &PgPool, filter: &Filter) -> Result<Vec<Entry>, sqlx::Error> {
    let f = filter.cleaned();
    sqlx::query_as(&format!("SELECT {ENTRY_COLUMNS} FROM waitlist_entries WHERE {FILTER_SQL} ORDER BY priority DESC, created_at"))
        .bind(&f.q)
        .bind(&f.status)
        .bind(&f.source)
        .bind(&f.business_type)
        .fetch_all(pool)
        .await
}

fn csv_cell(value: &str) -> String {
    let value = if value.starts_with(['=', '+', '-', '@']) { format!("'{value}") } else { value.to_string() };
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

pub fn to_csv(entries: &[Entry]) -> String {
    let mut out = String::from("email,name,business_name,business_type,building,locale,source,status,utm_source,utm_campaign,referrer_host,joined_at,verified_at,last_emailed_at\n");
    for e in entries {
        let row = [
            e.email.as_str(),
            &e.name,
            &e.business_name,
            &e.business_type,
            &e.building,
            &e.locale,
            &e.source,
            &e.status,
            &e.utm_source,
            &e.utm_campaign,
            &e.referrer_host,
            &e.created_at.to_rfc3339(),
            &e.verified_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
            &e.last_emailed_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
        ];
        out.push_str(&row.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    out
}

const AUDIENCE_SQL: &str = "status NOT IN ('pending', 'unsubscribed') AND ($1::text IS NULL OR email ILIKE '%' || $1 || '%' OR name ILIKE '%' || $1 || '%' OR business_name ILIKE '%' || $1 || '%') \
     AND ($2::text IS NULL OR status = $2) AND ($3::text IS NULL OR source = $3) AND ($4::text IS NULL OR business_type = $4)";

pub async fn reach(pool: &PgPool, audience: &Filter) -> Result<i64, sqlx::Error> {
    let f = audience.cleaned();
    let matching: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM waitlist_entries WHERE {AUDIENCE_SQL}"))
        .bind(&f.q)
        .bind(&f.status)
        .bind(&f.source)
        .bind(&f.business_type)
        .fetch_one(pool)
        .await?;
    Ok(f.limit.map_or(matching, |n| n.min(matching)))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Draft {
    pub subject: String,
    pub body: String,
    #[serde(default)]
    pub action_label: String,
    #[serde(default)]
    pub action_url: String,
    #[serde(default)]
    pub audience: Filter,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Campaign {
    pub id: Uuid,
    pub wave: i32,
    pub subject: String,
    pub body: String,
    pub action_label: String,
    pub action_url: String,
    pub audience: sqlx::types::Json<Filter>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub sent_at: Option<DateTime<Utc>>,
    pub queued: i64,
    pub sent: i64,
    pub failed: i64,
    pub unsubscribed: i64,
}

const CAMPAIGN_SQL: &str = "SELECT c.id, c.wave, c.subject, c.body, c.action_label, c.action_url, c.audience, c.status, c.created_at, c.sent_at, \
     count(o.id) FILTER (WHERE o.status = 'queued' AND NOT o.is_test) AS queued, \
     count(o.id) FILTER (WHERE o.status = 'sent' AND NOT o.is_test) AS sent, \
     count(o.id) FILTER (WHERE o.status = 'failed' AND NOT o.is_test) AS failed, \
     count(o.id) FILTER (WHERE e.status = 'unsubscribed' AND NOT o.is_test) AS unsubscribed \
     FROM waitlist_campaigns c LEFT JOIN waitlist_outbox o ON o.campaign_id = c.id LEFT JOIN waitlist_entries e ON e.id = o.entry_id";

pub async fn campaigns(pool: &PgPool) -> Result<Vec<Campaign>, sqlx::Error> {
    sqlx::query_as(&format!("{CAMPAIGN_SQL} GROUP BY c.id ORDER BY c.wave DESC")).fetch_all(pool).await
}

pub async fn campaign(pool: &PgPool, id: Uuid) -> Result<Option<Campaign>, sqlx::Error> {
    sqlx::query_as(&format!("{CAMPAIGN_SQL} WHERE c.id = $1 GROUP BY c.id")).bind(id).fetch_optional(pool).await
}

#[derive(Debug, Clone, PartialEq)]
pub enum DraftProblem {
    NoSubject,
    NoBody,
    BadLink,
}

pub fn check_draft(draft: &Draft) -> Result<(), DraftProblem> {
    if draft.subject.trim().is_empty() {
        return Err(DraftProblem::NoSubject);
    }
    if draft.body.trim().is_empty() {
        return Err(DraftProblem::NoBody);
    }
    let url = draft.action_url.trim();
    if !url.is_empty() && !(url.starts_with("https://") || (url.starts_with('/') && !url.starts_with("//"))) {
        return Err(DraftProblem::BadLink);
    }
    Ok(())
}

pub async fn create_campaign(pool: &PgPool, by: Uuid, draft: &Draft) -> Result<Campaign, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO waitlist_campaigns (subject, body, action_label, action_url, audience, wave, created_by) \
         VALUES ($1, $2, $3, $4, $5, (SELECT COALESCE(max(wave), 0) + 1 FROM waitlist_campaigns), $6) RETURNING id",
    )
    .bind(clip(&draft.subject, 200))
    .bind(clip(&draft.body, 10_000))
    .bind(clip(&draft.action_label, 60))
    .bind(clip(&draft.action_url, 500))
    .bind(sqlx::types::Json(draft.audience.cleaned()))
    .bind(by)
    .fetch_one(pool)
    .await?;
    Ok(campaign(pool, id).await?.expect("the campaign was just made"))
}

pub async fn queue_test(pool: &PgPool, id: Uuid, to: &str) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("INSERT INTO waitlist_outbox (campaign_id, to_email, is_test) SELECT id, $2, true FROM waitlist_campaigns WHERE id = $1")
        .bind(id)
        .bind(to)
        .execute(pool)
        .await?;
    Ok(done.rows_affected() > 0)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sent {
    Queued(i64),
    AlreadySent,
    Missing,
}

pub async fn send_campaign(pool: &PgPool, id: Uuid) -> Result<Sent, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, sqlx::types::Json<Filter>)> =
        sqlx::query_as("SELECT status, audience FROM waitlist_campaigns WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((status, audience)) = row else { return Ok(Sent::Missing) };
    if status != "draft" {
        return Ok(Sent::AlreadySent);
    }
    let f = audience.0.cleaned();
    let queued = sqlx::query(&format!(
        "INSERT INTO waitlist_outbox (campaign_id, entry_id, to_email) \
         SELECT $5, id, email FROM waitlist_entries WHERE {AUDIENCE_SQL} ORDER BY priority DESC, created_at LIMIT $6"
    ))
    .bind(&f.q)
    .bind(&f.status)
    .bind(&f.source)
    .bind(&f.business_type)
    .bind(id)
    .bind(f.limit.unwrap_or(i64::MAX))
    .execute(&mut *tx)
    .await?
    .rows_affected() as i64;
    sqlx::query(
        "UPDATE waitlist_entries SET status = CASE WHEN status = 'waiting' THEN 'emailed' ELSE status END \
         WHERE id IN (SELECT entry_id FROM waitlist_outbox WHERE campaign_id = $1 AND NOT is_test)",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE waitlist_campaigns SET status = 'sending', sent_at = now() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Sent::Queued(queued))
}

type OutboxRow = (i64, Uuid, Option<Uuid>, String, i32, String, String, String, String, Option<String>, Option<String>, Option<String>);

pub async fn drain_outbox(pool: &PgPool, mailer: &dyn Mailer, batch: i64) -> Result<usize, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows: Vec<OutboxRow> = sqlx::query_as(
        "SELECT o.id, o.campaign_id, o.entry_id, o.to_email, o.attempts, c.subject, c.body, c.action_label, c.action_url, e.name, e.locale, e.unsubscribe_token \
         FROM waitlist_outbox o JOIN waitlist_campaigns c ON c.id = o.campaign_id LEFT JOIN waitlist_entries e ON e.id = o.entry_id \
         WHERE o.status = 'queued' ORDER BY o.id LIMIT $1 FOR UPDATE OF o SKIP LOCKED",
    )
    .bind(batch)
    .fetch_all(&mut *tx)
    .await?;
    let app = crate::public_url::app_url();
    let mut campaigns = Vec::new();
    for (id, campaign_id, entry_id, to, attempts, subject, body, action_label, action_url, name, locale, token) in &rows {
        let locale = Locale::from_code_or_default(locale.as_deref());
        let email = wave_email(to, subject, body, action_label, action_url, name.as_deref().unwrap_or(""), locale, token.as_deref(), app.as_deref());
        let unsubscribed = match entry_id {
            Some(entry) => sqlx::query_scalar::<_, bool>("SELECT status = 'unsubscribed' FROM waitlist_entries WHERE id = $1").bind(entry).fetch_one(&mut *tx).await?,
            None => false,
        };
        if unsubscribed {
            sqlx::query("UPDATE waitlist_outbox SET status = 'failed', last_error = 'unsubscribed' WHERE id = $1").bind(id).execute(&mut *tx).await?;
        } else {
            match mailer.send(email).await {
                Ok(()) => {
                    sqlx::query("UPDATE waitlist_outbox SET status = 'sent', sent_at = now(), attempts = attempts + 1 WHERE id = $1").bind(id).execute(&mut *tx).await?;
                    if let Some(entry) = entry_id {
                        sqlx::query("UPDATE waitlist_entries SET last_emailed_at = now() WHERE id = $1").bind(entry).execute(&mut *tx).await?;
                    }
                }
                Err(e) => {
                    let status = if attempts + 1 >= SEND_ATTEMPTS { "failed" } else { "queued" };
                    sqlx::query("UPDATE waitlist_outbox SET status = $2, attempts = attempts + 1, last_error = $3 WHERE id = $1")
                        .bind(id)
                        .bind(status)
                        .bind(clip(&e.to_string(), 500))
                        .execute(&mut *tx)
                        .await?;
                }
            }
        }
        if !campaigns.contains(campaign_id) {
            campaigns.push(*campaign_id);
        }
    }
    for campaign_id in campaigns {
        sqlx::query(
            "UPDATE waitlist_campaigns SET status = 'sent' WHERE id = $1 AND status = 'sending' \
             AND NOT EXISTS (SELECT 1 FROM waitlist_outbox WHERE campaign_id = $1 AND status = 'queued')",
        )
        .bind(campaign_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(rows.len())
}

#[allow(clippy::too_many_arguments)]
pub fn wave_email(to: &str, subject: &str, body: &str, action_label: &str, action_url: &str, name: &str, locale: Locale, token: Option<&str>, app: Option<&str>) -> nomi_mail::Email {
    let greeting = match name.trim() {
        "" => locale.t("waitlist.wave_greeting"),
        name => locale.tf("waitlist.wave_greeting_named", &[("name", name)]),
    };
    let paragraphs = std::iter::once(greeting)
        .chain(body.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).map(str::to_string))
        .collect();
    let url = match (action_url.trim(), app) {
        ("", _) => None,
        (path, Some(app)) if path.starts_with('/') => Some(format!("{app}{path}")),
        (path, None) if path.starts_with('/') => None,
        (url, _) => Some(url.to_string()),
    };
    let action = url.filter(|_| !action_label.trim().is_empty()).map(|url| Action { label: action_label.trim().to_string(), url });
    branded(to, subject.to_string(), subject.to_string(), paragraphs, action, locale, token, app)
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct BetaState {
    pub beta: String,
    pub staff_domains: Vec<String>,
    pub changed_at: DateTime<Utc>,
}

pub async fn beta_state(pool: &PgPool) -> Result<BetaState, sqlx::Error> {
    sqlx::query_as("SELECT beta, staff_domains, changed_at FROM platform_access WHERE singleton").fetch_one(pool).await
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BetaPreview {
    pub beta_users: i64,
    pub already_on_list: i64,
    pub staff: i64,
}

const BETA_USERS_SQL: &str = "FROM users u JOIN web_credentials wc ON wc.user_id = u.id WHERE u.deleted_at IS NULL AND u.erased_at IS NULL";

pub async fn beta_preview(pool: &PgPool) -> Result<BetaPreview, sqlx::Error> {
    let (beta_users, already_on_list, staff): (i64, i64, i64) = sqlx::query_as(&format!(
        "SELECT count(*) FILTER (WHERE NOT nomi_is_staff(u.id)), \
                count(*) FILTER (WHERE NOT nomi_is_staff(u.id) AND EXISTS (SELECT 1 FROM waitlist_entries w WHERE lower(w.email) = lower(wc.email))), \
                count(*) FILTER (WHERE nomi_is_staff(u.id)) {BETA_USERS_SQL}"
    ))
    .fetch_one(pool)
    .await?;
    Ok(BetaPreview { beta_users, already_on_list, staff })
}

pub async fn close_beta(pool: &PgPool, by: Uuid) -> Result<i64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE platform_access SET beta = 'closed', changed_by = $1, changed_at = now() WHERE singleton").bind(by).execute(&mut *tx).await?;
    let moved = sqlx::query(
        "INSERT INTO waitlist_entries (email, name, locale, source, priority, user_id, status, verified_at) \
         SELECT lower(wc.email), COALESCE(p.display_name, ''), COALESCE(pref.language, 'id'), 'beta', true, u.id, \
                CASE WHEN COALESCE(pref.email_promos, false) THEN 'waiting' ELSE 'unsubscribed' END, now() \
         FROM users u JOIN web_credentials wc ON wc.user_id = u.id \
         LEFT JOIN user_profiles p ON p.user_id = u.id LEFT JOIN user_preferences pref ON pref.user_id = u.id \
         WHERE u.deleted_at IS NULL AND u.erased_at IS NULL AND NOT nomi_is_staff(u.id) \
         ON CONFLICT ((lower(email))) DO UPDATE SET priority = true, user_id = EXCLUDED.user_id, \
             verified_at = COALESCE(waitlist_entries.verified_at, now()), \
             status = CASE WHEN waitlist_entries.status = 'pending' THEN EXCLUDED.status ELSE waitlist_entries.status END",
    )
    .execute(&mut *tx)
    .await?
    .rows_affected() as i64;
    tx.commit().await?;
    Ok(moved)
}

pub async fn open_beta(pool: &PgPool, by: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE platform_access SET beta = 'open', changed_by = $1, changed_at = now() WHERE singleton").bind(by).execute(pool).await?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BetaStory {
    pub apps_built: i64,
    pub builders: i64,
    pub chats: i64,
}

pub async fn beta_story(pool: &PgPool) -> Result<BetaStory, sqlx::Error> {
    let (apps_built, builders, chats): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM projects), \
                (SELECT count(*) FROM users u WHERE u.deleted_at IS NULL AND u.erased_at IS NULL AND NOT nomi_is_staff(u.id)), \
                (SELECT count(*) FROM sessions)",
    )
    .fetch_one(pool)
    .await?;
    Ok(BetaStory { apps_built, builders, chats })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_the_way_each_language_writes_them() {
        let launch = NaiveDate::from_ymd_opt(2027, 2, 7).unwrap();
        assert_eq!(short_date(launch, Locale::Id), "7 Feb 2027");
        assert_eq!(short_date(NaiveDate::from_ymd_opt(2026, 8, 17).unwrap(), Locale::Id), "17 Agu 2026");
        assert_eq!(short_date(NaiveDate::from_ymd_opt(2026, 8, 17).unwrap(), Locale::En), "17 Aug 2026");
    }

    #[test]
    fn csv_cells_are_quoted_and_cannot_run_formulas() {
        assert_eq!(csv_cell("Kopi Senja, Bandung"), "\"Kopi Senja, Bandung\"");
        assert_eq!(csv_cell("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_cell("Budi"), "Budi");
    }

    #[test]
    fn an_address_is_kept_only_as_a_hash() {
        let hash = address_hash(Some("203.0.113.9"));
        assert_eq!(hash.len(), 64);
        assert!(!hash.contains("203"));
        assert_eq!(address_hash(Some("  ")), "");
        assert_eq!(address_hash(None), "");
    }

    #[test]
    fn a_draft_needs_a_subject_a_body_and_a_safe_link() {
        let draft = |subject: &str, body: &str, url: &str| Draft {
            subject: subject.into(),
            body: body.into(),
            action_label: "Buka".into(),
            action_url: url.into(),
            audience: Filter::default(),
        };
        assert_eq!(check_draft(&draft("", "isi", "")), Err(DraftProblem::NoSubject));
        assert_eq!(check_draft(&draft("Kabar", " ", "")), Err(DraftProblem::NoBody));
        assert_eq!(check_draft(&draft("Kabar", "isi", "javascript:alert(1)")), Err(DraftProblem::BadLink));
        assert_eq!(check_draft(&draft("Kabar", "isi", "//evil.example")), Err(DraftProblem::BadLink));
        assert_eq!(check_draft(&draft("Kabar", "isi", "/manifesto")), Ok(()));
        assert_eq!(check_draft(&draft("Kabar", "isi", "https://nomi.build")), Ok(()));
    }

    #[test]
    fn a_filter_drops_what_it_does_not_know() {
        let f = Filter { q: Some("  ".into()), status: Some("vip".into()), source: Some("beta".into()), business_type: Some("umkm".into()), limit: Some(0) }.cleaned();
        assert_eq!(f, Filter { q: None, status: None, source: Some("beta".into()), business_type: Some("umkm".into()), limit: None });
    }

    #[test]
    fn a_wave_greets_by_name_and_links_into_the_app() {
        let email = wave_email("budi@kopisenja.id", "Kabar dari Nomi", "Paragraf satu.\n\nParagraf dua.", "Baca manifesto", "/manifesto", "Budi", Locale::Id, Some("tok"), Some("https://nomi.build"));
        assert_eq!(email.subject, "Kabar dari Nomi");
        assert!(email.text.contains("Budi"));
        assert!(email.text.contains("Paragraf dua."));
        assert!(email.text.contains("https://nomi.build/manifesto"));
        assert_eq!(email.list_unsubscribe.as_deref(), Some("https://nomi.build/unsubscribe/tok/one-click"));
    }
}
