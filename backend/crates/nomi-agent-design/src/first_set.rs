use nomi_agent_core::prompts::SORA_FIRST_SET_ASKED;
use nomi_agent_core::what_was_asked::what_was_asked;
use sqlx::PgConnection;
use uuid::Uuid;

pub async fn start(conn: &mut PgConnection, session_id: Uuid) -> Option<String> {
    let asked = what_was_asked(conn, session_id).await.inspect_err(|e| tracing::warn!(error = %e, %session_id, "couldn't tell Sora what was asked")).ok().filter(|asked| !asked.is_empty())?;
    Some(format!("{SORA_FIRST_SET_ASKED}\n{asked}"))
}
