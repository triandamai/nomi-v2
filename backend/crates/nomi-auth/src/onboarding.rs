use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub const GOALS: &[&str] = &["business_app", "website", "internal_tool", "brand_material", "other"];
pub const CODE_COMFORT: &[&str] = &["never", "some", "fluent"];
pub const HEARD_FROM: &[&str] = &["instagram", "tiktok", "youtube", "google", "ai_assistant", "friend", "community", "x", "facebook", "other"];
pub const ROLES: &[&str] = &["business_owner", "founder", "ceo", "builder", "engineer", "designer", "marketer", "freelancer", "student", "other"];
pub const BUSINESS_TYPES: &[&str] = &["food_beverage", "retail", "services", "creative", "technology", "education", "health_beauty", "other"];
pub const TEAM_SIZES: &[&str] = &["1_5", "6_10", "11_50", "51_200", "201_plus"];
pub const STEPS: std::ops::RangeInclusive<i16> = 1..=5;
pub const DESCRIPTION_LIMIT: usize = 1000;
pub const LINK_LIMIT: usize = 300;
pub const HEARD_FROM_OTHER_LIMIT: usize = 120;
const ATTRIBUTION_LIMIT: usize = 120;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attribution {
    pub utm_source: Option<String>,
    pub utm_medium: Option<String>,
    pub utm_campaign: Option<String>,
    pub utm_term: Option<String>,
    pub utm_content: Option<String>,
    pub referrer_host: Option<String>,
}

fn kept(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().chars().take(ATTRIBUTION_LIMIT).collect::<String>()).filter(|v| !v.is_empty())
}

impl Attribution {
    pub fn cleaned(self) -> Self {
        Attribution {
            utm_source: kept(self.utm_source),
            utm_medium: kept(self.utm_medium),
            utm_campaign: kept(self.utm_campaign),
            utm_term: kept(self.utm_term),
            utm_content: kept(self.utm_content),
            referrer_host: kept(self.referrer_host),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Attribution::default()
    }
}

pub async fn open(conn: &mut PgConnection, user_id: Uuid, attribution: &Attribution) -> Result<(), sqlx::Error> {
    let a = attribution.clone().cleaned();
    sqlx::query(
        "INSERT INTO user_onboarding (user_id, signup_utm_source, signup_utm_medium, signup_utm_campaign, signup_utm_term, signup_utm_content, signup_referrer_host) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(a.utm_source)
    .bind(a.utm_medium)
    .bind(a.utm_campaign)
    .bind(a.utm_term)
    .bind(a.utm_content)
    .bind(a.referrer_host)
    .execute(&mut *conn)
    .await?;
    crate::crew::start_with_the_builders(conn, user_id).await
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, sqlx::FromRow)]
pub struct Answers {
    pub goal: Option<String>,
    pub code_comfort: Option<String>,
    pub heard_from: Option<String>,
    pub heard_from_other: Option<String>,
    pub business_description: Option<String>,
    pub business_link: Option<String>,
    pub role: Option<String>,
    pub business_type: Option<String>,
    pub team_size: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Onboarding {
    pub needed: bool,
    pub step: i16,
    pub skipped: bool,
    pub ask_later: bool,
    pub answers: Answers,
}

impl Onboarding {
    fn none() -> Self {
        Onboarding { needed: false, step: *STEPS.start(), skipped: false, ask_later: false, answers: Answers::default() }
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    step: i16,
    skipped: bool,
    completed: bool,
    ask_later: bool,
    #[sqlx(flatten)]
    answers: Answers,
}

const SELECT: &str = "SELECT step, skipped, completed_at IS NOT NULL AS completed, \
                      completed_at IS NOT NULL AND asked_later_at IS NULL AND (role IS NULL OR business_type IS NULL) \
                        AND EXISTS (SELECT 1 FROM build_journeys j JOIN projects p ON p.id = j.project_id WHERE p.user_id = $1 AND j.first_version_at IS NOT NULL) AS ask_later, \
                      goal, code_comfort, heard_from, heard_from_other, business_description, business_link, role, business_type, team_size \
                      FROM user_onboarding WHERE user_id = $1";

async fn row(pool: &PgPool, user_id: Uuid) -> Result<Option<Row>, sqlx::Error> {
    sqlx::query_as(SELECT).bind(user_id).fetch_optional(pool).await
}

impl From<Row> for Onboarding {
    fn from(row: Row) -> Self {
        Onboarding { needed: !row.completed, step: row.step, skipped: row.skipped, ask_later: row.ask_later, answers: row.answers }
    }
}

pub async fn load(pool: &PgPool, user_id: Uuid) -> Result<Onboarding, sqlx::Error> {
    Ok(row(pool, user_id).await?.map(Onboarding::from).unwrap_or_else(Onboarding::none))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Changes {
    pub step: Option<i16>,
    pub goal: Option<String>,
    pub code_comfort: Option<String>,
    pub heard_from: Option<String>,
    pub heard_from_other: Option<String>,
    pub business_description: Option<String>,
    pub business_link: Option<String>,
    pub role: Option<String>,
    pub business_type: Option<String>,
    pub team_size: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChangeError {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("this account has no onboarding")]
    NoOnboarding,
    #[error("onboarding is already finished")]
    Completed,
    #[error("onboarding isn't finished yet")]
    NotFinished,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

fn choice(value: Option<String>, allowed: &[&str], error: &'static str) -> Result<Option<Option<String>>, ChangeError> {
    match value.map(|v| v.trim().to_string()) {
        None => Ok(None),
        Some(v) if v.is_empty() => Ok(Some(None)),
        Some(v) if allowed.contains(&v.as_str()) => Ok(Some(Some(v))),
        Some(_) => Err(ChangeError::Invalid(error)),
    }
}

fn text(value: Option<String>, limit: usize, error: &'static str) -> Result<Option<Option<String>>, ChangeError> {
    match value.map(|v| v.trim().to_string()) {
        None => Ok(None),
        Some(v) if v.is_empty() => Ok(Some(None)),
        Some(v) if v.chars().count() <= limit => Ok(Some(Some(v))),
        Some(_) => Err(ChangeError::Invalid(error)),
    }
}

struct Checked {
    step: Option<i16>,
    goal: Option<Option<String>>,
    code_comfort: Option<Option<String>>,
    heard_from: Option<Option<String>>,
    heard_from_other: Option<Option<String>>,
    business_description: Option<Option<String>>,
    business_link: Option<Option<String>>,
    role: Option<Option<String>>,
    business_type: Option<Option<String>>,
    team_size: Option<Option<String>>,
}

impl Changes {
    fn checked(self) -> Result<Checked, ChangeError> {
        if self.step.is_some_and(|s| !STEPS.contains(&s)) {
            return Err(ChangeError::Invalid("invalid_step"));
        }
        Ok(Checked {
            step: self.step,
            goal: choice(self.goal, GOALS, "invalid_goal")?,
            code_comfort: choice(self.code_comfort, CODE_COMFORT, "invalid_code_comfort")?,
            heard_from: choice(self.heard_from, HEARD_FROM, "invalid_heard_from")?,
            heard_from_other: text(self.heard_from_other, HEARD_FROM_OTHER_LIMIT, "heard_from_other_too_long")?,
            business_description: text(self.business_description, DESCRIPTION_LIMIT, "business_description_too_long")?,
            business_link: text(self.business_link, LINK_LIMIT, "business_link_too_long")?,
            role: choice(self.role, ROLES, "invalid_role")?,
            business_type: choice(self.business_type, BUSINESS_TYPES, "invalid_business_type")?,
            team_size: choice(self.team_size, TEAM_SIZES, "invalid_team_size")?,
        })
    }
}

pub async fn save(pool: &PgPool, user_id: Uuid, changes: Changes) -> Result<Onboarding, ChangeError> {
    let c = changes.checked()?;
    let current = row(pool, user_id).await?.ok_or(ChangeError::NoOnboarding)?;
    if current.completed {
        return Err(ChangeError::Completed);
    }
    let pick = |change: Option<Option<String>>, now: Option<String>| change.unwrap_or(now);
    let a = current.answers;
    sqlx::query(
        "UPDATE user_onboarding SET step = $2, goal = $3, code_comfort = $4, heard_from = $5, heard_from_other = $6, \
         business_description = $7, business_link = $8, role = $9, business_type = $10, team_size = $11 WHERE user_id = $1 AND completed_at IS NULL",
    )
    .bind(user_id)
    .bind(c.step.unwrap_or(current.step))
    .bind(pick(c.goal, a.goal))
    .bind(pick(c.code_comfort, a.code_comfort))
    .bind(pick(c.heard_from, a.heard_from))
    .bind(pick(c.heard_from_other, a.heard_from_other))
    .bind(pick(c.business_description, a.business_description))
    .bind(pick(c.business_link, a.business_link))
    .bind(pick(c.role, a.role))
    .bind(pick(c.business_type, a.business_type))
    .bind(pick(c.team_size, a.team_size))
    .execute(pool)
    .await?;
    Ok(load(pool, user_id).await?)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LaterAnswers {
    pub role: Option<String>,
    pub business_type: Option<String>,
    pub heard_from: Option<String>,
}

pub async fn answer_later(pool: &PgPool, user_id: Uuid, answers: LaterAnswers) -> Result<Onboarding, ChangeError> {
    let role = choice(answers.role, ROLES, "invalid_role")?.flatten();
    let business_type = choice(answers.business_type, BUSINESS_TYPES, "invalid_business_type")?.flatten();
    let heard_from = choice(answers.heard_from, HEARD_FROM, "invalid_heard_from")?.flatten();
    if !row(pool, user_id).await?.ok_or(ChangeError::NoOnboarding)?.completed {
        return Err(ChangeError::NotFinished);
    }
    sqlx::query(
        "UPDATE user_onboarding SET role = COALESCE($2, role), business_type = COALESCE($3, business_type), heard_from = COALESCE($4, heard_from), \
         asked_later_at = COALESCE(asked_later_at, now()) WHERE user_id = $1",
    )
    .bind(user_id)
    .bind(role)
    .bind(business_type)
    .bind(heard_from)
    .execute(pool)
    .await?;
    Ok(load(pool, user_id).await?)
}

pub async fn complete(pool: &PgPool, user_id: Uuid, skipped: bool) -> Result<Onboarding, ChangeError> {
    let found: Option<bool> = sqlx::query_scalar(
        "UPDATE user_onboarding SET completed_at = COALESCE(completed_at, now()), skipped = CASE WHEN completed_at IS NULL THEN $2 ELSE skipped END \
         WHERE user_id = $1 RETURNING true",
    )
    .bind(user_id)
    .bind(skipped)
    .fetch_optional(pool)
    .await?;
    found.ok_or(ChangeError::NoOnboarding)?;
    Ok(load(pool, user_id).await?)
}
