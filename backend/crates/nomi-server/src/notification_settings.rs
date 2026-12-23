//! How each kind of notification reaches a person (Settings › Notifications): by push, by email
//! and in the in-app inbox ("web"), per type. Each type has its own defaults, some channels can't
//! be switched off (receipts, account notices), and some types have only some channels (chat
//! replies and reminders are pushes).
//!
//! Choices live in `notification_settings`, one sparse row per type. Two keep their old homes,
//! since other code reads them: the reminders push (`user_preferences.push_reminders`, the
//! reminders worker) and news email (`user_preferences.email_promos`, unsubscribe links). The old
//! all-or-nothing `email_account` switch still holds for a type whose email was never set here.

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::notifications::Kind;

/// A kind of notification, as Settings › Notifications lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    DeployFailures,
    DeployReady,
    AppHealth,
    PublishRequests,
    ProjectTransfers,
    Billing,
    Usage,
    TeamAndAccount,
    ChatReplies,
    Reminders,
    Routines,
    News,
}

/// Where a notification can reach a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Push,
    Email,
    Web,
}

impl Channel {
    pub const ALL: [Channel; 3] = [Channel::Push, Channel::Email, Channel::Web];

    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Push => "push",
            Channel::Email => "email",
            Channel::Web => "web",
        }
    }
}

/// One channel of a type: on by default or not, and whether it can be switched off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub default: bool,
    pub locked: bool,
}

const ON: Option<Rule> = Some(Rule { default: true, locked: false });
const OFF: Option<Rule> = Some(Rule { default: false, locked: false });
const ALWAYS: Option<Rule> = Some(Rule { default: true, locked: true });
const NONE: Option<Rule> = None;

/// The groups, in the page's order, with their types in order.
pub const GROUPS: &[(&str, &[Category])] = &[
    ("projects", &[Category::DeployFailures, Category::DeployReady, Category::AppHealth, Category::PublishRequests, Category::ProjectTransfers]),
    ("account", &[Category::Billing, Category::Usage, Category::TeamAndAccount]),
    ("crew", &[Category::ChatReplies, Category::Reminders, Category::Routines]),
    ("news", &[Category::News]),
];

impl Category {
    pub fn key(self) -> &'static str {
        match self {
            Category::DeployFailures => "deploy_failures",
            Category::DeployReady => "deploy_ready",
            Category::AppHealth => "app_health",
            Category::PublishRequests => "publish_requests",
            Category::ProjectTransfers => "project_transfers",
            Category::Billing => "billing",
            Category::Usage => "usage",
            Category::TeamAndAccount => "team_and_account",
            Category::ChatReplies => "chat_replies",
            Category::Reminders => "reminders",
            Category::Routines => "routines",
            Category::News => "news",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        GROUPS.iter().flat_map(|(_, types)| types.iter().copied()).find(|c| c.key() == key)
    }

    /// The type a notice of `kind` is, when its sender doesn't say (deploys say).
    pub fn for_kind(kind: Kind) -> Self {
        match kind {
            Kind::Account => Category::TeamAndAccount,
            Kind::Subscription => Category::Billing,
            Kind::Quota => Category::Usage,
            Kind::Promo => Category::News,
            Kind::Deploy => Category::DeployFailures,
            Kind::Project => Category::ProjectTransfers,
            Kind::Routine => Category::Routines,
        }
    }

    /// The type's push, email and web rules (None: it has no such channel).
    pub fn rules(self) -> [Option<Rule>; 3] {
        match self {
            Category::DeployFailures | Category::PublishRequests | Category::ProjectTransfers | Category::Usage => [ON, ON, ON],
            Category::DeployReady | Category::AppHealth | Category::Routines => [ON, OFF, ON],
            Category::Billing => [ON, ALWAYS, ALWAYS],
            Category::TeamAndAccount => [ON, ON, ALWAYS],
            Category::ChatReplies | Category::Reminders => [ON, NONE, NONE],
            Category::News => [OFF, OFF, ON],
        }
    }

    fn rule(self, channel: Channel) -> Option<Rule> {
        self.rules()[channel as usize]
    }
}

/// Whether a notice of one type goes out by each channel, for one person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Channels {
    pub push: bool,
    pub email: bool,
    pub web: bool,
}

/// What a person has chosen, and the old switches that still count.
struct Stored {
    row: Option<(Option<bool>, Option<bool>, Option<bool>)>,
    email_account: bool,
    email_promos: bool,
    push_reminders: bool,
}

async fn stored(pool: &PgPool, user_id: Uuid, category: Category) -> Result<Stored, sqlx::Error> {
    let row: Option<(Option<bool>, Option<bool>, Option<bool>)> =
        sqlx::query_as("SELECT push, email, web FROM notification_settings WHERE user_id = $1 AND category = $2").bind(user_id).bind(category.key()).fetch_optional(pool).await?;
    let prefs: Option<(bool, bool, Option<bool>)> =
        sqlx::query_as("SELECT email_account, email_promos, push_reminders FROM user_preferences WHERE user_id = $1").bind(user_id).fetch_optional(pool).await?;
    let (email_account, email_promos, push_reminders) = prefs.map(|(a, p, r)| (a, p, r.unwrap_or(true))).unwrap_or((true, false, true));
    Ok(Stored { row, email_account, email_promos, push_reminders })
}

fn resolve(category: Category, stored: &Stored) -> Channels {
    let chosen = |channel: Channel| -> Option<bool> {
        let (push, email, web) = stored.row?;
        match channel {
            Channel::Push => push,
            Channel::Email => email,
            Channel::Web => web,
        }
    };
    let value = |channel: Channel| -> bool {
        let Some(rule) = category.rule(channel) else { return false };
        if rule.locked {
            return rule.default;
        }
        match (category, channel) {
            (Category::Reminders, Channel::Push) => return stored.push_reminders,
            (Category::News, Channel::Email) => return stored.email_promos,
            _ => {}
        }
        if let Some(choice) = chosen(channel) {
            return choice;
        }
        if channel == Channel::Email && !stored.email_account {
            return false;
        }
        rule.default
    };
    Channels { push: value(Channel::Push), email: value(Channel::Email), web: value(Channel::Web) }
}

/// How a notice of `category` reaches `user_id`.
pub async fn channels_for(pool: &PgPool, user_id: Uuid, category: Category) -> Result<Channels, sqlx::Error> {
    Ok(resolve(category, &stored(pool, user_id, category).await?))
}

#[derive(Debug)]
pub enum SetError {
    /// This channel of this type can't be switched off.
    Locked,
    /// This type has no such channel.
    Unavailable,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for SetError {
    fn from(e: sqlx::Error) -> Self {
        SetError::Db(e)
    }
}

/// Switches one channel of one type on or off for `user_id`.
pub async fn set(pool: &PgPool, user_id: Uuid, category: Category, channel: Channel, enabled: bool) -> Result<(), SetError> {
    let rule = category.rule(channel).ok_or(SetError::Unavailable)?;
    if rule.locked {
        return Err(SetError::Locked);
    }
    match (category, channel) {
        (Category::Reminders, Channel::Push) => {
            sqlx::query("INSERT INTO user_preferences (user_id, push_reminders) VALUES ($1, $2) ON CONFLICT (user_id) DO UPDATE SET push_reminders = $2, updated_at = now()")
                .bind(user_id)
                .bind(enabled)
                .execute(pool)
                .await?;
        }
        (Category::News, Channel::Email) => {
            sqlx::query("INSERT INTO user_preferences (user_id, email_promos) VALUES ($1, $2) ON CONFLICT (user_id) DO UPDATE SET email_promos = $2, updated_at = now()")
                .bind(user_id)
                .bind(enabled)
                .execute(pool)
                .await?;
        }
        _ => {
            // The column comes from Channel::as_str, never from a request.
            let column = channel.as_str();
            let sql = format!(
                "INSERT INTO notification_settings (user_id, category, {column}) VALUES ($1, $2, $3) \
                 ON CONFLICT (user_id, category) DO UPDATE SET {column} = $3, updated_at = now()"
            );
            sqlx::query(&sql).bind(user_id).bind(category.key()).bind(enabled).execute(pool).await?;
        }
    }
    Ok(())
}

/// The old all-emails switch (`PUT /api/notifications/preferences` `email_account`): every type's
/// email choice made here goes, so the switch decides again.
pub async fn clear_email_choices(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE notification_settings SET email = NULL, updated_at = now() WHERE user_id = $1").bind(user_id).execute(pool).await?;
    Ok(())
}

/// One type on the settings page.
#[derive(Debug, Clone, Serialize)]
pub struct TypeView {
    pub key: &'static str,
    pub push: bool,
    pub email: bool,
    pub web: bool,
    /// The channels that can't be switched off.
    pub locked: Vec<&'static str>,
    /// The channels this type has.
    pub channels: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupView {
    pub key: &'static str,
    pub types: Vec<TypeView>,
}

/// Every type, grouped, as `user_id` has them.
pub async fn page(pool: &PgPool, user_id: Uuid) -> Result<Vec<GroupView>, sqlx::Error> {
    let mut groups = Vec::new();
    for (key, types) in GROUPS {
        let mut views = Vec::new();
        for &category in *types {
            let channels = channels_for(pool, user_id, category).await?;
            let rules = category.rules();
            views.push(TypeView {
                key: category.key(),
                push: channels.push,
                email: channels.email,
                web: channels.web,
                locked: Channel::ALL.iter().filter(|c| rules[**c as usize].is_some_and(|r| r.locked)).map(|c| c.as_str()).collect(),
                channels: Channel::ALL.iter().filter(|c| rules[**c as usize].is_some()).map(|c| c.as_str()).collect(),
            });
        }
        groups.push(GroupView { key, types: views });
    }
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_is_listed_once_and_parses_back() {
        let all: Vec<Category> = GROUPS.iter().flat_map(|(_, t)| t.iter().copied()).collect();
        assert_eq!(all.len(), 12);
        for c in &all {
            assert_eq!(Category::parse(c.key()), Some(*c));
        }
        assert_eq!(Category::parse("nope"), None);
    }

    #[test]
    fn a_locked_channel_is_on_and_a_missing_one_off_whatever_was_stored() {
        let stored = Stored { row: Some((Some(false), Some(false), Some(false))), email_account: false, email_promos: false, push_reminders: true };
        assert_eq!(resolve(Category::Billing, &stored), Channels { push: false, email: true, web: true });
        assert_eq!(resolve(Category::ChatReplies, &stored), Channels { push: false, email: false, web: false });
    }
}
