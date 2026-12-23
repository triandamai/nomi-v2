//! What Nomi tells a person outside a chat: plan and quota changes, deploys, promos and account
//! notices. Each is of one type (`notification_settings::Category`), and goes to the in-app inbox,
//! by push and by email as the person set that type in Settings › Notifications.

use std::sync::{Arc, OnceLock};

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_i18n::Locale;
use nomi_mail::layout::{Action, BrandedEmail, EmailOptions, Sender};
use nomi_mail::Mailer;

use crate::notification_settings::{self, Category, Channels};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Account,
    Subscription,
    Quota,
    Promo,
    /// A published project failed, crashed or ran hot.
    Deploy,
    /// A project was moved into one of the person's organizations.
    Project,
    Routine,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Account => "account",
            Kind::Subscription => "subscription",
            Kind::Quota => "quota",
            Kind::Promo => "promo",
            Kind::Deploy => "deploy",
            Kind::Project => "project",
            Kind::Routine => "routine",
        }
    }

}

/// One notification, in the person's language already.
#[derive(Debug, Clone)]
pub struct Notice {
    pub kind: Kind,
    pub title: String,
    pub body: String,
    /// Where it leads in the app, e.g. `/billing`.
    pub link: Option<String>,
}

static MAILER: OnceLock<Arc<dyn Mailer>> = OnceLock::new();

/// The mailer notifications go out through, set once at startup (SMTP, or the log).
pub fn init_mailer(mailer: Arc<dyn Mailer>) {
    let _ = MAILER.set(mailer);
}

pub fn mailer() -> Arc<dyn Mailer> {
    MAILER.get_or_init(|| Arc::new(nomi_mail::LogMailer)).clone()
}

/// The address and language to email `user_id` at. A closed account gets no email. Whether a
/// notice is emailed at all is its type's email channel (`notification_settings`).
pub async fn email_target(pool: &PgPool, user_id: Uuid, _kind: Kind) -> Option<(String, Locale)> {
    let row: Option<(Option<String>, String)> = sqlx::query_as(
        "SELECT COALESCE(w.email, g.email), COALESCE(p.language, 'en') \
         FROM users u \
         LEFT JOIN web_credentials w ON w.user_id = u.id \
         LEFT JOIN google_identities g ON g.user_id = u.id \
         LEFT JOIN user_preferences p ON p.user_id = u.id \
         WHERE u.id = $1 AND u.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    match row {
        Some((Some(email), language)) => Some((email, Locale::from_code_or_default(Some(&language)))),
        _ => None,
    }
}

/// `unsubscribe` is the person's token, for news and offers.
fn email_for(to: String, notice: &Notice, locale: Locale, unsubscribe: Option<&str>) -> nomi_mail::Email {
    // A button to the page when Nomi knows its own address; otherwise the page to open.
    let mut notes = Vec::new();
    let mut action = None;
    if let Some(link) = &notice.link {
        match crate::public_url::link(link) {
            Some(url) => action = Some(Action { label: locale.t("notify.open_button"), url }),
            None => notes.push(locale.tf("notify.open_in_app", &[("where", link)])),
        }
    }
    let reason = if notice.kind == Kind::Promo { "notify.reason_promo" } else { "notify.reason_account" };
    let email = BrandedEmail {
        sender: Sender::nomi(),
        to,
        subject: notice.title.clone(),
        preheader: notice.body.chars().take(120).collect(),
        title: notice.title.clone(),
        paragraphs: notice.body.split("\n\n").map(str::to_string).collect(),
        highlight: None,
        action,
        notes,
        crew_label: locale.t("email.crew_label"),
        footer: format!("{} {}", locale.t(reason), locale.t("email.tagline")),
    };
    let app = crate::public_url::app_url();
    let (mut links, one_click) = crate::unsubscribe::footer(app.as_deref(), locale, unsubscribe);
    // Every notice links to where its kind's emails are switched off (Settings › Notifications),
    // after Unsubscribe and before the legal pages.
    if let Some(app) = &app {
        let at = links.len().saturating_sub(2);
        links.insert(at, Action { label: locale.t("email.notification_settings"), url: format!("{app}/settings/notifications") });
    }
    let mut email = email.build_with_options(&links, &EmailOptions { lang: Some(locale.code().into()), ..Default::default() });
    email.list_unsubscribe = one_click;
    email
}

/// Emails an address that may not have a Nomi account yet (a team invite), in the background.
/// `reason` is the footer saying why they got it.
pub fn email_address(to: String, title: String, paragraphs: Vec<String>, action: Option<Action>, notes: Vec<String>, reason: String, locale: Locale) {
    let email = BrandedEmail {
        sender: Sender::nomi(),
        to,
        subject: title.clone(),
        preheader: paragraphs.first().map(|p| p.chars().take(120).collect()).unwrap_or_default(),
        title,
        paragraphs,
        highlight: None,
        action,
        notes,
        crew_label: locale.t("email.crew_label"),
        footer: format!("{reason} {}", locale.t("email.tagline")),
    }
    .build_with_options(
        &crate::unsubscribe::footer(crate::public_url::app_url().as_deref(), locale, None).0,
        &EmailOptions { lang: Some(locale.code().into()), ..Default::default() },
    );
    tokio::spawn(async move {
        if let Err(e) = mailer().send(email).await {
            tracing::warn!(error = %e, "failed to send an email");
        }
    });
}

/// Sends `notice` to `user_id` by the channels they keep for its kind's type. The inbox row's id,
/// when it went to the inbox.
pub async fn send(pool: &PgPool, user_id: Uuid, notice: Notice) -> Result<Option<Uuid>, sqlx::Error> {
    let category = Category::for_kind(notice.kind);
    send_with(pool, user_id, notice, category, None).await
}

/// [`send`] for a notice whose type its sender knows better than its kind does (a deploy that
/// went live, a health alert).
pub async fn send_as(pool: &PgPool, user_id: Uuid, notice: Notice, category: Category) -> Result<Option<Uuid>, sqlx::Error> {
    send_with(pool, user_id, notice, category, None).await
}

/// Puts `notice` in `user_id`'s inbox only, for something that is emailed separately anyway.
pub async fn send_to_inbox(pool: &PgPool, user_id: Uuid, notice: Notice) -> Result<Uuid, sqlx::Error> {
    let category = Category::for_kind(notice.kind);
    let push = channels_or_default(pool, user_id, category).await.push;
    insert(pool, user_id, &notice, category, None, push).await
}

/// The person's channels for `category`; its defaults when they can't be read.
async fn channels_or_default(pool: &PgPool, user_id: Uuid, category: Category) -> Channels {
    match notification_settings::channels_for(pool, user_id, category).await {
        Ok(channels) => channels,
        Err(e) => {
            tracing::warn!(error = %e, %user_id, "couldn't read notification settings; using the type's defaults");
            let [push, email, web] = category.rules().map(|r| r.is_some_and(|r| r.default));
            Channels { push, email, web }
        }
    }
}

/// Stores `notice` in the inbox, tells the person's open apps, and pushes it when `push`.
async fn insert(pool: &PgPool, user_id: Uuid, notice: &Notice, category: Category, broadcast_id: Option<Uuid>, push: bool) -> Result<Uuid, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO notifications (user_id, kind, title, body, link, broadcast_id, category) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(user_id)
    .bind(notice.kind.as_str())
    .bind(&notice.title)
    .bind(&notice.body)
    .bind(&notice.link)
    .bind(broadcast_id)
    .bind(category.key())
    .fetch_one(pool)
    .await?;
    crate::user_events::publish(
        user_id,
        &nomi_realtime::UserEvent::NotificationCreated {
            notification_id: id,
            kind: notice.kind.as_str().into(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            link: notice.link.clone(),
        },
    );
    if push {
        crate::push::spawn_dispatch(pool, user_id, crate::push::PushMessage::alert(notice));
    }
    Ok(id)
}

async fn send_with(pool: &PgPool, user_id: Uuid, notice: Notice, category: Category, broadcast_id: Option<Uuid>) -> Result<Option<Uuid>, sqlx::Error> {
    let channels = channels_or_default(pool, user_id, category).await;
    let id = if channels.web {
        Some(insert(pool, user_id, &notice, category, broadcast_id, channels.push).await?)
    } else {
        if channels.push {
            crate::push::spawn_dispatch(pool, user_id, crate::push::PushMessage::alert(&notice));
        }
        None
    };
    if !channels.email {
        return Ok(id);
    }

    let pool = pool.clone();
    tokio::spawn(async move {
        let Some((to, locale)) = email_target(&pool, user_id, notice.kind).await else { return };
        // News and offers always carry a way out; without a token, they aren't emailed.
        let token = match notice.kind {
            Kind::Promo => match crate::unsubscribe::token_for(&pool, user_id).await {
                Ok(token) => Some(token),
                Err(e) => {
                    tracing::warn!(error = %e, notification_id = ?id, "no unsubscribe token, so the promo isn't emailed");
                    return;
                }
            },
            _ => None,
        };
        match mailer().send(email_for(to, &notice, locale, token.as_deref())).await {
            Ok(()) => {
                if let Some(id) = id {
                    let _ = sqlx::query("UPDATE notifications SET emailed_at = now() WHERE id = $1").bind(id).execute(&pool).await;
                }
            }
            Err(e) => tracing::warn!(error = %e, notification_id = ?id, "failed to email a notification"),
        }
    });
    Ok(id)
}

/// Who a broadcast goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    /// People currently on this plan.
    Plan(Uuid),
}

impl Audience {
    pub fn as_str(&self) -> String {
        match self {
            Audience::Everyone => "all".to_string(),
            Audience::Plan(id) => id.to_string(),
        }
    }
}

/// Sends the same notice to everyone in `audience`; returns the broadcast's id and how many it
/// reached. Emails go out in the background, to those who allow them.
pub async fn broadcast(pool: &PgPool, notice: Notice, audience: Audience, sent_by: Uuid) -> Result<(Uuid, i64), sqlx::Error> {
    let recipients: Vec<Uuid> = match &audience {
        // Closed accounts are left out.
        Audience::Everyone => sqlx::query_scalar("SELECT id FROM users WHERE deleted_at IS NULL").fetch_all(pool).await?,
        Audience::Plan(plan_id) => {
            sqlx::query_scalar("SELECT s.user_id FROM user_subscriptions s JOIN users u ON u.id = s.user_id AND u.deleted_at IS NULL WHERE s.plan_id = $1")
                .bind(plan_id)
                .fetch_all(pool)
                .await?
        }
    };
    let broadcast_id: Uuid = sqlx::query_scalar(
        "INSERT INTO notification_broadcasts (title, body, link, audience, emailed, recipients, sent_by) \
         VALUES ($1, $2, $3, $4, true, $5, $6) RETURNING id",
    )
    .bind(&notice.title)
    .bind(&notice.body)
    .bind(&notice.link)
    .bind(audience.as_str())
    .bind(recipients.len() as i32)
    .bind(sent_by)
    .fetch_one(pool)
    .await?;
    for user_id in &recipients {
        send_with(pool, *user_id, notice.clone(), Category::for_kind(notice.kind), Some(broadcast_id)).await?;
    }
    Ok((broadcast_id, recipients.len() as i64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_email_carries_its_link_and_why_it_was_sent() {
        let notice = Notice {
            kind: Kind::Subscription,
            title: "You're on Pro now".into(),
            body: "Your plan changed to Pro.\n\nYou can use 10,000,000 tokens a month.".into(),
            link: Some("/billing".into()),
        };
        let email = email_for("ana@example.com".into(), &notice, Locale::En, None);
        let html = email.html.unwrap();
        assert_eq!(email.subject, "You're on Pro now");
        assert!(html.contains("10,000,000 tokens"));
        assert!(html.contains("/billing"));
        assert!(email.text.contains("Your plan changed to Pro."));
    }

    #[test]
    fn a_notice_email_links_to_the_page_by_its_full_address() {
        // No other unit test here depends on APP_URL being unset.
        std::env::set_var("APP_URL", "https://nomi.example.com/");
        let notice = Notice { kind: Kind::Account, title: "Hi".into(), body: "Body".into(), link: Some("/billing".into()) };
        let email = email_for("ana@example.com".into(), &notice, Locale::En, None);
        let html = email.html.unwrap();
        assert!(html.contains(r#"href="https://nomi.example.com/billing""#), "a button to the full address");
        assert!(email.text.contains("Open in Nomi: https://nomi.example.com/billing"));
        assert!(!email.text.contains("go to /billing"));
        assert!(html.contains(r#"href="https://nomi.example.com/legal/privasi?lang=en""#), "account email links the Privacy Policy");
        assert!(email.text.contains("Terms of Service: https://nomi.example.com/legal/ketentuan?lang=en"));
        assert!(email.text.contains("Notification settings: https://nomi.example.com/settings/notifications"), "every notice says where its emails are switched off");
        assert!(!html.contains("/unsubscribe/"), "account email isn't unsubscribable");
        assert_eq!(email.list_unsubscribe, None);
    }

    #[test]
    fn news_and_offers_carry_a_one_click_unsubscribe() {
        // Same address as the test above, so the two can run in either order.
        std::env::set_var("APP_URL", "https://nomi.example.com/");
        let notice = Notice { kind: Kind::Promo, title: "Pro is 20% off".into(), body: "This week only.".into(), link: None };
        let email = email_for("ana@example.com".into(), &notice, Locale::Id, Some("abc"));
        assert!(email.html.unwrap().contains(r#"href="https://nomi.example.com/unsubscribe/abc""#));
        assert!(email.text.contains("Berhenti berlangganan: https://nomi.example.com/unsubscribe/abc"));
        assert_eq!(email.list_unsubscribe.as_deref(), Some("https://nomi.example.com/unsubscribe/abc/one-click"));
    }
}
