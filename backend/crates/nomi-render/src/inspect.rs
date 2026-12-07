//! Visual screenshot inspection + DOM diagnostics for Sora's HTML decks and HTML video
//! compositions so `screenshot_preview` works across all modalities, not just `.pen`.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::cdp::CdpPage;
use crate::RenderError;

const SLIDE_W: u32 = 1920;
const SLIDE_H: u32 = 1080;
const MAX_OVERVIEW_SLIDES: usize = 8;
const MAX_AUDIT_SLIDES: usize = 20;

const HIDE_DECK_CHROME_JS: &str = r#"(async () => {
    const style = document.createElement('style');
    style.textContent = '.deck-header,.deck-footer,.progress-bar,.notes-overlay,.overview{display:none!important}';
    document.head.appendChild(style);
    if (document.fonts && document.fonts.ready) {
        await document.fonts.ready;
    }
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    const ending = (document.getAnimations ? document.getAnimations() : []).filter(
        (a) => a.effect && Number.isFinite(a.effect.getComputedTiming().endTime)
    );
    await Promise.race([
        Promise.all(ending.map((a) => a.finished.catch(() => {}))),
        new Promise((r) => setTimeout(r, 3000))
    ]);
    return true;
})()"#;

const DECK_METADATA_JS: &str = r#"(() => {
    const deck = document.querySelector('.deck');
    const dr = deck ? deck.getBoundingClientRect() : null;
    const slides = [...document.querySelectorAll('.deck > section.slide')];
    return slides.map((s, idx) => {
        const heading = s.querySelector('h1, h2, h3');
        const id = (s.getAttribute('data-design-id') || s.id || `slide-${idx + 1}`).trim();
        const title = (s.getAttribute('data-title') || (heading ? heading.textContent : '') || `Slide ${idx + 1}`).trim();
        return {
            index: idx,
            id,
            title,
            width: Math.round((dr && dr.width > 0) ? dr.width : 1920),
            height: Math.round((dr && dr.height > 0) ? dr.height : 1080)
        };
    });
})()"#;

const AUDIT_SLIDE_JS: &str = r#"((idx) => {
    const slides = [...document.querySelectorAll('.deck > section.slide')];
    const active = slides[idx] || slides.find((s) => s.style.display !== 'none' && getComputedStyle(s).display !== 'none' && parseFloat(getComputedStyle(s).opacity) > 0.05) || slides[0];
    if (!active) return { empty: true };
    const sr = active.getBoundingClientRect();
    const w = active.clientWidth || Math.round(sr.width) || 1920;
    const h = active.clientHeight || Math.round(sr.height) || 1080;
    const overflowX = active.scrollWidth > w + 6;
    const overflowY = active.scrollHeight > h + 6;

    const brokenImages = [];
    for (const img of active.querySelectorAll('img')) {
        if (!img.complete || img.naturalWidth === 0) {
            brokenImages.push(img.getAttribute('src') || '(empty src)');
        }
    }

    let words = 0;
    let minFontPx = 999;
    let bottomMarginViolation = false;
    let outsideChildren = 0;

    for (const el of active.querySelectorAll('*')) {
        if (el.closest('.notes, aside.notes, .speaker-notes, .deck-header, .deck-footer, .progress-bar')) continue;
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.05) continue;
        const r = el.getBoundingClientRect();
        if (r.width < 1 || r.height < 1) continue;
        if (r.right - sr.left > w + 12 || r.bottom - sr.top > h + 12 || r.left - sr.left < -12 || r.top - sr.top < -12) {
            outsideChildren++;
        }
        const ownText = [...el.childNodes]
            .filter((n) => n.nodeType === 3)
            .map((n) => n.textContent.trim())
            .filter(Boolean)
            .join(' ');
        if (ownText.length > 0) {
            words += ownText.split(/\s+/).filter(Boolean).length;
            const fs = parseFloat(st.fontSize);
            if (Number.isFinite(fs) && fs > 0 && fs < minFontPx) minFontPx = fs;
            if (r.bottom - sr.top > h - 42) bottomMarginViolation = true;
        }
    }

    return {
        empty: false,
        overflowX,
        overflowY,
        outsideChildren,
        bottomMarginViolation,
        brokenImages,
        words,
        minFontPx: minFontPx < 999 ? minFontPx : null
    };
})"#;

const VIDEO_METADATA_JS: &str = r#"(() => {
    const root = document.querySelector('[data-composition-id]') || document.body;
    const num = (attr, fallback) => {
        const v = Number(root && root.getAttribute ? root.getAttribute(attr) : NaN);
        return Number.isFinite(v) && v > 0 ? v : fallback;
    };
    return {
        id: (root && root.getAttribute && root.getAttribute('data-composition-id')) || 'main',
        width: num('data-width', 1280),
        height: num('data-height', 720),
        duration: num('data-duration', 5),
        fps: num('data-fps', 30)
    };
})()"#;

const AUDIT_VIDEO_FRAME_JS: &str = r#"(({ w, h }) => {
    const root = document.querySelector('[data-composition-id]') || document.body;
    const rr = root.getBoundingClientRect();
    const brokenImages = [];
    for (const img of root.querySelectorAll('img')) {
        const st = getComputedStyle(img);
        if (st.display === 'none' || st.visibility === 'hidden' || img.closest('[data-nomi-hidden="1"]')) continue;
        if (!img.complete || img.naturalWidth === 0) {
            brokenImages.push(img.getAttribute('src') || '(empty src)');
        }
    }

    const portrait = h > w;
    let visibleElements = 0;
    let safeBandViolations = 0;
    let horizontalSafeViolations = 0;

    for (const el of root.querySelectorAll('*')) {
        if (el === root || el.closest('.nomi-safe-zone')) continue;
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.03) continue;
        if (el.closest('[data-nomi-hidden="1"]')) continue;
        const r = el.getBoundingClientRect();
        if (r.width < 1 || r.height < 1) continue;
        const tag = el.tagName.toLowerCase();
        const ownText = [...el.childNodes]
            .filter((n) => n.nodeType === 3)
            .map((n) => n.textContent.trim())
            .filter(Boolean)
            .join(' ');
        if (ownText.length > 0 || tag === 'img' || tag === 'svg' || tag === 'canvas' || tag === 'video') {
            visibleElements++;
        }
        if (ownText.length > 0) {
            const topRel = r.top - rr.top;
            const botRel = r.bottom - rr.top;
            const leftRel = r.left - rr.left;
            const rightRel = r.right - rr.left;
            if (portrait && (topRel < 190 || botRel > h - 250)) {
                safeBandViolations++;
            }
            if (leftRel < w * 0.04 || rightRel > w * 0.96) {
                horizontalSafeViolations++;
            }
        }
    }

    return { brokenImages, visibleElements, safeBandViolations, horizontalSafeViolations };
})"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectItem {
    pub id: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct InspectOutput {
    pub target_label: String,
    pub target_kind: String,
    pub width: u32,
    pub height: u32,
    pub png: Vec<u8>,
    pub items: Vec<InspectItem>,
    pub diagnostics: Vec<String>,
}

struct CapturedTile {
    title: String,
    subtitle: String,
    png: Vec<u8>,
}

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Parses a requested video timestamp target like `"t=2.5"`, `"2.5s"`, `"1500ms"`, or `"2.5"`.
pub fn parse_video_timestamp_target(raw: &str, duration: f64) -> Result<f64, RenderError> {
    let clean = raw.trim().to_ascii_lowercase();
    let stripped = clean.strip_prefix("t=").unwrap_or(&clean).trim();
    let secs = if let Some(ms) = stripped.strip_suffix("ms") {
        ms.trim()
            .parse::<f64>()
            .map(|v| v / 1000.0)
            .map_err(|_| RenderError::InvalidInput(format!("invalid video timestamp target \"{raw}\"")))?
    } else if let Some(s) = stripped.strip_suffix('s') {
        s.trim()
            .parse::<f64>()
            .map_err(|_| RenderError::InvalidInput(format!("invalid video timestamp target \"{raw}\"")))?
    } else {
        stripped
            .parse::<f64>()
            .map_err(|_| RenderError::InvalidInput(format!("video screenshot target must be 'all' or a timestamp like 't=2.5', not \"{raw}\"")))?
    };
    if !secs.is_finite() || secs < 0.0 {
        return Err(RenderError::InvalidInput(format!("invalid video timestamp \"{raw}\"")));
    }
    Ok(secs.clamp(0.0, duration))
}

async fn render_contact_sheet(
    page: &mut CdpPage,
    work_dir: &Path,
    heading: &str,
    tile_w: u32,
    tile_h: u32,
    cols: usize,
    tiles: &[CapturedTile],
) -> Result<(u32, u32, Vec<u8>), RenderError> {
    use base64::Engine as _;

    let cols = cols.max(1).min(tiles.len().max(1));
    let rows = tiles.len().div_ceil(cols);
    let pad = 28u32;
    let gap = 20u32;
    let header_h = 56u32;
    let card_label_h = 34u32;
    let sheet_w = pad * 2 + (cols as u32) * tile_w + ((cols as u32).saturating_sub(1)) * gap;
    let sheet_h =
        pad * 2 + header_h + (rows as u32) * (tile_h + card_label_h) + ((rows as u32).saturating_sub(1)) * gap;

    let mut cards_html = String::new();
    for tile in tiles {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&tile.png);
        let _ = write!(
            cards_html,
            r#"<div class="card">
  <div class="meta"><span class="title">{}</span><span class="sub">{}</span></div>
  <div class="shot"><img src="data:image/png;base64,{b64}" width="{tile_w}" height="{tile_h}" alt=""></div>
</div>"#,
            escape_html(&tile.title),
            escape_html(&tile.subtitle),
        );
    }

    let html = format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #111216;
    color: #F4F4F5;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    padding: {pad}px;
    width: {sheet_w}px;
  }}
  header {{
    height: {header_h}px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 16px;
    font-weight: 600;
    color: #E4E4E7;
    padding-bottom: 14px;
  }}
  .grid {{
    display: grid;
    grid-template-columns: repeat({cols}, {tile_w}px);
    gap: {gap}px;
  }}
  .card {{
    background: #18181B;
    border: 1px solid #27272A;
    border-radius: 10px;
    overflow: hidden;
  }}
  .meta {{
    height: {card_label_h}px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    font-size: 12px;
    border-bottom: 1px solid #27272A;
  }}
  .title {{ color: #FAFAFA; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 72%; }}
  .sub {{ color: #A1A1AA; font-family: monospace; font-size: 11px; }}
  .shot {{ width: {tile_w}px; height: {tile_h}px; background: #09090B; display: flex; align-items: center; justify-content: center; }}
  .shot img {{ width: {tile_w}px; height: {tile_h}px; object-fit: contain; display: block; }}
</style>
</head>
<body>
  <header><span>{}</span><span style="color:#A1A1AA;font-size:13px;">Nomi Studio Inspect</span></header>
  <div class="grid">{cards_html}</div>
</body>
</html>"#,
        escape_html(heading)
    );

    let sheet_path = work_dir.join("_nomi_contact_sheet.html");
    tokio::fs::write(&sheet_path, html)
        .await
        .map_err(|e| RenderError::Internal(format!("write contact sheet html: {e}")))?;

    page.set_viewport(sheet_w, sheet_h).await?;
    page.navigate(&file_url(&sheet_path)).await?;
    page.eval_json(
        "(async () => { await Promise.all([...document.images].map((img) => img.complete ? Promise.resolve() : new Promise((r) => { img.onload = r; img.onerror = r; }))); return true; })()",
    )
    .await?;
    let png = page.screenshot_png(sheet_w, sheet_h).await?;
    Ok((sheet_w, sheet_h, png))
}

/// Captures screenshots (overview contact sheet or targeted slide) + DOM diagnostics of an HTML deck.
pub async fn inspect_deck(
    chromium: &Path,
    work_dir: &Path,
    target: Option<&str>,
) -> Result<InspectOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let base_url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, SLIDE_W, SLIDE_H, true).await?;

    let result = async {
        page.navigate(&base_url).await?;
        page.eval_json(HIDE_DECK_CHROME_JS).await?;
        let raw_meta = page.eval_json(DECK_METADATA_JS).await?;
        let slides = raw_meta
            .as_array()
            .ok_or_else(|| RenderError::Failed("could not inspect deck slides".into()))?;
        if slides.is_empty() {
            return Err(RenderError::Failed("the deck has no slides (.deck > section.slide)".into()));
        }

        let items: Vec<InspectItem> = slides
            .iter()
            .enumerate()
            .map(|(_i, s)| InspectItem {
                id: s.get("id").and_then(Value::as_str).unwrap_or("slide").to_string(),
                label: s.get("title").and_then(Value::as_str).unwrap_or("Slide").to_string(),
                width: s.get("width").and_then(Value::as_u64).unwrap_or(u64::from(SLIDE_W)) as u32,
                height: s.get("height").and_then(Value::as_u64).unwrap_or(u64::from(SLIDE_H)) as u32,
            })
            .collect();

        let clean_target = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all") && !t.eq_ignore_ascii_case("overview"));
        let selected_idx = if let Some(t) = clean_target {
            let found = items.iter().position(|it| it.id.eq_ignore_ascii_case(t) || it.label.eq_ignore_ascii_case(t))
                .or_else(|| {
                    let num_str = t.strip_prefix("slide-").unwrap_or(t);
                    num_str.parse::<usize>().ok().filter(|n| *n >= 1 && *n <= items.len()).map(|n| n - 1)
                });
            let Some(idx) = found else {
                let known: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
                return Err(RenderError::InvalidInput(format!(
                    "no slide matching \"{t}\"; slides are: {}",
                    known.join(", ")
                )));
            };
            Some(idx)
        } else {
            None
        };

        let mut diagnostics = Vec::new();
        let mut tiles = Vec::new();

        let indices: Vec<usize> = match selected_idx {
            Some(idx) => vec![idx],
            None => (0..items.len().min(MAX_AUDIT_SLIDES)).collect(),
        };

        for idx in indices {
            let item = &items[idx];
            let slide_num = idx + 1;
            let slide_w = item.width.clamp(320, 2560);
            let slide_h = item.height.clamp(240, 2560);
            page.set_viewport(slide_w, slide_h).await?;
            page.navigate(&format!("{base_url}?preview={slide_num}")).await?;
            page.eval_json(HIDE_DECK_CHROME_JS).await?;
            let _ = page
                .eval_json(&format!(
                    "(() => {{ const s = document.querySelectorAll('.deck > section.slide'); \
                     if (s.length > 1) {{ s.forEach((el, i) => {{ el.style.display = i === {idx} ? '' : 'none'; }}); }} return true; }})()"
                ))
                .await;

            let audit = page.eval_json(&format!("({AUDIT_SLIDE_JS})({idx})")).await?;
            if audit.get("overflowX").and_then(Value::as_bool) == Some(true)
                || audit.get("overflowY").and_then(Value::as_bool) == Some(true)
                || audit.get("outsideChildren").and_then(Value::as_u64).unwrap_or(0) > 0
            {
                diagnostics.push(format!(
                    "Deck overflow: Slide {slide_num} (`{}`) overflows the slide canvas — trim copy or adjust layout.",
                    item.id
                ));
            }
            if audit.get("bottomMarginViolation").and_then(Value::as_bool) == Some(true) {
                diagnostics.push(format!(
                    "Deck safe margin: Slide {slide_num} (`{}`) places text within 42px of the bottom edge.",
                    item.id
                ));
            }
            if let Some(broken) = audit.get("brokenImages").and_then(Value::as_array) {
                for src in broken.iter().filter_map(Value::as_str) {
                    diagnostics.push(format!(
                        "Broken image: Slide {slide_num} (`{}`) failed to load `{src}`.",
                        item.id
                    ));
                }
            }
            let words = audit.get("words").and_then(Value::as_u64).unwrap_or(0);
            if words > 85 {
                diagnostics.push(format!(
                    "Deck density: Slide {slide_num} (`{}`) has {words} visible words (keep live slides <= 40 words, read-alone <= 80).",
                    item.id
                ));
            }
            if let Some(min_px) = audit.get("minFontPx").and_then(Value::as_f64) {
                if slide_w >= 1600 && min_px < 18.0 {
                    diagnostics.push(format!(
                        "Deck type floor: Slide {slide_num} (`{}`) sets readable text at {min_px:.0}px (floor on 1920x1080 is 22px).",
                        item.id
                    ));
                }
            }

            if selected_idx.is_some() || tiles.len() < MAX_OVERVIEW_SLIDES {
                let scale = if selected_idx.is_some() {
                    (1280.0 / f64::from(slide_w)).min(1.0)
                } else {
                    560.0 / f64::from(slide_w)
                };
                let png = page.screenshot_png_scaled(slide_w, slide_h, scale).await?;
                tiles.push(CapturedTile {
                    title: format!("Slide {slide_num} · {}", item.label),
                    subtitle: item.id.clone(),
                    png,
                });
            }
        }

        if let Some(idx) = selected_idx {
            let item = &items[idx];
            let out_w = item.width.min(1280);
            let out_h = ((f64::from(item.height) * f64::from(out_w)) / f64::from(item.width.max(1))).round() as u32;
            let png = tiles.pop().map(|t| t.png).unwrap_or_default();
            return Ok(InspectOutput {
                target_label: format!("Slide {} ({})", idx + 1, item.label),
                target_kind: "slide".to_string(),
                width: out_w,
                height: out_h,
                png,
                items,
                diagnostics,
            });
        }

        let tile_w = 560u32;
        let first_w = items[0].width.max(1);
        let first_h = items[0].height.max(1);
        let tile_h = ((f64::from(tile_w) * f64::from(first_h)) / f64::from(first_w)).round() as u32;
        let cols = if tiles.len() == 1 { 1 } else { 2 };
        let heading = format!("Deck overview ({} slides)", items.len());
        let (sheet_w, sheet_h, sheet_png) =
            render_contact_sheet(&mut page, work_dir, &heading, tile_w, tile_h, cols, &tiles).await?;

        Ok(InspectOutput {
            target_label: format!("Deck overview ({} slides)", items.len()),
            target_kind: "deck overview".to_string(),
            width: sheet_w,
            height: sheet_h,
            png: sheet_png,
            items,
            diagnostics,
        })
    }
    .await;

    page.close().await;
    result
}

/// Captures screenshots (5-keyframe contact sheet or single timestamp) + motion/safe-zone diagnostics
/// of an HTML/CSS/WAAPI video composition.
pub async fn inspect_video(
    chromium: &Path,
    work_dir: &Path,
    target: Option<&str>,
) -> Result<InspectOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a video composition needs an index.html entry file".into()));
    }
    let url = format!("{}?render=1", file_url(&index));
    let mut page = CdpPage::launch(chromium, work_dir, 1280, 720, false).await?;

    let result = async {
        page.navigate(&url).await?;
        let meta = page.eval_json(VIDEO_METADATA_JS).await?;
        let width = (meta.get("width").and_then(Value::as_u64).unwrap_or(1280) as u32).clamp(320, 1920);
        let height = (meta.get("height").and_then(Value::as_u64).unwrap_or(720) as u32).clamp(240, 1920);
        let duration = meta.get("duration").and_then(Value::as_f64).unwrap_or(5.0).clamp(0.5, 60.0);
        page.set_viewport(width, height).await?;
        page.eval_json("(async () => { if (document.fonts && document.fonts.ready) await document.fonts.ready; return true; })()")
            .await?;

        let clean_target = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all") && !t.eq_ignore_ascii_case("overview"));
        let single_time = clean_target.map(|t| parse_video_timestamp_target(t, duration)).transpose()?;
        let timestamps: Vec<f64> = match single_time {
            Some(ts) => vec![ts],
            None => vec![
                (duration * 0.05).min(0.1),
                duration * 0.25,
                duration * 0.50,
                duration * 0.75,
                duration * 0.95,
            ],
        };

        let mut tiles = Vec::new();
        let mut items = Vec::new();
        let mut broken_seen = HashSet::new();
        let mut safe_band_frames = Vec::new();
        let mut hsafe_frames = Vec::new();
        let mut empty_mid_frames = Vec::new();
        let mut diagnostics = Vec::new();

        for (i, &t_sec) in timestamps.iter().enumerate() {
            let t_ms = t_sec * 1000.0;
            page.eval_json(&format!(
                "(async () => {{ \
                    if (typeof window.__nomiSeek === 'function') {{ window.__nomiSeek({t_ms:.3}); }} \
                    else if (document.getAnimations) {{ for (const a of document.getAnimations()) {{ a.pause(); a.currentTime = {t_ms:.3}; }} }} \
                    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))); \
                    return true; \
                }})()"
            ))
            .await?;

            let audit = page
                .eval_json(&format!("{AUDIT_VIDEO_FRAME_JS}({{ w: {width}, h: {height} }})"))
                .await?;
            if let Some(broken) = audit.get("brokenImages").and_then(Value::as_array) {
                for src in broken.iter().filter_map(Value::as_str) {
                    if broken_seen.insert(src.to_string()) {
                        diagnostics.push(format!(
                            "Broken image: Video frame at t={t_sec:.2}s failed to load `{src}`."
                        ));
                    }
                }
            }
            if audit.get("safeBandViolations").and_then(Value::as_u64).unwrap_or(0) > 0 {
                safe_band_frames.push(format!("{t_sec:.2}s"));
            }
            if audit.get("horizontalSafeViolations").and_then(Value::as_u64).unwrap_or(0) > 0 {
                hsafe_frames.push(format!("{t_sec:.2}s"));
            }
            if i > 0 && audit.get("visibleElements").and_then(Value::as_u64).unwrap_or(0) == 0 {
                empty_mid_frames.push(format!("{t_sec:.2}s"));
            }

            let scale = if single_time.is_some() {
                (960.0 / f64::from(width)).min(1.0)
            } else {
                420.0 / f64::from(width)
            };
            let png = page.screenshot_png_scaled(width, height, scale).await?;
            items.push(InspectItem {
                id: format!("t-{:.2}s", t_sec),
                label: format!("t = {t_sec:.2}s"),
                width,
                height,
            });
            tiles.push(CapturedTile {
                title: format!("Frame {}", i + 1),
                subtitle: format!("{t_sec:.2}s / {duration:.1}s"),
                png,
            });
        }

        if !safe_band_frames.is_empty() {
            diagnostics.push(format!(
                "Video safe zone: 9:16 portrait text enters top/bottom app chrome bands at {}.",
                safe_band_frames.join(", ")
            ));
        }
        if !hsafe_frames.is_empty() {
            diagnostics.push(format!(
                "Video safe zone: text comes within 4% of horizontal edge at {}.",
                hsafe_frames.join(", ")
            ));
        }
        if !empty_mid_frames.is_empty() {
            diagnostics.push(format!(
                "Video blank frames: no visible text or media at {}; check [data-start]/[data-duration] windows.",
                empty_mid_frames.join(", ")
            ));
        }
        if tiles.len() >= 2 && tiles.windows(2).all(|w| w[0].png == w[1].png) {
            diagnostics.push(
                "Video motion: all sampled keyframes are identical — ensure animations use CSS @keyframes / WAAPI or window.__nomiRenderFrame.".to_string(),
            );
        }

        if let Some(ts) = single_time {
            let scale = (960.0 / f64::from(width)).min(1.0);
            let out_w = (f64::from(width) * scale).round() as u32;
            let out_h = (f64::from(height) * scale).round() as u32;
            let png = tiles.pop().map(|t| t.png).unwrap_or_default();
            return Ok(InspectOutput {
                target_label: format!("Video frame at {ts:.2}s"),
                target_kind: "video frame".to_string(),
                width: out_w,
                height: out_h,
                png,
                items,
                diagnostics,
            });
        }

        let tile_w = 420u32;
        let tile_h = ((f64::from(tile_w) * f64::from(height)) / f64::from(width.max(1))).round() as u32;
        let cols = if height > width { 5 } else { 3 };
        let heading = format!("Video keyframes ({width}x{height}, {duration:.1}s)");
        let (sheet_w, sheet_h, sheet_png) =
            render_contact_sheet(&mut page, work_dir, &heading, tile_w, tile_h, cols, &tiles).await?;

        Ok(InspectOutput {
            target_label: format!("Video keyframes ({width}x{height}, {duration:.1}s)"),
            target_kind: "video contact sheet".to_string(),
            width: sheet_w,
            height: sheet_h,
            png: sheet_png,
            items,
            diagnostics,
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
    fn parses_video_timestamp_targets_cleanly() {
        assert_eq!(parse_video_timestamp_target("t=2.5", 10.0).unwrap(), 2.5);
        assert_eq!(parse_video_timestamp_target("1500ms", 10.0).unwrap(), 1.5);
        assert_eq!(parse_video_timestamp_target("4s", 10.0).unwrap(), 4.0);
        assert_eq!(parse_video_timestamp_target("15", 10.0).unwrap(), 10.0);
        assert!(parse_video_timestamp_target("bad-time", 10.0).is_err());
    }
}
