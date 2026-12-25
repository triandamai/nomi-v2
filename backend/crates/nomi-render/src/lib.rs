//! In-process Rust export renderer for Sora's decks (PDF, PowerPoint) and HTML videos (MP4).
//!
//! Runs headless Chromium and `ffmpeg` on demand as short-lived, isolated subprocesses (empty
//! environment, outbound network blocked, one job at a time via semaphore) so the backend incurs
//! **0 MB idle memory** and requires **no Node.js or separate container**.

pub mod cdp;
pub mod deck;
pub mod fonts;
pub mod inspect;
pub mod pages;
pub mod pptx;
pub mod video;

pub use cdp::{CdpNetworkPolicy, UrlGuard};
pub use inspect::{
    AppInspectOutput, AppInspectTarget, DesignIdBox, RoleColors, WebPageAudit, WebPageCapture,
};

use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

/// Supported export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RenderKind {
    DeckPdf,
    DeckPptx,
    VideoMp4,
}

impl RenderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DeckPdf => "deck-pdf",
            Self::DeckPptx => "deck-pptx",
            Self::VideoMp4 => "video-mp4",
        }
    }
}

/// One UTF-8 text file staged into the temporary render workspace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderFile {
    pub path: String,
    pub content: String,
}

/// One binary asset (such as Sora's `_images/<file>` pictures) staged into the render workspace.
#[derive(Debug, Clone)]
pub struct RenderBinaryFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// A render job request.
#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub kind: RenderKind,
    pub title: Option<String>,
    pub files: Vec<RenderFile>,
    pub binary_files: Vec<RenderBinaryFile>,
}

/// The rendered export artifact.
#[derive(Debug, Clone)]
pub struct RenderOutput {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
    pub extension: &'static str,
}

/// Errors returned by [`Renderer::render`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    InvalidInput(String),
    Unavailable(String),
    Timeout(String),
    Failed(String),
    Internal(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(m) => write!(f, "invalid render input: {m}"),
            Self::Unavailable(m) => write!(f, "renderer unavailable: {m}"),
            Self::Timeout(m) => write!(f, "render timed out: {m}"),
            Self::Failed(m) => write!(f, "render failed: {m}"),
            Self::Internal(m) => write!(f, "render internal error: {m}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Configuration for [`Renderer`].
#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub chromium_path: Option<PathBuf>,
    pub ffmpeg_path: Option<PathBuf>,
    pub deck_timeout: Duration,
    pub video_timeout: Duration,
    pub max_concurrent_jobs: usize,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            chromium_path: None,
            ffmpeg_path: None,
            deck_timeout: Duration::from_secs(120),
            video_timeout: Duration::from_secs(180),
            max_concurrent_jobs: 1,
        }
    }
}

/// Coordinates on-demand deck and video exports with concurrency limiting and workspace isolation.
#[derive(Clone)]
pub struct Renderer {
    config: RenderConfig,
    gate: Arc<Semaphore>,
}

impl Renderer {
    pub fn new(config: RenderConfig) -> Self {
        let permits = config.max_concurrent_jobs.max(1);
        Self { config, gate: Arc::new(Semaphore::new(permits)) }
    }

    /// Process-wide shared renderer with default config (1 concurrent job, 0 MB idle memory).
    pub fn shared() -> &'static Self {
        static INSTANCE: OnceLock<Renderer> = OnceLock::new();
        INSTANCE.get_or_init(|| Self::new(RenderConfig::default()))
    }

    /// Whether Chromium is available on this host (required for all exports).
    pub fn is_available(&self) -> bool {
        cdp::find_chromium(self.config.chromium_path.as_deref()).is_some()
    }

    /// Whether `ffmpeg` is available on this host (required for `VideoMp4`).
    pub fn supports_video(&self) -> bool {
        self.is_available() && video::find_ffmpeg(self.config.ffmpeg_path.as_deref()).is_some()
    }

    /// Runs a render job inside a fresh temporary directory, enforcing concurrency limits and timeouts.
    pub async fn render(&self, req: &RenderRequest) -> Result<RenderOutput, RenderError> {
        if req.files.is_empty() {
            return Err(RenderError::InvalidInput("files cannot be empty".into()));
        }
        let chromium = cdp::find_chromium(self.config.chromium_path.as_deref())
            .ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
        let ffmpeg = match req.kind {
            RenderKind::VideoMp4 => Some(
                video::find_ffmpeg(self.config.ffmpeg_path.as_deref())
                    .ok_or_else(|| RenderError::Unavailable("ffmpeg executable not found (set FFMPEG_PATH)".into()))?,
            ),
            RenderKind::DeckPdf | RenderKind::DeckPptx => None,
        };

        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| RenderError::Internal("render semaphore closed".into()))?;

        let tmp = tempfile::Builder::new()
            .prefix("nomi-render-")
            .tempdir()
            .map_err(|e| RenderError::Internal(format!("failed to create render tempdir: {e}")))?;

        stage_files(tmp.path(), &req.files).await?;
        stage_binary_files(tmp.path(), &req.binary_files).await?;
        let _ = fonts::stage_local_fonts(tmp.path(), &req.files).await?;

        let timeout = match req.kind {
            RenderKind::DeckPdf | RenderKind::DeckPptx => self.config.deck_timeout,
            RenderKind::VideoMp4 => self.config.video_timeout,
        };

        let work = async {
            match req.kind {
                RenderKind::DeckPdf => deck::render_deck_pdf(&chromium, tmp.path()).await,
                RenderKind::DeckPptx => deck::render_deck_pptx(&chromium, tmp.path(), req.title.as_deref()).await,
                RenderKind::VideoMp4 => video::render_video_mp4(&chromium, ffmpeg.as_deref().unwrap(), tmp.path()).await,
            }
        };

        tokio::time::timeout(timeout, work)
            .await
            .map_err(|_| RenderError::Timeout(format!("{} exceeded {:?}", req.kind.as_str(), timeout)))?
    }

    /// Captures a contact-sheet (or single-slide) PNG + DOM diagnostics for an HTML deck.
    pub async fn inspect_deck(
        &self,
        req: &RenderRequest,
        target: Option<&str>,
    ) -> Result<inspect::InspectOutput, RenderError> {
        if req.files.is_empty() {
            return Err(RenderError::InvalidInput("files cannot be empty".into()));
        }
        let chromium = cdp::find_chromium(self.config.chromium_path.as_deref())
            .ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| RenderError::Internal("render semaphore closed".into()))?;
        let tmp = tempfile::Builder::new()
            .prefix("nomi-inspect-")
            .tempdir()
            .map_err(|e| RenderError::Internal(format!("failed to create inspect tempdir: {e}")))?;
        stage_files(tmp.path(), &req.files).await?;
        stage_binary_files(tmp.path(), &req.binary_files).await?;
        let _ = fonts::stage_local_fonts(tmp.path(), &req.files).await?;
        let timeout = self.config.deck_timeout;
        tokio::time::timeout(timeout, inspect::inspect_deck(&chromium, tmp.path(), target))
            .await
            .map_err(|_| RenderError::Timeout(format!("deck inspect exceeded {timeout:?}")))?
    }

    /// Captures a 5-frame contact-sheet (or single-timestamp) PNG + motion/safe-zone diagnostics for an HTML video.
    pub async fn inspect_video(
        &self,
        req: &RenderRequest,
        target: Option<&str>,
    ) -> Result<inspect::InspectOutput, RenderError> {
        if req.files.is_empty() {
            return Err(RenderError::InvalidInput("files cannot be empty".into()));
        }
        let chromium = cdp::find_chromium(self.config.chromium_path.as_deref())
            .ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| RenderError::Internal("render semaphore closed".into()))?;
        let tmp = tempfile::Builder::new()
            .prefix("nomi-inspect-")
            .tempdir()
            .map_err(|e| RenderError::Internal(format!("failed to create inspect tempdir: {e}")))?;
        stage_files(tmp.path(), &req.files).await?;
        stage_binary_files(tmp.path(), &req.binary_files).await?;
        let _ = fonts::stage_local_fonts(tmp.path(), &req.files).await?;
        let timeout = self.config.video_timeout;
        tokio::time::timeout(timeout, inspect::inspect_video(&chromium, tmp.path(), target))
            .await
            .map_err(|_| RenderError::Timeout(format!("video inspect exceeded {timeout:?}")))?
    }

    /// Captures a CSSOM/DOM audit and 960×600 PNG of a public web page via SSRF-guarded CDP.
    pub async fn inspect_public_page(
        &self,
        url: &str,
        url_guard: UrlGuard,
    ) -> Result<WebPageCapture, RenderError> {
        let chromium = cdp::find_chromium(self.config.chromium_path.as_deref())
            .ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| RenderError::Internal("render semaphore closed".into()))?;
        let tmp = tempfile::Builder::new()
            .prefix("nomi-ref-")
            .tempdir()
            .map_err(|e| RenderError::Internal(format!("failed to create inspect tempdir: {e}")))?;
        let timeout = self.config.deck_timeout.min(Duration::from_secs(30));
        tokio::time::timeout(timeout, inspect::inspect_public_page(&chromium, tmp.path(), url, url_guard))
            .await
            .map_err(|_| RenderError::Timeout(format!("public page inspect exceeded {timeout:?}")))?
    }

    /// Inspects a web app across viewports (default Desktop 1280×800 and Mobile 390×844) and
    /// returns per-viewport audits plus a composited contact-sheet PNG.
    pub async fn inspect_app(
        &self,
        target: AppInspectTarget,
        viewports: &[(u32, u32)],
        url_guard: UrlGuard,
    ) -> Result<AppInspectOutput, RenderError> {
        let chromium = cdp::find_chromium(self.config.chromium_path.as_deref())
            .ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| RenderError::Internal("render semaphore closed".into()))?;
        let tmp = tempfile::Builder::new()
            .prefix("nomi-app-inspect-")
            .tempdir()
            .map_err(|e| RenderError::Internal(format!("failed to create inspect tempdir: {e}")))?;
        let timeout = self.config.deck_timeout.min(Duration::from_secs(60));
        tokio::time::timeout(timeout, inspect::inspect_app(&chromium, tmp.path(), target, viewports, url_guard))
            .await
            .map_err(|_| RenderError::Timeout(format!("app inspect exceeded {timeout:?}")))?
    }
}

const APP_VISITS_AT_ONCE: usize = 3;
const APP_VISIT_WAITS: Duration = Duration::from_secs(30);
const APP_VISIT_TAKES: Duration = Duration::from_secs(120);

pub async fn visit_app(visit: &pages::AppVisit, url_guard: UrlGuard) -> Result<Vec<pages::PageLook>, RenderError> {
    static VISITS: Semaphore = Semaphore::const_new(APP_VISITS_AT_ONCE);
    let chromium = cdp::find_chromium(None).ok_or_else(|| RenderError::Unavailable("chromium executable not found (set CHROMIUM_PATH)".into()))?;
    let _permit = tokio::time::timeout(APP_VISIT_WAITS, VISITS.acquire())
        .await
        .map_err(|_| RenderError::Unavailable("every page check is taken".into()))?
        .map_err(|_| RenderError::Internal("page check semaphore closed".into()))?;
    let tmp = tempfile::Builder::new().prefix("nomi-app-visit-").tempdir().map_err(|e| RenderError::Internal(format!("failed to create a visit tempdir: {e}")))?;
    tokio::time::timeout(APP_VISIT_TAKES, pages::visit_app(&chromium, tmp.path(), visit, url_guard))
        .await
        .map_err(|_| RenderError::Timeout(format!("the visit exceeded {APP_VISIT_TAKES:?}")))?
}

async fn stage_entry(root: &Path, path: &str, bytes: &[u8]) -> Result<(), RenderError> {
    let rel = validate_relative_path(path)?;
    let dest = root.join(rel);
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| RenderError::Internal(format!("create_dir_all failed: {e}")))?;
    }
    tokio::fs::write(&dest, bytes)
        .await
        .map_err(|e| RenderError::Internal(format!("write {path} failed: {e}")))?;
    Ok(())
}

/// Validates and writes text `files` into `root`, rejecting absolute paths or `..` traversal.
pub async fn stage_files(root: &Path, files: &[RenderFile]) -> Result<(), RenderError> {
    for file in files {
        stage_entry(root, &file.path, file.content.as_bytes()).await?;
    }
    Ok(())
}

/// Validates and writes binary `files` (such as `_images/*`) into `root`.
pub async fn stage_binary_files(root: &Path, files: &[RenderBinaryFile]) -> Result<(), RenderError> {
    for file in files {
        stage_entry(root, &file.path, &file.bytes).await?;
    }
    Ok(())
}

fn validate_relative_path(raw: &str) -> Result<PathBuf, RenderError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(RenderError::InvalidInput("file path cannot be empty".into()));
    }
    let path = Path::new(trimmed);
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(RenderError::InvalidInput(format!("unsafe file path \"{raw}\"")));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(RenderError::InvalidInput(format!("invalid file path \"{raw}\"")));
    }
    Ok(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        assert!(validate_relative_path("../etc/passwd").is_err());
        assert!(validate_relative_path("/etc/passwd").is_err());
        assert!(validate_relative_path("a/../../b").is_err());
        assert!(validate_relative_path("").is_err());
        assert_eq!(validate_relative_path("index.html").unwrap(), PathBuf::from("index.html"));
        assert_eq!(validate_relative_path("_runtime/html-ppt/base.css").unwrap(), PathBuf::from("_runtime/html-ppt/base.css"));
    }

    fn chrome_test_lock() -> &'static tokio::sync::Mutex<()> {
        static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
    }

    #[tokio::test]
    async fn renders_real_deck_to_pdf_and_pptx_when_chromium_is_installed() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        if !renderer.is_available() {
            return;
        }
        let html = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <style>
    body { margin: 0; font-family: sans-serif; }
    .deck > section.slide { width: 1920px; height: 1080px; display: flex; align-items: center; justify-content: center; background: #FAF8F5; color: #1A1917; font-size: 64px; page-break-after: always; }
    .notes { display: none; }
  </style>
</head>
<body>
  <div class="deck">
    <section class="slide"><h1>Roti Pagi</h1><aside class="notes">Welcome everyone</aside></section>
    <section class="slide"><h2>Menu &amp; Harga</h2><aside class="notes">Highlight bestsellers</aside></section>
  </div>
</body>
</html>"#;

        let pdf = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPdf,
                title: Some("Roti Pagi Deck".into()),
                files: vec![RenderFile { path: "index.html".into(), content: html.into() }],
                binary_files: vec![],
            })
            .await
            .unwrap();
        assert_eq!(pdf.content_type, "application/pdf");
        assert!(pdf.bytes.starts_with(b"%PDF-"), "expected valid PDF header");

        let pptx = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPptx,
                title: Some("Roti Pagi Deck".into()),
                files: vec![RenderFile { path: "index.html".into(), content: html.into() }],
                binary_files: vec![],
            })
            .await
            .unwrap();
        assert_eq!(pptx.extension, "pptx");
        assert!(pptx.bytes.starts_with(b"PK\x03\x04"), "expected valid PPTX zip header");
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(pptx.bytes)).unwrap();
        assert!(zip.by_name("ppt/slides/slide1.xml").is_ok());
        assert!(zip.by_name("ppt/slides/slide2.xml").is_ok());
        assert!(zip.by_name("ppt/notesSlides/notesSlide1.xml").is_ok());
        assert!(zip.by_name("ppt/notesSlides/notesSlide2.xml").is_ok());
    }

    #[tokio::test]
    async fn renders_sora_deck_with_real_html_ppt_runtime() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        if !renderer.is_available() {
            return;
        }
        let html = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Roti Pagi Pitch</title>
  <link rel="stylesheet" href="_runtime/html-ppt/base.css">
  <link rel="stylesheet" href="_runtime/html-ppt/themes/editorial-serif.css">
</head>
<body>
  <div class="deck">
    <section class="slide" data-design-id="slide-cover">
      <h1>Roti Pagi</h1>
      <p>Fresh sourdough every morning</p>
      <aside class="notes">Introduce the bakery story</aside>
    </section>
    <section class="slide" data-design-id="slide-pricing">
      <h2>Pricing</h2>
      <p>Rp 18.000 per loaf</p>
      <aside class="notes">Mention wholesale discounts</aside>
    </section>
  </div>
  <script src="_runtime/html-ppt/runtime.js"></script>
</body>
</html>"#;

        // Validate through Sora's exact DesignArtifact parser and bundle Sora's deck runtime.
        let artifact = nomi_agent_core::design_artifact::DesignArtifact::parse(&serde_json::json!({
            "direction_id": "editorial",
            "kind": "deck",
            "title": "Roti Pagi Pitch",
            "files": [{ "path": "index.html", "content": html }]
        }))
        .unwrap();
        let bundled = nomi_agent_core::deck_runtime::publishable_files(artifact.manifest.kind, &artifact.files);
        let files: Vec<RenderFile> = bundled
            .into_iter()
            .map(|f| RenderFile { path: f.path, content: f.content })
            .collect();

        let pdf = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPdf,
                title: Some(artifact.manifest.title.clone()),
                files: files.clone(),
                binary_files: vec![],
            })
            .await
            .unwrap();
        assert!(pdf.bytes.starts_with(b"%PDF-"));

        let pptx = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPptx,
                title: Some(artifact.manifest.title.clone()),
                files,
                binary_files: vec![],
            })
            .await
            .unwrap();
        assert!(pptx.bytes.starts_with(b"PK\x03\x04"));

        // Verify simple HTML slides emit editable OOXML text boxes rather than full-bleed raster PNGs.
        {
            use std::io::{Cursor, Read};
            let mut zip = zip::ZipArchive::new(Cursor::new(&pptx.bytes)).unwrap();
            assert!(zip.by_name("ppt/media/slide1.png").is_err(), "expected native OOXML without slide1.png raster");
            let mut s1 = String::new();
            zip.by_name("ppt/slides/slide1.xml").unwrap().read_to_string(&mut s1).unwrap();
            assert!(s1.contains(r#"txBox="1""#), "expected native txBox in slide1.xml: {s1}");
            assert!(s1.contains("Roti Pagi"), "expected slide heading text in slide1.xml");
        }

        // Verify a slide containing complex <svg> graphics cleanly falls back to a full-bleed PNG.
        let svg_html = r#"<!doctype html><html><body><div class="deck"><section class="slide"><h1>Chart</h1><svg width="120" height="120"><circle cx="60" cy="60" r="40" fill="red"/></svg></section></div></body></html>"#;
        let svg_pptx = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPptx,
                title: Some("Chart Fallback".into()),
                files: vec![RenderFile { path: "index.html".into(), content: svg_html.into() }],
                binary_files: vec![],
            })
            .await
            .unwrap();
        {
            use std::io::Cursor;
            let mut zip = zip::ZipArchive::new(Cursor::new(&svg_pptx.bytes)).unwrap();
            assert!(zip.by_name("ppt/media/slide1.png").is_ok(), "expected full-bleed PNG fallback for SVG slide");
        }
    }

    /// One frame of `mp4` at `secs`, scaled to 64x36, as RGB bytes.
    fn frame_at(ffmpeg: &std::path::Path, mp4: &[u8], secs: f64) -> Vec<u8> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.mp4");
        std::fs::write(&path, mp4).unwrap();
        let out = std::process::Command::new(ffmpeg)
            .args(["-loglevel", "error", "-ss", &format!("{secs}"), "-i"])
            .arg(&path)
            .args(["-frames:v", "1", "-vf", "scale=64:36", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        out.stdout
    }

    fn pixel(frame: &[u8], x: usize, y: usize) -> (u8, u8, u8) {
        let at = (y * 64 + x) * 3;
        (frame[at], frame[at + 1], frame[at + 2])
    }

    #[tokio::test]
    async fn a_two_scene_video_shows_each_scene_in_its_slot_with_its_own_clock() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        let Some(ffmpeg) = video::find_ffmpeg(None) else { return };
        if !renderer.is_available() {
            return;
        }
        let root = r#"<!doctype html>
<html>
<head><meta charset="utf-8"><meta name="viewport" content="width=640, height=360"><title>Two scenes</title><style>html, body { margin: 0; width: 640px; height: 360px; overflow: hidden; background: #000; }</style></head>
<body>
  <div id="root" data-composition-id="main" data-start="0" data-width="640" data-height="360" data-duration="4" data-fps="10">
    <div id="intro" data-composition-id="intro" data-composition-src="compositions/intro.html" data-start="0" data-duration="2"></div>
    <div id="menu" data-composition-id="menu" data-composition-src="compositions/menu.html" data-start="intro + 0" data-duration="2"></div>
  </div>
</body>
</html>"#;
        let intro = r#"<template>
  <style>#root { position: absolute; inset: 0; background: #ff0000; }</style>
  <div id="root" data-composition-id="intro" data-width="640" data-height="360"><h1>Intro</h1></div>
</template>"#;
        let menu = r#"<template>
  <style>
    #root { position: absolute; inset: 0; background: #0000ff; }
    @keyframes menu-in { from { opacity: 0; } to { opacity: 1; } }
    #menu-box { position: absolute; left: 220px; top: 80px; width: 200px; height: 200px; background: #00ff00; animation: menu-in 1s linear 1 both; }
  </style>
  <div id="root" data-composition-id="menu" data-width="640" data-height="360"><div id="menu-box"></div></div>
</template>"#;
        let artifact = nomi_agent_core::design_artifact::DesignArtifact::parse(&serde_json::json!({
            "kind": "video",
            "direction_id": "video",
            "title": "Two scenes",
            "files": [
                { "path": "index.html", "content": root },
                { "path": "compositions/intro.html", "content": intro },
                { "path": "compositions/menu.html", "content": menu }
            ]
        }))
        .unwrap();
        let files = nomi_agent_core::deck_runtime::publishable_files(artifact.manifest.kind, &artifact.files)
            .into_iter()
            .map(|f| RenderFile { path: f.path, content: f.content })
            .collect();
        let out = renderer
            .render(&RenderRequest { kind: RenderKind::VideoMp4, title: Some("Two scenes".into()), files, binary_files: vec![] })
            .await
            .unwrap();

        let (r, g, b) = pixel(&frame_at(&ffmpeg, &out.bytes, 0.5), 2, 2);
        assert!(r > 200 && g < 60 && b < 60, "the intro is red at 0.5s, got {r},{g},{b}");
        let menu_early = frame_at(&ffmpeg, &out.bytes, 2.5);
        let (r, g, b) = pixel(&menu_early, 2, 2);
        assert!(b > 200 && r < 60 && g < 60, "the menu is blue at 2.5s, got {r},{g},{b}");
        let (_, g, _) = pixel(&menu_early, 32, 18);
        assert!((70..190).contains(&g), "the menu's box is half in 0.5s into its scene, got green {g}");
        let (r, g, b) = pixel(&frame_at(&ffmpeg, &out.bytes, 3.5), 32, 18);
        assert!(g > 220 && r < 60 && b < 60, "the box is fully in by 3.5s, got {r},{g},{b}");
    }

    #[test]
    fn render_kind_strings_and_error_display_are_well_formed() {
        assert_eq!(RenderKind::DeckPdf.as_str(), "deck-pdf");
        assert_eq!(RenderKind::DeckPptx.as_str(), "deck-pptx");
        assert_eq!(RenderKind::VideoMp4.as_str(), "video-mp4");
        assert!(RenderError::InvalidInput("a".into()).to_string().contains("invalid render input: a"));
        assert!(RenderError::Unavailable("b".into()).to_string().contains("renderer unavailable: b"));
        assert!(RenderError::Timeout("c".into()).to_string().contains("render timed out: c"));
        assert!(RenderError::Failed("d".into()).to_string().contains("render failed: d"));
        assert!(RenderError::Internal("e".into()).to_string().contains("render internal error: e"));
        let _ = Renderer::shared().is_available();
        let _ = Renderer::shared().supports_video();
    }

    #[tokio::test]
    async fn validates_inputs_and_stages_binary_files() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        let empty_err = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPdf,
                title: None,
                files: vec![],
                binary_files: vec![],
            })
            .await
            .unwrap_err();
        assert!(matches!(empty_err, RenderError::InvalidInput(_)));

        let tmp = tempfile::tempdir().unwrap();
        stage_binary_files(
            tmp.path(),
            &[RenderBinaryFile { path: "_images/a1b2.png".into(), bytes: vec![1, 2, 3] }],
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(tmp.path().join("_images/a1b2.png")).unwrap(), vec![1, 2, 3]);
        assert!(stage_binary_files(tmp.path(), &[RenderBinaryFile { path: "../evil.png".into(), bytes: vec![1] }])
            .await
            .is_err());

        // Missing chromium override falls back or errors cleanly when missing index.html.
        if renderer.is_available() {
            let no_index = renderer
                .render(&RenderRequest {
                    kind: RenderKind::DeckPdf,
                    title: None,
                    files: vec![RenderFile { path: "other.html".into(), content: "<p>hi</p>".into() }],
                    binary_files: vec![],
                })
                .await
                .unwrap_err();
            assert!(matches!(no_index, RenderError::InvalidInput(_)));

            let no_slides = renderer
                .render(&RenderRequest {
                    kind: RenderKind::DeckPdf,
                    title: None,
                    files: vec![RenderFile { path: "index.html".into(), content: "<html><body><p>no deck</p></body></html>".into() }],
                    binary_files: vec![],
                })
                .await
                .unwrap_err();
            assert!(matches!(no_slides, RenderError::Failed(_)));
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn renders_html_video_frames_into_ffmpeg_and_handles_ffmpeg_failure() {
        use std::os::unix::fs::PermissionsExt;

        let _guard = chrome_test_lock().lock().await;
        let base = Renderer::new(RenderConfig::default());
        if !base.is_available() {
            return;
        }
        let bin_dir = tempfile::tempdir().unwrap();

        // 1. Fake ffmpeg that drains stdin PNG frames and writes a mock MP4 to the last arg.
        let ok_ffmpeg = bin_dir.path().join("fake-ffmpeg-ok");
        std::fs::write(
            &ok_ffmpeg,
            "#!/bin/sh\ncat > /dev/null\nfor last; do :; done\nprintf '\\000\\000\\000\\030ftypmp42' > \"$last\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&ok_ffmpeg, std::fs::Permissions::from_mode(0o755)).unwrap();

        let renderer = Renderer::new(RenderConfig {
            ffmpeg_path: Some(ok_ffmpeg),
            ..RenderConfig::default()
        });
        assert!(renderer.supports_video());

        let video_html = r#"<!doctype html>
<html>
<head><style>@keyframes fade { from { opacity: 0; } to { opacity: 1; } } .box { animation: fade 0.5s linear; }</style></head>
<body>
  <div data-composition-id="promo" data-width="640" data-height="360" data-duration="0.5" data-fps="10">
    <div class="box">Hello Nomi</div>
  </div>
</body>
</html>"#;

        let out = renderer
            .render(&RenderRequest {
                kind: RenderKind::VideoMp4,
                title: Some("Promo".into()),
                files: vec![RenderFile { path: "index.html".into(), content: video_html.into() }],
                binary_files: vec![RenderBinaryFile { path: "_images/a1b2.png".into(), bytes: vec![0x89, b'P', b'N', b'G'] }],
            })
            .await
            .unwrap();
        assert_eq!(out.content_type, "video/mp4");
        assert_eq!(out.extension, "mp4");
        assert!(out.bytes.len() >= 8);

        // 2. Fake ffmpeg that fails with non-zero exit code.
        let fail_ffmpeg = bin_dir.path().join("fake-ffmpeg-fail");
        std::fs::write(&fail_ffmpeg, "#!/bin/sh\necho 'encode error' >&2\nexit 1\n").unwrap();
        std::fs::set_permissions(&fail_ffmpeg, std::fs::Permissions::from_mode(0o755)).unwrap();
        let fail_renderer = Renderer::new(RenderConfig {
            ffmpeg_path: Some(fail_ffmpeg),
            ..RenderConfig::default()
        });
        let err = fail_renderer
            .render(&RenderRequest {
                kind: RenderKind::VideoMp4,
                title: None,
                files: vec![RenderFile { path: "index.html".into(), content: video_html.into() }],
                binary_files: vec![],
            })
            .await
            .unwrap_err();
        assert!(matches!(err, RenderError::Failed(_)));

        // 3. Missing index.html for video returns InvalidInput.
        let no_index = renderer
            .render(&RenderRequest {
                kind: RenderKind::VideoMp4,
                title: None,
                files: vec![RenderFile { path: "scene.html".into(), content: "<p>hi</p>".into() }],
                binary_files: vec![],
            })
            .await
            .unwrap_err();
        assert!(matches!(no_index, RenderError::InvalidInput(_)));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn render_times_out_when_chromium_stalls() {
        use std::os::unix::fs::PermissionsExt;

        let bin_dir = tempfile::tempdir().unwrap();
        let slow = bin_dir.path().join("slow-chromium");
        std::fs::write(&slow, "#!/bin/sh\nsleep 5\n").unwrap();
        std::fs::set_permissions(&slow, std::fs::Permissions::from_mode(0o755)).unwrap();

        let renderer = Renderer::new(RenderConfig {
            chromium_path: Some(slow),
            deck_timeout: Duration::from_millis(50),
            ..RenderConfig::default()
        });
        let err = renderer
            .render(&RenderRequest {
                kind: RenderKind::DeckPdf,
                title: None,
                files: vec![RenderFile { path: "index.html".into(), content: "<p>hi</p>".into() }],
                binary_files: vec![],
            })
            .await
            .unwrap_err();
        assert!(matches!(err, RenderError::Timeout(_)));
    }

    #[tokio::test]
    async fn inspects_deck_contact_sheet_and_flags_overflow_and_broken_images() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        if !renderer.is_available() {
            return;
        }
        let html = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="_runtime/html-ppt/base.css">
</head>
<body>
  <div class="deck">
    <section class="slide" data-design-id="cover" data-title="Cover">
      <h1 style="font-size:88px;">Roti Pagi</h1>
    </section>
    <section class="slide" data-design-id="broken" data-title="Overflow & Image">
      <div style="width:2400px;height:1400px;font-size:12px;">Too wide box with tiny text</div>
      <img src="_images/missing.png" alt="missing" style="width:200px;height:200px;">
    </section>
  </div>
  <script src="_runtime/html-ppt/runtime.js"></script>
</body>
</html>"#;
        let mut files: Vec<RenderFile> = nomi_agent_core::deck_runtime::artifact_files()
            .into_iter()
            .map(|f| RenderFile { path: f.path, content: f.content })
            .collect();
        files.insert(0, RenderFile { path: "index.html".into(), content: html.into() });

        let overview = renderer
            .inspect_deck(
                &RenderRequest {
                    kind: RenderKind::DeckPdf,
                    title: Some("Deck".into()),
                    files: files.clone(),
                    binary_files: vec![],
                },
                Some("all"),
            )
            .await
            .unwrap();
        assert!(overview.png.starts_with(b"\x89PNG"));
        assert_eq!(overview.items.len(), 2);
        assert!(overview.diagnostics.iter().any(|d| d.contains("Deck overflow")), "{:?}", overview.diagnostics);
        assert!(overview.diagnostics.iter().any(|d| d.contains("Deck type floor")), "{:?}", overview.diagnostics);
        assert!(overview.diagnostics.iter().any(|d| d.contains("Broken image")), "{:?}", overview.diagnostics);

        let single = renderer
            .inspect_deck(
                &RenderRequest {
                    kind: RenderKind::DeckPdf,
                    title: Some("Deck".into()),
                    files,
                    binary_files: vec![],
                },
                Some("cover"),
            )
            .await
            .unwrap();
        assert!(single.png.starts_with(b"\x89PNG"));
        assert_eq!(single.target_kind, "slide");
    }

    #[tokio::test]
    async fn inspects_video_keyframes_with_nomi_video_runtime_and_detects_motion_vs_frozen() {
        let _guard = chrome_test_lock().lock().await;
        let renderer = Renderer::new(RenderConfig::default());
        if !renderer.is_available() {
            return;
        }
        let animated_html = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="_runtime/video/nomi-video.css">
  <style>
    .scene { inset: 0; padding: 300px 96px; background: #18181B; color: #FAFAFA; font-family: sans-serif; }
    .badge { padding: 16px 24px; background: #1F6F5C; font-size: 48px; animation: slideIn 2s linear 0s both; }
    @keyframes slideIn { from { transform: translateY(120px); opacity: 0.2; } to { transform: translateY(0); opacity: 1; } }
  </style>
</head>
<body>
  <div id="root" data-composition-id="reel" data-start="0" data-duration="4" data-width="720" data-height="1280" data-fps="30">
    <section id="s1" class="clip scene" data-start="0" data-duration="2"><div class="badge">Scene One</div></section>
    <section id="s2" class="clip scene" data-start="2" data-duration="2"><div style="font-size:56px;color:#F59E0B;">Scene Two</div></section>
  </div>
  <script src="_runtime/video/nomi-video.js"></script>
</body>
</html>"#;

        let mut anim_files: Vec<RenderFile> = nomi_agent_core::video_runtime::artifact_files()
            .into_iter()
            .map(|f| RenderFile { path: f.path, content: f.content })
            .collect();
        anim_files.insert(0, RenderFile { path: "index.html".into(), content: animated_html.into() });

        let animated = renderer
            .inspect_video(
                &RenderRequest {
                    kind: RenderKind::VideoMp4,
                    title: Some("Animated".into()),
                    files: anim_files,
                    binary_files: vec![],
                },
                None,
            )
            .await
            .unwrap();
        assert!(animated.png.starts_with(b"\x89PNG"));
        assert_eq!(animated.items.len(), 5);
        assert!(
            !animated.diagnostics.iter().any(|d| d.contains("Video motion")),
            "animated video should not be flagged as frozen: {:?}",
            animated.diagnostics
        );

        let frozen_html = r#"<!doctype html>
<html>
<head><meta charset="utf-8"><link rel="stylesheet" href="_runtime/video/nomi-video.css"></head>
<body>
  <div id="root" data-composition-id="still" data-start="0" data-duration="4" data-width="720" data-height="1280">
    <div style="padding:40px;color:#fff;font-size:48px;">Static frame stuck at top</div>
  </div>
  <script src="_runtime/video/nomi-video.js"></script>
</body>
</html>"#;
        let mut frozen_files: Vec<RenderFile> = nomi_agent_core::video_runtime::artifact_files()
            .into_iter()
            .map(|f| RenderFile { path: f.path, content: f.content })
            .collect();
        frozen_files.insert(0, RenderFile { path: "index.html".into(), content: frozen_html.into() });

        let frozen = renderer
            .inspect_video(
                &RenderRequest {
                    kind: RenderKind::VideoMp4,
                    title: Some("Frozen".into()),
                    files: frozen_files,
                    binary_files: vec![],
                },
                Some("all"),
            )
            .await
            .unwrap();
        assert!(frozen.diagnostics.iter().any(|d| d.contains("Video motion")), "{:?}", frozen.diagnostics);
        assert!(frozen.diagnostics.iter().any(|d| d.contains("Video safe zone")), "{:?}", frozen.diagnostics);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn renderer_inspect_methods_execute_over_mock_cdp_and_reject_empty_static_dir() {
        use base64::Engine as _;
        use futures_util::{SinkExt, StreamExt};
        use serde_json::json;
        use std::os::unix::fs::PermissionsExt;
        use tokio_tungstenite::tungstenite::Message;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let ws_url = format!("ws://{addr}/devtools/browser/renderer-mock");

        let server = tokio::spawn(async move {
            let fake_png = base64::engine::general_purpose::STANDARD.encode(b"\x89PNG\r\n\x1a\nMOCK");
            for _ in 0..2 {
                let Ok((stream, _)) = listener.accept().await else {
                    break;
                };
                let png = fake_png.clone();
                tokio::spawn(async move {
                    let Ok(mut ws) = tokio_tungstenite::accept_async(stream).await else {
                        return;
                    };
                    while let Some(Ok(Message::Text(text))) = ws.next().await {
                        let req: serde_json::Value = serde_json::from_str(&text).unwrap();
                        let id = req["id"].as_u64().unwrap();
                        let method = req["method"].as_str().unwrap_or("");
                        let resp = match method {
                            "Target.createTarget" => json!({ "id": id, "result": { "targetId": "t1" } }),
                            "Target.attachToTarget" => json!({ "id": id, "result": { "sessionId": "s1" } }),
                            "Page.enable" | "Fetch.enable" | "Emulation.setDeviceMetricsOverride" | "Emulation.setEmulatedMedia" => {
                                json!({ "id": id, "result": {} })
                            }
                            "Page.navigate" => {
                                let reply = json!({ "id": id, "result": { "frameId": "f1" } });
                                let _ = ws.send(Message::Text(reply.to_string().into())).await;
                                let loaded = json!({ "method": "Page.loadEventFired", "params": { "timestamp": 1 } });
                                let _ = ws.send(Message::Text(loaded.to_string().into())).await;
                                continue;
                            }
                            "Runtime.evaluate" => json!({
                                "id": id,
                                "result": { "result": { "value": { "title": "Wrapper Mock", "url": "https://example.com" } } }
                            }),
                            "Page.captureScreenshot" => json!({ "id": id, "result": { "data": png } }),
                            _ => break,
                        };
                        if ws.send(Message::Text(resp.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                });
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let fake_chrome = tmp.path().join("fake-chrome.sh");
        let body = format!("#!/bin/sh\necho \"DevTools listening on {ws_url}\" >&2\nsleep 30\n");
        std::fs::write(&fake_chrome, body).unwrap();
        std::fs::set_permissions(&fake_chrome, std::fs::Permissions::from_mode(0o755)).unwrap();

        let renderer = Renderer::new(RenderConfig {
            chromium_path: Some(fake_chrome),
            ffmpeg_path: None,
            deck_timeout: Duration::from_secs(10),
            video_timeout: Duration::from_secs(10),
            max_concurrent_jobs: 1,
        });
        let guard: UrlGuard = Arc::new(|_| Box::pin(async { Ok(()) }));

        let pub_out = renderer.inspect_public_page("https://example.com", guard.clone()).await.unwrap();
        assert_eq!(pub_out.audit.title.as_deref(), Some("Wrapper Mock"));
        assert!(pub_out.screenshot_png.starts_with(b"\x89PNG"));

        let empty_dir = tmp.path().join("empty");
        std::fs::create_dir_all(&empty_dir).unwrap();
        let err_app = renderer
            .inspect_app(AppInspectTarget::StaticHtmlDir(empty_dir), &[], guard)
            .await
            .err()
            .unwrap();
        assert!(matches!(err_app, RenderError::InvalidInput(_)), "{err_app}");

        server.abort();
    }
}

