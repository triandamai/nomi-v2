pub const CANVAS: &str = include_str!("../formats/canvas.md");
pub const DECK: &str = include_str!("../formats/deck.md");
pub const VIDEO: &str = include_str!("../formats/video.md");

pub fn all() -> String {
    [CANVAS, DECK, VIDEO].map(str::trim).join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canvas_format_says_what_the_studio_can_draw() {
        for said in [
            "\"type\": \"frame\"", "rectangle", "ellipse", "\"text\"", "path", "\"ref\"", "reusable", "descendants",
            "fill_container", "fit_content", "justifyContent", "alignItems", "space-between", "padding", "gap",
            "cornerRadius", "stroke", "shadow", "textGrowth", "fixed-width", "lineHeight", "themes", "\"theme\"",
            "solid", "lowercase", "1500", "canvas.pen",
        ] {
            assert!(CANVAS.contains(said), "the canvas format says {said:?}");
        }
    }

    #[test]
    fn the_deck_format_keeps_the_licence_of_what_it_was_adapted_from() {
        let sources = include_str!("../library/SOURCES.md");
        for said in ["formats/deck.md", "html-ppt-skill", "Copyright (c) 2026 lewis", "## The MIT notice", "Permission is hereby granted"] {
            assert!(sources.contains(said), "SOURCES.md says {said:?}");
        }
    }

    #[test]
    fn a_deck_and_a_video_are_told_what_their_players_need() {
        for said in ["class=\"deck\"", "class=\"slide\"", "nomi-bridge.css", "1920x1080", "class=\"notes\""] {
            assert!(DECK.contains(said), "the deck format says {said:?}");
        }
        for said in ["data-composition-id", "data-duration", "__nomiSeek", "GSAP"] {
            assert!(VIDEO.contains(said), "the video format says {said:?}");
        }
    }
}
