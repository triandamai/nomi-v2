//! The language each person picked (Account → Language), for everything the backend writes to
//! them. See `nomi_i18n` for the texts themselves.

use sqlx::PgConnection;
use uuid::Uuid;

pub use nomi_i18n::Locale;

/// The person's language: the one they picked, else their device's for the request being handled
/// (`Accept-Language`), else English.
pub async fn user_locale(conn: &mut PgConnection, user_id: Uuid) -> Locale {
    let code: Option<String> = sqlx::query_scalar("SELECT language FROM user_preferences WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(conn)
        .await
        .ok()
        .flatten();
    Locale::preferred(code.as_deref())
}
