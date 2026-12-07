//! Video exports: HTML/CSS/WAAPI compositions (`video-hyperframes`) → H.264 MP4 using
//! deterministic frame capture via headless Chromium CDP piped into `ffmpeg`.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::cdp::CdpPage;
use crate::{RenderError, RenderOutput};

const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 720;
const DEFAULT_FPS: u32 = 30;
const DEFAULT_DURATION_SECS: f64 = 5.0;
const MAX_DURATION_SECS: f64 = 60.0;
const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;

/// Resolves the `ffmpeg` executable path from `override_path`, `FFMPEG_PATH`, or standard paths.
pub fn find_ffmpeg(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = override_path {
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    if let Ok(env_path) = std::env::var("FFMPEG_PATH") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    for candidate in ["/usr/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/opt/homebrew/bin/ffmpeg"] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Waits for Nomi's video runtime (when the page has it) to mount its scenes.
const WAIT_FOR_RUNTIME_JS: &str = "(async () => { if (window.__nomiVideoReady) await window.__nomiVideoReady; return true; })()";

/// Seeks one frame: through the video runtime, which seeks each scene's animations from that scene's
/// start, or else every animation to the same time.
fn seek_frame_js(t_ms: f64) -> String {
    format!(
        "(() => {{ if (typeof window.__nomiSeek === 'function') {{ window.__nomiSeek({t_ms:.3}); return true; }} \
         if (document.getAnimations) {{ for (const a of document.getAnimations()) {{ a.pause(); a.currentTime = {t_ms:.3}; }} }} \
         return true; }})()"
    )
}

const READ_META_JS: &str = r#"(() => {
    const root = document.querySelector('[data-composition-id]') || document.body;
    const num = (attr, fallback) => {
        const v = Number(root && root.getAttribute ? root.getAttribute(attr) : NaN);
        return Number.isFinite(v) && v > 0 ? v : fallback;
    };
    return {
        width: num('data-width', 1280),
        height: num('data-height', 720),
        duration: num('data-duration', 5),
        fps: num('data-fps', 30)
    };
})()"#;

fn even(n: u32) -> u32 {
    // H.264 yuv420p requires even width and height.
    (n / 2) * 2
}

/// Renders an HTML/CSS/WAAPI video composition in `work_dir/index.html` to an H.264 `.mp4`.
pub async fn render_video_mp4(
    chromium: &Path,
    ffmpeg: &Path,
    work_dir: &Path,
) -> Result<RenderOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a video composition needs an index.html entry file".into()));
    }
    let url = format!("file://{}?render=1", index.display());

    // Launch at default size first to inspect data-width / data-height / data-duration / data-fps.
    let mut page = CdpPage::launch(chromium, work_dir, DEFAULT_WIDTH, DEFAULT_HEIGHT, false).await?;
    let result = async {
        page.navigate(&url).await?;
        page.eval_json(WAIT_FOR_RUNTIME_JS).await?;
        let meta = page.eval_json(READ_META_JS).await?;
        let width = even((meta.get("width").and_then(|v| v.as_u64()).unwrap_or(u64::from(DEFAULT_WIDTH)) as u32).clamp(320, MAX_WIDTH));
        let height = even((meta.get("height").and_then(|v| v.as_u64()).unwrap_or(u64::from(DEFAULT_HEIGHT)) as u32).clamp(240, MAX_HEIGHT));
        let fps = (meta.get("fps").and_then(|v| v.as_u64()).unwrap_or(u64::from(DEFAULT_FPS)) as u32).clamp(10, 60);
        let duration = meta
            .get("duration")
            .and_then(|v| v.as_f64())
            .unwrap_or(DEFAULT_DURATION_SECS)
            .clamp(0.5, MAX_DURATION_SECS);
        let total_frames = ((duration * f64::from(fps)).round() as u32).max(1);

        if width != DEFAULT_WIDTH || height != DEFAULT_HEIGHT {
            page.set_viewport(width, height).await?;
        }

        // Wait for fonts and pause animations so we can seek every frame deterministically.
        page.eval_json(
            "(async () => { if (document.fonts && document.fonts.ready) await document.fonts.ready; \
             if (document.getAnimations) { for (const a of document.getAnimations()) a.pause(); } return true; })()",
        )
        .await?;

        let out_mp4 = work_dir.join("output.mp4");
        let mut ff = Command::new(ffmpeg);
        ff.env_clear()
            .env("HOME", work_dir)
            .env("TMPDIR", work_dir)
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "image2pipe",
                "-vcodec",
                "png",
                "-r",
                &fps.to_string(),
                "-i",
                "-",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "20",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(&out_mp4)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut ff_child = ff
            .spawn()
            .map_err(|e| RenderError::Unavailable(format!("failed to start ffmpeg ({}): {e}", ffmpeg.display())))?;
        let mut ff_stdin = ff_child
            .stdin
            .take()
            .ok_or_else(|| RenderError::Internal("ffmpeg stdin unavailable".into()))?;

        for frame in 0..total_frames {
            let t_ms = (f64::from(frame) * 1000.0) / f64::from(fps);
            page.eval_json(&seek_frame_js(t_ms)).await?;
            let png = page.screenshot_png(width, height).await?;
            ff_stdin
                .write_all(&png)
                .await
                .map_err(|e| RenderError::Failed(format!("failed piping frame {frame} to ffmpeg: {e}")))?;
        }
        drop(ff_stdin);

        let output = ff_child
            .wait_with_output()
            .await
            .map_err(|e| RenderError::Failed(format!("ffmpeg wait failed: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(RenderError::Failed(format!("ffmpeg exited with {}: {stderr}", output.status)));
        }

        let bytes = tokio::fs::read(&out_mp4)
            .await
            .map_err(|e| RenderError::Internal(format!("could not read rendered MP4: {e}")))?;
        Ok(RenderOutput {
            bytes,
            content_type: "video/mp4",
            extension: "mp4",
        })
    }
    .await;

    page.close().await;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_seeked_through_the_runtime_when_the_page_has_it() {
        let js = seek_frame_js(250.0);
        let runtime = js.find("window.__nomiSeek(250.000); return true;").unwrap();
        let fallback = js.find("a.currentTime = 250.000").unwrap();
        assert!(runtime < fallback, "{js}");
    }

    #[test]
    fn even_rounds_down_odd_dimensions() {
        assert_eq!(even(1280), 1280);
        assert_eq!(even(1281), 1280);
        assert_eq!(even(1), 0);
    }

    #[test]
    fn find_ffmpeg_prefers_existing_override() {
        let tmp = tempfile::tempdir().unwrap();
        let fake = tmp.path().join("ffmpeg");
        std::fs::write(&fake, b"").unwrap();
        assert_eq!(find_ffmpeg(Some(&fake)), Some(fake));
    }

    #[tokio::test]
    async fn render_video_rejects_missing_index_html() {
        let tmp = tempfile::tempdir().unwrap();
        let err = render_video_mp4(Path::new("/bin/false"), Path::new("/bin/false"), tmp.path())
            .await
            .unwrap_err();
        assert!(matches!(err, RenderError::InvalidInput(_)));
    }
}

