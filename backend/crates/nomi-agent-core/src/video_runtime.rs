//! The runtime Sora's HTML video compositions run on: fixed-canvas scaling, deterministic
//! `window.__nomiSeek(t_ms)` frame seeking for `nomi-render`, scene `[data-start]` visibility,
//! scene file mounting (`data-composition-src`), WAAPI/CSS `@keyframes` synchronization, safe-zone
//! guides, and the Studio playback bridge.
//!
//! Legacy multi-scene compositions carry their scenes inline (`with_scenes`) and link
//! `_runtime/video/runtime.js`; single-file compositions link `_runtime/video/nomi-video.js` and
//! `_runtime/video/nomi-video.css`. Both runtimes are served under `_runtime/video/`.

use crate::design_artifact::{ArtifactFile, ENTRY_PAGE, Kind};

/// Where a video composition finds the runtime, relative to its `index.html`.
pub const PREFIX: &str = "_runtime/video/";

/// The runtime's files: `(path under PREFIX, contents)`.
pub static FILES: &[(&str, &str)] = &[
    ("nomi-video.js", include_str!("../assets/video-runtime/nomi-video.js")),
    ("nomi-video.css", include_str!("../assets/video-runtime/nomi-video.css")),
    ("runtime.js", include_str!("../assets/video-runtime/runtime.js")),
];

const BODY_END: &str = "</body>";
const SCENE_SRC: &str = "data-composition-src=";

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

/// Whether `html` is a video's root page: a composition with a length.
pub fn is_composition(html: &str) -> bool {
    html.contains("data-composition-id") && html.contains("data-duration")
}

fn script_tag() -> String {
    format!("<script src=\"{PREFIX}runtime.js\"></script>")
}

fn nomi_video_script_tag() -> String {
    format!("{PREFIX}nomi-video.js")
}

fn before_body_end(html: &str, insert: &str) -> String {
    match html.to_ascii_lowercase().rfind(BODY_END) {
        Some(at) => format!("{}{insert}{}", &html[..at], &html[at..]),
        None => format!("{html}{insert}"),
    }
}

/// A video's root page with the runtime linked at the end of its body (once).
/// Compositions that already link `_runtime/video/nomi-video.js` are left untouched.
pub fn with_runtime(html: &str) -> String {
    if html.contains(&script_tag()) || html.contains(&nomi_video_script_tag()) {
        return html.to_string();
    }
    before_body_end(html, &script_tag())
}

/// The scene files the root page mounts, in the order it names them.
pub fn scene_sources(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find(SCENE_SRC) {
        rest = &rest[at + SCENE_SRC.len()..];
        let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        let Some(end) = rest[1..].find(quote) else { break };
        let src = normalize(&rest[1..1 + end]);
        if !src.is_empty() && !found.contains(&src) {
            found.push(src);
        }
        rest = &rest[1 + end..];
    }
    found
}

fn normalize(src: &str) -> String {
    src.trim().trim_start_matches("./").to_string()
}

/// What a scene file keeps: everything inside its `<template>`.
pub fn template_body(scene: &str) -> Option<&str> {
    let lower = scene.to_ascii_lowercase();
    let open = lower.find("<template")?;
    let start = open + lower[open..].find('>')? + 1;
    let end = lower.rfind("</template>")?;
    (end >= start).then(|| &scene[start..end])
}

/// A video's root page with every scene it mounts inline (`scene_of` gives a scene file's content
/// by path) and the runtime linked after them.
pub fn with_scenes(html: &str, scene_of: impl Fn(&str) -> Option<String>) -> String {
    let inline: String = scene_sources(html)
        .iter()
        .filter_map(|src| {
            let scene = scene_of(src)?;
            let body = template_body(&scene)?;
            Some(format!("<template data-nomi-scene=\"{src}\">{body}</template>"))
        })
        .collect();
    with_runtime(&before_body_end(html, &inline))
}

/// A video's files as they are published or rendered: the root page carries every scene inline and
/// links the runtime, and the runtime travels with it.
pub fn bundle(files: &[ArtifactFile]) -> Vec<ArtifactFile> {
    let mut out = files.to_vec();
    if let Some(entry) = out.iter_mut().find(|f| f.path == ENTRY_PAGE && is_composition(&f.content)) {
        entry.content = with_scenes(&entry.content, |src| files.iter().find(|f| f.path == src).map(|f| f.content.clone()));
    }
    out.extend(artifact_files());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(path: &str, content: &str) -> ArtifactFile {
        ArtifactFile { path: path.into(), content: content.into() }
    }

    const ROOT: &str = "<!doctype html><html><body><div id=\"root\" data-composition-id=\"main\" data-start=\"0\" data-duration=\"4\">\
        <div id=\"intro\" data-composition-id=\"intro\" data-composition-src=\"compositions/intro.html\" data-start=\"0\" data-duration=\"2\"></div>\
        <div id=\"menu\" data-composition-id=\"menu\" data-composition-src='./compositions/menu.html' data-start=\"2\" data-duration=\"2\"></div>\
        </div></body></html>";

    #[test]
    fn video_runtime_serves_js_and_css_under_prefix() {
        assert!(file("_runtime/video/nomi-video.js").unwrap().contains("__nomiSeek"));
        assert!(file("_runtime/video/nomi-video.css").unwrap().contains("--video-scale"));
        assert!(file("_runtime/video/runtime.js").unwrap().contains("__nomiSeek"));
        assert_eq!(file("index.html"), None);
        assert_eq!(file("_runtime/video/../secret"), None);
        assert!(file("_runtime/video/other.js").is_none());
        assert!(file("runtime.js").is_none());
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
        assert!(video.iter().any(|f| f.path == "_runtime/video/runtime.js"));
        let deck = bundle_for(Kind::Deck, &own);
        assert_eq!(deck.len(), own.len() + crate::deck_runtime::FILES.len());
        assert_eq!(bundle_for(Kind::Design, &own), own);
    }

    #[test]
    fn knows_a_composition_from_a_page() {
        assert!(is_composition(ROOT));
        assert!(!is_composition("<html><body><section class=\"slide\"></section></body></html>"));
    }

    #[test]
    fn links_the_runtime_once_at_the_end_of_the_body() {
        let once = with_runtime(ROOT);
        assert!(once.ends_with("<script src=\"_runtime/video/runtime.js\"></script></body></html>"), "{once}");
        assert_eq!(with_runtime(&once), once);
        assert_eq!(with_runtime("<div></div>"), "<div></div><script src=\"_runtime/video/runtime.js\"></script>");
        let nomi_video = "<html><body><script src=\"_runtime/video/nomi-video.js\"></script></body></html>";
        assert_eq!(with_runtime(nomi_video), nomi_video);
    }

    #[test]
    fn finds_the_scene_files_in_order() {
        assert_eq!(scene_sources(ROOT), vec!["compositions/intro.html", "compositions/menu.html"]);
        assert!(scene_sources("<div data-composition-src=x></div>").is_empty());
    }

    #[test]
    fn keeps_only_what_is_inside_a_scene_template() {
        assert_eq!(template_body("<!-- a --><template id=\"t\"><h1>Hi</h1></template>\n"), Some("<h1>Hi</h1>"));
        assert_eq!(template_body("<h1>no template</h1>"), None);
    }

    #[test]
    fn a_bundled_video_carries_its_scenes_and_the_runtime() {
        let files = vec![
            f("index.html", ROOT),
            f("compositions/intro.html", "<template><div id=\"root\" data-composition-id=\"intro\">Intro</div></template>"),
            f("compositions/menu.html", "<template><div id=\"root\" data-composition-id=\"menu\">Menu</div></template>"),
        ];
        let out = bundle(&files);
        let entry = &out.iter().find(|f| f.path == "index.html").unwrap().content;
        let intro = entry.find("<template data-nomi-scene=\"compositions/intro.html\"><div id=\"root\" data-composition-id=\"intro\">Intro</div></template>").unwrap();
        let menu = entry.find("<template data-nomi-scene=\"compositions/menu.html\">").unwrap();
        let script = entry.find("_runtime/video/runtime.js").unwrap();
        assert!(intro < menu && menu < script);
        assert!(out.iter().any(|f| f.path == "_runtime/video/runtime.js"));
        assert_eq!(out.len(), files.len() + FILES.len());
    }

    #[test]
    fn a_scene_that_is_missing_is_left_out() {
        let page = with_scenes(ROOT, |src| (src == "compositions/menu.html").then(|| "<template><p>Menu</p></template>".to_string()));
        assert!(!page.contains("data-nomi-scene=\"compositions/intro.html\""));
        assert!(page.contains("<template data-nomi-scene=\"compositions/menu.html\"><p>Menu</p></template><script src=\"_runtime/video/runtime.js\"></script>"), "{page}");
    }

    #[test]
    fn a_page_that_is_not_a_composition_is_left_alone() {
        let files = vec![f("index.html", "<html><body>hi</body></html>")];
        assert_eq!(bundle(&files)[0].content, "<html><body>hi</body></html>");
    }
}
