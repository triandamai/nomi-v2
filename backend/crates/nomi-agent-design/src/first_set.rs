use std::sync::LazyLock;

use nomi_agent_core::prompts::{SORA_FIRST_SET_ASKED, SORA_FIRST_SET_CARDS, SORA_FIRST_SET_GUIDES};
use nomi_agent_core::what_was_asked::what_was_asked;
use nomi_agent_core::{design_artifact, design_directions};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::library::{closest_reference, read_design_skill, Mode};

const GUIDES: [(&str, Option<&str>); 6] = [("sora-taste", None), ("sora-taste", Some("moves")), ("sora-taste", Some("fonts")), ("sora-craft", None), ("taste-copywriting", None), ("styles-index", None)];
const CARDS: [Mode; 4] = [Mode::Light, Mode::Light, Mode::Light, Mode::Dark];

static READ_FOR_HER: LazyLock<String> = LazyLock::new(|| {
    let read = GUIDES.iter().filter_map(|(topic, reference)| read_design_skill(&reference.map_or(json!({ "topic": topic }), |reference| json!({ "topic": topic, "reference": reference }))).ok());
    std::iter::once(SORA_FIRST_SET_GUIDES.to_string()).chain(read.map(|guide| guide.trim().to_string())).collect::<Vec<_>>().join("\n\n")
});

pub async fn is_next(conn: &mut PgConnection, session_id: Uuid) -> Result<bool, sqlx::Error> {
    Ok(design_directions::latest(&mut *conn, session_id).await?.is_none() && design_artifact::latest(conn, session_id).await?.is_none())
}

pub fn guides() -> &'static str {
    &READ_FOR_HER
}

pub async fn start(conn: &mut PgConnection, session_id: Uuid, with_cards: bool) -> Option<String> {
    let asked = what_was_asked(conn, session_id).await.inspect_err(|e| tracing::warn!(error = %e, %session_id, "couldn't tell Sora what was asked")).ok().filter(|asked| !asked.is_empty())?;
    let cards = with_cards.then(|| closest_cards(&asked)).flatten();
    Some([Some(format!("{SORA_FIRST_SET_ASKED}\n{asked}")), cards].into_iter().flatten().collect::<Vec<_>>().join("\n\n"))
}

fn closest_cards(asked: &str) -> Option<String> {
    let mut cards = Vec::new();
    for mode in CARDS {
        let used: Vec<&str> = cards.iter().map(|(name, _)| *name).collect();
        if let Some(card) = closest_reference(asked, "", mode, &used) {
            cards.push((card.name, card.text.trim()));
        }
    }
    let shown: Vec<String> = cards.into_iter().map(|(slug, text)| format!("taste_card_slug: {slug}\n{text}")).collect();
    (!shown.is_empty()).then(|| format!("{SORA_FIRST_SET_CARDS}\n\n{}", shown.join("\n\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_come_from_what_the_person_wrote() {
        let slugs = |asked: &str| -> Vec<String> {
            let cards = closest_cards(asked).unwrap_or_default();
            cards.lines().filter_map(|line| line.strip_prefix("taste_card_slug: ")).map(str::to_string).collect()
        };
        assert!(slugs("- Bikin web kasir buat warung kopi aku").iter().any(|slug| slug.contains("cashier") || slug.contains("pos")));
        assert!(slugs("- website sewa kos putri di Jogja")[0].contains("boarding-room"), "short words count when they say what it is about");
        assert!(slugs("- Aku punya klinik gigi, butuh web buat booking jadwal dokter").iter().any(|slug| slug.contains("clinic")));
        assert!(slugs("").is_empty());
    }
}
