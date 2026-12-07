//! Deck exports: HTML slide decks (`.deck > section.slide`) → 16:9 PDF or PowerPoint (`.pptx`).

use std::path::Path;

use crate::cdp::CdpPage;
use crate::pptx::{build_pptx, EditableSlide, PptxImage, PptxShape, PptxSlide, PptxText, PptxTextAlign};
use crate::{RenderError, RenderOutput};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;

const HIDE_CHROME_JS: &str = r#"(async () => {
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
        new Promise((r) => setTimeout(r, 5000))
    ]);
    return true;
})()"#;

const EXTRACT_SLIDES_JS: &str = r#"(() => {
    const sections = [...document.querySelectorAll('.deck > section.slide')];
    return sections.map((section) =>
        [...section.querySelectorAll('.notes, aside.notes, .speaker-notes')]
            .map((el) => (el.textContent || '').trim())
            .filter(Boolean)
            .join('\n\n')
    );
})()"#;

fn extract_editable_slide_js(idx: usize) -> String {
    format!(
        r#"(() => {{
    const slides = [...document.querySelectorAll('.deck > section.slide')];
    const section = slides[{idx}];
    if (!section) return null;

    const toHex = (c) => Math.max(0, Math.min(255, Math.round(c))).toString(16).padStart(2, '0').toUpperCase();
    const parseColor = (raw) => {{
        if (!raw || raw === 'transparent') return {{ hex: null, alpha: 0 }};
        const m = raw.match(/rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)/i);
        if (!m) return {{ hex: null, alpha: 1 }};
        const a = m[4] === undefined ? 1 : Number(m[4]);
        if (!Number.isFinite(a) || a <= 0.01) return {{ hex: null, alpha: 0 }};
        return {{ hex: `${{toHex(Number(m[1]))}}${{toHex(Number(m[2]))}}${{toHex(Number(m[3]))}}`, alpha: Math.min(1, a) }};
    }};

    const secCs = getComputedStyle(section);
    const bodyCs = getComputedStyle(document.body);
    const bgParsed = parseColor(secCs.backgroundColor);
    const bodyBgParsed = parseColor(bodyCs.backgroundColor);
    const backgroundHex = bgParsed.hex || bodyBgParsed.hex || 'FFFFFF';

    const hasComplexGraphics = Boolean(section.querySelector('svg, canvas, video'));

    const isHidden = (el) => {{
        if (el.closest('.notes, aside.notes, .speaker-notes, script, style')) return true;
        let cur = el;
        while (cur && cur !== section.parentElement) {{
            const cs = getComputedStyle(cur);
            if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) <= 0.01) return true;
            cur = cur.parentElement;
        }}
        return false;
    }};

    const shapes = [];
    const images = [];
    const texts = [];

    for (const el of section.querySelectorAll('*')) {{
        if (isHidden(el)) continue;
        const rect = el.getBoundingClientRect();
        if (rect.width < 1 || rect.height < 1) continue;
        if (rect.right <= 0 || rect.bottom <= 0 || rect.left >= 1920 || rect.top >= 1080) continue;
        const x = Math.max(0, rect.left);
        const y = Math.max(0, rect.top);
        const w = Math.min(1920 - x, rect.right - x);
        const h = Math.min(1080 - y, rect.bottom - y);
        if (w < 1 || h < 1) continue;

        const cs = getComputedStyle(el);
        const tag = el.tagName.toLowerCase();

        if (tag === 'img') {{
            const src = (el.getAttribute('src') || '').trim();
            if (src && !/^(https?:|data:|blob:|file:|\/\/)/i.test(src)) {{
                images.push({{ src, x, y, w, h }});
            }}
            continue;
        }}

        // Capture decorative card/pill containers (fill or visible border, smaller than full slide)
        const fill = parseColor(cs.backgroundColor);
        const borderW = parseFloat(cs.borderTopWidth) || 0;
        const border = borderW >= 0.75 && cs.borderTopStyle !== 'none' ? parseColor(cs.borderTopColor) : {{ hex: null, alpha: 0 }};
        const isFullSlide = w >= 1916 && h >= 1076;
        if (!isFullSlide && (fill.hex || border.hex) && !(tag === 'span' && el.children.length === 0)) {{
            const radius = parseFloat(cs.borderTopLeftRadius) || 0;
            shapes.push({{
                x, y, w, h,
                fillHex: fill.hex,
                fillAlphaPct: fill.hex && fill.alpha < 0.99 ? Math.round(fill.alpha * 100000) : null,
                strokeHex: border.hex,
                strokeWidthPx: border.hex ? borderW : 0,
                roundedPx: radius,
            }});
        }}

        // Extract leaf text blocks cleanly without duplicating parent containers
        const directText = [...el.childNodes]
            .filter((n) => n.nodeType === Node.TEXT_NODE)
            .map((n) => n.textContent || '')
            .join('')
            .trim();
        const hasChildElements = el.children.length > 0;
        const inlineOnlyChildren = hasChildElements && [...el.children].every((c) => {{
            const ct = c.tagName.toLowerCase();
            return ['span', 'strong', 'b', 'em', 'i', 'code', 'br', 'a', 'small'].includes(ct);
        }});

        let textContent = '';
        if (!hasChildElements) {{
            textContent = (el.innerText || el.textContent || '').trim();
        }} else if (directText && inlineOnlyChildren) {{
            textContent = (el.innerText || el.textContent || '').trim();
        }}

        if (textContent && !el.closest('svg')) {{
            const colorParsed = parseColor(cs.color);
            const fontWeightNum = parseInt(cs.fontWeight, 10);
            const bold = cs.fontWeight === 'bold' || (Number.isFinite(fontWeightNum) && fontWeightNum >= 600);
            const italic = cs.fontStyle === 'italic';
            const fontSizePx = parseFloat(cs.fontSize) || 18;
            const fontFamily = (cs.fontFamily || 'DejaVu Sans').split(',')[0].trim();
            const align = cs.textAlign === 'center' ? 'center' : (cs.textAlign === 'right' || cs.textAlign === 'end' ? 'right' : 'left');
            texts.push({{
                x, y,
                w: Math.max(w + 4, 20),
                h: Math.max(h + 4, fontSizePx * 1.2),
                text: textContent,
                fontFamily,
                fontSizePx,
                bold,
                italic,
                colorHex: colorParsed.hex || '111827',
                align,
            }});
        }}
    }}

    return {{
        backgroundHex,
        hasComplexGraphics,
        shapes,
        images,
        texts,
    }};
}})()"#
    )
}

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

fn slide_url(base_url: &str, idx: usize) -> String {
    format!("{base_url}?preview={}", idx + 1)
}

fn resolve_work_dir_image(work_dir: &Path, raw_src: &str) -> Option<(Vec<u8>, String)> {
    let trimmed = raw_src.trim().trim_start_matches("./");
    if trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("data:")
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
    if !canon_file.starts_with(&canon_work) || !canon_file.is_file() {
        return None;
    }
    let bytes = std::fs::read(&canon_file).ok()?;
    let ext = canon_file
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "png".to_string());
    Some((bytes, ext))
}

fn parse_editable_slide(val: serde_json::Value, work_dir: &Path) -> Option<EditableSlide> {
    if val.is_null() {
        return None;
    }
    if val.get("hasComplexGraphics").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    let texts_arr = val.get("texts").and_then(|v| v.as_array())?;
    let mut texts = Vec::new();
    for item in texts_arr {
        let text = item.get("text").and_then(|v| v.as_str()).map(str::trim).unwrap_or_default();
        if text.is_empty() {
            continue;
        }
        let align = match item.get("align").and_then(|v| v.as_str()) {
            Some("center") => PptxTextAlign::Center,
            Some("right") => PptxTextAlign::Right,
            _ => PptxTextAlign::Left,
        };
        texts.push(PptxText {
            x_px: item.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
            y_px: item.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
            w_px: item.get("w").and_then(|v| v.as_f64()).unwrap_or(100.0),
            h_px: item.get("h").and_then(|v| v.as_f64()).unwrap_or(40.0),
            text: text.to_string(),
            font_family: item.get("fontFamily").and_then(|v| v.as_str()).unwrap_or("DejaVu Sans").to_string(),
            font_size_px: item.get("fontSizePx").and_then(|v| v.as_f64()).unwrap_or(24.0),
            bold: item.get("bold").and_then(|v| v.as_bool()).unwrap_or(false),
            italic: item.get("italic").and_then(|v| v.as_bool()).unwrap_or(false),
            color_hex: item.get("colorHex").and_then(|v| v.as_str()).unwrap_or("111827").to_string(),
            align,
        });
    }
    if texts.is_empty() {
        return None;
    }

    let mut shapes = Vec::new();
    if let Some(arr) = val.get("shapes").and_then(|v| v.as_array()) {
        for item in arr {
            shapes.push(PptxShape {
                x_px: item.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                y_px: item.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
                w_px: item.get("w").and_then(|v| v.as_f64()).unwrap_or(10.0),
                h_px: item.get("h").and_then(|v| v.as_f64()).unwrap_or(10.0),
                fill_hex: item.get("fillHex").and_then(|v| v.as_str()).map(str::to_string),
                fill_alpha_pct: item.get("fillAlphaPct").and_then(|v| v.as_u64()).map(|n| n as u32),
                stroke_hex: item.get("strokeHex").and_then(|v| v.as_str()).map(str::to_string),
                stroke_width_px: item.get("strokeWidthPx").and_then(|v| v.as_f64()).unwrap_or(0.0),
                rounded_px: item.get("roundedPx").and_then(|v| v.as_f64()).unwrap_or(0.0),
            });
        }
    }

    let mut images = Vec::new();
    if let Some(arr) = val.get("images").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(src) = item.get("src").and_then(|v| v.as_str()) else {
                continue;
            };
            if let Some((bytes, ext)) = resolve_work_dir_image(work_dir, src) {
                images.push(PptxImage {
                    x_px: item.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    y_px: item.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    w_px: item.get("w").and_then(|v| v.as_f64()).unwrap_or(100.0),
                    h_px: item.get("h").and_then(|v| v.as_f64()).unwrap_or(100.0),
                    bytes,
                    ext,
                });
            }
        }
    }

    Some(EditableSlide {
        background_hex: val.get("backgroundHex").and_then(|v| v.as_str()).unwrap_or("FFFFFF").to_string(),
        shapes,
        images,
        texts,
    })
}

async fn open_and_settle(page: &mut CdpPage, url: &str) -> Result<(), RenderError> {
    page.navigate(url).await?;
    page.eval_json(HIDE_CHROME_JS).await?;
    Ok(())
}

async fn extract_slide_notes(page: &mut CdpPage) -> Result<Vec<Option<String>>, RenderError> {
    let val = page.eval_json(EXTRACT_SLIDES_JS).await?;
    let arr = val
        .as_array()
        .ok_or_else(|| RenderError::Failed("could not inspect deck slides".into()))?;
    if arr.is_empty() {
        return Err(RenderError::Failed("the deck has no slides (.deck > section.slide)".into()));
    }
    Ok(arr
        .iter()
        .map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
        .collect())
}

/// Renders `work_dir/index.html` to a 16:9 PDF (one page per slide).
pub async fn render_deck_pdf(chromium: &Path, work_dir: &Path) -> Result<RenderOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, WIDTH, HEIGHT, true).await?;
    let result = async {
        open_and_settle(&mut page, &url).await?;
        extract_slide_notes(&mut page).await?;
        page.emulate_media("print").await?;
        let bytes = page.print_to_pdf(WIDTH, HEIGHT).await?;
        Ok(RenderOutput {
            bytes,
            content_type: "application/pdf",
            extension: "pdf",
        })
    }
    .await;
    page.close().await;
    result
}

/// Renders `work_dir/index.html` to a 16:9 widescreen PowerPoint (`.pptx`) with speaker notes.
pub async fn render_deck_pptx(
    chromium: &Path,
    work_dir: &Path,
    title: Option<&str>,
) -> Result<RenderOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let base_url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, WIDTH, HEIGHT, true).await?;
    let result = async {
        open_and_settle(&mut page, &base_url).await?;
        let notes = extract_slide_notes(&mut page).await?;
        let mut slides = Vec::with_capacity(notes.len());
        for (idx, note) in notes.into_iter().enumerate() {
            open_and_settle(&mut page, &slide_url(&base_url, idx)).await?;
            // Ensure only the requested slide is visible even if the deck has no preview-mode JS.
            let _ = page
                .eval_json(&format!(
                    "(() => {{ const s = document.querySelectorAll('.deck > section.slide'); \
                     if (s.length > 1) {{ s.forEach((el, i) => {{ el.style.display = i === {idx} ? '' : 'none'; }}); }} return true; }})()"
                ))
                .await;
            let editable = match page.eval_json(&extract_editable_slide_js(idx)).await {
                Ok(val) => parse_editable_slide(val, work_dir),
                Err(_) => None,
            };
            let png = if editable.is_some() {
                Vec::new()
            } else {
                page.screenshot_png(WIDTH, HEIGHT).await?
            };
            slides.push(PptxSlide { png, notes: note, editable });
        }
        let bytes = build_pptx(title, &slides).map_err(RenderError::Failed)?;
        Ok(RenderOutput {
            bytes,
            content_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            extension: "pptx",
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
    fn file_url_prefixes_path() {
        assert_eq!(file_url(Path::new("/tmp/index.html")), "file:///tmp/index.html");
    }

    #[test]
    fn slide_url_counts_from_one_as_the_runtime_does() {
        assert_eq!(slide_url("file:///d/index.html", 0), "file:///d/index.html?preview=1");
        assert_eq!(slide_url("file:///d/index.html", 2), "file:///d/index.html?preview=3");
    }

    #[tokio::test]
    async fn deck_renders_reject_missing_index_html() {
        let tmp = tempfile::tempdir().unwrap();
        let pdf_err = render_deck_pdf(Path::new("/bin/false"), tmp.path()).await.unwrap_err();
        assert!(matches!(pdf_err, RenderError::InvalidInput(_)));
        let pptx_err = render_deck_pptx(Path::new("/bin/false"), tmp.path(), Some("Deck"))
            .await
            .unwrap_err();
        assert!(matches!(pptx_err, RenderError::InvalidInput(_)));
    }
}

