use nomi_settings::config::{self, Section, PLAYGROUND};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::Tokens;

const TOKEN_BUDGET: i64 = 10_000_000;
const SESSIONS_PER_ADDRESS: i64 = 3;
const KEEP_DAYS: i64 = 7;
pub const PROVIDER: &str = "deepseek";
pub const PLAN: &str = "playground";

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub model: Option<Uuid>,
    pub token_budget: i64,
    pub sessions_per_address: i64,
    pub keep_days: i64,
}

impl Settings {
    pub fn from_section(section: &Section) -> Self {
        let number = |field: &str, fallback: i64| section.number(field).map_or(fallback, |n| i64::try_from(n).unwrap_or(i64::MAX));
        Self {
            enabled: section.get("enabled").as_deref() == Some("on"),
            model: section.get("model").and_then(|id| id.trim().parse().ok()),
            token_budget: number("token_budget", TOKEN_BUDGET),
            sessions_per_address: number("sessions_per_address", SESSIONS_PER_ADDRESS),
            keep_days: number("keep_days", KEEP_DAYS),
        }
    }

    pub async fn saved(pool: &PgPool) -> Result<Self, sqlx::Error> {
        Ok(Self::from_section(&config::load(pool, None, &PLAYGROUND).await?.with_env(|_| None)))
    }
}

pub async fn model(pool: &PgPool, settings: &Settings) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM admin_llm_models WHERE enabled AND provider = $1 AND ($2::uuid IS NULL OR id = $2) ORDER BY created_at LIMIT 1",
    )
    .bind(PROVIDER)
    .bind(settings.model)
    .fetch_optional(pool)
    .await
}

pub async fn is_visitor(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    is_visitor_in(&mut *pool.acquire().await?, user_id).await
}

pub async fn is_visitor_in(conn: &mut PgConnection, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND is_playground)").bind(user_id).fetch_one(conn).await
}

pub async fn used_tokens(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT used_tokens FROM playground_budget").fetch_one(pool).await
}

pub async fn used_up(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let used: Option<i64> = sqlx::query_scalar("SELECT b.used_tokens FROM users u CROSS JOIN playground_budget b WHERE u.id = $1 AND u.is_playground")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    let Some(used) = used else { return Ok(false) };
    Ok(used >= Settings::saved(pool).await?.token_budget || crate::allowance_used_up(pool, user_id).await?)
}

pub async fn count(pool: &PgPool, user_id: Uuid, tokens: Tokens) -> Result<(), sqlx::Error> {
    let counted = tokens.counted();
    if counted == 0 {
        return Ok(());
    }
    sqlx::query("UPDATE playground_budget SET used_tokens = used_tokens + $2, updated_at = now() WHERE EXISTS (SELECT 1 FROM users WHERE id = $1 AND is_playground)")
        .bind(user_id)
        .bind(counted)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_fields_take_the_demo_defaults() {
        let settings = Settings::from_section(&Section::default());
        assert_eq!(settings, Settings { enabled: false, model: None, token_budget: 10_000_000, sessions_per_address: 3, keep_days: 7 });
        let saved = Settings::from_section(&Section::from_pairs([("enabled", "on"), ("token_budget", "2000000"), ("model", "bukan-uuid")]));
        assert_eq!((saved.enabled, saved.token_budget, saved.model), (true, 2_000_000, None));
    }

    #[test]
    fn the_budget_counts_cached_input_at_a_tenth() {
        assert_eq!(Tokens { input: 1200, output: 300, cached_input: 0 }.counted(), 1500);
        assert_eq!(Tokens { input: 1000, output: 0, cached_input: 1000 }.counted(), 100);
    }
}
