//! The runtime Sora's HTML video compositions run on: fixed-canvas scaling, deterministic
//! `window.__nomiSeek(t_ms)` frame seeking for `nomi-render`, scene `[data-start]` visibility,
//! WAAPI/CSS `@keyframes` synchronization, safe-zone guides, and the Studio playback bridge.

use crate::design_artifact::{ArtifactFile, Kind};

/// Where a video composition finds the runtime, relative to its `index.html`.
pub const PREFIX: &str = "_runtime/video/";

/// The runtime's files: `(path under PREFIX, contents)`.
pub static FILES: &[(&str, &str)] = &[
    ("nomi-video.js", include_str!("../assets/video-runtime/nomi-video.js")),
    ("nomi-video.css", include_str!("../assets/video-runtime/nomi-video.css")),
];

/// The runtime file a video asked for at `path`; `None` when it isn't part of `PREFIX`.
pub fn file(path: &str) -> Option<&'static str> {
    let name = path.strip_prefix(PREFIX)?;
    FILES.iter().find(|(file, _)| *file == name).map(|(_, text)| *text)
}

/// The video runtime as files bundled for export or inspection.
pub fn artifact_files() -> Vec<ArtifactFile> {
    FILES
        .iter()
        .map(|(name, text)| ArtifactFile {
            path: format!("{PREFIX}{name}"),
            content: (*text).to_string(),
        })
        .collect()
}

/// Bundles runtime files appropriate for `kind` (`deck_runtime` for `Deck`, `video_runtime` for `Video`).
pub fn bundle_for(kind: Kind, files: &[ArtifactFile]) -> Vec<ArtifactFile> {
    let mut out = files.to_vec();
    match kind {
        Kind::Deck => out.extend(crate::deck_runtime::artifact_files()),
        Kind::Video => out.extend(artifact_files()),
        Kind::Design | Kind::Asset => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_runtime_serves_js_and_css_under_prefix() {
        assert!(file("_runtime/video/nomi-video.js").unwrap().contains("__nomiSeek"));
        assert!(file("_runtime/video/nomi-video.css").unwrap().contains("--video-scale"));
        assert_eq!(file("index.html"), None);
        assert_eq!(file("_runtime/video/../secret"), None);
    }

    #[test]
    fn bundle_for_adds_runtime_by_kind() {
        let own = vec![ArtifactFile {
            path: "index.html".into(),
            content: "<div data-composition-id=\"main\" data-duration=\"5\"></div>".into(),
        }];
        let video = bundle_for(Kind::Video, &own);
        assert_eq!(video.len(), own.len() + FILES.len());
        assert!(video.iter().any(|f| f.path == "_runtime/video/nomi-video.js"));
        let deck = bundle_for(Kind::Deck, &own);
        assert_eq!(deck.len(), own.len() + crate::deck_runtime::FILES.len());
        assert_eq!(bundle_for(Kind::Design, &own), own);
    }
}
