use sqlx::PgConnection;
use uuid::Uuid;

pub use nomi_i18n::Locale;

/// The person's language, or English when they haven't picked one (or it can't be read).
pub async fn user_locale(conn: &mut PgConnection, user_id: Uuid) -> Locale {
    let code: Option<String> = sqlx::query_scalar("SELECT language FROM user_preferences WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(conn)
        .await
        .ok()
        .flatten();
    Locale::from_code_or_default(code.as_deref())
}

const MESSAGES_READ: i64 = 6;

pub async fn chat_locale(conn: &mut PgConnection, user_id: Uuid, session_id: Uuid) -> Locale {
    let said: Vec<String> = sqlx::query_scalar(
        "SELECT content FROM messages WHERE session_id = $1 AND sender_channel_identity_id IS NOT NULL AND agent_display_name IS NULL AND NOT is_notice \
         ORDER BY created_at DESC LIMIT $2",
    )
    .bind(session_id)
    .bind(MESSAGES_READ)
    .fetch_all(&mut *conn)
    .await
    .unwrap_or_default();
    match said.iter().find_map(|text| Locale::written_in(text)) {
        Some(written_in) => written_in,
        None => user_locale(conn, user_id).await,
    }
}
