//! Required reading: each of Sora's steps follows rules in her library, so a step's tool waits
//! until she has read those skills in this chat (with `read_design_skill`), and tells her which.
//! What she read is taken from the engine's log of her tool calls (`agent_events`), so a read
//! counts for the whole chat even after its text is trimmed from her context.

use std::collections::HashSet;

use nomi_agent_core::design_artifact::Kind;
use nomi_agent_core::prompts::DESIGN_READ_FIRST;
use sqlx::PgConnection;
use uuid::Uuid;

/// A step that has required reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Proposing directions.
    Directions,
    /// Building a preview of this kind.
    Preview(Kind),
    /// Writing the handoff for Koda.
    Handoff,
    /// Making or changing an image.
    Image,
}

pub fn required(step: Step) -> &'static [&'static str] {
    match step {
        Step::Directions => &["sora-taste", "sora-craft", "styles-index"],
        Step::Preview(Kind::Design) => &["sora-taste", "pen-format", "sora-critique"],
        Step::Preview(Kind::Asset) => &["sora-taste", "pen-format", "visual-assets", "sora-critique"],
        Step::Preview(Kind::Deck) => &["sora-taste", "decks-html-ppt"],
        Step::Preview(Kind::Video) => &["sora-taste", "video-composition", "video-motion-craft"],
        Step::Handoff => &["components-handoff", "starter-systems"],
        Step::Image => &["sora-taste", "image-art-direction"],
    }
}

pub fn missing(step: Step, read: &HashSet<String>) -> Option<String> {
    let unread: Vec<&str> = required(step).iter().copied().filter(|name| !read.contains(*name)).collect();
    (!unread.is_empty()).then(|| DESIGN_READ_FIRST.replace("{skills}", &unread.join(", ")))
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

pub async fn check(conn: &mut PgConnection, session_id: Uuid, step: Step) -> Result<(), String> {
    if step == Step::Directions && crate::first_set::is_next(conn, session_id).await.unwrap_or(true) {
        return Ok(());
    }
    match read_in(conn, session_id).await {
        Ok(read) => missing(step, &read).map_or(Ok(()), Err),
        Err(e) => {
            tracing::warn!(error = %e, "design: couldn't read which skills Sora read; letting the step go ahead");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nomi_agent_core::design_artifact::Kind;
    use std::collections::HashSet;

    fn read(topics: &[&str]) -> HashSet<String> {
        topics.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn each_step_names_the_skills_it_needs() {
        assert_eq!(required(Step::Directions), ["sora-taste", "sora-craft", "styles-index"]);
        assert_eq!(required(Step::Preview(Kind::Design)), ["sora-taste", "pen-format", "sora-critique"]);
        assert_eq!(required(Step::Preview(Kind::Asset)), ["sora-taste", "pen-format", "visual-assets", "sora-critique"]);
        assert_eq!(required(Step::Preview(Kind::Deck)), ["sora-taste", "decks-html-ppt"]);
        assert_eq!(required(Step::Preview(Kind::Video)), ["sora-taste", "video-composition", "video-motion-craft"]);
        assert_eq!(required(Step::Handoff), ["components-handoff", "starter-systems"]);
        assert_eq!(required(Step::Image), ["sora-taste", "image-art-direction"]);
    }

    #[test]
    fn every_required_skill_is_in_the_library() {
        let steps = [
            Step::Directions,
            Step::Preview(Kind::Design),
            Step::Preview(Kind::Asset),
            Step::Preview(Kind::Deck),
            Step::Preview(Kind::Video),
            Step::Handoff,
            Step::Image,
        ];
        for step in steps {
            for name in required(step) {
                assert!(crate::library::LIBRARY.iter().any(|s| s.name == *name), "{name} is a skill Sora can read");
            }
        }
    }

    #[test]
    fn a_step_waits_until_its_skills_are_read_and_says_which() {
        let none = missing(Step::Directions, &read(&[])).unwrap();
        assert!(
            none.contains("sora-craft")
                && none.contains("styles-index")
                && none.contains("read_design_skill"),
            "{none}"
        );
        let partial = missing(Step::Directions, &read(&["sora-craft"])).unwrap();
        assert!(
            partial.contains("styles-index") && !partial.contains("sora-craft"),
            "only what is still unread: {partial}"
        );
        assert_eq!(
            missing(
                Step::Directions,
                &read(&["sora-taste", "sora-craft", "styles-index", "pen-format"])
            ),
            None
        );
        assert_eq!(missing(Step::Preview(Kind::Deck), &read(&["sora-taste", "decks-html-ppt"])), None);
    }
}
