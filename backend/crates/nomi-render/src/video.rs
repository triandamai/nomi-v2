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

const MAX_AUDIO_TRACKS: usize = 8;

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
    const audioTracks = [];
    for (const el of document.querySelectorAll('audio, [data-audio-src]')) {
        const sourceEl = el.querySelector ? el.querySelector('source') : null;
        const src = (
            el.getAttribute('data-audio-src') ||
            el.getAttribute('src') ||
            (sourceEl && sourceEl.getAttribute('src')) ||
            ''
        ).trim();
        if (!src || /^(https?:|data:|blob:|file:|\/\/)/i.test(src)) continue;
        const startRaw = Number(el.getAttribute('data-start'));
        const start = Number.isFinite(startRaw) && startRaw >= 0 ? startRaw : 0;
        const durRaw = el.hasAttribute('data-duration') ? Number(el.getAttribute('data-duration')) : NaN;
        const duration = Number.isFinite(durRaw) && durRaw > 0 ? durRaw : null;
        const volRaw = el.hasAttribute('data-volume') ? Number(el.getAttribute('data-volume')) : NaN;
        const volume = Number.isFinite(volRaw) ? Math.max(0, Math.min(2, volRaw)) : 1.0;
        audioTracks.push({ src, start, duration, volume });
        if (audioTracks.length >= 8) break;
    }
    return {
        width: num('data-width', 1280),
        height: num('data-height', 720),
        duration: num('data-duration', 5),
        fps: num('data-fps', 30),
        audioTracks
    };
})()"#;

fn even(n: u32) -> u32 {
    // H.264 yuv420p requires even width and height.
    (n / 2) * 2
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResolvedAudioTrack {
    pub path: std::path::PathBuf,
    pub start_secs: f64,
    pub duration_secs: Option<f64>,
    pub volume: f64,
}

pub(crate) fn resolve_work_dir_audio(work_dir: &Path, raw_src: &str) -> Option<std::path::PathBuf> {
    let trimmed = raw_src.trim().trim_start_matches("./");
    if trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("data:")
        || trimmed.starts_with("blob:")
        || trimmed.starts_with("file:")
    {
        return None;
    }
    let rel = Path::new(trimmed);
    if rel.components().any(|c| {
        matches!(
            c,
            std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_)
        )
    }) {
        return None;
    }
    let canon_work = std::fs::canonicalize(work_dir).ok()?;
    let canon_file = std::fs::canonicalize(work_dir.join(rel)).ok()?;
    if canon_file.starts_with(&canon_work) && canon_file.is_file() {
        Some(canon_file)
    } else {
        None
    }
}

pub(crate) fn build_ffmpeg_args(fps: u32, out_mp4: &Path, audio_tracks: &[ResolvedAudioTrack]) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-f".to_string(),
        "image2pipe".to_string(),
        "-vcodec".to_string(),
        "png".to_string(),
        "-r".to_string(),
        fps.to_string(),
        "-i".to_string(),
        "-".to_string(),
    ];

    let tracks: Vec<&ResolvedAudioTrack> = audio_tracks.iter().take(MAX_AUDIO_TRACKS).collect();
    for track in &tracks {
        args.push("-i".to_string());
        args.push(track.path.to_string_lossy().into_owned());
    }

    if !tracks.is_empty() {
        let mut filter_parts = Vec::with_capacity(tracks.len() + 1);
        let mut mixed_labels = Vec::with_capacity(tracks.len());
        for (i, track) in tracks.iter().enumerate() {
            let input_idx = i + 1;
            let delay_ms = (track.start_secs.max(0.0) * 1000.0).round() as u64;
            let mut chain = Vec::new();
            if let Some(dur) = track.duration_secs.filter(|d| d.is_finite() && *d > 0.0) {
                chain.push(format!("atrim=0:{dur:.3},asetpts=PTS-STARTPTS"));
            }
            chain.push(format!("adelay={delay_ms}:all=1"));
            let vol = track.volume.clamp(0.0, 2.0);
            if (vol - 1.0).abs() > 0.001 {
                chain.push(format!("volume={vol:.3}"));
            }
            let out_label = format!("[a{i}]");
            filter_parts.push(format!("[{input_idx}:a]{}{out_label}", chain.join(",")));
            mixed_labels.push(out_label);
        }

        let final_audio = if tracks.len() == 1 {
            "[a0]".to_string()
        } else {
            filter_parts.push(format!(
                "{}amix=inputs={}:duration=longest:dropout_transition=0:normalize=0[aout]",
                mixed_labels.concat(),
                tracks.len()
            ));
            "[aout]".to_string()
        };

        args.push("-filter_complex".to_string());
        args.push(filter_parts.join(";"));
        args.push("-map".to_string());
        args.push("0:v:0".to_string());
        args.push("-map".to_string());
        args.push(final_audio);
        args.extend([
            "-c:a".to_string(),
            "aac".to_string(),
            "-b:a".to_string(),
            "192k".to_string(),
            "-shortest".to_string(),
        ]);
    }

    args.extend([
        "-c:v".to_string(),
        "libx264".to_string(),
        "-preset".to_string(),
        "veryfast".to_string(),
        "-crf".to_string(),
        "20".to_string(),
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        out_mp4.to_string_lossy().into_owned(),
    ]);
    args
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

        let mut audio_tracks = Vec::new();
        if let Some(items) = meta.get("audioTracks").and_then(|v| v.as_array()) {
            for item in items.iter().take(MAX_AUDIO_TRACKS) {
                let Some(src) = item.get("src").and_then(|v| v.as_str()) else {
                    continue;
                };
                if let Some(path) = resolve_work_dir_audio(work_dir, src) {
                    let start_secs = item.get("start").and_then(|v| v.as_f64()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.0);
                    let duration_secs = item.get("duration").and_then(|v| v.as_f64()).filter(|v| v.is_finite() && *v > 0.0);
                    let volume = item.get("volume").and_then(|v| v.as_f64()).filter(|v| v.is_finite()).unwrap_or(1.0).clamp(0.0, 2.0);
                    audio_tracks.push(ResolvedAudioTrack { path, start_secs, duration_secs, volume });
                }
            }
        }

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
        let ff_args = build_ffmpeg_args(fps, &out_mp4, &audio_tracks);
        let mut ff = Command::new(ffmpeg);
        ff.env_clear()
            .env("HOME", work_dir)
            .env("TMPDIR", work_dir)
            .args(&ff_args)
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

    #[test]
    fn resolve_work_dir_audio_rejects_traversal_and_external_urls() {
        let tmp = tempfile::tempdir().unwrap();
        let assets = tmp.path().join("_assets");
        std::fs::create_dir_all(&assets).unwrap();
        let track = assets.join("theme.mp3");
        std::fs::write(&track, b"ID3").unwrap();

        assert_eq!(resolve_work_dir_audio(tmp.path(), "_assets/theme.mp3").unwrap(), std::fs::canonicalize(&track).unwrap());
        assert_eq!(resolve_work_dir_audio(tmp.path(), "./_assets/theme.mp3").unwrap(), std::fs::canonicalize(&track).unwrap());
        assert!(resolve_work_dir_audio(tmp.path(), "../outside.mp3").is_none());
        assert!(resolve_work_dir_audio(tmp.path(), "/etc/passwd").is_none());
        assert!(resolve_work_dir_audio(tmp.path(), "https://cdn.example/bgm.mp3").is_none());
        assert!(resolve_work_dir_audio(tmp.path(), "_assets/missing.mp3").is_none());
    }

    #[test]
    fn build_ffmpeg_args_with_and_without_audio_tracks() {
        let out = Path::new("/tmp/out.mp4");
        let silent = build_ffmpeg_args(30, out, &[]);
        assert!(!silent.contains(&"-filter_complex".to_string()));
        assert_eq!(silent.last().unwrap(), "/tmp/out.mp4");

        let single = build_ffmpeg_args(
            24,
            out,
            &[ResolvedAudioTrack {
                path: "/tmp/voice.wav".into(),
                start_secs: 0.5,
                duration_secs: Some(3.2),
                volume: 0.75,
            }],
        );
        let fc_idx = single.iter().position(|a| a == "-filter_complex").unwrap();
        let fc = &single[fc_idx + 1];
        assert!(fc.contains("[1:a]atrim=0:3.200,asetpts=PTS-STARTPTS,adelay=500:all=1,volume=0.750[a0]"), "{fc}");
        assert!(single.windows(2).any(|w| w == ["-map", "[a0]"]));
        assert!(single.windows(2).any(|w| w == ["-c:a", "aac"]));
        assert!(single.contains(&"-shortest".to_string()));
        assert_eq!(single.last().unwrap(), "/tmp/out.mp4");

        let mixed = build_ffmpeg_args(
            30,
            out,
            &[
                ResolvedAudioTrack { path: "/tmp/bgm.mp3".into(), start_secs: 0.0, duration_secs: None, volume: 0.4 },
                ResolvedAudioTrack { path: "/tmp/vo.wav".into(), start_secs: 1.25, duration_secs: None, volume: 1.0 },
            ],
        );
        let fc2_idx = mixed.iter().position(|a| a == "-filter_complex").unwrap();
        let fc2 = &mixed[fc2_idx + 1];
        assert!(fc2.contains("[1:a]adelay=0:all=1,volume=0.400[a0]"), "{fc2}");
        assert!(fc2.contains("[a0][a1]amix=inputs=2:duration=longest:dropout_transition=0:normalize=0[aout]"), "{fc2}");
        assert!(mixed.windows(2).any(|w| w == ["-map", "[aout]"]));
        assert_eq!(mixed.last().unwrap(), "/tmp/out.mp4");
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

