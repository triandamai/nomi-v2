use std::collections::HashSet;

use nomi_agent_core::design_artifact::Kind;
use nomi_agent_core::prompts::DESIGN_READ_FIRST;
use sqlx::PgConnection;
use uuid::Uuid;

pub fn required(kind: Kind) -> &'static str {
    match kind {
        Kind::Design | Kind::Asset => "pen-format",
        Kind::Deck => "decks-html-ppt",
        Kind::Video => "video-composition",
    }
}

pub fn missing(kind: Kind, read: &HashSet<String>) -> Option<String> {
    let guide = required(kind);
    (!read.contains(guide)).then(|| DESIGN_READ_FIRST.replace("{skills}", guide))
}

pub async fn read_in(conn: &mut PgConnection, session_id: Uuid) -> Result<HashSet<String>, sqlx::Error> {
    let topics: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT lower(trim(payload->'input'->>'topic')) FROM agent_events \
         WHERE session_id = $1 AND event_type = 'ToolCalled' AND payload->>'tool_name' = 'read_design_skill' \
           AND COALESCE((payload->>'is_error')::boolean, false) = false AND payload->'input'->>'topic' IS NOT NULL",
    )
    .bind(session_id)
    .fetch_all(conn)
    .await?;
    Ok(topics.into_iter().collect())
}

pub async fn check(conn: &mut PgConnection, session_id: Uuid, kind: Kind) -> Result<(), String> {
    match read_in(conn, session_id).await {
        Ok(read) => missing(kind, &read).map_or(Ok(()), Err),
        Err(e) => {
            tracing::warn!(error = %e, "design: couldn't read which guides Sora read; letting the preview go ahead");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(topics: &[&str]) -> HashSet<String> {
        topics.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn every_required_guide_is_in_the_library() {
        for kind in [Kind::Design, Kind::Asset, Kind::Deck, Kind::Video] {
            assert!(crate::library::LIBRARY.iter().any(|guide| guide.name == required(kind)), "{kind:?}");
        }
    }

    #[test]
    fn a_preview_waits_until_its_guide_is_read_and_says_which() {
        let told = missing(Kind::Design, &read(&["decks-html-ppt"])).unwrap();
        assert!(told.contains("pen-format") && told.contains("read_design_skill"), "{told}");
        assert_eq!(missing(Kind::Design, &read(&["pen-format"])), None);
    }
}
