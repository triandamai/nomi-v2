//! Unsubscribing from news and offers in one click, from the email itself (UU PDP: withdrawing
//! consent must be as easy as giving it). Each person has one random token; the email's footer
//! links to the app's `/unsubscribe/<token>` page, and its `List-Unsubscribe` header points mail
//! apps at `/unsubscribe/<token>/one-click` (RFC 8058). Both post the token here.

use axum::{extract::State, http::StatusCode, Json};
use rand::RngCore;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use nomi_i18n::Locale;
use nomi_mail::layout::Action;

use crate::app::AppState;

/// `user_id`'s token, made the first time it's needed.
pub async fn token_for(pool: &PgPool, user_id: Uuid) -> Result<String, sqlx::Error> {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    sqlx::query("INSERT INTO email_unsubscribe_tokens (user_id, token) VALUES ($1, $2) ON CONFLICT (user_id) DO NOTHING")
        .bind(user_id)
        .bind(hex::encode(bytes))
        .execute(pool)
        .await?;
    sqlx::query_scalar("SELECT token FROM email_unsubscribe_tokens WHERE user_id = $1").bind(user_id).fetch_one(pool).await
}

/// Turns news and offers off for the person `token` belongs to. False when it belongs to no one.
pub async fn unsubscribe(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
    let user: Option<Uuid> = sqlx::query_scalar("SELECT user_id FROM email_unsubscribe_tokens WHERE token = $1").bind(token).fetch_optional(pool).await?;
    let Some(user_id) = user else { return crate::waitlist::unsubscribe(pool, token).await };
    sqlx::query("INSERT INTO user_preferences (user_id, email_promos) VALUES ($1, false) ON CONFLICT (user_id) DO UPDATE SET email_promos = false")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(true)
}

#[derive(Deserialize)]
pub struct UnsubscribeRequest {
    token: String,
}

/// `POST /api/email/unsubscribe` `{ token }`: no sign-in, the token is the proof. 204, or 404 for
/// a token that belongs to no one.
pub async fn unsubscribe_route(State(state): State<AppState>, Json(body): Json<UnsubscribeRequest>) -> StatusCode {
    match unsubscribe(&state.pool, body.token.trim()).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(e) => {
            tracing::error!(error = %e, "couldn't unsubscribe");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

/// The legal page `slug` (Indonesian is the binding text; English readers get the translation).
fn legal_path(slug: &str, locale: Locale) -> String {
    match locale {
        Locale::Id => format!("/legal/{slug}"),
        Locale::En => format!("/legal/{slug}?lang=en"),
    }
}

/// What an email's footer links to on `app` (the web app's address): the unsubscribe page when
/// there's a `token` (news and offers), then the Privacy Policy and the Terms. Also where a mail
/// app's own Unsubscribe button posts, for the List-Unsubscribe header. Nothing without `app`.
pub fn footer(app: Option<&str>, locale: Locale, token: Option<&str>) -> (Vec<Action>, Option<String>) {
    let Some(app) = app else { return (Vec::new(), None) };
    let mut links = Vec::new();
    let mut one_click = None;
    if let Some(token) = token {
        links.push(Action { label: locale.t("email.unsubscribe"), url: format!("{app}/unsubscribe/{token}") });
        one_click = Some(format!("{app}/unsubscribe/{token}/one-click"));
    }
    links.push(Action { label: locale.t("email.privacy"), url: format!("{app}{}", legal_path("privasi", locale)) });
    links.push(Action { label: locale.t("email.terms"), url: format!("{app}{}", legal_path("ketentuan", locale)) });
    (links, one_click)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_links_to_unsubscribe_and_the_legal_pages() {
        let (links, one_click) = footer(Some("https://nomi.example.com"), Locale::En, Some("abc"));
        let urls: Vec<&str> = links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(urls, ["https://nomi.example.com/unsubscribe/abc", "https://nomi.example.com/legal/privasi?lang=en", "https://nomi.example.com/legal/ketentuan?lang=en"]);
        assert_eq!(links[0].label, "Unsubscribe");
        assert_eq!(one_click.as_deref(), Some("https://nomi.example.com/unsubscribe/abc/one-click"));
    }

    #[test]
    fn account_email_links_the_legal_pages_in_its_language() {
        let (links, one_click) = footer(Some("https://nomi.example.com"), Locale::Id, None);
        assert_eq!(links.iter().map(|l| (l.label.as_str(), l.url.as_str())).collect::<Vec<_>>(), [("Kebijakan Privasi", "https://nomi.example.com/legal/privasi"), ("Syarat dan Ketentuan", "https://nomi.example.com/legal/ketentuan")]);
        assert_eq!(one_click, None);
    }

    #[test]
    fn without_the_apps_address_there_is_nothing_to_link() {
        assert_eq!(footer(None, Locale::En, Some("abc")), (Vec::new(), None));
    }
}
