//! The deck runtime Sora's slide decks run on: html-ppt-skill's runtime, base styles, animations
//! and themes (MIT, Copyright (c) 2026 lewis; its LICENSE travels with it), plus Nomi's bridge from
//! its theme variables to a design's own tokens. A deck links these under `{PREFIX}` (relative to
//! the deck), so the same files are served with every preview and copied into every published deck.

use crate::design_artifact::ArtifactFile;

/// Where a deck finds the runtime, relative to its own `index.html`.
pub const PREFIX: &str = "_runtime/html-ppt/";

/// The runtime's files: (path under `PREFIX`, contents).
pub static FILES: &[(&str, &str)] = &[
    ("LICENSE", include_str!("../assets/deck-runtime/html-ppt/LICENSE")),
    ("runtime.js", include_str!("../assets/deck-runtime/html-ppt/runtime.js")),
    ("base.css", include_str!("../assets/deck-runtime/html-ppt/base.css")),
    ("animations.css", include_str!("../assets/deck-runtime/html-ppt/animations.css")),
    ("nomi-bridge.css", include_str!("../assets/deck-runtime/html-ppt/nomi-bridge.css")),
    ("themes/academic-paper.css", include_str!("../assets/deck-runtime/html-ppt/themes/academic-paper.css")),
    ("themes/bold-studio-poster.css", include_str!("../assets/deck-runtime/html-ppt/themes/bold-studio-poster.css")),
    ("themes/editorial-serif.css", include_str!("../assets/deck-runtime/html-ppt/themes/editorial-serif.css")),
    ("themes/fintech-slate.css", include_str!("../assets/deck-runtime/html-ppt/themes/fintech-slate.css")),
    ("themes/hospitality-warm.css", include_str!("../assets/deck-runtime/html-ppt/themes/hospitality-warm.css")),
    ("themes/minimal-white.css", include_str!("../assets/deck-runtime/html-ppt/themes/minimal-white.css")),
    ("themes/obsidian-keynote.css", include_str!("../assets/deck-runtime/html-ppt/themes/obsidian-keynote.css")),
    ("themes/sharp-mono.css", include_str!("../assets/deck-runtime/html-ppt/themes/sharp-mono.css")),
    ("themes/swiss-grid.css", include_str!("../assets/deck-runtime/html-ppt/themes/swiss-grid.css")),
    ("themes/warm-paper-craft.css", include_str!("../assets/deck-runtime/html-ppt/themes/warm-paper-craft.css")),
];

pub fn file(path: &str) -> Option<&'static str> {
    let name = path.strip_prefix(PREFIX)?;
    FILES.iter().find(|(file, _)| *file == name).map(|(_, text)| *text)
}

pub fn artifact_files() -> Vec<ArtifactFile> {
    FILES.iter().map(|(name, text)| ArtifactFile { path: format!("{PREFIX}{name}"), content: text.to_string() }).collect()
}

/// A version's files as they are published or rendered: a deck takes the runtime (and its licence)
/// along, and a video its own runtime and scenes inline (`video_runtime::bundle`), so each works
/// wherever it is opened; anything else is published as it is.
pub fn publishable_files(kind: crate::design_artifact::Kind, files: &[ArtifactFile]) -> Vec<ArtifactFile> {
    match kind {
        crate::design_artifact::Kind::Deck => {
            let mut out = files.to_vec();
            out.extend(artifact_files());
            out
        }
        crate::design_artifact::Kind::Video => crate::video_runtime::bundle(files),
        _ => files.to_vec(),
    }
}

pub fn themes() -> Vec<&'static str> {
    FILES.iter().filter_map(|(name, _)| name.strip_prefix("themes/")?.strip_suffix(".css")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deck_finds_the_runtime_and_its_licence_under_the_prefix() {
        assert!(file("_runtime/html-ppt/runtime.js").unwrap().contains("BroadcastChannel"));
        assert!(file("_runtime/html-ppt/base.css").is_some() && file("_runtime/html-ppt/animations.css").is_some());
        assert!(file("_runtime/html-ppt/LICENSE").unwrap().contains("MIT License"), "the MIT notice travels with the runtime");
        assert_eq!(file("index.html"), None);
        assert_eq!(file("_runtime/html-ppt/../secret"), None);
    }

    #[test]
    fn there_are_curated_themes_and_a_bridge_to_the_designs_own_tokens() {
        assert_eq!(themes().len(), 10, "expected 10 curated studio themes, got {:?}", themes());
        assert!(file("_runtime/html-ppt/themes/academic-paper.css").is_some());
        assert!(file("_runtime/html-ppt/themes/obsidian-keynote.css").is_some());
        let bridge = file("_runtime/html-ppt/nomi-bridge.css").unwrap();
        assert!(bridge.contains("--accent: var(--color-primary)") && bridge.contains("--bg: var(--color-background)"));
    }

    #[test]
    fn curated_deck_themes_contain_no_slop_effects() {
        let banned = ["text-fill-color:transparent", "text-fill-color: transparent", "backdrop-filter", "text-shadow", "rainbow", "neon", "vaporwave", "cyberpunk", "animation:"];
        for (path, css) in FILES {
            if !path.starts_with("themes/") {
                continue;
            }
            let lower = css.to_ascii_lowercase();
            for pattern in banned {
                assert!(!lower.contains(pattern), "{path} contains banned slop pattern {pattern:?}");
            }
        }
    }

    #[test]
    fn a_deck_takes_the_deck_runtime_and_a_video_its_own() {
        use crate::design_artifact::Kind;
        let own = vec![ArtifactFile { path: "index.html".into(), content: "<div class=\"deck\"></div>".into() }];
        let deck = publishable_files(Kind::Deck, &own);
        assert_eq!(deck.len(), own.len() + FILES.len());
        assert_eq!(deck[0], own[0], "the deck's own files come first");
        assert_eq!(publishable_files(Kind::Design, &own), own, "a design is published as it is");
        let video = publishable_files(Kind::Video, &own);
        assert_eq!(video[0], own[0], "a page that isn't a composition stays as it is");
        assert!(video.iter().any(|f| f.path == "_runtime/video/runtime.js"));
        assert!(!video.iter().any(|f| f.path.starts_with(PREFIX)));
    }

    #[test]
    fn a_published_deck_carries_every_runtime_file() {
        let files = artifact_files();
        assert_eq!(files.len(), FILES.len());
        assert!(files.iter().all(|f| f.path.starts_with(PREFIX)));
        assert!(files.iter().any(|f| f.path == "_runtime/html-ppt/LICENSE"));
    }
}
