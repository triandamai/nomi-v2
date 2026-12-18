use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use resvg::{tiny_skia, usvg};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const CANVAS_W: u32 = 1600;
const CANVAS_H: u32 = 960;
const COLS: usize = 4;
const MAX_ITEMS: usize = 12;
const PAD_X: u32 = 24;
const PAD_Y: u32 = 24;
const GAP_X: u32 = 16;
const GAP_Y: u32 = 18;
const TILE_W: u32 = 376;
const TILE_H: u32 = 292;
const THUMB_W: u32 = 360;
const THUMB_H: u32 = 214;

/// Single reference item rendered into a contact sheet tile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactSheetItem {
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub thumbnail_path: Option<PathBuf>,
}

fn tier_badge_colors(tier: &str) -> (&'static str, &'static str, &'static str) {
    match tier.trim().to_ascii_lowercase().as_str() {
        "strong" => ("#10B981", "#042F1E", "strong"),
        "good" => ("#3B82F6", "#F8FAFC", "good"),
        "related" => ("#64748B", "#F8FAFC", "related"),
        "discovery" => ("#F59E0B", "#1C1917", "discovery"),
        _ => ("#64748B", "#F8FAFC", "related"),
    }
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn truncate_label(input: &str, max_chars: usize) -> String {
    let trimmed = input.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let prefix: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{prefix}…")
}

fn is_valid_jpeg(bytes: &[u8]) -> bool {
    bytes.len() >= 12
        && bytes[0] == 0xFF
        && bytes[1] == 0xD8
        && bytes[2] == 0xFF
        && bytes.windows(2).any(|w| w == [0xFF, 0xD9])
}

fn load_valid_image_data_uri(path: Option<&Path>) -> Option<String> {
    let path = path?;
    if !path.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let mime = if tiny_skia::Pixmap::decode_png(&bytes).is_ok() {
        "image/png"
    } else if is_valid_jpeg(&bytes) {
        "image/jpeg"
    } else {
        return None;
    };
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:{mime};base64,{encoded}"))
}

fn build_contact_sheet_svg(items: &[ContactSheetItem]) -> (String, Vec<Value>, usize, usize) {
    let mut defs = String::new();
    let mut body = format!(
        r##"<rect x="0" y="0" width="{CANVAS_W}" height="{CANVAS_H}" fill="#0B0C0E"/>"##
    );
    let mut meta = Vec::with_capacity(items.len());
    let mut valid_count = 0usize;
    let mut placeholder_count = 0usize;

    for (idx, item) in items.iter().enumerate() {
        let col = (idx % COLS) as u32;
        let row = (idx / COLS) as u32;
        let x = PAD_X + col * (TILE_W + GAP_X);
        let y = PAD_Y + row * (TILE_H + GAP_Y);
        let thumb_x = x + 8;
        let thumb_y = y + 8;

        let badge = format!("[{:02}]", idx + 1);
        let display_title = if item.title.trim().is_empty() {
            item.slug.as_str()
        } else {
            item.title.as_str()
        };
        let title_escaped = xml_escape(&truncate_label(display_title, 26));
        let slug_escaped = xml_escape(&truncate_label(&item.slug, 30));
        let (pill_bg, pill_fg, tier_label) = tier_badge_colors(&item.tier);
        let pill_w = (tier_label.len() as u32 * 7 + 16).max(58);
        let pill_x = x + TILE_W - 12 - pill_w;
        let pill_y = y + 248;

        let _ = write!(
            defs,
            r##"<clipPath id="clip-{idx}"><rect x="{thumb_x}" y="{thumb_y}" width="{THUMB_W}" height="{THUMB_H}" rx="8"/></clipPath>"##
        );

        let _ = write!(
            body,
            r##"<rect x="{x}" y="{y}" width="{TILE_W}" height="{TILE_H}" rx="12" fill="#13151A" stroke="#232730" stroke-width="1"/>"##
        );

        let data_uri = load_valid_image_data_uri(item.thumbnail_path.as_deref());
        let status = if let Some(uri) = data_uri {
            valid_count += 1;
            let _ = write!(
                body,
                r##"<rect x="{thumb_x}" y="{thumb_y}" width="{THUMB_W}" height="{THUMB_H}" rx="8" fill="#181B22"/><image href="{uri}" x="{thumb_x}" y="{thumb_y}" width="{THUMB_W}" height="{THUMB_H}" preserveAspectRatio="xMidYMid slice" clip-path="url(#clip-{idx})"/>"##
            );
            "rendered"
        } else {
            placeholder_count += 1;
            let cx = thumb_x + THUMB_W / 2;
            let cy = thumb_y + THUMB_H / 2 + 4;
            let _ = write!(
                body,
                r##"<rect x="{thumb_x}" y="{thumb_y}" width="{THUMB_W}" height="{THUMB_H}" rx="8" fill="#181B22" stroke="#262A35" stroke-width="1"/><text x="{cx}" y="{cy}" text-anchor="middle" font-family="DejaVu Sans, Inter, sans-serif" font-size="13" fill="#64748B">No Preview</text>"##
            );
            "placeholder"
        };

        let badge_x = thumb_x + 8;
        let badge_y = thumb_y + 8;
        let badge_tx = badge_x + 21;
        let badge_ty = badge_y + 15;
        let title_x = x + 12;
        let title_y = y + 244;
        let slug_y = y + 266;
        let pill_tx = pill_x + pill_w / 2;
        let pill_ty = pill_y + 14;

        let _ = write!(
            body,
            r##"<rect x="{badge_x}" y="{badge_y}" width="42" height="22" rx="6" fill="#0B0C0EE0" stroke="#334155" stroke-width="1"/><text x="{badge_tx}" y="{badge_ty}" text-anchor="middle" font-family="DejaVu Sans Mono, monospace" font-size="11" font-weight="700" fill="#F8FAFC">{badge}</text><text x="{title_x}" y="{title_y}" font-family="DejaVu Sans, Inter, sans-serif" font-size="14" font-weight="700" fill="#F8FAFC">{title_escaped}</text><text x="{title_x}" y="{slug_y}" font-family="DejaVu Sans, Inter, sans-serif" font-size="11" fill="#94A3B8">{slug_escaped}</text><rect x="{pill_x}" y="{pill_y}" width="{pill_w}" height="20" rx="10" fill="{pill_bg}"/><text x="{pill_tx}" y="{pill_ty}" text-anchor="middle" font-family="DejaVu Sans, Inter, sans-serif" font-size="10" font-weight="700" fill="{pill_fg}">{tier_label}</text>"##
        );

        meta.push(json!({
            "index": idx + 1,
            "badge": badge,
            "slug": item.slug,
            "title": display_title,
            "tier": tier_label,
            "status": status,
        }));
    }

    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{CANVAS_W}" height="{CANVAS_H}" viewBox="0 0 {CANVAS_W} {CANVAS_H}"><defs>{defs}</defs>{body}</svg>"#
    );
    (svg, meta, valid_count, placeholder_count)
}

/// Renders up to 12 items into a 4x3 (1600x960) PNG contact sheet on `#0B0C0E`.
pub fn render_contact_sheet_png(items: &[ContactSheetItem], out_path: &Path) -> Result<Value, String> {
    let slice: &[ContactSheetItem] = &items[..items.len().min(MAX_ITEMS)];
    let (svg, rendered_items, valid_thumbnails, placeholder_thumbnails) =
        build_contact_sheet_svg(slice);

    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    let opt = usvg::Options {
        fontdb: Arc::new(db),
        font_family: "DejaVu Sans".to_string(),
        default_size: usvg::Size::from_wh(CANVAS_W as f32, CANVAS_H as f32)
            .ok_or_else(|| "invalid contact sheet canvas size".to_string())?,
        ..usvg::Options::default()
    };

    let tree = usvg::Tree::from_str(&svg, &opt)
        .map_err(|e| format!("failed to parse contact sheet SVG: {e}"))?;
    let mut pixmap = tiny_skia::Pixmap::new(CANVAS_W, CANVAS_H)
        .ok_or_else(|| "failed to allocate contact sheet pixmap".to_string())?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
        }
    }
    let png = pixmap
        .encode_png()
        .map_err(|e| format!("failed to encode contact sheet PNG: {e}"))?;
    std::fs::write(out_path, png)
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;

    Ok(json!({
        "out_path": out_path.to_string_lossy(),
        "width": CANVAS_W,
        "height": CANVAS_H,
        "tile_count": slice.len(),
        "valid_thumbnails": valid_thumbnails,
        "placeholder_thumbnails": placeholder_thumbnails,
        "items": rendered_items,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_sample_png(path: &Path, r: u8, g: u8, b: u8) {
        let mut pix = tiny_skia::Pixmap::new(64, 48).unwrap();
        pix.fill(tiny_skia::Color::from_rgba8(r, g, b, 255));
        let bytes = pix.encode_png().unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn renders_4x3_contact_sheet_png_with_badges_tiers_and_graceful_placeholders() {
        let tmp = tempdir().unwrap();
        let valid_png = tmp.path().join("valid.png");
        let valid_jpg = tmp.path().join("valid.jpg");
        let corrupt_png = tmp.path().join("corrupt.png");
        let missing_png = tmp.path().join("does-not-exist.png");

        make_sample_png(&valid_png, 16, 185, 129);
        std::fs::write(&valid_jpg, [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0xFF, 0xD9]).unwrap();
        std::fs::write(&corrupt_png, b"not-a-real-png-image").unwrap();

        let tiers = ["strong", "good", "related", "discovery"];
        let mut items = Vec::new();
        for i in 0..14 {
            let thumb = match i % 4 {
                0 => Some(valid_png.clone()),
                1 => Some(corrupt_png.clone()),
                2 => Some(missing_png.clone()),
                _ => Some(valid_jpg.clone()),
            };
            items.push(ContactSheetItem {
                slug: format!("ref-{:02}", i + 1),
                title: if i == 0 {
                    "".to_string()
                } else {
                    format!("Reference Design System & Entry <{}>", i + 1)
                },
                tier: tiers[i % tiers.len()].to_string(),
                thumbnail_path: thumb,
            });
        }

        let out_path = tmp.path().join("nested/contact_sheet.png");
        let report = render_contact_sheet_png(&items, &out_path).unwrap();

        assert!(out_path.is_file());
        assert_eq!(report["width"], 1600);
        assert_eq!(report["height"], 960);
        assert_eq!(report["tile_count"], 12);
        assert_eq!(report["valid_thumbnails"], 6);
        assert_eq!(report["placeholder_thumbnails"], 6);

        let png_bytes = std::fs::read(&out_path).unwrap();
        let decoded = tiny_skia::Pixmap::decode_png(&png_bytes).unwrap();
        assert_eq!(decoded.width(), 1600);
        assert_eq!(decoded.height(), 960);

        let rendered_items = report["items"].as_array().unwrap();
        assert_eq!(rendered_items[0]["badge"], "[01]");
        assert_eq!(rendered_items[0]["title"], "ref-01");
        assert_eq!(rendered_items[11]["badge"], "[12]");
        assert_eq!(rendered_items[0]["status"], "rendered");
        assert_eq!(rendered_items[1]["status"], "placeholder");
    }

    #[test]
    fn renders_empty_items_escapes_xml_and_preserves_derived_traits() {
        let tmp = tempdir().unwrap();
        let out_path = tmp.path().join("empty.png");
        let report = render_contact_sheet_png(&[], &out_path).unwrap();
        assert_eq!(report["tile_count"], 0);
        assert!(out_path.is_file());

        assert_eq!(xml_escape("a&b<c>\"d'\n"), "a&amp;b&lt;c&gt;&quot;d&apos; ");
        assert_eq!(truncate_label("short", 10), "short");

        let item = ContactSheetItem {
            slug: "emerald-studio".into(),
            title: "Emerald Studio & Co <Test>".into(),
            tier: "unknown".into(),
            thumbnail_path: None,
        };
        let cloned = item.clone();
        assert_eq!(item, cloned);
        assert!(format!("{item:?}").contains("emerald-studio"));

        let deser: ContactSheetItem = serde_json::from_str(r#"{"slug":"x"}"#).unwrap();
        assert_eq!(deser.slug, "x");
    }
}
