//! Pure-Rust OpenPencil (`.pen`) visual renderer and layout inspector for Sora.
//!
//! Parses one or more `.pen` files, resolves design variables, themes, and reusable component
//! instances (`ref` + `descendants`), runs an auto-layout pass matching OpenPencil's flex rules,
//! emits an SVG, and rasterizes it to PNG via `resvg` so Sora can visually inspect every screen,
//! component, or element she creates before showing it to the user.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Arc;

use base64::Engine as _;
use resvg::{tiny_skia, usvg};
use serde_json::Value;

/// Maximum pixel dimension (width or height) of a rendered PNG screenshot so images stay crisp
/// for vision models while keeping payload size fast and compact.
const MAX_RENDER_PX: f64 = 1600.0;
/// Padding around a cropped element or overview canvas, in logical pixels.
const CROP_PADDING: f64 = 24.0;
/// Maximum nesting depth when expanding `"type": "ref"` component instances.
const MAX_REF_DEPTH: usize = 12;

/// Summary of one top-level screen/artboard in the `.pen` document.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenInfo {
    pub id: String,
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub theme: String,
}

/// Bounding box of a laid-out element inside the rendered target.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementBox {
    pub id: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The rendered PNG screenshot plus structured layout metadata and visual diagnostics.
#[derive(Debug, Clone)]
pub struct RenderedScreenshot {
    pub png_base64: String,
    pub width: u32,
    pub height: u32,
    pub target_label: String,
    pub target_kind: &'static str,
    pub theme: String,
    pub screens: Vec<ScreenInfo>,
    pub elements: Vec<ElementBox>,
    pub diagnostics: Vec<String>,
    pub balance: Vec<String>,
}

/// Renders a `.pen` preview (one or more `(path, content)` files) into a PNG screenshot.
///
/// - `target`: `None` or `Some("all")` renders the full canvas overview of all top-level screens;
///   otherwise matches a top-level screen by `id` or `name`, or any nested element by `id`.
/// - `theme_override`: optional `"light"` or `"dark"` override for token resolution.
pub fn render_pen_screenshot(
    files: &[(&str, &str)],
    target: Option<&str>,
    theme_override: Option<&str>,
) -> Result<RenderedScreenshot, String> {
    let empty = HashMap::new();
    render_pen_screenshot_with_images(files, target, theme_override, &empty)
}

/// Same as [`render_pen_screenshot`], with a map of `_images/<file>` paths to `data:<mime>;base64,...`
/// URIs so image fills render with the real generated assets.
pub fn render_pen_screenshot_with_images(
    files: &[(&str, &str)],
    target: Option<&str>,
    theme_override: Option<&str>,
    images: &HashMap<String, String>,
) -> Result<RenderedScreenshot, String> {
    render_pen_screenshot_with_assets(
        files,
        target,
        theme_override,
        images,
        crate::fonts::FontCache::global().current_db(),
    )
}

/// Same as [`render_pen_screenshot_with_images`], with a dynamically populated `usvg::fontdb::Database`
/// containing any Google Fonts fetched on demand for the `.pen` document.
pub fn render_pen_screenshot_with_assets(
    files: &[(&str, &str)],
    target: Option<&str>,
    theme_override: Option<&str>,
    images: &HashMap<String, String>,
    fontdb: Arc<usvg::fontdb::Database>,
) -> Result<RenderedScreenshot, String> {
    let (laid_out_screens, mut diagnostics, reference_mode) = layout_pen_screens(files, theme_override, images, &fontdb)?;

    // Automated taste & anti-slop checks (contrast, type hierarchy, border soup, slop colors, placeholders).
    audit_taste_diagnostics(&laid_out_screens, reference_mode, &mut diagnostics);

    let balance: Vec<String> = laid_out_screens.iter().filter(|screen| !is_design_system(&screen.id, &screen.name)).flat_map(balance_of).collect();

    let screens_summary: Vec<ScreenInfo> = laid_out_screens
        .iter()
        .map(|s| ScreenInfo {
            id: s.id.clone(),
            name: s.name.clone(),
            width: s.node.w,
            height: s.node.h,
            theme: s.theme.clone(),
        })
        .collect();

    let requested = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all"));

    let (svg, logical_w, logical_h, target_label, target_kind, theme, elements) = match requested {
        None => render_overview_svg(&laid_out_screens),
        Some(query) => {
            if let Some(screen) = find_screen(&laid_out_screens, query) {
                render_screen_svg(screen)
            } else if let Some((screen, elem, abs_x, abs_y)) = find_element(&laid_out_screens, query) {
                render_element_svg(screen, elem, abs_x, abs_y)
            } else {
                let available: Vec<String> = laid_out_screens.iter().map(|s| format!("`{}` ({})", s.id, s.name)).collect();
                return Err(format!(
                    "no screen or element `{query}` found in the preview. Available screens: {}",
                    available.join(", ")
                ));
            }
        }
    };

    let (png_bytes, px_w, px_h) = rasterize_svg(&svg, logical_w, logical_h, fontdb)?;
    let png_base64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);

    // Deduplicate diagnostics while preserving order.
    let mut seen = std::collections::HashSet::new();
    diagnostics.retain(|d| seen.insert(d.clone()));

    Ok(RenderedScreenshot {
        png_base64,
        width: px_w,
        height: px_h,
        target_label,
        target_kind,
        theme,
        screens: screens_summary,
        elements,
        diagnostics,
        balance,
    })
}

/// Renders visible `.pen` screens (or a single named `target` screen/element) as a PDF 1.4 document,
/// embedding compressed RGB page rasters with resolved `_images/<file>` assets and `fontdb` typography.
pub fn render_pen_pdf_with_assets(
    files: &[(&str, &str)],
    target: Option<&str>,
    theme_override: Option<&str>,
    images: &HashMap<String, String>,
    fontdb: Arc<usvg::fontdb::Database>,
) -> Result<Vec<u8>, String> {
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write as _;

    let (laid_out_screens, _, _) = layout_pen_screens(files, theme_override, images, &fontdb)?;
    let requested = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all"));
    let svgs: Vec<(String, f64, f64)> = match requested {
        None => laid_out_screens
            .iter()
            .map(|screen| {
                let (svg, w, h, _, _, _, _) = render_screen_svg(screen);
                (svg, w, h)
            })
            .collect(),
        Some(query) => {
            if let Some(screen) = find_screen(&laid_out_screens, query) {
                let (svg, w, h, _, _, _, _) = render_screen_svg(screen);
                vec![(svg, w, h)]
            } else if let Some((screen, elem, abs_x, abs_y)) = find_element(&laid_out_screens, query) {
                let (svg, w, h, _, _, _, _) = render_element_svg(screen, elem, abs_x, abs_y);
                vec![(svg, w, h)]
            } else {
                let available: Vec<String> = laid_out_screens.iter().map(|s| format!("`{}` ({})", s.id, s.name)).collect();
                return Err(format!(
                    "no screen or element `{query}` found in the preview. Available screens: {}",
                    available.join(", ")
                ));
            }
        }
    };

    let mut pages = Vec::with_capacity(svgs.len());
    for (svg, logical_w, logical_h) in svgs {
        let (pixmap, px_w, px_h) = rasterize_pixmap(&svg, logical_w, logical_h, Arc::clone(&fontdb))?;
        let raw = pixmap.data();
        let mut rgb = Vec::with_capacity(raw.len() / 4 * 3);
        for px in raw.chunks_exact(4) {
            // Premultiplied RGBA composited over opaque white canvas.
            let inv_a = 255u8.saturating_sub(px[3]);
            rgb.push(px[0].saturating_add(inv_a));
            rgb.push(px[1].saturating_add(inv_a));
            rgb.push(px[2].saturating_add(inv_a));
        }
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(&rgb).map_err(|e| format!("PDF compression failed: {e}"))?;
        let compressed = encoder.finish().map_err(|e| format!("PDF compression failed: {e}"))?;
        pages.push(PdfPageImage {
            logical_w: logical_w.max(1.0),
            logical_h: logical_h.max(1.0),
            px_w,
            px_h,
            compressed_rgb: compressed,
        });
    }

    Ok(build_rgb_pdf(&pages))
}

struct PdfPageImage {
    logical_w: f64,
    logical_h: f64,
    px_w: u32,
    px_h: u32,
    compressed_rgb: Vec<u8>,
}

fn build_rgb_pdf(pages: &[PdfPageImage]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0usize]; // object 0 is always free

    let page_kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 3 + i * 3)).collect();

    // 1: Catalog
    offsets.push(out.len());
    out.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

    // 2: Pages
    offsets.push(out.len());
    let pages_obj = format!("2 0 obj\n<< /Type /Pages /Kids [ {} ] /Count {} >>\nendobj\n", page_kids.join(" "), pages.len());
    out.extend_from_slice(pages_obj.as_bytes());

    for (i, page) in pages.iter().enumerate() {
        let page_id = 3 + i * 3;
        let content_id = page_id + 1;
        let image_id = page_id + 2;

        // Page object
        offsets.push(out.len());
        let page_dict = format!(
            "{page_id} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /XObject << /Im0 {image_id} 0 R >> >> /Contents {content_id} 0 R >>\nendobj\n",
            page.logical_w, page.logical_h
        );
        out.extend_from_slice(page_dict.as_bytes());

        // Content stream
        offsets.push(out.len());
        let stream = format!("q\n{:.2} 0 0 {:.2} 0 0 cm\n/Im0 Do\nQ\n", page.logical_w, page.logical_h);
        let content_obj = format!(
            "{content_id} 0 obj\n<< /Length {} >>\nstream\n{stream}endstream\nendobj\n",
            stream.len()
        );
        out.extend_from_slice(content_obj.as_bytes());

        // RGB Image XObject
        offsets.push(out.len());
        let img_header = format!(
            "{image_id} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            page.px_w,
            page.px_h,
            page.compressed_rgb.len()
        );
        out.extend_from_slice(img_header.as_bytes());
        out.extend_from_slice(&page.compressed_rgb);
        out.extend_from_slice(b"\nendstream\nendobj\n");
    }

    let xref_offset = out.len();
    let total_objs = offsets.len();
    out.extend_from_slice(format!("xref\n0 {total_objs}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets[1..] {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {total_objs} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n").as_bytes(),
    );
    out
}

fn layout_pen_screens(
    files: &[(&str, &str)],
    theme_override: Option<&str>,
    images: &HashMap<String, String>,
    fontdb: &Arc<usvg::fontdb::Database>,
) -> Result<(Vec<LaidOutScreen>, Vec<String>, bool), String> {
    let doc = MergedPen::parse(files)?;
    let mut diagnostics = Vec::new();
    let chosen_colours: HashSet<String> = doc.variables.values().filter(|variable| crate::taste_lint::serves_an_idea(variable)).flat_map(variable_colours).collect();

    // Lay out every top-level frame, carrying theme forward as OpenPencil does.
    let mut active_theme = "light".to_string();
    let mut laid_out_screens: Vec<LaidOutScreen> = Vec::new();
    for raw_screen in &doc.children {
        if raw_screen.get("enabled").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        if let Some(t) = extract_theme(raw_screen) {
            active_theme = t;
        }
        let screen_theme = theme_override.unwrap_or(&active_theme).to_string();
        let ctx = ResolveCtx {
            vars: &doc.variables,
            components: &doc.components,
            theme: &screen_theme,
            images,
            fontdb: fontdb.as_ref(),
        };

        let id = node_str(raw_screen, "id").unwrap_or("screen").to_string();
        let name = node_str(raw_screen, "name").unwrap_or(&id).to_string();
        if raw_screen.get("fill").is_none() {
            diagnostics.push(format!("Screen `{id}` has no `fill`; Studio will paint its default background."));
        }

        let expanded = expand_node(raw_screen, &ctx, 0, &mut diagnostics);
        let screen_x = resolve_number(expanded.get("x"), &ctx, &mut diagnostics).unwrap_or(0.0);
        let screen_y = resolve_number(expanded.get("y"), &ctx, &mut diagnostics).unwrap_or(0.0);
        let node = layout_node(&expanded, &ctx, None, None, None, &mut diagnostics);

        laid_out_screens.push(LaidOutScreen {
            id,
            name,
            x: screen_x,
            y: screen_y,
            theme: screen_theme,
            chosen_colours: chosen_colours.clone(),
            node,
        });
    }

    if laid_out_screens.is_empty() {
        return Err("the .pen canvas has no visible top-level frames to screenshot".to_string());
    }

    // Check for overlapping top-level screens.
    for i in 0..laid_out_screens.len() {
        for j in (i + 1)..laid_out_screens.len() {
            let a = &laid_out_screens[i];
            let b = &laid_out_screens[j];
            if rects_overlap(a.x, a.y, a.node.w, a.node.h, b.x, b.y, b.node.w, b.node.h) {
                diagnostics.push(format!(
                    "Top-level frames `{}` and `{}` overlap on the canvas; separate them by at least 120px.",
                    a.id, b.id
                ));
            }
        }
    }

    Ok((laid_out_screens, diagnostics, doc.reference_mode))
}

fn find_screen<'a>(screens: &'a [LaidOutScreen], query: &str) -> Option<&'a LaidOutScreen> {
    screens
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(query) || s.name.eq_ignore_ascii_case(query))
}

fn find_element<'a>(screens: &'a [LaidOutScreen], query: &str) -> Option<(&'a LaidOutScreen, &'a LaidOutNode, f64, f64)> {
    for screen in screens {
        if let Some((node, ax, ay)) = find_node_recursive(&screen.node, query, 0.0, 0.0) {
            return Some((screen, node, ax, ay));
        }
    }
    None
}

fn find_node_recursive<'a>(node: &'a LaidOutNode, query: &str, ox: f64, oy: f64) -> Option<(&'a LaidOutNode, f64, f64)> {
    let ax = ox + node.x;
    let ay = oy + node.y;
    if node.id.eq_ignore_ascii_case(query) {
        return Some((node, ax, ay));
    }
    for child in &node.children {
        if let Some(found) = find_node_recursive(child, query, ax, ay) {
            return Some(found);
        }
    }
    None
}

fn render_overview_svg(screens: &[LaidOutScreen]) -> (String, f64, f64, String, &'static str, String, Vec<ElementBox>) {
    // Compute canvas bounding box.
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let label_h = 28.0;

    for s in screens {
        min_x = min_x.min(s.x);
        min_y = min_y.min(s.y - label_h);
        max_x = max_x.max(s.x + s.node.w);
        max_y = max_y.max(s.y + s.node.h);
    }

    let pad = 40.0;
    let w = (max_x - min_x + pad * 2.0).max(120.0);
    let h = (max_y - min_y + pad * 2.0).max(120.0);

    let mut defs = String::new();
    let mut body = String::new();
    let mut id_counter = 0usize;
    let mut elements = Vec::new();

    // Subtle Studio canvas backdrop so light and dark artboards both stand out clearly.
    let _ = writeln!(body, r##"<rect x="0" y="0" width="{w:.1}" height="{h:.1}" fill="#E6E4DF"/>"##);

    for s in screens {
        let sx = s.x - min_x + pad;
        let sy = s.y - min_y + pad;
        let _ = writeln!(
            body,
            r##"<text x="{sx:.1}" y="{:.1}" font-family="DejaVu Sans, sans-serif" font-size="14" font-weight="600" fill="#52525B">{}</text>"##,
            sy - 10.0,
            escape_xml(&format!("{} ({})", s.name, s.id))
        );
        // Subtle artboard elevation border.
        let _ = writeln!(
            body,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="#00000022" stroke-width="1"/>"##,
            sx - 0.5,
            sy - 0.5,
            s.node.w + 1.0,
            s.node.h + 1.0
        );
        emit_node_svg(&s.node, sx, sy, &mut defs, &mut body, &mut id_counter);
        elements.push(ElementBox {
            id: s.id.clone(),
            kind: "screen".into(),
            x: s.x,
            y: s.y,
            width: s.node.w,
            height: s.node.h,
        });
    }

    let svg = wrap_svg(w, h, &defs, &body);
    let theme = screens.first().map(|s| s.theme.clone()).unwrap_or_else(|| "light".into());
    (svg, w, h, format!("All screens ({})", screens.len()), "overview", theme, elements)
}

fn render_screen_svg(screen: &LaidOutScreen) -> (String, f64, f64, String, &'static str, String, Vec<ElementBox>) {
    let w = screen.node.w.max(1.0);
    let h = screen.node.h.max(1.0);
    let mut defs = String::new();
    let mut body = String::new();
    let mut id_counter = 0usize;

    // Default Studio backdrop if the screen omitted `fill`.
    let _ = writeln!(body, r##"<rect x="0" y="0" width="{w:.1}" height="{h:.1}" fill="#FFFFFF"/>"##);
    emit_node_svg(&screen.node, 0.0, 0.0, &mut defs, &mut body, &mut id_counter);

    let mut elements = Vec::new();
    collect_boxes(&screen.node, 0.0, 0.0, &mut elements, 60);

    let svg = wrap_svg(w, h, &defs, &body);
    (svg, w, h, format!("{} (`{}`)", screen.name, screen.id), "screen", screen.theme.clone(), elements)
}

fn render_element_svg(
    screen: &LaidOutScreen,
    elem: &LaidOutNode,
    _abs_x: f64,
    _abs_y: f64,
) -> (String, f64, f64, String, &'static str, String, Vec<ElementBox>) {
    let w = elem.w.max(1.0) + CROP_PADDING * 2.0;
    let h = elem.h.max(1.0) + CROP_PADDING * 2.0;
    let mut defs = String::new();
    let mut body = String::new();
    let mut id_counter = 0usize;

    // Backdrop matches the parent screen's fill (or a clean neutral) so translucent/borderless elements are readable.
    let backdrop = screen
        .node
        .fills
        .first()
        .and_then(ResolvedFill::solid_hex)
        .unwrap_or(if screen.theme == "dark" { "#18181B" } else { "#F4F4F5" });
    let _ = writeln!(body, r##"<rect x="0" y="0" width="{w:.1}" height="{h:.1}" fill="{}"/>"##, escape_xml(backdrop));

    emit_node_svg(elem, CROP_PADDING, CROP_PADDING, &mut defs, &mut body, &mut id_counter);

    let mut elements = Vec::new();
    collect_boxes(elem, 0.0, 0.0, &mut elements, 40);

    let svg = wrap_svg(w, h, &defs, &body);
    (
        svg,
        w,
        h,
        format!("`{}` inside `{}`", elem.id, screen.id),
        "element",
        screen.theme.clone(),
        elements,
    )
}

fn collect_boxes(node: &LaidOutNode, ox: f64, oy: f64, out: &mut Vec<ElementBox>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let ax = ox + node.x;
    let ay = oy + node.y;
    out.push(ElementBox {
        id: node.id.clone(),
        kind: node.kind.clone(),
        x: ax.round(),
        y: ay.round(),
        width: node.w.round(),
        height: node.h.round(),
    });
    for child in &node.children {
        collect_boxes(child, ax, ay, out, limit);
    }
}

fn wrap_svg(w: f64, h: f64, defs: &str, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}" height="{h:.1}" viewBox="0 0 {w:.1} {h:.1}"><defs>{defs}</defs>{body}</svg>"#
    )
}

fn rasterize_pixmap(
    svg: &str,
    logical_w: f64,
    logical_h: f64,
    fontdb: Arc<usvg::fontdb::Database>,
) -> Result<(tiny_skia::Pixmap, u32, u32), String> {
    let mut opt = usvg::Options {
        fontdb,
        font_family: "DejaVu Sans".to_string(),
        ..usvg::Options::default()
    };
    // Keep text crisp and predictable.
    opt.default_size = usvg::Size::from_wh(logical_w.max(1.0) as f32, logical_h.max(1.0) as f32)
        .unwrap_or_else(|| usvg::Size::from_wh(800.0, 600.0).unwrap());

    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| format!("failed to parse rendered SVG: {e}"))?;

    let max_dim = logical_w.max(logical_h).max(1.0);
    // Render small elements at 2x for readability, cap large artboards at MAX_RENDER_PX.
    let scale = if max_dim < 700.0 {
        (MAX_RENDER_PX / max_dim).min(2.0)
    } else if max_dim > MAX_RENDER_PX {
        MAX_RENDER_PX / max_dim
    } else {
        1.0
    };

    let px_w = (logical_w * scale).round().clamp(1.0, MAX_RENDER_PX) as u32;
    let px_h = (logical_h * scale).round().clamp(1.0, MAX_RENDER_PX) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(px_w, px_h).ok_or("rendered image size was invalid")?;

    resvg::render(&tree, tiny_skia::Transform::from_scale(scale as f32, scale as f32), &mut pixmap.as_mut());
    Ok((pixmap, px_w, px_h))
}

fn rasterize_svg(
    svg: &str,
    logical_w: f64,
    logical_h: f64,
    fontdb: Arc<usvg::fontdb::Database>,
) -> Result<(Vec<u8>, u32, u32), String> {
    let (pixmap, px_w, px_h) = rasterize_pixmap(svg, logical_w, logical_h, fontdb)?;
    let png = pixmap.encode_png().map_err(|e| format!("failed to encode PNG: {e}"))?;
    Ok((png, px_w, px_h))
}

// -----------------------------------------------------------------------------
// Document parsing, variable resolution, and component expansion
// -----------------------------------------------------------------------------

struct MergedPen {
    variables: BTreeMap<String, Value>,
    components: HashMap<String, Value>,
    children: Vec<Value>,
    reference_mode: bool,
}

impl MergedPen {
    fn parse(files: &[(&str, &str)]) -> Result<Self, String> {
        let mut pen_files: Vec<(&str, &str)> = files.iter().copied().filter(|(p, _)| p.ends_with(".pen")).collect();
        if pen_files.is_empty() {
            return Err("this preview has no .pen files to screenshot (only OpenPencil .pen canvases can be screenshotted)".to_string());
        }
        pen_files.sort_by_key(|(p, _)| *p);

        let mut variables = BTreeMap::new();
        let mut children = Vec::new();
        let mut reference_mode = false;
        for (path, content) in pen_files {
            let parsed: Value = serde_json::from_str(content).map_err(|e| format!("{path} is not valid JSON: {e}"))?;
            if parsed.get("referenceMode").and_then(Value::as_bool).unwrap_or(false) {
                reference_mode = true;
            }
            if let Some(vars) = parsed.get("variables").and_then(Value::as_object) {
                for (k, v) in vars {
                    variables.insert(k.clone(), v.clone());
                }
            }
            if let Some(list) = parsed.get("children").and_then(Value::as_array) {
                children.extend(list.iter().cloned());
            }
        }

        let mut components = HashMap::new();
        for child in &children {
            index_reusable(child, &mut components);
        }

        Ok(Self { variables, components, children, reference_mode })
    }
}

fn index_reusable(node: &Value, out: &mut HashMap<String, Value>) {
    if node.get("reusable").and_then(Value::as_bool) == Some(true) {
        if let Some(id) = node.get("id").and_then(Value::as_str) {
            out.insert(id.to_string(), node.clone());
        }
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            index_reusable(child, out);
        }
    }
}

struct ResolveCtx<'a> {
    vars: &'a BTreeMap<String, Value>,
    components: &'a HashMap<String, Value>,
    theme: &'a str,
    images: &'a HashMap<String, String>,
    fontdb: &'a usvg::fontdb::Database,
}

fn extract_theme(node: &Value) -> Option<String> {
    node.get("theme")
        .and_then(Value::as_object)
        .and_then(|obj| obj.get("theme").or_else(|| obj.values().next()))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn expand_node(node: &Value, ctx: &ResolveCtx<'_>, depth: usize, diagnostics: &mut Vec<String>) -> Value {
    if depth >= MAX_REF_DEPTH {
        return node.clone();
    }
    if node_str(node, "type") == Some("ref") {
        let Some(ref_id) = node_str(node, "ref") else {
            return node.clone();
        };
        let Some(template) = ctx.components.get(ref_id) else {
            diagnostics.push(format!("Instance `{}` references unknown component `{ref_id}`.", node_str(node, "id").unwrap_or("?")));
            return node.clone();
        };
        let mut merged = template.clone();
        if let (Some(dst), Some(src)) = (merged.as_object_mut(), node.as_object()) {
            dst.remove("reusable");
            for (k, v) in src {
                if k != "type" && k != "ref" && k != "descendants" {
                    dst.insert(k.clone(), v.clone());
                }
            }
        }
        if let Some(descendants) = node.get("descendants").and_then(Value::as_object) {
            apply_descendants(&mut merged, descendants);
        }
        return expand_node(&merged, ctx, depth + 1, diagnostics);
    }

    let mut out = node.clone();
    if let Some(children) = out.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            *child = expand_node(child, ctx, depth + 1, diagnostics);
        }
    }
    out
}

fn apply_descendants(node: &mut Value, descendants: &serde_json::Map<String, Value>) {
    if let Some(id) = node.get("id").and_then(Value::as_str).map(str::to_string) {
        if let Some(overrides) = descendants.get(&id).and_then(Value::as_object) {
            if let Some(obj) = node.as_object_mut() {
                for (k, v) in overrides {
                    obj.insert(k.clone(), v.clone());
                }
            }
        }
    }
    if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
        for child in children.iter_mut() {
            apply_descendants(child, descendants);
        }
    }
}

fn lookup_var<'a>(name: &str, ctx: &'a ResolveCtx<'a>) -> Option<&'a Value> {
    let key = name.trim_start_matches('$').trim_start_matches("--");
    let def = ctx.vars.get(key).or_else(|| ctx.vars.get(&format!("--{key}")))?;
    let val = def.get("value").unwrap_or(def);
    if let Some(entries) = val.as_array() {
        // Pick matching theme entry, else fall back to first (light/default).
        for entry in entries {
            if let Some(t) = entry.get("theme").and_then(Value::as_object) {
                if t.values().any(|v| v.as_str() == Some(ctx.theme)) {
                    return entry.get("value");
                }
            }
        }
        return entries.first().and_then(|e| e.get("value").or(Some(e)));
    }
    Some(val)
}

fn resolve_color(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Option<String> {
    let raw = val?.as_str()?.trim();
    if raw.starts_with('$') {
        if let Some(resolved) = lookup_var(raw, ctx).and_then(Value::as_str) {
            return Some(resolved.to_string());
        }
        diagnostics.push(format!("Unresolved color token `{raw}`."));
        return None;
    }
    Some(raw.to_string())
}

#[derive(Debug, Clone)]
enum ResolvedFill {
    Solid(String),
    LinearGradient {
        angle_deg: f64,
        stops: Vec<(f64, String)>,
    },
    RadialGradient {
        cx: f64,
        cy: f64,
        r: f64,
        stops: Vec<(f64, String)>,
    },
    Image {
        data_uri: Option<String>,
    },
}

impl ResolvedFill {
    fn solid_hex(&self) -> Option<&str> {
        match self {
            Self::Solid(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

fn parse_gradient_stops(
    obj: &serde_json::Map<String, Value>,
    ctx: &ResolveCtx<'_>,
    diagnostics: &mut Vec<String>,
) -> Option<Vec<(f64, String)>> {
    let raw_stops = obj
        .get("stops")
        .or_else(|| obj.get("colors"))
        .and_then(Value::as_array)?;
    let n = raw_stops.len();
    if n == 0 {
        return None;
    }
    let mut stops = Vec::with_capacity(n);
    for (i, stop) in raw_stops.iter().enumerate() {
        let default_pos = if n > 1 { i as f64 / (n - 1) as f64 } else { 0.0 };
        if let Some(so) = stop.as_object() {
            let Some(color) = resolve_color(so.get("color").or_else(|| so.get("fill")), ctx, diagnostics) else {
                continue;
            };
            let raw_pos = so
                .get("position")
                .or_else(|| so.get("offset"))
                .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
                .unwrap_or(default_pos);
            let pos = if raw_pos > 1.0 {
                (raw_pos / 100.0).clamp(0.0, 1.0)
            } else {
                raw_pos.clamp(0.0, 1.0)
            };
            stops.push((pos, color));
        } else if let Some(color) = resolve_color(Some(stop), ctx, diagnostics) {
            stops.push((default_pos, color));
        }
    }
    if stops.is_empty() { None } else { Some(stops) }
}

fn resolve_single_fill(val: &Value, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Option<ResolvedFill> {
    match val {
        Value::String(_) => resolve_color(Some(val), ctx, diagnostics).map(ResolvedFill::Solid),
        Value::Object(obj) => {
            let kind = obj
                .get("type")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase());
            if matches!(kind.as_deref(), Some("radial" | "radial-gradient")) {
                let norm01 = |raw: f64| -> f64 {
                    if raw > 1.0 {
                        (raw / 100.0).clamp(0.0, 1.0)
                    } else {
                        raw.clamp(0.0, 1.0)
                    }
                };
                let raw_cx = obj.get("center").and_then(|c| c.get("x")).or_else(|| obj.get("cx"));
                let cx = resolve_number(raw_cx, ctx, diagnostics).map(norm01).unwrap_or(0.5);
                let raw_cy = obj.get("center").and_then(|c| c.get("y")).or_else(|| obj.get("cy"));
                let cy = resolve_number(raw_cy, ctx, diagnostics).map(norm01).unwrap_or(0.5);
                let raw_r = obj
                    .get("r")
                    .or_else(|| obj.get("radius"))
                    .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
                    .unwrap_or(0.5);
                let r = if raw_r > 2.0 {
                    (raw_r / 100.0).clamp(0.05, 2.0)
                } else {
                    raw_r.clamp(0.05, 2.0)
                };
                let stops = parse_gradient_stops(obj, ctx, diagnostics)?;
                return Some(ResolvedFill::RadialGradient { cx, cy, r, stops });
            }
            if matches!(kind.as_deref(), Some("linear" | "gradient" | "linear-gradient"))
                || obj.contains_key("stops")
            {
                let angle_deg = obj
                    .get("angle")
                    .or_else(|| obj.get("rotation"))
                    .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
                    .unwrap_or(180.0);
                let stops = parse_gradient_stops(obj, ctx, diagnostics)?;
                return Some(ResolvedFill::LinearGradient { angle_deg, stops });
            }
            if matches!(kind.as_deref(), Some("image"))
                || obj.contains_key("src")
                || obj.contains_key("url")
            {
                let src = obj
                    .get("src")
                    .or_else(|| obj.get("url"))
                    .and_then(|v| resolve_string(Some(v), ctx))?;
                let normalized = src.trim_start_matches("./").trim_start_matches('/');
                let data_uri = if src.starts_with("data:image/") {
                    Some(src.clone())
                } else {
                    ctx.images
                        .get(&src)
                        .or_else(|| ctx.images.get(normalized))
                        .cloned()
                };
                if data_uri.is_none() {
                    diagnostics.push(format!(
                        "Image fill `{src}` could not be loaded (generate it with `generate_image` first and reference `_images/<file>`)."
                    ));
                }
                return Some(ResolvedFill::Image { data_uri });
            }
            resolve_color(obj.get("color").or_else(|| obj.get("fill")), ctx, diagnostics)
                .map(ResolvedFill::Solid)
        }
        _ => None,
    }
}

fn resolve_fills(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Vec<ResolvedFill> {
    let Some(val) = val else { return Vec::new() };
    match val {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| resolve_single_fill(item, ctx, diagnostics))
            .collect(),
        other => resolve_single_fill(other, ctx, diagnostics).into_iter().collect(),
    }
}

fn resolve_number(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Option<f64> {
    let val = val?;
    if let Some(n) = val.as_f64() {
        return Some(n);
    }
    if let Some(s) = val.as_str() {
        let s = s.trim();
        if s.starts_with('$') {
            if let Some(resolved) = lookup_var(s, ctx) {
                return resolved.as_f64().or_else(|| resolved.as_str().and_then(|v| v.parse::<f64>().ok()));
            }
            diagnostics.push(format!("Unresolved number token `{s}`."));
            return None;
        }
        if let Ok(n) = s.parse::<f64>() {
            return Some(n);
        }
    }
    None
}

fn resolve_string(val: Option<&Value>, ctx: &ResolveCtx<'_>) -> Option<String> {
    let s = val?.as_str()?.trim();
    if s.starts_with('$') {
        return lookup_var(s, ctx).and_then(Value::as_str).map(str::to_string);
    }
    Some(s.to_string())
}

fn node_str<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key).and_then(Value::as_str)
}

// -----------------------------------------------------------------------------
// Layout engine
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
enum SizeSpec {
    Fixed(f64),
    Fill(Option<f64>),
    Fit(Option<f64>),
}

fn parse_size(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> SizeSpec {
    let Some(val) = val else { return SizeSpec::Fit(None) };
    if let Some(n) = val.as_f64() {
        return SizeSpec::Fixed(n.max(0.0));
    }
    if let Some(s) = val.as_str() {
        let s = s.trim();
        if s.starts_with('$') {
            if let Some(n) = resolve_number(Some(val), ctx, diagnostics) {
                return SizeSpec::Fixed(n.max(0.0));
            }
            return SizeSpec::Fit(None);
        }
        if s == "fill_container" {
            return SizeSpec::Fill(None);
        }
        if let Some(inner) = s.strip_prefix("fill_container(").and_then(|r| r.strip_suffix(')')) {
            return SizeSpec::Fill(inner.trim().parse::<f64>().ok());
        }
        if s == "fit_content" {
            return SizeSpec::Fit(None);
        }
        if let Some(inner) = s.strip_prefix("fit_content(").and_then(|r| r.strip_suffix(')')) {
            return SizeSpec::Fit(inner.trim().parse::<f64>().ok());
        }
        if let Ok(n) = s.parse::<f64>() {
            return SizeSpec::Fixed(n.max(0.0));
        }
    }
    SizeSpec::Fit(None)
}

#[derive(Debug, Clone, Copy, Default)]
struct Padding {
    top: f64,
    right: f64,
    bottom: f64,
    left: f64,
}

fn parse_padding(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Padding {
    let Some(val) = val else { return Padding::default() };
    if let Some(n) = resolve_number(Some(val), ctx, diagnostics) {
        return Padding { top: n, right: n, bottom: n, left: n };
    }
    if let Some(arr) = val.as_array() {
        let nums: Vec<f64> = arr.iter().map(|v| resolve_number(Some(v), ctx, diagnostics).unwrap_or(0.0)).collect();
        return match nums.as_slice() {
            [a] => Padding { top: *a, right: *a, bottom: *a, left: *a },
            [v, h] => Padding { top: *v, right: *h, bottom: *v, left: *h },
            [t, r, b, l] => Padding { top: *t, right: *r, bottom: *b, left: *l },
            _ => Padding::default(),
        };
    }
    Padding::default()
}

fn parse_radii(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> [f64; 4] {
    let Some(val) = val else { return [0.0; 4] };
    if let Some(n) = resolve_number(Some(val), ctx, diagnostics) {
        return [n.max(0.0); 4];
    }
    if let Some(arr) = val.as_array() {
        let nums: Vec<f64> = arr.iter().map(|v| resolve_number(Some(v), ctx, diagnostics).unwrap_or(0.0).max(0.0)).collect();
        if nums.len() == 4 {
            return [nums[0], nums[1], nums[2], nums[3]];
        }
    }
    [0.0; 4]
}

#[derive(Debug, Clone)]
struct StrokeSpec {
    color: String,
    top: f64,
    right: f64,
    bottom: f64,
    left: f64,
    uniform: bool,
    align: String,
    cap: Option<String>,
    join: Option<String>,
}

fn parse_stroke(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Option<StrokeSpec> {
    let obj = val?.as_object()?;
    let color = resolve_color(obj.get("fill").or_else(|| obj.get("color")), ctx, diagnostics)?;
    let align = obj.get("align").and_then(Value::as_str).unwrap_or("inside").to_string();
    let cap = obj.get("cap").and_then(Value::as_str).map(str::to_string);
    let join = obj.get("join").and_then(Value::as_str).map(str::to_string);
    let (top, right, bottom, left, uniform) = match obj.get("thickness") {
        Some(Value::Object(sides)) => (
            resolve_number(sides.get("top"), ctx, diagnostics).unwrap_or(0.0),
            resolve_number(sides.get("right"), ctx, diagnostics).unwrap_or(0.0),
            resolve_number(sides.get("bottom"), ctx, diagnostics).unwrap_or(0.0),
            resolve_number(sides.get("left"), ctx, diagnostics).unwrap_or(0.0),
            false,
        ),
        other => {
            let t = resolve_number(other, ctx, diagnostics).unwrap_or(1.0);
            (t, t, t, t, true)
        }
    };
    if top <= 0.0 && right <= 0.0 && bottom <= 0.0 && left <= 0.0 {
        return None;
    }
    Some(StrokeSpec { color, top, right, bottom, left, uniform, align, cap, join })
}

#[derive(Debug, Clone)]
struct ShadowSpec {
    inner: bool,
    color: String,
    dx: f64,
    dy: f64,
    blur: f64,
    spread: f64,
}

fn parse_shadows(val: Option<&Value>, ctx: &ResolveCtx<'_>, diagnostics: &mut Vec<String>) -> Vec<ShadowSpec> {
    let Some(val) = val else { return Vec::new() };
    let items: Vec<&Value> = match val {
        Value::Array(list) => list.iter().collect(),
        Value::Object(_) => vec![val],
        _ => return Vec::new(),
    };
    let mut out = Vec::new();
    for item in items {
        let Some(obj) = item.as_object() else { continue };
        if obj.get("enabled").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let kind = obj.get("type").and_then(Value::as_str).unwrap_or("");
        if !matches!(kind, "shadow" | "inner-shadow" | "drop-shadow") {
            continue;
        }
        let inner = kind == "inner-shadow" || obj.get("shadowType").and_then(Value::as_str) == Some("inner");
        let color = resolve_color(obj.get("color"), ctx, diagnostics).unwrap_or_else(|| "#00000026".to_string());
        let dx = obj
            .get("offset")
            .and_then(|o| o.get("x"))
            .or_else(|| obj.get("x"))
            .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
            .unwrap_or(0.0);
        let dy = obj
            .get("offset")
            .and_then(|o| o.get("y"))
            .or_else(|| obj.get("y"))
            .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
            .unwrap_or(4.0);
        let blur = obj
            .get("blur")
            .or_else(|| obj.get("radius"))
            .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
            .unwrap_or(12.0);
        let spread = obj
            .get("spread")
            .and_then(|v| resolve_number(Some(v), ctx, diagnostics))
            .unwrap_or(0.0);
        out.push(ShadowSpec { inner, color, dx, dy, blur, spread });
    }
    out
}

#[derive(Debug, Clone)]
struct TextData {
    lines: Vec<String>,
    font_family: String,
    font_size: f64,
    font_weight: u16,
    line_height_px: f64,
    letter_spacing: f64,
    align: String,
    vertical_align: String,
    overflow: Option<String>,
    tabular_nums: bool,
}

#[derive(Debug, Clone)]
struct LaidOutNode {
    id: String,
    kind: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    opacity: f64,
    rotation: f64,
    clip: bool,
    serves_an_idea: bool,
    fills: Vec<ResolvedFill>,
    radii: [f64; 4],
    stroke: Option<StrokeSpec>,
    shadows: Vec<ShadowSpec>,
    text: Option<TextData>,
    geometry: Option<String>,
    children: Vec<LaidOutNode>,
}

struct LaidOutScreen {
    id: String,
    name: String,
    x: f64,
    y: f64,
    theme: String,
    chosen_colours: HashSet<String>,
    node: LaidOutNode,
}

fn layout_node(
    raw: &Value,
    ctx: &ResolveCtx<'_>,
    avail_w: Option<f64>,
    avail_h: Option<f64>,
    parent_bg: Option<[f64; 3]>,
    diagnostics: &mut Vec<String>,
) -> LaidOutNode {
    let kind = node_str(raw, "type").unwrap_or("frame").to_string();
    let id = node_str(raw, "id").unwrap_or("node").to_string();
    let opacity = raw.get("opacity").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0);
    let rotation = raw.get("rotation").and_then(Value::as_f64).unwrap_or(0.0);
    let clip = raw.get("clip").and_then(Value::as_bool).unwrap_or(false);
    let serves_an_idea = crate::taste_lint::serves_an_idea(raw);
    let fills = resolve_fills(raw.get("fill"), ctx, diagnostics);
    let radii = parse_radii(raw.get("cornerRadius"), ctx, diagnostics);
    let stroke = parse_stroke(raw.get("stroke"), ctx, diagnostics);
    let shadows = parse_shadows(raw.get("effect"), ctx, diagnostics);

    let mut effective_bg = parent_bg;
    for fill in &fills {
        if let ResolvedFill::Solid(hex) = fill {
            if let Some((rgb, alpha)) = parse_rgb_alpha(hex) {
                let a = alpha * opacity;
                effective_bg = Some(match effective_bg {
                    Some(prev) => blend_rgb(rgb, a, prev),
                    None => rgb,
                });
            }
        }
    }

    let w_spec = parse_size(raw.get("width"), ctx, diagnostics);
    let h_spec = parse_size(raw.get("height"), ctx, diagnostics);

    let icon_match = if kind == "icon" || kind == "icon_font" {
        ["icon", "iconName", "iconFontName", "content", "name"]
            .iter()
            .find_map(|key| {
                let candidate = resolve_string(raw.get(*key), ctx)?;
                crate::icons::lucide_path(&candidate)
            })
    } else {
        None
    };

    if let Some(icon_d) = icon_match {
        let w = match w_spec {
            SizeSpec::Fixed(n) => n,
            SizeSpec::Fill(fb) => avail_w.or(fb).unwrap_or(20.0),
            SizeSpec::Fit(fb) => fb.unwrap_or(20.0),
        };
        let h = match h_spec {
            SizeSpec::Fixed(n) => n,
            SizeSpec::Fill(fb) => avail_h.or(fb).unwrap_or(20.0),
            SizeSpec::Fit(fb) => fb.unwrap_or(20.0),
        };
        let icon_stroke = stroke.unwrap_or_else(|| {
            let mut color_diag = Vec::new();
            let on_dark_parent = parent_bg.is_some_and(|bg| relative_luminance(bg) < 0.25);
            let color = fills
                .last()
                .and_then(ResolvedFill::solid_hex)
                .map(str::to_string)
                .or_else(|| resolve_color(raw.get("color").or_else(|| raw.get("fill")), ctx, &mut color_diag))
                .or_else(|| if on_dark_parent { Some("#FFFFFF".to_string()) } else { None })
                .or_else(|| lookup_var("$color-foreground", ctx).and_then(Value::as_str).map(str::to_string))
                .unwrap_or_else(|| "#111111".to_string());
            let thickness = resolve_number(raw.get("strokeWidth"), ctx, diagnostics).unwrap_or(1.75);
            StrokeSpec {
                color,
                top: thickness,
                right: thickness,
                bottom: thickness,
                left: thickness,
                uniform: true,
                align: "center".into(),
                cap: Some("round".into()),
                join: Some("round".into()),
            }
        });
        return LaidOutNode {
            id,
            kind: "path".into(),
            x: 0.0,
            y: 0.0,
            w,
            h,
            opacity,
            rotation,
            clip,
            serves_an_idea,
            fills: Vec::new(),
            radii,
            stroke: Some(icon_stroke),
            shadows,
            text: None,
            geometry: Some(icon_d.to_string()),
            children: Vec::new(),
        };
    }

    if kind == "icon_font" {
        diagnostics.push(format!("Node `{id}` uses `icon_font`, which Studio doesn't render as an icon; draw a `path` node instead."));
    } else if kind == "icon" {
        diagnostics.push(format!("Icon node `{id}` names an unknown icon; draw a `path` node or use a standard Lucide name."));
    }

    match kind.as_str() {
        "text" | "icon_font" | "icon" => {
            let content = node_str(raw, "content")
                .or_else(|| node_str(raw, "icon"))
                .or_else(|| node_str(raw, "iconFontName"))
                .unwrap_or("");
            let font_family = map_font_family(resolve_string(raw.get("fontFamily"), ctx).as_deref());
            let font_size = resolve_number(raw.get("fontSize"), ctx, diagnostics).unwrap_or(16.0).max(6.0);
            let font_weight = parse_font_weight(raw.get("fontWeight"));
            let lh_raw = resolve_number(raw.get("lineHeight"), ctx, diagnostics).unwrap_or(1.35);
            let line_height_px = if lh_raw < 5.0 { font_size * lh_raw } else { lh_raw };
            let letter_spacing = resolve_number(raw.get("letterSpacing"), ctx, diagnostics).unwrap_or(0.0);
            let align = node_str(raw, "textAlign").unwrap_or("left").to_string();
            let vertical_align = node_str(raw, "textAlignVertical").unwrap_or("top").trim().to_ascii_lowercase();
            let fixed_width = node_str(raw, "textGrowth") == Some("fixed-width");
            let overflow = node_str(raw, "textOverflow").and_then(|s| match s.trim().to_ascii_lowercase().as_str() {
                "ellipsis" => Some("ellipsis".to_string()),
                "clip" => Some("clip".to_string()),
                _ => None,
            });
            let max_lines = raw.get("maxLines").and_then(Value::as_u64).map(|n| n.clamp(1, 200) as usize);
            let tabular_nums = raw.get("tabularNums").and_then(Value::as_bool).unwrap_or(false)
                || node_str(raw, "fontVariantNumeric").is_some_and(|v| v.eq_ignore_ascii_case("tabular-nums"));

            let measure = |sample: &str| {
                measure_text_width(
                    sample,
                    &font_family,
                    font_size,
                    font_weight,
                    letter_spacing,
                    tabular_nums,
                    ctx.fontdb,
                )
            };

            let constrained_w = match w_spec {
                SizeSpec::Fixed(n) => Some(n),
                SizeSpec::Fill(fb) => avail_w.or(fb),
                SizeSpec::Fit(fb) => if fixed_width { avail_w.or(fb) } else { None },
            };

            let mut lines = if let Some(max_w) = constrained_w {
                wrap_text_measured(content, max_w, &measure)
            } else {
                content.lines().map(str::to_string).collect::<Vec<_>>()
            };
            if lines.is_empty() {
                lines.push(String::new());
            }

            if overflow.as_deref() == Some("ellipsis") {
                let effective_max_lines = max_lines.or_else(|| match h_spec {
                    SizeSpec::Fixed(fh) => Some(((fh / line_height_px.max(1.0)).floor().max(1.0)) as usize),
                    _ if !fixed_width => Some(1),
                    _ => None,
                });
                if let Some(limit) = effective_max_lines {
                    if lines.len() > limit {
                        lines.truncate(limit);
                        if let Some(last) = lines.last_mut() {
                            if let Some(max_w) = constrained_w {
                                *last = truncate_with_ellipsis(last, max_w, &measure);
                            } else {
                                let trimmed = last.trim_end();
                                *last = format!("{trimmed}…");
                            }
                        }
                    } else if let (Some(max_w), Some(last)) = (constrained_w, lines.last_mut()) {
                        if measure(last) > max_w {
                            *last = truncate_with_ellipsis(last, max_w, &measure);
                        }
                    }
                }
            }

            let measured_w = lines
                .iter()
                .map(|line| measure(line))
                .fold(0.0_f64, f64::max)
                .ceil();
            let measured_h = (lines.len() as f64 * line_height_px).ceil();

            let w = match w_spec {
                SizeSpec::Fixed(n) => n,
                SizeSpec::Fill(fb) => avail_w.or(fb).unwrap_or(measured_w),
                SizeSpec::Fit(fb) => fb.unwrap_or(measured_w).max(if fixed_width { constrained_w.unwrap_or(0.0) } else { 0.0 }),
            };
            let h = match h_spec {
                SizeSpec::Fixed(n) => n,
                SizeSpec::Fill(fb) => avail_h.or(fb).unwrap_or(measured_h),
                SizeSpec::Fit(fb) => fb.unwrap_or(measured_h).max(measured_h),
            };

            LaidOutNode {
                id,
                kind: "text".into(),
                x: 0.0,
                y: 0.0,
                w,
                h,
                opacity,
                rotation,
                clip,
                serves_an_idea,
                fills,
                radii,
                stroke,
                shadows,
                text: Some(TextData {
                    lines,
                    font_family,
                    font_size,
                    font_weight,
                    line_height_px,
                    letter_spacing,
                    align,
                    vertical_align,
                    overflow,
                    tabular_nums,
                }),
                geometry: None,
                children: Vec::new(),
            }
        }
        "rectangle" | "ellipse" | "path" => {
            let w = match w_spec {
                SizeSpec::Fixed(n) => n,
                SizeSpec::Fill(fb) => avail_w.or(fb).unwrap_or(100.0),
                SizeSpec::Fit(fb) => fb.unwrap_or(24.0),
            };
            let h = match h_spec {
                SizeSpec::Fixed(n) => n,
                SizeSpec::Fill(fb) => avail_h.or(fb).unwrap_or(100.0),
                SizeSpec::Fit(fb) => fb.unwrap_or(24.0),
            };
            let geometry = node_str(raw, "geometry").map(str::to_string);
            LaidOutNode {
                id,
                kind,
                x: 0.0,
                y: 0.0,
                w,
                h,
                opacity,
                rotation,
                clip,
                serves_an_idea,
                fills,
                radii,
                stroke,
                shadows,
                text: None,
                geometry,
                children: Vec::new(),
            }
        }
        _ => {
            // Frame (default layout is "horizontal" per OpenPencil spec when omitted).
            let layout = node_str(raw, "layout").unwrap_or("horizontal");
            let pad = parse_padding(raw.get("padding"), ctx, diagnostics);
            let gap = resolve_number(raw.get("gap"), ctx, diagnostics).unwrap_or(0.0).max(0.0);
            let justify = node_str(raw, "justifyContent").unwrap_or("start");
            let align = node_str(raw, "alignItems").unwrap_or("start");

            let known_w = match w_spec {
                SizeSpec::Fixed(n) => Some(n),
                SizeSpec::Fill(fb) => avail_w.or(fb),
                SizeSpec::Fit(_) => None,
            };
            let known_h = match h_spec {
                SizeSpec::Fixed(n) => Some(n),
                SizeSpec::Fill(fb) => avail_h.or(fb),
                SizeSpec::Fit(_) => None,
            };

            let inner_w = known_w.map(|w| (w - pad.left - pad.right).max(0.0));
            let inner_h = known_h.map(|h| (h - pad.top - pad.bottom).max(0.0));

            let raw_children: Vec<&Value> = raw
                .get("children")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter(|c| c.get("enabled").and_then(Value::as_bool) != Some(false))
                        .collect()
                })
                .unwrap_or_default();

            let mut children = Vec::with_capacity(raw_children.len());

            if layout == "none" {
                let mut content_w = 0.0_f64;
                let mut content_h = 0.0_f64;
                for rc in &raw_children {
                    let cx = resolve_number(rc.get("x"), ctx, diagnostics).unwrap_or(0.0);
                    let cy = resolve_number(rc.get("y"), ctx, diagnostics).unwrap_or(0.0);
                    let mut child = layout_node(rc, ctx, inner_w, inner_h, effective_bg, diagnostics);
                    child.x = cx;
                    child.y = cy;
                    content_w = content_w.max(cx + child.w);
                    content_h = content_h.max(cy + child.h);
                    children.push(child);
                }
                let w = known_w.unwrap_or_else(|| match w_spec {
                    SizeSpec::Fit(Some(fb)) => fb.max(content_w + pad.left + pad.right),
                    _ => content_w + pad.left + pad.right,
                });
                let h = known_h.unwrap_or_else(|| match h_spec {
                    SizeSpec::Fit(Some(fb)) => fb.max(content_h + pad.top + pad.bottom),
                    _ => content_h + pad.top + pad.bottom,
                });
                return LaidOutNode {
                    id,
                    kind: "frame".into(),
                    x: 0.0,
                    y: 0.0,
                    w,
                    h,
                    opacity,
                    rotation,
                    clip,
                    serves_an_idea,
                    fills,
                    radii,
                    stroke,
                    shadows,
                    text: None,
                    geometry: None,
                    children,
                };
            }

            let is_vertical = layout == "vertical";

            // First pass: measure non-fill main-axis children to compute remaining space for fill_container children.
            let mut fill_count = 0usize;
            let mut fixed_main = 0.0_f64;
            let mut first_pass: Vec<Option<LaidOutNode>> = Vec::with_capacity(raw_children.len());

            for rc in &raw_children {
                let main_spec = if is_vertical {
                    parse_size(rc.get("height"), ctx, diagnostics)
                } else {
                    parse_size(rc.get("width"), ctx, diagnostics)
                };
                let has_no_width = match main_spec {
                    SizeSpec::Fixed(_) => false,
                    SizeSpec::Fill(_) => inner_w.is_none(),
                    SizeSpec::Fit(_) => true,
                };
                if !is_vertical && has_no_width && node_str(rc, "type") == Some("text") && node_str(rc, "textGrowth") == Some("fixed-width") {
                    diagnostics.push(format!(
                        "Text `{}` in row `{id}` wraps (`textGrowth: fixed-width`) but has no width to wrap to, so it can collapse to one letter per line; set `width: fit_content` and remove `textGrowth`.",
                        node_str(rc, "id").unwrap_or("text")
                    ));
                }
                if matches!(main_spec, SizeSpec::Fill(_)) {
                    fill_count += 1;
                    first_pass.push(None);
                } else {
                    let child = if is_vertical {
                        layout_node(rc, ctx, inner_w, None, effective_bg, diagnostics)
                    } else {
                        layout_node(rc, ctx, None, inner_h, effective_bg, diagnostics)
                    };
                    fixed_main += if is_vertical { child.h } else { child.w };
                    first_pass.push(Some(child));
                }
            }

            let total_gaps = if raw_children.len() > 1 {
                gap * (raw_children.len() - 1) as f64
            } else {
                0.0
            };
            let fill_share = if fill_count > 0 {
                let avail_main = if is_vertical { inner_h } else { inner_w };
                avail_main.map(|m| ((m - fixed_main - total_gaps) / fill_count as f64).max(0.0))
            } else {
                None
            };

            for (rc, slot) in raw_children.iter().zip(first_pass.into_iter()) {
                let child = match slot {
                    Some(c) => c,
                    None => {
                        if is_vertical {
                            layout_node(rc, ctx, inner_w, fill_share, effective_bg, diagnostics)
                        } else {
                            layout_node(rc, ctx, fill_share, inner_h, effective_bg, diagnostics)
                        }
                    }
                };
                children.push(child);
            }

            let sum_main: f64 = children.iter().map(|c| if is_vertical { c.h } else { c.w }).sum::<f64>() + total_gaps;
            let max_cross: f64 = children.iter().map(|c| if is_vertical { c.w } else { c.h }).fold(0.0_f64, f64::max);

            let w = known_w.unwrap_or_else(|| {
                let natural = (if is_vertical { max_cross } else { sum_main }) + pad.left + pad.right;
                match w_spec {
                    SizeSpec::Fit(Some(fb)) => fb.max(natural),
                    _ => natural,
                }
            });
            let h = known_h.unwrap_or_else(|| {
                let natural = (if is_vertical { sum_main } else { max_cross }) + pad.top + pad.bottom;
                match h_spec {
                    SizeSpec::Fit(Some(fb)) => fb.max(natural),
                    _ => natural,
                }
            });

            let final_inner_w = (w - pad.left - pad.right).max(0.0);
            let final_inner_h = (h - pad.top - pad.bottom).max(0.0);
            let final_main = if is_vertical { final_inner_h } else { final_inner_w };
            let final_cross = if is_vertical { final_inner_w } else { final_inner_h };

            let (mut cursor, step_gap) = match justify {
                "center" => (((final_main - sum_main).max(0.0)) / 2.0, gap),
                "end" => ((final_main - sum_main).max(0.0), gap),
                "space-between" | "space_between" if children.len() > 1 => {
                    let raw_sum: f64 = children.iter().map(|c| if is_vertical { c.h } else { c.w }).sum();
                    (0.0, ((final_main - raw_sum).max(0.0)) / (children.len() - 1) as f64)
                }
                _ => (0.0, gap),
            };

            for child in &mut children {
                let child_cross = if is_vertical { child.w } else { child.h };
                let cross_pos = match align {
                    "center" => (final_cross - child_cross) / 2.0,
                    "end" => final_cross - child_cross,
                    "stretch" => {
                        if is_vertical {
                            child.w = final_cross;
                        } else {
                            child.h = final_cross;
                        }
                        0.0
                    }
                    _ => 0.0,
                };
                if is_vertical {
                    child.x = pad.left + cross_pos;
                    child.y = pad.top + cursor;
                    cursor += child.h + step_gap;
                } else {
                    child.x = pad.left + cursor;
                    child.y = pad.top + cross_pos;
                    cursor += child.w + step_gap;
                }

                if child.w <= 0.0 || child.h <= 0.0 {
                    diagnostics.push(format!("Node `{}` has collapsed size ({:.0}x{:.0}).", child.id, child.w, child.h));
                } else if !clip && (child.x + child.w > w + 2.0 || child.y + child.h > h + 2.0) {
                    diagnostics.push(format!(
                        "Node `{}` ({:.0}x{:.0} at {:.0},{:.0}) overflows parent `{}` ({:.0}x{:.0}).",
                        child.id, child.w, child.h, child.x, child.y, id, w, h
                    ));
                }
            }

            // Snap optical SVG text-anchor for horizontal flex rows so right-aligned trailing prices
            // pin cleanly to the exact right edge and single centered button labels sit dead-center.
            if !is_vertical {
                if matches!(justify, "space-between" | "space_between" | "end") && children.len() > 1 {
                    if let Some(last) = children.last_mut() {
                        if last.kind == "text" {
                            if let Some(td) = last.text.as_mut() {
                                if td.lines.len() <= 1 && td.align == "left" {
                                    td.align = "right".to_string();
                                }
                            }
                        }
                    }
                } else if justify == "center" && children.len() == 1 {
                    if let Some(only) = children.first_mut() {
                        if only.kind == "text" {
                            if let Some(td) = only.text.as_mut() {
                                if td.lines.len() <= 1 && td.align == "left" {
                                    td.align = "center".to_string();
                                }
                            }
                        }
                    }
                }
            }

            LaidOutNode {
                id,
                kind: "frame".into(),
                x: 0.0,
                y: 0.0,
                w,
                h,
                opacity,
                rotation,
                clip,
                serves_an_idea,
                fills,
                radii,
                stroke,
                shadows,
                text: None,
                geometry: None,
                children,
            }
        }
    }
}

// -----------------------------------------------------------------------------
// SVG emission
// -----------------------------------------------------------------------------

fn emit_node_svg(
    node: &LaidOutNode,
    ox: f64,
    oy: f64,
    defs: &mut String,
    body: &mut String,
    id_counter: &mut usize,
) {
    let mut group_attrs = String::new();
    if (node.opacity - 1.0).abs() > 0.001 {
        let _ = write!(group_attrs, r#" opacity="{:.3}""#, node.opacity);
    }
    if node.rotation.abs() > 0.01 {
        let cx = ox + node.w / 2.0;
        let cy = oy + node.h / 2.0;
        let _ = write!(group_attrs, r#" transform="rotate({:.2} {cx:.1} {cy:.1})""#, node.rotation);
    }
    let outer_shadows: Vec<&ShadowSpec> = node.shadows.iter().filter(|s| !s.inner).collect();
    let inner_shadows: Vec<&ShadowSpec> = node.shadows.iter().filter(|s| s.inner).collect();

    if !outer_shadows.is_empty() {
        *id_counter += 1;
        let fid = format!("sh{}", *id_counter);
        let _ = write!(
            defs,
            r#"<filter id="{fid}" x="-50%" y="-50%" width="200%" height="200%">"#
        );
        let mut merge_nodes = String::new();
        for (idx, s) in outer_shadows.iter().enumerate() {
            let (hex, alpha) = split_hex_alpha(&s.color);
            let std_dev = (s.blur / 2.0).max(0.5);
            let alpha_src = if s.spread > 0.1 {
                let _ = write!(
                    defs,
                    r#"<feMorphology in="SourceAlpha" operator="dilate" radius="{:.2}" result="mor{idx}"/>"#,
                    s.spread
                );
                format!("mor{idx}")
            } else {
                "SourceAlpha".to_string()
            };
            let _ = write!(
                defs,
                r#"<feGaussianBlur in="{alpha_src}" stdDeviation="{std_dev:.2}" result="blur{idx}"/><feOffset in="blur{idx}" dx="{:.1}" dy="{:.1}" result="off{idx}"/><feFlood flood-color="{hex}" flood-opacity="{alpha:.3}" result="col{idx}"/><feComposite in="col{idx}" in2="off{idx}" operator="in" result="sh{idx}"/>"#,
                s.dx, s.dy
            );
            let _ = write!(merge_nodes, r#"<feMergeNode in="sh{idx}"/>"#);
        }
        let _ = writeln!(defs, r#"<feMerge>{merge_nodes}<feMergeNode in="SourceGraphic"/></feMerge></filter>"#);
        let _ = write!(group_attrs, r#" filter="url(#{fid})""#);
    }

    let opened_group = !group_attrs.is_empty();
    if opened_group {
        let _ = writeln!(body, "<g{group_attrs}>");
    }

    match node.kind.as_str() {
        "frame" | "rectangle" => {
            let shape_path = rounded_rect_path(ox, oy, node.w, node.h, node.radii);
            for fill in &node.fills {
                match fill {
                    ResolvedFill::Solid(raw) => {
                        let (hex, alpha) = split_hex_alpha(raw);
                        let _ = writeln!(
                            body,
                            r#"<path d="{shape_path}" fill="{hex}" fill-opacity="{alpha:.3}"/>"#
                        );
                    }
                    ResolvedFill::LinearGradient { angle_deg, stops } => {
                        let gid = emit_linear_gradient_def(*angle_deg, stops, defs, id_counter);
                        let _ = writeln!(body, r#"<path d="{shape_path}" fill="url(#{gid})"/>"#);
                    }
                    ResolvedFill::RadialGradient { cx, cy, r, stops } => {
                        let gid = emit_radial_gradient_def(*cx, *cy, *r, stops, defs, id_counter);
                        let _ = writeln!(body, r#"<path d="{shape_path}" fill="url(#{gid})"/>"#);
                    }
                    ResolvedFill::Image { data_uri: Some(uri), .. } => {
                        *id_counter += 1;
                        let cid = format!("imgcp{}", *id_counter);
                        let _ = writeln!(defs, r#"<clipPath id="{cid}"><path d="{shape_path}"/></clipPath>"#);
                        let _ = writeln!(
                            body,
                            r#"<g clip-path="url(#{cid})"><image x="{ox:.1}" y="{oy:.1}" width="{:.1}" height="{:.1}" href="{}" preserveAspectRatio="xMidYMid slice"/></g>"#,
                            node.w,
                            node.h,
                            escape_xml(uri)
                        );
                    }
                    ResolvedFill::Image { data_uri: None, .. } => {
                        let _ = writeln!(
                            body,
                            r##"<path d="{shape_path}" fill="#2A2927" fill-opacity="0.16"/>"##
                        );
                    }
                }
            }
            if !inner_shadows.is_empty() && node.w > 0.0 && node.h > 0.0 {
                *id_counter += 1;
                let clip_id = format!("incp{}", *id_counter);
                let _ = writeln!(defs, r#"<clipPath id="{clip_id}"><path d="{shape_path}"/></clipPath>"#);
                let _ = writeln!(body, r#"<g clip-path="url(#{clip_id})">"#);
                for s in &inner_shadows {
                    *id_counter += 1;
                    let fid = format!("ish{}", *id_counter);
                    let (hex, alpha) = split_hex_alpha(&s.color);
                    let std_dev = (s.blur / 2.0).max(0.5);
                    let pad = (s.blur * 2.0 + s.dx.abs() + s.dy.abs() + 24.0).max(32.0);
                    let _ = writeln!(
                        defs,
                        r#"<filter id="{fid}" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="{std_dev:.2}"/></filter>"#
                    );
                    let outer = format!(
                        "M {:.1} {:.1} H {:.1} V {:.1} H {:.1} Z ",
                        ox - pad,
                        oy - pad,
                        ox + node.w + pad,
                        oy + node.h + pad,
                        ox - pad
                    );
                    let inset_w = (node.w - s.spread * 2.0).max(0.5);
                    let inset_h = (node.h - s.spread * 2.0).max(0.5);
                    let inset_radii = node.radii.map(|rad| (rad - s.spread).max(0.0));
                    let cut_path = rounded_rect_path(ox + s.spread, oy + s.spread, inset_w, inset_h, inset_radii);
                    let _ = writeln!(
                        body,
                        r#"<path d="{outer}{cut_path}" fill-rule="evenodd" transform="translate({:.1},{:.1})" fill="{hex}" fill-opacity="{alpha:.3}" filter="url(#{fid})"/>"#,
                        s.dx, s.dy
                    );
                }
                let _ = writeln!(body, "</g>");
            }
            if let Some(stroke) = &node.stroke {
                emit_stroke_svg(body, ox, oy, node.w, node.h, node.radii, stroke);
            }
            if !node.children.is_empty() {
                if node.clip {
                    *id_counter += 1;
                    let cid = format!("cp{}", *id_counter);
                    let _ = writeln!(defs, r#"<clipPath id="{cid}"><path d="{shape_path}"/></clipPath>"#);
                    let _ = writeln!(body, r#"<g clip-path="url(#{cid})">"#);
                }
                for child in &node.children {
                    emit_node_svg(child, ox + child.x, oy + child.y, defs, body, id_counter);
                }
                if node.clip {
                    let _ = writeln!(body, "</g>");
                }
            }
        }
        "ellipse" => {
            let cx = ox + node.w / 2.0;
            let cy = oy + node.h / 2.0;
            let rx = (node.w / 2.0).max(0.5);
            let ry = (node.h / 2.0).max(0.5);
            let fill_attr = match node.fills.last() {
                Some(ResolvedFill::Solid(raw)) => {
                    let (hex, alpha) = split_hex_alpha(raw);
                    format!(r#"fill="{hex}" fill-opacity="{alpha:.3}""#)
                }
                Some(ResolvedFill::LinearGradient { angle_deg, stops }) => {
                    let gid = emit_linear_gradient_def(*angle_deg, stops, defs, id_counter);
                    format!(r#"fill="url(#{gid})""#)
                }
                Some(ResolvedFill::RadialGradient { cx, cy, r, stops }) => {
                    let gid = emit_radial_gradient_def(*cx, *cy, *r, stops, defs, id_counter);
                    format!(r#"fill="url(#{gid})""#)
                }
                _ => r#"fill="none" fill-opacity="0.000""#.to_string(),
            };
            let stroke_attr = match &node.stroke {
                Some(s) => {
                    let (sh, sa) = split_hex_alpha(&s.color);
                    format!(r#" stroke="{sh}" stroke-opacity="{sa:.3}" stroke-width="{:.2}""#, s.top)
                }
                None => String::new(),
            };
            let _ = writeln!(
                body,
                r#"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" {fill_attr}{stroke_attr}/>"#
            );
            if !inner_shadows.is_empty() && node.w > 0.0 && node.h > 0.0 {
                *id_counter += 1;
                let clip_id = format!("incp{}", *id_counter);
                let _ = writeln!(
                    defs,
                    r#"<clipPath id="{clip_id}"><ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}"/></clipPath>"#
                );
                let _ = writeln!(body, r#"<g clip-path="url(#{clip_id})">"#);
                for s in &inner_shadows {
                    *id_counter += 1;
                    let fid = format!("ish{}", *id_counter);
                    let (hex, alpha) = split_hex_alpha(&s.color);
                    let std_dev = (s.blur / 2.0).max(0.5);
                    let pad = (s.blur * 2.0 + s.dx.abs() + s.dy.abs() + 24.0).max(32.0);
                    let _ = writeln!(
                        defs,
                        r#"<filter id="{fid}" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="{std_dev:.2}"/></filter>"#
                    );
                    let irx = (rx - s.spread).max(0.5);
                    let iry = (ry - s.spread).max(0.5);
                    let outer = format!(
                        "M {:.1} {:.1} H {:.1} V {:.1} H {:.1} Z M {:.1} {:.1} A {irx:.1} {iry:.1} 0 1 0 {:.1} {:.1} A {irx:.1} {iry:.1} 0 1 0 {:.1} {:.1} Z",
                        ox - pad, oy - pad, ox + node.w + pad, oy + node.h + pad, ox - pad,
                        cx - irx, cy, cx + irx, cy, cx - irx, cy
                    );
                    let _ = writeln!(
                        body,
                        r#"<path d="{outer}" fill-rule="evenodd" transform="translate({:.1},{:.1})" fill="{hex}" fill-opacity="{alpha:.3}" filter="url(#{fid})"/>"#,
                        s.dx, s.dy
                    );
                }
                let _ = writeln!(body, "</g>");
            }
            if let Some(ResolvedFill::Image { data_uri: Some(uri), .. }) = node.fills.last() {
                *id_counter += 1;
                let cid = format!("imgcp{}", *id_counter);
                let _ = writeln!(
                    defs,
                    r#"<clipPath id="{cid}"><ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}"/></clipPath>"#
                );
                let _ = writeln!(
                    body,
                    r#"<g clip-path="url(#{cid})"><image x="{ox:.1}" y="{oy:.1}" width="{:.1}" height="{:.1}" href="{}" preserveAspectRatio="xMidYMid slice"/></g>"#,
                    node.w,
                    node.h,
                    escape_xml(uri)
                );
            }
        }
        "path" => {
            if let Some(d) = &node.geometry {
                let fill_attr = match node.fills.last() {
                    Some(ResolvedFill::Solid(raw)) => {
                        let (hex, alpha) = split_hex_alpha(raw);
                        format!(r#"fill="{hex}" fill-opacity="{alpha:.3}""#)
                    }
                    Some(ResolvedFill::LinearGradient { angle_deg, stops }) => {
                        let gid = emit_linear_gradient_def(*angle_deg, stops, defs, id_counter);
                        format!(r#"fill="url(#{gid})""#)
                    }
                    Some(ResolvedFill::RadialGradient { cx, cy, r, stops }) => {
                        let gid = emit_radial_gradient_def(*cx, *cy, *r, stops, defs, id_counter);
                        format!(r#"fill="url(#{gid})""#)
                    }
                    _ => r#"fill="none""#.to_string(),
                };
                let stroke_attr = match &node.stroke {
                    Some(s) => {
                        let (sh, sa) = split_hex_alpha(&s.color);
                        let cap = s.cap.as_deref().unwrap_or("round");
                        let join = s.join.as_deref().unwrap_or("round");
                        format!(
                            r#" stroke="{sh}" stroke-opacity="{sa:.3}" stroke-width="{:.2}" stroke-linecap="{cap}" stroke-linejoin="{join}""#,
                            s.top
                        )
                    }
                    None => String::new(),
                };
                // OpenPencil SVG paths are typically authored in a 24x24 icon box; translate to (ox, oy) and scale if needed.
                let scale_x = (node.w / 24.0).max(0.1);
                let scale_y = (node.h / 24.0).max(0.1);
                let _ = writeln!(
                    body,
                    r#"<g transform="translate({ox:.1},{oy:.1}) scale({scale_x:.3},{scale_y:.3})"><path d="{}" {fill_attr}{stroke_attr}/></g>"#,
                    escape_xml(d)
                );
            }
        }
        "text" => {
            if let Some(td) = &node.text {
                let (hex, alpha) = node
                    .fills
                    .last()
                    .and_then(ResolvedFill::solid_hex)
                    .map(split_hex_alpha)
                    .unwrap_or(("#111111".into(), 1.0));
                let (anchor, tx) = match td.align.as_str() {
                    "center" => ("middle", ox + node.w / 2.0),
                    "right" => ("end", ox + node.w),
                    _ => ("start", ox),
                };
                let ls_attr = if td.letter_spacing.abs() > 0.01 {
                    format!(r#" letter-spacing="{:.2}""#, td.letter_spacing)
                } else {
                    String::new()
                };
                let tab_attr = if td.tabular_nums {
                    r#" font-variant-numeric="tabular-nums""#
                } else {
                    ""
                };
                let clipped = td.overflow.as_deref() == Some("clip") && node.w > 0.0 && node.h > 0.0;
                if clipped {
                    *id_counter += 1;
                    let cid = format!("txtcp{}", *id_counter);
                    let _ = writeln!(
                        defs,
                        r#"<clipPath id="{cid}"><rect x="{ox:.1}" y="{oy:.1}" width="{:.1}" height="{:.1}"/></clipPath>"#,
                        node.w, node.h
                    );
                    let _ = writeln!(body, r#"<g clip-path="url(#{cid})">"#);
                }
                let half_leading = (td.line_height_px - td.font_size).max(0.0) / 2.0;
                let spare = (node.h - td.lines.len() as f64 * td.line_height_px).max(0.0);
                let drop = match td.vertical_align.as_str() {
                    "center" | "middle" => spare / 2.0,
                    "bottom" | "end" => spare,
                    _ => 0.0,
                };
                let baseline_offset = drop + half_leading + td.font_size * 0.80;
                for (i, line) in td.lines.iter().enumerate() {
                    let ty = oy + baseline_offset + (i as f64) * td.line_height_px;
                    let _ = writeln!(
                        body,
                        r#"<text x="{tx:.1}" y="{ty:.1}" font-family="{}" font-size="{:.1}" font-weight="{}" text-anchor="{anchor}" fill="{hex}" fill-opacity="{alpha:.3}"{ls_attr}{tab_attr}>{}</text>"#,
                        escape_xml(&td.font_family),
                        td.font_size,
                        td.font_weight,
                        escape_xml(line)
                    );
                }
                if clipped {
                    let _ = writeln!(body, "</g>");
                }
            }
        }
        _ => {}
    }

    if opened_group {
        let _ = writeln!(body, "</g>");
    }
}

fn emit_linear_gradient_def(
    angle_deg: f64,
    stops: &[(f64, String)],
    defs: &mut String,
    id_counter: &mut usize,
) -> String {
    *id_counter += 1;
    let gid = format!("lg{}", *id_counter);
    let rad = angle_deg.to_radians();
    let dx = rad.sin();
    let dy = -rad.cos();
    let x1 = (0.5 - dx * 0.5) * 100.0;
    let y1 = (0.5 - dy * 0.5) * 100.0;
    let x2 = (0.5 + dx * 0.5) * 100.0;
    let y2 = (0.5 + dy * 0.5) * 100.0;
    let _ = write!(
        defs,
        r#"<linearGradient id="{gid}" x1="{x1:.1}%" y1="{y1:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">"#
    );
    for (pos, raw_color) in stops {
        let (hex, alpha) = split_hex_alpha(raw_color);
        let _ = write!(
            defs,
            r#"<stop offset="{:.1}%" stop-color="{hex}" stop-opacity="{alpha:.3}"/>"#,
            pos * 100.0
        );
    }
    let _ = writeln!(defs, "</linearGradient>");
    gid
}

fn emit_radial_gradient_def(
    cx: f64,
    cy: f64,
    r: f64,
    stops: &[(f64, String)],
    defs: &mut String,
    id_counter: &mut usize,
) -> String {
    *id_counter += 1;
    let gid = format!("rg{}", *id_counter);
    let _ = write!(
        defs,
        r#"<radialGradient id="{gid}" cx="{:.1}%" cy="{:.1}%" r="{:.1}%">"#,
        cx * 100.0,
        cy * 100.0,
        r * 100.0
    );
    for (pos, raw_color) in stops {
        let (hex, alpha) = split_hex_alpha(raw_color);
        let _ = write!(
            defs,
            r#"<stop offset="{:.1}%" stop-color="{hex}" stop-opacity="{alpha:.3}"/>"#,
            pos * 100.0
        );
    }
    let _ = writeln!(defs, "</radialGradient>");
    gid
}

fn emit_stroke_svg(body: &mut String, x: f64, y: f64, w: f64, h: f64, radii: [f64; 4], stroke: &StrokeSpec) {
    let (hex, alpha) = split_hex_alpha(&stroke.color);
    if stroke.uniform {
        let inset = match stroke.align.as_str() {
            "inside" => stroke.top / 2.0,
            "outside" => -stroke.top / 2.0,
            _ => 0.0,
        };
        let sx = x + inset;
        let sy = y + inset;
        let sw = (w - inset * 2.0).max(0.0);
        let sh = (h - inset * 2.0).max(0.0);
        let sr = radii.map(|r| (r - inset).max(0.0));
        let path = rounded_rect_path(sx, sy, sw, sh, sr);
        let _ = writeln!(
            body,
            r#"<path d="{path}" fill="none" stroke="{hex}" stroke-opacity="{alpha:.3}" stroke-width="{:.2}"/>"#,
            stroke.top
        );
    } else {
        if stroke.top > 0.0 {
            let _ = writeln!(body, r#"<line x1="{x:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{hex}" stroke-opacity="{alpha:.3}" stroke-width="{:.2}"/>"#, y + stroke.top / 2.0, x + w, y + stroke.top / 2.0, stroke.top);
        }
        if stroke.bottom > 0.0 {
            let _ = writeln!(body, r#"<line x1="{x:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{hex}" stroke-opacity="{alpha:.3}" stroke-width="{:.2}"/>"#, y + h - stroke.bottom / 2.0, x + w, y + h - stroke.bottom / 2.0, stroke.bottom);
        }
        if stroke.left > 0.0 {
            let _ = writeln!(body, r#"<line x1="{:.2}" y1="{y:.2}" x2="{:.2}" y2="{:.2}" stroke="{hex}" stroke-opacity="{alpha:.3}" stroke-width="{:.2}"/>"#, x + stroke.left / 2.0, x + stroke.left / 2.0, y + h, stroke.left);
        }
        if stroke.right > 0.0 {
            let _ = writeln!(body, r#"<line x1="{:.2}" y1="{y:.2}" x2="{:.2}" y2="{:.2}" stroke="{hex}" stroke-opacity="{alpha:.3}" stroke-width="{:.2}"/>"#, x + w - stroke.right / 2.0, x + w - stroke.right / 2.0, y + h, stroke.right);
        }
    }
}

fn rounded_rect_path(x: f64, y: f64, w: f64, h: f64, radii: [f64; 4]) -> String {
    let max_r = (w / 2.0).min(h / 2.0).max(0.0);
    let [tl, tr, br, bl] = radii.map(|r| r.clamp(0.0, max_r));
    let mut d = String::with_capacity(128);
    let _ = write!(d, "M {:.2} {:.2} H {:.2}", x + tl, y, x + w - tr);
    if tr > 0.05 {
        let _ = write!(d, " A {tr:.2} {tr:.2} 0 0 1 {:.2} {:.2}", x + w, y + tr);
    }
    let _ = write!(d, " V {:.2}", y + h - br);
    if br > 0.05 {
        let _ = write!(d, " A {br:.2} {br:.2} 0 0 1 {:.2} {:.2}", x + w - br, y + h);
    }
    let _ = write!(d, " H {:.2}", x + bl);
    if bl > 0.05 {
        let _ = write!(d, " A {bl:.2} {bl:.2} 0 0 1 {:.2} {:.2}", x, y + h - bl);
    }
    let _ = write!(d, " V {:.2}", y + tl);
    if tl > 0.05 {
        let _ = write!(d, " A {tl:.2} {tl:.2} 0 0 1 {:.2} {:.2}", x + tl, y);
    }
    d.push_str(" Z");
    d
}

// -----------------------------------------------------------------------------
// Text & color utilities
// -----------------------------------------------------------------------------

fn map_font_family(name: Option<&str>) -> String {
    let Some(raw) = name.map(str::trim).filter(|s| !s.is_empty()) else {
        return "Inter, DejaVu Sans, sans-serif".to_string();
    };
    let lower = raw.to_ascii_lowercase();
    if lower.contains("mono") || lower.contains("code") || lower.contains("jetbrains") || lower.contains("fira") {
        format!("{raw}, IBM Plex Mono, DejaVu Sans Mono, monospace")
    } else if lower.contains("serif")
        || lower.contains("fraunces")
        || lower.contains("playfair")
        || lower.contains("georgia")
        || lower.contains("lora")
        || lower.contains("merriweather")
        || lower.contains("garamond")
        || lower.contains("newsreader")
        || lower.contains("instrument serif")
    {
        format!("{raw}, EB Garamond, DejaVu Serif, serif")
    } else {
        format!("{raw}, Inter, DejaVu Sans, sans-serif")
    }
}

fn parse_font_weight(val: Option<&Value>) -> u16 {
    match val {
        Some(Value::Number(n)) => n.as_u64().unwrap_or(400).clamp(100, 900) as u16,
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "thin" => 100,
            "extralight" => 200,
            "light" => 300,
            "normal" | "regular" => 400,
            "medium" => 500,
            "semibold" | "semi-bold" => 600,
            "bold" => 700,
            "extrabold" | "extra-bold" => 800,
            "black" => 900,
            other => other.parse::<u16>().unwrap_or(400).clamp(100, 900),
        },
        _ => 400,
    }
}

fn estimate_char_width(font_size: f64, font_weight: u16, font_family: &str) -> f64 {
    let base = if font_family.contains("monospace") {
        0.60
    } else if font_weight >= 600 {
        0.58
    } else {
        0.55
    };
    font_size * base
}

fn measure_text_width(
    text: &str,
    font_family: &str,
    font_size: f64,
    font_weight: u16,
    letter_spacing: f64,
    tabular_nums: bool,
    fontdb: &usvg::fontdb::Database,
) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let names: Vec<String> = font_family
        .split(',')
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut families: Vec<usvg::fontdb::Family<'_>> = Vec::with_capacity(names.len() + 1);
    for name in &names {
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "serif" => families.push(usvg::fontdb::Family::Serif),
            "sans-serif" => families.push(usvg::fontdb::Family::SansSerif),
            "monospace" => families.push(usvg::fontdb::Family::Monospace),
            _ => families.push(usvg::fontdb::Family::Name(name.as_str())),
        }
    }
    if families.is_empty() {
        families.push(usvg::fontdb::Family::SansSerif);
    }
    let query = usvg::fontdb::Query {
        families: &families,
        weight: usvg::fontdb::Weight(font_weight),
        stretch: usvg::fontdb::Stretch::Normal,
        style: usvg::fontdb::Style::Normal,
    };

    let char_count = text.chars().count();
    let tracking = (char_count.saturating_sub(1) as f64) * letter_spacing;

    if let Some(face_id) = fontdb.query(&query) {
        if let Some(Some(width)) = fontdb.with_face_data(face_id, |data, face_index| {
            let face = ttf_parser::Face::parse(data, face_index).ok()?;
            let upem = f64::from(face.units_per_em());
            if upem <= 0.0 {
                return None;
            }
            let scale = font_size / upem;
            let fallback_adv = (upem * 0.55) as u16;
            let tabular_digit_adv = if tabular_nums {
                ('0'..='9')
                    .filter_map(|d| face.glyph_index(d).and_then(|g| face.glyph_hor_advance(g)))
                    .max()
            } else {
                None
            };
            let mut sum = 0.0_f64;
            for ch in text.chars() {
                let adv = if tabular_nums && ch.is_ascii_digit() {
                    tabular_digit_adv.unwrap_or(fallback_adv)
                } else {
                    face.glyph_index(ch)
                        .and_then(|gid| face.glyph_hor_advance(gid))
                        .unwrap_or(fallback_adv)
                };
                sum += f64::from(adv) * scale;
            }
            Some((sum + tracking).max(0.0))
        }) {
            return width;
        }
    }

    let fallback_char = estimate_char_width(font_size, font_weight, font_family);
    ((char_count as f64) * fallback_char + tracking).max(0.0)
}

fn wrap_text_measured<F>(text: &str, max_width: f64, measure: &F) -> Vec<String>
where
    F: Fn(&str) -> f64,
{
    let mut lines = Vec::new();
    for para in text.split('\n') {
        if para.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in para.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else {
                let candidate = format!("{current} {word}");
                if measure(&candidate) <= max_width {
                    current = candidate;
                } else {
                    lines.push(current);
                    current = word.to_string();
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    lines
}

fn truncate_with_ellipsis<F>(line: &str, max_width: f64, measure: &F) -> String
where
    F: Fn(&str) -> f64,
{
    let trimmed = line.trim_end();
    let with_ellipsis = format!("{trimmed}…");
    if measure(&with_ellipsis) <= max_width {
        return with_ellipsis;
    }
    let mut chars: Vec<char> = trimmed.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect();
        let candidate = format!("{}…", candidate.trim_end());
        if measure(&candidate) <= max_width {
            return candidate;
        }
    }
    "…".to_string()
}

fn split_hex_alpha(color: &str) -> (String, f64) {
    let c = color.trim();
    if let Some(hex) = c.strip_prefix('#') {
        if hex.len() == 8 {
            if let Ok(a) = u8::from_str_radix(&hex[6..8], 16) {
                return (format!("#{}", &hex[0..6]), f64::from(a) / 255.0);
            }
        } else if hex.len() == 4 {
            let chars: Vec<char> = hex.chars().collect();
            if let Ok(a) = u8::from_str_radix(&format!("{}{}", chars[3], chars[3]), 16) {
                return (format!("#{}{}{}", chars[0], chars[1], chars[2]), f64::from(a) / 255.0);
            }
        }
    }
    (c.to_string(), 1.0)
}

fn rects_overlap(ax: f64, ay: f64, aw: f64, ah: f64, bx: f64, by: f64, bw: f64, bh: f64) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

// -----------------------------------------------------------------------------
// Automated taste & anti-slop diagnostics
// -----------------------------------------------------------------------------

fn parse_rgb_alpha(color: &str) -> Option<([f64; 3], f64)> {
    let (hex, alpha) = split_hex_alpha(color);
    let h = hex.strip_prefix('#')?;
    let (r, g, b) = match h.len() {
        6 => (
            u8::from_str_radix(&h[0..2], 16).ok()?,
            u8::from_str_radix(&h[2..4], 16).ok()?,
            u8::from_str_radix(&h[4..6], 16).ok()?,
        ),
        3 => {
            let cs: Vec<char> = h.chars().collect();
            (
                u8::from_str_radix(&format!("{}{}", cs[0], cs[0]), 16).ok()?,
                u8::from_str_radix(&format!("{}{}", cs[1], cs[1]), 16).ok()?,
                u8::from_str_radix(&format!("{}{}", cs[2], cs[2]), 16).ok()?,
            )
        }
        _ => return None,
    };
    Some(([f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0], alpha))
}

fn blend_rgb(fg: [f64; 3], alpha: f64, bg: [f64; 3]) -> [f64; 3] {
    let a = alpha.clamp(0.0, 1.0);
    [
        fg[0] * a + bg[0] * (1.0 - a),
        fg[1] * a + bg[1] * (1.0 - a),
        fg[2] * a + bg[2] * (1.0 - a),
    ]
}

fn relative_luminance(rgb: [f64; 3]) -> f64 {
    fn channel(c: f64) -> f64 {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

fn contrast_ratio(a: [f64; 3], b: [f64; 3]) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

pub(crate) const DEFAULT_PURPLES: &[&str] = &["#6366f1", "#4f46e5", "#8b5cf6"];

pub(crate) fn variable_colours(variable: &Value) -> Vec<String> {
    let value = variable.get("value").unwrap_or(&Value::Null);
    let per_theme = value.as_array().into_iter().flatten().filter_map(|entry| entry.get("value"));
    per_theme.chain([value]).filter_map(Value::as_str).filter_map(canonical_hex6).collect()
}

pub(crate) fn canonical_hex6(color: &str) -> Option<String> {
    let (hex, _) = split_hex_alpha(color);
    let h = hex.strip_prefix('#')?;
    if h.len() == 6 {
        Some(format!("#{}", h.to_ascii_lowercase()))
    } else if h.len() == 3 {
        let cs: Vec<char> = h.chars().collect();
        Some(
            format!("#{}{}{}{}{}{}", cs[0], cs[0], cs[1], cs[1], cs[2], cs[2]).to_ascii_lowercase(),
        )
    } else {
        None
    }
}

fn rgb_chroma_hsl(rgb: [f64; 3]) -> (f64, f64, f64) {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let chroma = max - min;
    let light = (max + min) / 2.0;
    let sat = if chroma <= 1e-6 || light <= 0.0 || light >= 1.0 {
        0.0
    } else {
        chroma / (1.0 - (2.0 * light - 1.0).abs())
    };
    (chroma, sat, light)
}

struct ScreenTasteStats<'a> {
    font_sizes: Vec<f64>,
    total_frames: usize,
    stroked_frames: usize,
    nested_stroked_pairs: Vec<(String, String)>,
    low_contrast_texts: Vec<String>,
    slop_color_nodes: Vec<String>,
    neon_nodes: Vec<String>,
    root_tinted_surface: Option<String>,
    tinted_surface_nodes: Vec<String>,
    accent_fill_nodes: usize,
    accent_fill_area: f64,
    dark_screen_light_leaks: Vec<String>,
    photo_placeholders: usize,
    real_images: usize,
    chosen_colours: &'a HashSet<String>,
}

pub(crate) const MISSING_PHOTOS: &str = "Taste (imagery)";

fn is_photo_placeholder(text: &str) -> bool {
    const LABEL_WORDS: usize = 3;
    let text = text.to_lowercase();
    let (lead, rest) = text.split_once(char::is_whitespace).unwrap_or((&text, ""));
    let rest = rest.trim_start();
    let names_a_picture = rest.is_empty() || rest.starts_with(['·', '-']);
    match lead {
        "photo" => names_a_picture,
        "foto" | "gambar" | "ilustrasi" => names_a_picture || rest.split_whitespace().count() <= LABEL_WORDS,
        _ => false,
    }
}

fn walk_taste(
    node: &LaidOutNode,
    parent_bg: [f64; 3],
    parent_stroked_id: Option<&str>,
    is_root: bool,
    root_is_dark: bool,
    stats: &mut ScreenTasteStats,
) {
    let mut effective_bg = parent_bg;
    let has_image_or_grad = node
        .fills
        .iter()
        .any(|f| !matches!(f, ResolvedFill::Solid(_)));

    for fill in &node.fills {
        match fill {
            ResolvedFill::Solid(raw) => {
                if let Some((rgb, raw_alpha)) = parse_rgb_alpha(raw) {
                    let alpha = raw_alpha * node.opacity;
                    let (chroma, sat, light) = rgb_chroma_hsl(rgb);

                    if !is_root
                        && relative_luminance(parent_bg) < 0.15
                        && alpha >= 0.7
                        && sat >= 0.78
                        && light >= 0.48
                        && chroma >= 0.55
                        && stats.neon_nodes.len() < 3
                    {
                        stats.neon_nodes.push(format!("`{}` (`{raw}`)", node.id));
                    }

                    if !has_image_or_grad
                        && node.kind != "text"
                        && alpha >= 0.7
                        && (is_root || (node.w >= 160.0 && node.h >= 80.0))
                    {
                        let is_warm_paper =
                            rgb[0] >= rgb[1] && rgb[1] >= rgb[2] && chroma < 0.14;
                        let light_tinted = light >= 0.65
                            && !is_warm_paper
                            && (chroma >= 0.09 || (sat >= 0.45 && chroma >= 0.06));
                        let dark_tinted = light <= 0.22 && sat >= 0.35 && chroma >= 0.05;
                        if light_tinted || dark_tinted {
                            if is_root {
                                if stats.root_tinted_surface.is_none() {
                                    stats.root_tinted_surface = Some(raw.clone());
                                }
                            } else if stats.tinted_surface_nodes.len() < 3 {
                                stats
                                    .tinted_surface_nodes
                                    .push(format!("`{}` (`{raw}`)", node.id));
                            }
                        }
                    }

                    if !is_root
                        && node.kind != "text"
                        && alpha >= 0.8
                        && chroma >= 0.25
                        && node.w >= 24.0
                        && node.h >= 24.0
                    {
                        stats.accent_fill_nodes += 1;
                        stats.accent_fill_area += node.w * node.h;
                    }

                    if root_is_dark
                        && !is_root
                        && node.kind != "text"
                        && !has_image_or_grad
                        && alpha >= 0.85
                        && node.w >= 48.0
                        && node.h >= 24.0
                        && relative_luminance(rgb) > 0.85
                        && stats.dark_screen_light_leaks.len() < 3
                    {
                        stats
                            .dark_screen_light_leaks
                            .push(format!("`{}` (`{raw}`)", node.id));
                    }

                    if node.kind != "text" {
                        effective_bg = blend_rgb(rgb, alpha, effective_bg);
                    }
                }
                if let Some(hex6) = canonical_hex6(raw) {
                    const DEAD_GREYS: &[&str] = &["#cccccc", "#d1d5db", "#e5e7eb", "#9ca3af"];
                    let is_divider = node.w <= 3.0 || node.h <= 3.0;
                    if DEFAULT_PURPLES.contains(&hex6.as_str()) {
                        if !node.serves_an_idea && !stats.chosen_colours.contains(&hex6) && stats.slop_color_nodes.len() < 3 {
                            stats.slop_color_nodes.push(format!(
                                "`{}` uses default AI-slop indigo/violet `{hex6}`",
                                node.id
                            ));
                        }
                    } else if node.kind != "text"
                        && !is_divider
                        && DEAD_GREYS.contains(&hex6.as_str())
                        && stats.slop_color_nodes.len() < 3
                    {
                        stats.slop_color_nodes.push(format!(
                            "`{}` uses dead neutral grey `{hex6}` (tint it toward the palette hue)",
                            node.id
                        ));
                    }
                }
            }
            ResolvedFill::LinearGradient { stops, .. }
            | ResolvedFill::RadialGradient { stops, .. } => {
                if let Some((_, first_hex)) = stops.first() {
                    if let Some((rgb, alpha)) = parse_rgb_alpha(first_hex) {
                        effective_bg = blend_rgb(rgb, alpha * node.opacity, effective_bg);
                    }
                }
            }
            ResolvedFill::Image { .. } => {
                stats.real_images += 1;
            }
        }
    }

    let is_uniform_stroked_frame = !is_root
        && node.kind == "frame"
        && node.stroke.as_ref().is_some_and(|s| s.uniform && s.top >= 0.5);

    if !is_root && node.kind == "frame" {
        stats.total_frames += 1;
        if is_uniform_stroked_frame {
            stats.stroked_frames += 1;
            if let Some(pid) = parent_stroked_id {
                if stats.nested_stroked_pairs.len() < 3 {
                    stats.nested_stroked_pairs.push((pid.to_string(), node.id.clone()));
                }
            }
        }
    }

    if let Some(td) = &node.text {
        let joined = td.lines.join(" ");
        let trimmed = joined.trim();
        if !trimmed.is_empty() {
            stats.font_sizes.push(td.font_size);
            if is_photo_placeholder(trimmed) {
                stats.photo_placeholders += 1;
            }
            if !has_image_or_grad {
                let text_hex = node
                    .fills
                    .last()
                    .and_then(ResolvedFill::solid_hex)
                    .unwrap_or("#111111");
                if let Some((fg_rgb, fg_alpha)) = parse_rgb_alpha(text_hex) {
                    let composited_fg = blend_rgb(fg_rgb, fg_alpha * node.opacity, effective_bg);
                    let ratio = contrast_ratio(composited_fg, effective_bg);
                    let is_large = td.font_size >= 24.0 || (td.font_size >= 18.66 && td.font_weight >= 700);
                    let min_ratio = if is_large { 3.0 } else { 4.5 };
                    if ratio < min_ratio && stats.low_contrast_texts.len() < 3 {
                        stats.low_contrast_texts.push(format!(
                            "`{}` ({:.1}:1, needs ≥{min_ratio:.1}:1)",
                            node.id, ratio
                        ));
                    }
                }
            }
        }
    } else if node.kind == "path" && node.geometry.is_some() && node.w <= 48.0 && node.h <= 48.0 {
        if let Some(stroke) = &node.stroke {
            if let Some((fg_rgb, fg_alpha)) = parse_rgb_alpha(&stroke.color) {
                let composited_fg = blend_rgb(fg_rgb, fg_alpha * node.opacity, effective_bg);
                let ratio = contrast_ratio(composited_fg, effective_bg);
                if ratio < 3.0 && stats.low_contrast_texts.len() < 3 {
                    stats.low_contrast_texts.push(format!(
                        "`{}` icon ({:.1}:1, needs ≥3.0:1)",
                        node.id, ratio
                    ));
                }
            }
        }
    }

    let next_stroked_parent = if is_uniform_stroked_frame {
        Some(node.id.as_str())
    } else {
        parent_stroked_id
    };

    for child in &node.children {
        walk_taste(child, effective_bg, next_stroked_parent, false, root_is_dark, stats);
    }
}

fn is_design_system(id: &str, name: &str) -> bool {
    let id = id.to_ascii_lowercase();
    ["design-system", "design_system", "tokens"].iter().any(|word| id.contains(word)) || name.to_ascii_lowercase().contains("design system")
}

fn audit_taste_diagnostics(screens: &[LaidOutScreen], reference_mode: bool, diagnostics: &mut Vec<String>) {
    for screen in screens {
        let is_ds = is_design_system(&screen.id, &screen.name);
        let may_use_strong_colour = reference_mode || screen.node.serves_an_idea;

        let default_bg = if screen.theme == "dark" {
            [0.09, 0.09, 0.11]
        } else {
            [1.0, 1.0, 1.0]
        };

        let root_lum = screen
            .node
            .fills
            .first()
            .and_then(ResolvedFill::solid_hex)
            .and_then(parse_rgb_alpha)
            .map(|(rgb, _)| relative_luminance(rgb))
            .unwrap_or_else(|| if screen.theme == "dark" { 0.01 } else { 1.0 });
        let root_is_dark = root_lum < 0.15;

        let mut stats = ScreenTasteStats {
            font_sizes: Vec::new(),
            total_frames: 0,
            stroked_frames: 0,
            nested_stroked_pairs: Vec::new(),
            low_contrast_texts: Vec::new(),
            slop_color_nodes: Vec::new(),
            neon_nodes: Vec::new(),
            root_tinted_surface: None,
            tinted_surface_nodes: Vec::new(),
            accent_fill_nodes: 0,
            accent_fill_area: 0.0,
            dark_screen_light_leaks: Vec::new(),
            photo_placeholders: 0,
            real_images: 0,
            chosen_colours: &screen.chosen_colours,
        };

        walk_taste(&screen.node, default_bg, None, true, root_is_dark, &mut stats);

        if !stats.low_contrast_texts.is_empty() {
            diagnostics.push(format!(
                "Taste (contrast) on `{}`: low WCAG contrast on {} — darken/lighten text or surface.",
                screen.id,
                stats.low_contrast_texts.join(", ")
            ));
        }

        if !is_ds && stats.font_sizes.len() >= 3 {
            let mut sorted = stats.font_sizes.clone();
            sorted.sort_by(|a, b| a.total_cmp(b));
            let median = sorted[sorted.len() / 2].max(1.0);
            let max_sz = *sorted.last().unwrap_or(&median);
            if max_sz / median < 2.0 {
                diagnostics.push(format!(
                    "Taste (type hierarchy) on `{}`: display-to-body ratio is only {:.2}x (max {:.0}px vs median {:.0}px) — push the hero/title to ≥2.2x body size.",
                    screen.id,
                    max_sz / median,
                    max_sz,
                    median
                ));
            }
        }

        if !is_ds && !stats.nested_stroked_pairs.is_empty() {
            let pairs = stats
                .nested_stroked_pairs
                .iter()
                .map(|(p, c)| format!("`{c}` inside `{p}`"))
                .collect::<Vec<_>>()
                .join(", ");
            diagnostics.push(format!(
                "Taste (nested borders) on `{}`: stroked frame nested inside stroked frame ({pairs}) — use tonal background contrast or spacing instead of cards-in-cards.",
                screen.id
            ));
        }

        if !is_ds
            && stats.stroked_frames >= 5
            && (stats.stroked_frames as f64 / stats.total_frames.max(1) as f64) > 0.45
        {
            diagnostics.push(format!(
                "Taste (border soup) on `{}`: {}/{} frames have uniform borders — remove most borders and separate sections with whitespace and subtle tonal shifts (or `{{\"bottom\": 1}}` hairlines).",
                screen.id, stats.stroked_frames, stats.total_frames
            ));
        }

        if !may_use_strong_colour && !stats.neon_nodes.is_empty() {
            diagnostics.push(format!(
                "Taste (neon) on `{}`: high-saturation neon on dark background ({}) — use clean neutral dark grounds (#09090B–#18181B) and a restrained accent.",
                screen.id,
                stats.neon_nodes.join(", ")
            ));
        }

        if !may_use_strong_colour && !is_ds && (stats.root_tinted_surface.is_some() || stats.tinted_surface_nodes.len() >= 3) {
            let mut places = Vec::new();
            if let Some(hex) = &stats.root_tinted_surface {
                places.push(format!("root canvas (`{hex}`)"));
            }
            places.extend(stats.tinted_surface_nodes.iter().cloned());
            diagnostics.push(format!(
                "Taste (surface neutrality) on `{}`: overly tinted chrome surfaces ({}) — keep 90–95% of app surfaces clean neutral white/grey (light) or neutral charcoal (dark).",
                screen.id,
                places.join(", ")
            ));
        }

        let screen_area = (screen.node.w * screen.node.h).max(1.0);
        if !is_ds
            && !screen.node.serves_an_idea
            && (stats.accent_fill_nodes >= 6
                || (stats.accent_fill_nodes >= 4 && stats.accent_fill_area / screen_area > 0.15))
        {
            diagnostics.push(format!(
                "Taste (accent overuse) on `{}`: {} filled accent elements ({:.0}% of screen area) — reserve the accent fill for the single primary CTA and use neutral ink contrast for tabs and pills.",
                screen.id,
                stats.accent_fill_nodes,
                (stats.accent_fill_area / screen_area) * 100.0
            ));
        }

        if !is_ds && stats.dark_screen_light_leaks.len() >= 2 {
            diagnostics.push(format!(
                "Taste (theme mismatch) on `{}`: hardcoded bright light fills inside a dark frame ({}) — bind every card, pill, and badge to themed `$color-*` tokens so themes never mix.",
                screen.id,
                stats.dark_screen_light_leaks.join(", ")
            ));
        }

        for msg in stats.slop_color_nodes {
            diagnostics.push(format!("Taste (palette) on `{}`: {msg}.", screen.id));
        }

        if !is_ds && stats.photo_placeholders >= 2 && stats.real_images == 0 {
            diagnostics.push(format!(
                "{MISSING_PHOTOS} on `{}`: {} `Photo · ...` text placeholders and 0 real images — generate 1–2 bespoke visuals with `generate_image` and apply them via `{{\"type\":\"image\",\"src\":\"_images/...\"}}`.",
                screen.id, stats.photo_placeholders
            ));
        }

        if !is_ds {
            let mut caps = LayoutGuardCaps::default();
            let mut raised_fabs: Vec<(String, String, f64, f64, f64, f64)> = Vec::new();
            let mut screen_texts: Vec<(String, String, f64, f64, f64, f64)> = Vec::new();
            walk_layout_guardrails(
                &screen.node,
                &screen.id,
                0.0,
                0.0,
                diagnostics,
                &mut caps,
                &mut raised_fabs,
                &mut screen_texts,
            );
            for (fab_id, bar_id, fx, fy, fw, fh) in &raised_fabs {
                for (txt_id, parent_id, tx, ty, tw, th) in &screen_texts {
                    if caps.collisions >= 3 || parent_id == bar_id {
                        continue;
                    }
                    let ow = (fx + fw).min(tx + tw) - fx.max(*tx);
                    let oh = (fy + fh).min(ty + th) - fy.max(*ty);
                    if ow > 4.0 && oh > 4.0 {
                        caps.collisions += 1;
                        diagnostics.push(format!(
                            "Layout (collision) on `{}`: raised control `{}` overlaps `{}` by {:.0}x{:.0}px — add >= 24px bottom clearance above the tab bar or keep the button flush.",
                            screen.id, fab_id, txt_id, ow, oh
                        ));
                    }
                }
            }
        }
    }
}

const EMPTY_SHARE_OF_SCREEN: f64 = 0.35;
const TALLEST_CARD_SHARE_OF_SCREEN: f64 = 0.6;
const NARROWEST_CARD: f64 = 120.0;
const EMPTY_SHARE_OF_CARD: f64 = 0.45;
const EMPTY_CARD_SPACE: f64 = 120.0;
const STRETCHED_CARDS_NAMED: usize = 3;

struct EmptySpace {
    above: f64,
    below: f64,
}

impl EmptySpace {
    fn sinks_to_the_bottom(&self, at_least: f64) -> bool {
        self.below >= at_least && self.below > self.above * 2.0
    }
}

fn is_visible_content(node: &LaidOutNode) -> bool {
    node.children.is_empty() && (node.kind != "frame" || !node.fills.is_empty())
        || node.fills.iter().any(|fill| matches!(fill, ResolvedFill::Image { .. }))
}

fn content_span(node: &LaidOutNode, top: f64) -> Option<(f64, f64)> {
    if is_visible_content(node) {
        return Some((top, top + node.h));
    }
    node.children.iter().filter_map(|child| content_span(child, top + child.y)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

fn empty_space(node: &LaidOutNode) -> Option<EmptySpace> {
    content_span(node, 0.0).map(|(top, bottom)| EmptySpace { above: top.max(0.0), below: node.h - bottom })
}

fn stretched_cards(node: &LaidOutNode, tallest: f64, found: &mut Vec<String>) {
    for child in &node.children {
        let is_card = child.kind == "frame"
            && (!child.fills.is_empty() || child.stroke.is_some())
            && child.w >= NARROWEST_CARD
            && child.h <= tallest
            && contains_text_node(child);
        let enough_to_notice = EMPTY_CARD_SPACE.max(child.h * EMPTY_SHARE_OF_CARD);
        match empty_space(child).filter(|space| is_card && space.sinks_to_the_bottom(enough_to_notice)) {
            Some(space) => found.push(format!("`{}` ({:.0}px tall, {:.0}px of it empty)", child.id, child.h, space.below)),
            None => stretched_cards(child, tallest, found),
        }
    }
}

fn balance_of(screen: &LaidOutScreen) -> Vec<String> {
    let mut problems = Vec::new();
    let height = screen.node.h;
    if let Some(space) = empty_space(&screen.node).filter(|space| space.sinks_to_the_bottom(height * EMPTY_SHARE_OF_SCREEN)) {
        problems.push(format!(
            "Layout (balance) on `{}`: the bottom {:.0}px of {height:.0}px are empty — add the next real section or give the content more room; never leave the screen half finished.",
            screen.id, space.below
        ));
    }
    let mut stretched = Vec::new();
    stretched_cards(&screen.node, height * TALLEST_CARD_SHARE_OF_SCREEN, &mut stretched);
    if !stretched.is_empty() {
        stretched.truncate(STRETCHED_CARDS_NAMED);
        problems.push(format!(
            "Layout (balance) on `{}`: stretched cards {} — let them hug their content or fill them with something useful.",
            screen.id,
            stretched.join(", ")
        ));
    }
    problems
}

#[derive(Default)]
struct LayoutGuardCaps {
    collisions: usize,
    clipped: usize,
    alignment: usize,
}

fn contains_text_node(node: &LaidOutNode) -> bool {
    node.kind == "text" || node.children.iter().any(contains_text_node)
}

#[allow(clippy::too_many_arguments)]
fn walk_layout_guardrails(
    node: &LaidOutNode,
    screen_id: &str,
    abs_x: f64,
    abs_y: f64,
    diagnostics: &mut Vec<String>,
    caps: &mut LayoutGuardCaps,
    raised_fabs: &mut Vec<(String, String, f64, f64, f64, f64)>,
    screen_texts: &mut Vec<(String, String, f64, f64, f64, f64)>,
) {
    // 1. Sibling text-vs-text collisions within the same parent.
    let children = &node.children;
    for i in 0..children.len() {
        let a = &children[i];
        if a.kind == "text" && a.w > 0.0 && a.h > 0.0 {
            screen_texts.push((a.id.clone(), node.id.clone(), abs_x + a.x, abs_y + a.y, a.w, a.h));
        }
        if a.y < -4.0 && a.w >= 32.0 && a.w <= 96.0 && a.h >= 32.0 && a.h <= 96.0 {
            raised_fabs.push((a.id.clone(), node.id.clone(), abs_x + a.x, abs_y + a.y, a.w, a.h));
        }
        if a.kind != "text" || caps.collisions >= 3 {
            continue;
        }
        for b in &children[(i + 1)..] {
            if b.kind != "text" || caps.collisions >= 3 {
                continue;
            }
            let ow = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
            let oh = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            if ow > 4.0 && oh > 4.0 {
                caps.collisions += 1;
                diagnostics.push(format!(
                    "Layout (collision) on `{}`: `{}` overlaps `{}` by {:.0}x{:.0}px — give wrapped text `height: \"fit_content\"` and increase gap/clearance.",
                    screen_id, a.id, b.id, ow, oh
                ));
            }
        }
    }

    // 2. Clipped content inside `clip: true` frames (catches sliced bottom list rows and overflowing text).
    if node.clip && node.kind == "frame" && node.w > 0.0 && node.h > 0.0 {
        for c in children {
            if caps.clipped >= 3 {
                break;
            }
            let is_decorative = matches!(c.kind.as_str(), "rectangle" | "ellipse" | "path")
                || c.fills.iter().any(|f| matches!(f, ResolvedFill::Image { .. }));
            if is_decorative || !contains_text_node(c) {
                continue;
            }
            let text_has_intentional_overflow = c
                .text
                .as_ref()
                .and_then(|td| td.overflow.as_deref())
                .is_some_and(|ov| ov == "ellipsis" || ov == "clip");
            if text_has_intentional_overflow {
                continue;
            }
            let starts_inside = c.x < node.w - 2.0 && c.y < node.h - 2.0;
            let over_bottom = (c.y + c.h) - node.h;
            let over_right = (c.x + c.w) - node.w;
            if starts_inside && (over_bottom > 6.0 || over_right > 6.0) {
                caps.clipped += 1;
                diagnostics.push(format!(
                    "Layout (clipped) on `{}`: `{}` is clipped by `{}` ({:.0}x{:.0}) — tighten spacing, reduce item count, or give the container more room.",
                    screen_id, c.id, node.id, node.w, node.h
                ));
            }
        }
    }

    // 3. Top-aligned single-line label inside filled/bordered fixed-height pills/buttons (`alignItems: "center"` missing).
    let has_surface = !node.fills.is_empty() || node.stroke.is_some();
    let is_vertical_stack =
        children.len() >= 2 && (children[1].y - children[0].y).abs() >= 8.0;
    if node.kind == "frame"
        && has_surface
        && !is_vertical_stack
        && caps.alignment < 3
        && (26.0..=52.0).contains(&node.h)
        && node.w > 0.0
        && node.w <= 280.0
        && !children.is_empty()
        && children.len() <= 2
    {
        for c in children {
            if let Some(td) = &c.text {
                if td.lines.len() == 1 && c.y <= 4.0 && (node.h - c.h) >= 12.0 {
                    caps.alignment += 1;
                    diagnostics.push(format!(
                        "Layout (alignment) on `{}`: button/pill `{}` label `{}` is stuck to the top edge — add `\"alignItems\": \"center\"` so labels sit vertically centered.",
                        screen_id, node.id, c.id
                    ));
                    break;
                }
            }
        }
    }

    for c in children {
        walk_layout_guardrails(
            c,
            screen_id,
            abs_x + c.x,
            abs_y + c.y,
            diagnostics,
            caps,
            raised_fabs,
            screen_texts,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_pen() -> String {
        json!({
            "version": "1.0",
            "themes": { "theme": ["light", "dark"] },
            "variables": {
                "color-background": { "type": "color", "value": [{ "value": "#F7F4EE" }, { "value": "#141311", "theme": { "theme": "dark" } }] },
                "color-foreground": { "type": "color", "value": [{ "value": "#1C1917" }, { "value": "#F5F5F4", "theme": { "theme": "dark" } }] },
                "color-primary": { "type": "color", "value": "#1F6F5C" },
                "color-card": { "type": "color", "value": "#FFFFFF" },
                "color-border": { "type": "color", "value": "#E5E0D8" },
                "radius-md": { "type": "number", "value": 12 },
                "font-heading": { "type": "string", "value": "Fraunces" },
                "font-body": { "type": "string", "value": "Instrument Sans" }
            },
            "children": [
                {
                    "type": "frame",
                    "id": "design-system",
                    "name": "Design System",
                    "x": 0,
                    "y": 0,
                    "width": 400,
                    "height": "fit_content",
                    "layout": "vertical",
                    "gap": 16,
                    "padding": 24,
                    "fill": "$color-background",
                    "theme": { "theme": "light" },
                    "children": [
                        {
                            "type": "frame",
                            "id": "button-primary",
                            "reusable": true,
                            "layout": "horizontal",
                            "padding": [12, 20],
                            "fill": "$color-primary",
                            "cornerRadius": "$radius-md",
                            "children": [
                                { "type": "text", "id": "button-label", "content": "Order now", "fontFamily": "$font-body", "fontSize": 15, "fontWeight": 600, "fill": "#FFFFFF" }
                            ]
                        }
                    ]
                },
                {
                    "type": "frame",
                    "id": "menu-phone",
                    "name": "Menu — Phone",
                    "x": 520,
                    "y": 0,
                    "width": 390,
                    "height": "fit_content",
                    "layout": "vertical",
                    "gap": 20,
                    "padding": [24, 20],
                    "fill": "$color-background",
                    "theme": { "theme": "light" },
                    "children": [
                        { "type": "text", "id": "menu-title", "content": "Roti hari ini", "fontFamily": "$font-heading", "fontSize": 28, "fontWeight": 600, "fill": "$color-foreground" },
                        {
                            "type": "frame",
                            "id": "menu-card",
                            "width": "fill_container",
                            "layout": "horizontal",
                            "gap": 12,
                            "padding": 12,
                            "fill": "$color-card",
                            "cornerRadius": "$radius-md",
                            "stroke": { "align": "inside", "thickness": 1, "fill": "$color-border" },
                            "children": [
                                { "type": "rectangle", "id": "menu-photo", "width": 64, "height": 64, "cornerRadius": 8, "fill": "#D9C7A7" },
                                { "type": "ref", "id": "menu-cta", "ref": "button-primary", "descendants": { "button-label": { "content": "Add" } } }
                            ]
                        }
                    ]
                }
            ]
        })
        .to_string()
    }

    #[test]
    fn renders_overview_screen_and_individual_element_to_valid_png() {
        let pen = sample_pen();
        let files = [("canvas.pen", pen.as_str())];

        let overview = render_pen_screenshot(&files, None, None).unwrap();
        assert_eq!(overview.target_kind, "overview");
        assert_eq!(overview.screens.len(), 2);
        let bytes = base64::engine::general_purpose::STANDARD.decode(&overview.png_base64).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let screen = render_pen_screenshot(&files, Some("menu-phone"), Some("dark")).unwrap();
        assert_eq!(screen.target_kind, "screen");
        assert_eq!(screen.theme, "dark");
        assert!(screen.width > 0 && screen.height > 0);

        let element = render_pen_screenshot(&files, Some("menu-card"), None).unwrap();
        assert_eq!(element.target_kind, "element");
        assert!(element.elements.iter().any(|e| e.id == "menu-cta"));
    }

    #[test]
    fn reports_diagnostics_for_overlapping_screens_and_unknown_tokens() {
        let pen = json!({
            "version": "1.0",
            "children": [
                { "type": "frame", "id": "a", "x": 0, "y": 0, "width": 300, "height": 300, "fill": "$missing-token" },
                { "type": "frame", "id": "b", "x": 100, "y": 0, "width": 300, "height": 300 }
            ]
        })
        .to_string();
        let shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], None, None).unwrap();
        assert!(shot.diagnostics.iter().any(|d| d.contains("Unresolved color token")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("overlap")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("has no `fill`")));
    }

    #[test]
    fn renders_linear_gradients_and_embedded_image_fills() {
        // 1x1 red PNG as a data URI.
        let tiny_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let mut images = HashMap::new();
        images.insert("_images/hero.png".to_string(), tiny_png.to_string());

        let pen = json!({
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "hero-screen",
                    "name": "Hero",
                    "x": 0,
                    "y": 0,
                    "width": 640,
                    "height": 420,
                    "layout": "vertical",
                    "padding": 32,
                    "gap": 20,
                    "fill": {
                        "type": "linear",
                        "angle": 160,
                        "stops": [
                            { "offset": 0, "color": "#111318" },
                            { "offset": 1, "color": "#1E2430" }
                        ]
                    },
                    "children": [
                        {
                            "type": "rectangle",
                            "id": "hero-photo",
                            "width": "fill_container",
                            "height": 220,
                            "cornerRadius": 16,
                            "fill": { "type": "image", "src": "_images/hero.png" }
                        },
                        {
                            "type": "text",
                            "id": "hero-title",
                            "content": "Quiet craft",
                            "fontSize": 40,
                            "fontWeight": 600,
                            "fill": "#F5F3EF"
                        }
                    ]
                }
            ]
        })
        .to_string();

        let shot = render_pen_screenshot_with_images(&[("canvas.pen", pen.as_str())], Some("hero-screen"), None, &images)
            .unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(&shot.png_base64).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        let decoded = tiny_skia::Pixmap::decode_png(&bytes).expect("valid rendered PNG");
        // The 1x1 test PNG is RGBA(255, 0, 0, 127) blended over dark #111318-#1E2430 (red <= 30),
        // producing blended red pixels ~135 while background/text never have red > 100 with green/blue < 40.
        let red_pixels = decoded
            .pixels()
            .iter()
            .filter(|p| p.red() > 100 && p.green() < 40 && p.blue() < 40)
            .count();
        assert!(
            red_pixels > 1000,
            "expected resvg raster-images to render the embedded red PNG fill, found only {red_pixels} red pixels"
        );
        assert!(!shot.diagnostics.iter().any(|d| d.contains("could not be loaded")));
    }

    #[test]
    fn flags_slop_taste_diagnostics() {
        let pen = json!({
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "slop-home",
                    "name": "Home",
                    "x": 0,
                    "y": 0,
                    "width": 400,
                    "height": 600,
                    "layout": "vertical",
                    "padding": 20,
                    "gap": 12,
                    "fill": "#FFFFFF",
                    "children": [
                        { "type": "text", "id": "t1", "content": "Dashboard", "fontSize": 18, "fill": "#D4D4D4" },
                        { "type": "text", "id": "t2", "content": "Photo · Coffee cup", "fontSize": 14, "fill": "#111111" },
                        { "type": "text", "id": "t3", "content": "Photo · Interior", "fontSize": 14, "fill": "#111111" },
                        {
                            "type": "frame",
                            "id": "outer-card",
                            "width": "fill_container",
                            "height": 120,
                            "fill": "#E5E7EB",
                            "stroke": { "thickness": 1, "fill": "#CBD5E1" },
                            "children": [
                                {
                                    "type": "frame",
                                    "id": "inner-card",
                                    "width": 120,
                                    "height": 40,
                                    "fill": "#6366F1",
                                    "stroke": { "thickness": 1, "fill": "#4F46E5" }
                                }
                            ]
                        }
                    ]
                }
            ]
        })
        .to_string();

        let shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("slop-home"), None).unwrap();
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (contrast)")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (type hierarchy)")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (nested borders)")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (palette)") && d.contains("#6366f1")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (palette)") && d.contains("#e5e7eb")));
        assert!(shot.diagnostics.iter().any(|d| d.contains("Taste (imagery)")));
    }

    #[test]
    fn flags_neon_tinted_chrome_accent_spam_and_theme_mismatch() {
        let pen = json!({
            "version": "1.0",
            "themes": { "theme": ["light", "dark"] },
            "children": [
                {
                    "type": "frame",
                    "id": "swamp-dark-pos",
                    "name": "Dark POS",
                    "x": 0,
                    "y": 0,
                    "width": 1000,
                    "height": 640,
                    "layout": "vertical",
                    "padding": 24,
                    "gap": 12,
                    "theme": { "theme": "dark" },
                    "fill": "#0B1A13",
                    "children": [
                        { "type": "text", "id": "pos-h1", "content": "Kasir", "fontSize": 36, "fontWeight": 700, "fill": "#F3F6FA" },
                        {
                            "type": "frame",
                            "id": "neon-cta",
                            "width": 220,
                            "height": 48,
                            "fill": "#2CE89A",
                            "children": [
                                { "type": "text", "id": "neon-cta-lbl", "content": "Bayar", "fontSize": 15, "fontWeight": 600, "fill": "#062016" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "pill-row",
                            "width": 900,
                            "height": 56,
                            "layout": "horizontal",
                            "gap": 10,
                            "children": [
                                { "type": "frame", "id": "p1", "width": 120, "height": 40, "fill": "#0D7A5F" },
                                { "type": "frame", "id": "p2", "width": 120, "height": 40, "fill": "#0D7A5F" },
                                { "type": "frame", "id": "p3", "width": 120, "height": 40, "fill": "#0D7A5F" },
                                { "type": "frame", "id": "p4", "width": 120, "height": 40, "fill": "#0D7A5F" },
                                { "type": "frame", "id": "p5", "width": 120, "height": 40, "fill": "#0D7A5F" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "light-leak-card",
                            "width": 320,
                            "height": 48,
                            "fill": "#FFFFFF",
                            "children": [
                                { "type": "text", "id": "ll-txt", "content": "Leaked white card", "fontSize": 14, "fill": "#111111" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "pink-leak-alert",
                            "width": 320,
                            "height": 48,
                            "fill": "#FEF2F2",
                            "children": [
                                { "type": "text", "id": "pl-txt", "content": "Leaked pink box", "fontSize": 14, "fill": "#7F1D1D" }
                            ]
                        }
                    ]
                },
                {
                    "type": "frame",
                    "id": "mint-light-pos",
                    "name": "Mint POS",
                    "x": 1120,
                    "y": 0,
                    "width": 800,
                    "height": 500,
                    "layout": "vertical",
                    "padding": 24,
                    "theme": { "theme": "light" },
                    "fill": "#DCFCE7",
                    "children": [
                        { "type": "text", "id": "mint-h1", "content": "Menu", "fontSize": 32, "fill": "#14532D" }
                    ]
                }
            ]
        })
        .to_string();

        let dark_shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("swamp-dark-pos"), None).unwrap();
        assert!(dark_shot.diagnostics.iter().any(|d| d.contains("Taste (neon)")), "{:?}", dark_shot.diagnostics);
        assert!(dark_shot.diagnostics.iter().any(|d| d.contains("Taste (surface neutrality)")), "{:?}", dark_shot.diagnostics);
        assert!(dark_shot.diagnostics.iter().any(|d| d.contains("Taste (accent overuse)")), "{:?}", dark_shot.diagnostics);
        assert!(dark_shot.diagnostics.iter().any(|d| d.contains("Taste (theme mismatch)")), "{:?}", dark_shot.diagnostics);

        let light_shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("mint-light-pos"), None).unwrap();
        assert!(light_shot.diagnostics.iter().any(|d| d.contains("Taste (surface neutrality)")), "{:?}", light_shot.diagnostics);
    }

    fn balance_problems(screen: Value) -> Vec<String> {
        let pen = json!({"version": "1.0", "children": [screen]}).to_string();
        render_pen_screenshot(&[("canvas.pen", &pen)], None, None).unwrap().balance
    }

    fn booking_screen(justify: &str, rows: usize) -> Value {
        let rows: Vec<Value> = (0..rows)
            .map(|n| json!({"type": "text", "id": format!("row-{n}"), "content": "Budi Santoso, 26 Jul 2026", "fontSize": 16, "fill": "#18181B"}))
            .collect();
        json!({
            "type": "frame", "id": "booking", "name": "Booking", "x": 0, "y": 0, "width": 390, "height": 844,
            "layout": "vertical", "gap": 24, "padding": 24, "justifyContent": justify, "fill": "#FFFFFF", "children": rows
        })
    }

    #[test]
    fn a_screen_that_stops_halfway_is_called_half_empty() {
        let found = balance_problems(booking_screen("start", 5));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`booking`") && found[0].contains("empty"), "{}", found[0]);
    }

    #[test]
    fn a_full_screen_and_a_centred_one_are_not_half_empty() {
        assert_eq!(balance_problems(booking_screen("start", 18)), Vec::<String>::new());
        assert_eq!(balance_problems(booking_screen("center", 3)), Vec::<String>::new());
    }

    fn row_of_cards(short_card_height: Value) -> Value {
        let card = |id: &str, height: Value, lines: usize| {
            let lines: Vec<Value> = (0..lines)
                .map(|n| json!({"type": "text", "id": format!("{id}-{n}"), "content": "Rp 249.000", "fontSize": 16, "fill": "#18181B"}))
                .collect();
            json!({"type": "frame", "id": id, "width": "fill_container", "height": height, "layout": "vertical", "gap": 16, "padding": 20, "fill": "#F4F4F5", "children": lines})
        };
        let filler: Vec<Value> =
            (0..8).map(|n| json!({"type": "text", "id": format!("below-{n}"), "content": "Pesanan hari ini", "fontSize": 16, "fill": "#18181B"})).collect();
        let mut children = vec![json!({
            "type": "frame", "id": "cards", "width": "fill_container", "layout": "horizontal", "gap": 16,
            "children": [card("tall", json!(360), 9), card("short", short_card_height, 2)]
        })];
        children.extend(filler);
        json!({
            "type": "frame", "id": "home", "name": "Home", "x": 0, "y": 0, "width": 1280, "height": 900,
            "layout": "vertical", "gap": 32, "padding": 40, "fill": "#FFFFFF", "children": children
        })
    }

    #[test]
    fn a_card_much_taller_than_what_it_holds_is_called_stretched() {
        let found = balance_problems(row_of_cards(json!(360)));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`short`") && found[0].contains("stretched"), "{}", found[0]);
        assert_eq!(balance_problems(row_of_cards(json!("fit_content"))), Vec::<String>::new());
    }

    #[test]
    fn clean_neutral_app_screens_pass_taste_diagnostics() {
        let pen = r##"{
            "version": "1.0",
            "themes": { "theme": ["light", "dark"] },
            "children": [
                {
                    "type": "frame",
                    "id": "clean-light-pos",
                    "name": "Clean Light POS",
                    "x": 0,
                    "y": 0,
                    "width": 1200,
                    "height": 680,
                    "layout": "horizontal",
                    "padding": 24,
                    "gap": 24,
                    "theme": { "theme": "light" },
                    "fill": "#FFFFFF",
                    "children": [
                        {
                            "type": "frame",
                            "id": "pos-catalog",
                            "width": "fill_container",
                            "height": "fill_container",
                            "layout": "vertical",
                            "gap": 16,
                            "fill": "#F8F9FA",
                            "padding": 20,
                            "children": [
                                { "type": "text", "id": "pos-title", "content": "Kahwa Counter", "fontSize": 32, "fontWeight": 600, "fill": "#18181B" },
                                {
                                    "type": "frame",
                                    "id": "row-1",
                                    "width": "fill_container",
                                    "height": 52,
                                    "layout": "horizontal",
                                    "justifyContent": "space-between",
                                    "alignItems": "center",
                                    "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "#E4E4E7" },
                                    "children": [
                                        { "type": "text", "id": "item-1", "content": "Kopi Susu Arena", "fontSize": 14, "fill": "#18181B" },
                                        { "type": "text", "id": "price-1", "content": "Rp 28.000", "fontSize": 14, "fill": "#52525B" }
                                    ]
                                },
                                {
                                    "type": "frame",
                                    "id": "row-2",
                                    "width": "fill_container",
                                    "height": 52,
                                    "layout": "horizontal",
                                    "justifyContent": "space-between",
                                    "alignItems": "center",
                                    "stroke": { "align": "inside", "thickness": { "bottom": 1 }, "fill": "#E4E4E7" },
                                    "children": [
                                        { "type": "text", "id": "item-2", "content": "Matcha Latte", "fontSize": 14, "fill": "#18181B" },
                                        { "type": "text", "id": "price-2", "content": "Rp 34.000", "fontSize": 14, "fill": "#52525B" }
                                    ]
                                }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "pos-ticket",
                            "width": 340,
                            "height": "fill_container",
                            "layout": "vertical",
                            "justifyContent": "space-between",
                            "padding": 20,
                            "fill": "#F4F4F5",
                            "children": [
                                { "type": "text", "id": "ticket-total", "content": "Rp 114.000", "fontSize": 32, "fontWeight": 600, "fill": "#18181B" },
                                {
                                    "type": "frame",
                                    "id": "pay-btn",
                                    "width": "fill_container",
                                    "height": 48,
                                    "cornerRadius": 10,
                                    "fill": "#0F766E",
                                    "layout": "horizontal",
                                    "justifyContent": "center",
                                    "alignItems": "center",
                                    "children": [
                                        { "type": "text", "id": "pay-txt", "content": "Charge Rp 114.000", "fontSize": 15, "fontWeight": 600, "fill": "#FFFFFF" }
                                    ]
                                }
                            ]
                        }
                    ]
                },
                {
                    "type": "frame",
                    "id": "clean-dark-app",
                    "name": "Clean Dark App",
                    "x": 1320,
                    "y": 0,
                    "width": 900,
                    "height": 600,
                    "layout": "vertical",
                    "padding": 28,
                    "gap": 20,
                    "theme": { "theme": "dark" },
                    "fill": "#09090B",
                    "children": [
                        { "type": "text", "id": "dark-h1", "content": "Daily Close", "fontSize": 36, "fontWeight": 600, "fill": "#F4F4F5" },
                        {
                            "type": "frame",
                            "id": "dark-panel",
                            "width": "fill_container",
                            "height": 180,
                            "layout": "vertical",
                            "padding": 20,
                            "gap": 10,
                            "fill": "#18181B",
                            "children": [
                                { "type": "text", "id": "dark-sub", "content": "Net Revenue", "fontSize": 14, "fill": "#A1A1AA" },
                                { "type": "text", "id": "dark-val", "content": "Rp 4.820.000", "fontSize": 28, "fill": "#F4F4F5" },
                                { "type": "text", "id": "dark-meta", "content": "42 settled orders today", "fontSize": 14, "fill": "#A1A1AA" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "dark-cta",
                            "width": 200,
                            "height": 44,
                            "cornerRadius": 8,
                            "fill": "#10B981",
                            "layout": "horizontal",
                            "justifyContent": "center",
                            "alignItems": "center",
                            "children": [
                                { "type": "text", "id": "dark-cta-lbl", "content": "Close Shift", "fontSize": 14, "fontWeight": 600, "fill": "#052E24" }
                            ]
                        }
                    ]
                },
                {
                    "type": "frame",
                    "id": "clean-warm-editorial",
                    "name": "Warm Editorial Roastery",
                    "x": 2340,
                    "y": 0,
                    "width": 900,
                    "height": 600,
                    "layout": "vertical",
                    "padding": 28,
                    "gap": 20,
                    "theme": { "theme": "light" },
                    "fill": "#F7F1E7",
                    "children": [
                        { "type": "text", "id": "ed-h1", "content": "Senja Roastery", "fontSize": 40, "fontWeight": 600, "fill": "#221A14" },
                        {
                            "type": "frame",
                            "id": "ed-card",
                            "width": "fill_container",
                            "height": 160,
                            "layout": "vertical",
                            "padding": 20,
                            "gap": 8,
                            "fill": "#EFE6D8",
                            "children": [
                                { "type": "text", "id": "ed-sub", "content": "Gayo Lues, Aceh", "fontSize": 16, "fontWeight": 600, "fill": "#221A14" },
                                { "type": "text", "id": "ed-body", "content": "Disangrai tiap Kamis di Kemang.", "fontSize": 14, "fill": "#5C4D40" }
                            ]
                        }
                    ]
                }
            ]
        }"##;

        for target in ["clean-light-pos", "clean-dark-app", "clean-warm-editorial"] {
            let shot = render_pen_screenshot(&[("canvas.pen", pen)], Some(target), None).unwrap();
            let taste_warnings: Vec<_> = shot.diagnostics.iter().filter(|d| d.starts_with("Taste (")).collect();
            assert!(taste_warnings.is_empty(), "{target} unexpected taste diagnostics: {taste_warnings:?}");
        }
    }

    #[test]
    fn renders_lucide_icons_radial_gradients_multi_and_inner_shadows() {
        let pen = r##"{
            "version": "1.0",
            "variables": {
                "color-foreground": { "type": "color", "value": "#111827" }
            },
            "children": [
                {
                    "type": "frame",
                    "id": "primitives-screen",
                    "name": "Primitives",
                    "x": 0,
                    "y": 0,
                    "width": 600,
                    "height": 400,
                    "layout": "vertical",
                    "gap": 16,
                    "padding": 24,
                    "fill": {
                        "type": "radial",
                        "cx": 0.5,
                        "cy": 0.3,
                        "r": 0.75,
                        "stops": [
                            { "offset": 0, "color": "#FFFFFF" },
                            { "offset": 1, "color": "#EDE9E2" }
                        ]
                    },
                    "children": [
                        {
                            "type": "frame",
                            "id": "elevated-card",
                            "width": 260,
                            "height": 88,
                            "padding": 16,
                            "gap": 12,
                            "layout": "horizontal",
                            "alignItems": "center",
                            "cornerRadius": 12,
                            "fill": "#FAF8F5",
                            "effect": [
                                { "type": "shadow", "color": "#0000001A", "offset": { "x": 0, "y": 4 }, "blur": 12 },
                                { "type": "shadow", "color": "#0000000F", "offset": { "x": 0, "y": 14 }, "blur": 28 },
                                { "type": "shadow", "shadowType": "inner", "color": "#FFFFFF80", "offset": { "x": 0, "y": 1 }, "blur": 2 }
                            ],
                            "children": [
                                { "type": "icon", "id": "ico-arrow", "icon": "arrow-right", "width": 20, "height": 20, "fill": "$color-foreground" },
                                { "type": "icon_font", "id": "ico-bag", "iconFontName": "shopping-bag", "width": 20, "height": 20 }
                            ]
                        }
                    ]
                }
            ]
        }"##;

        let shot = render_pen_screenshot(&[("canvas.pen", pen)], Some("primitives-screen"), None).unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(&shot.png_base64).unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
        assert!(
            !shot.diagnostics.iter().any(|d| d.contains("icon_font")),
            "matched Lucide icon_font should not emit fallback warning: {:?}",
            shot.diagnostics
        );

        let doc = MergedPen::parse(&[("canvas.pen", pen)]).unwrap();
        let db = crate::fonts::FontCache::global().current_db();
        let empty = HashMap::new();
        let ctx = ResolveCtx { vars: &doc.variables, components: &doc.components, theme: "light", images: &empty, fontdb: db.as_ref() };
        let mut diag = Vec::new();
        let node = layout_node(&doc.children[0], &ctx, None, None, None, &mut diag);
        let screen = LaidOutScreen { id: "primitives-screen".into(), name: "Primitives".into(), x: 0.0, y: 0.0, theme: "light".into(), chosen_colours: HashSet::new(), node };
        let (svg, _, _, _, _, _, _) = render_screen_svg(&screen);
        assert!(svg.contains("<radialGradient"), "expected <radialGradient> in {svg}");
        assert!(svg.contains("<feMerge>"), "expected <feMerge> for multi-layer shadows in {svg}");
        assert!(svg.contains(r#"fill-rule="evenodd""#), "expected evenodd inner shadow path in {svg}");
    }

    #[test]
    fn measures_glyph_widths_via_fontdb_and_applies_ellipsis_and_tabular_nums() {
        let db = crate::fonts::FontCache::global().current_db();
        let w_i = measure_text_width("iiiiii", "DejaVu Sans, sans-serif", 20.0, 400, 0.0, false, &db);
        let w_m = measure_text_width("MMMMMM", "DejaVu Sans, sans-serif", 20.0, 400, 0.0, false, &db);
        assert!(w_i < w_m, "expected narrow 'iiiiii' ({w_i}) < wide 'MMMMMM' ({w_m})");

        let pen = r##"{
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "type-screen",
                    "name": "Typography",
                    "x": 0,
                    "y": 0,
                    "width": 400,
                    "height": 200,
                    "layout": "vertical",
                    "padding": 24,
                    "gap": 12,
                    "fill": "#FAF8F5",
                    "children": [
                        {
                            "type": "text",
                            "id": "ellipsis-lbl",
                            "width": 140,
                            "textGrowth": "fixed-width",
                            "textOverflow": "ellipsis",
                            "maxLines": 1,
                            "content": "Single line headline that definitely exceeds 140 pixels",
                            "fontSize": 16,
                            "fill": "#111827"
                        },
                        {
                            "type": "text",
                            "id": "tabular-val",
                            "content": "Rp 124.800",
                            "fontSize": 22,
                            "fontWeight": 600,
                            "tabularNums": true,
                            "fill": "#111827"
                        }
                    ]
                }
            ]
        }"##;

        let doc = MergedPen::parse(&[("canvas.pen", pen)]).unwrap();
        let empty = HashMap::new();
        let ctx = ResolveCtx { vars: &doc.variables, components: &doc.components, theme: "light", images: &empty, fontdb: db.as_ref() };
        let mut diag = Vec::new();
        let node = layout_node(&doc.children[0], &ctx, None, None, None, &mut diag);
        let ellipsis_node = node.children[0].text.as_ref().unwrap();
        assert_eq!(ellipsis_node.lines.len(), 1);
        assert!(ellipsis_node.lines[0].ends_with('…'), "expected ellipsis in {:?}", ellipsis_node.lines);
        let screen = LaidOutScreen { id: "type-screen".into(), name: "Typography".into(), x: 0.0, y: 0.0, theme: "light".into(), chosen_colours: HashSet::new(), node };
        let (svg, _, _, _, _, _, _) = render_screen_svg(&screen);
        assert!(svg.contains(r#"font-variant-numeric="tabular-nums""#), "expected tabular-nums in {svg}");
    }

    #[test]
    fn renders_multi_page_pdf_for_pen_screens_and_single_target() {
        let pen = r##"{
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "home",
                    "name": "Home",
                    "x": 0,
                    "y": 0,
                    "width": 200,
                    "height": 320,
                    "fill": "#FAF8F5",
                    "children": [
                        { "type": "text", "id": "h1", "x": 16, "y": 24, "content": "Hello", "fontSize": 20, "fill": "#111827" }
                    ]
                },
                {
                    "type": "frame",
                    "id": "detail",
                    "name": "Detail",
                    "x": 360,
                    "y": 0,
                    "width": 200,
                    "height": 320,
                    "fill": "#FFFFFF",
                    "children": [
                        { "type": "text", "id": "d1", "x": 16, "y": 24, "content": "Details", "fontSize": 20, "fill": "#111827" }
                    ]
                }
            ]
        }"##;
        let db = crate::fonts::FontCache::global().current_db();
        let empty = HashMap::new();
        let all_pdf = render_pen_pdf_with_assets(&[("canvas.pen", pen)], None, Some("light"), &empty, Arc::clone(&db)).unwrap();
        let all_text = String::from_utf8_lossy(&all_pdf);
        assert!(all_pdf.starts_with(b"%PDF-1.4\n"), "expected %PDF-1.4 header");
        assert!(all_text.contains("/Count 2"), "expected 2 pages in multi-screen PDF");
        assert!(all_text.ends_with("%%EOF\n"), "expected PDF %%EOF trailer");

        let single_pdf = render_pen_pdf_with_assets(&[("canvas.pen", pen)], Some("detail"), Some("light"), &empty, Arc::clone(&db)).unwrap();
        let single_text = String::from_utf8_lossy(&single_pdf);
        assert!(single_text.contains("/Count 1"), "expected 1 page when targeting a single screen");

        let missing = render_pen_pdf_with_assets(&[("canvas.pen", pen)], Some("nonexistent"), None, &empty, db).unwrap_err();
        assert!(missing.contains("no screen or element `nonexistent`"), "{missing}");
    }

    #[test]
    fn flags_text_collision_clipped_content_and_top_aligned_pills() {
        let pen = json!({
            "version": "1.0",
            "themes": { "theme": ["light"] },
            "children": [
                {
                    "type": "frame",
                    "id": "broken-mobile",
                    "name": "Broken Mobile",
                    "x": 0,
                    "y": 0,
                    "width": 390,
                    "height": 220,
                    "clip": true,
                    "layout": "none",
                    "theme": { "theme": "light" },
                    "fill": "#FFFFFF",
                    "children": [
                        {
                            "type": "text",
                            "id": "promo-title",
                            "x": 16,
                            "y": 16,
                            "width": 120,
                            "height": 40,
                            "content": "Cashback 20% Weekend",
                            "textGrowth": "fixed-width",
                            "fontSize": 16,
                            "fontWeight": 700,
                            "fill": "#111827"
                        },
                        {
                            "type": "text",
                            "id": "promo-sub",
                            "x": 16,
                            "y": 28,
                            "width": 200,
                            "content": "Coffee shops, until 31 Jul",
                            "textGrowth": "fixed-width",
                            "fontSize": 13,
                            "fill": "#4B5563"
                        },
                        {
                            "type": "frame",
                            "id": "filter-pill",
                            "x": 16,
                            "y": 84,
                            "width": 110,
                            "height": 40,
                            "cornerRadius": 20,
                            "fill": "#111827",
                            "layout": "horizontal",
                            "padding": [0, 12],
                            "children": [
                                {
                                    "type": "text",
                                    "id": "pill-lbl",
                                    "content": "Semua (6)",
                                    "fontSize": 13,
                                    "fontWeight": 600,
                                    "fill": "#FFFFFF"
                                }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "tx-details",
                            "x": 140,
                            "y": 84,
                            "width": 180,
                            "height": 42,
                            "layout": "vertical",
                            "gap": 2,
                            "children": [
                                { "type": "text", "id": "tx-name", "content": "Budi Santoso", "fontSize": 14, "fontWeight": 600, "fill": "#111827" },
                                { "type": "text", "id": "tx-meta", "content": "Transfer in · 25 Jul", "fontSize": 11, "fill": "#6B7280" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "sliced-row",
                            "x": 16,
                            "y": 190,
                            "width": 358,
                            "height": 64,
                            "layout": "horizontal",
                            "alignItems": "center",
                            "fill": "#F8F9FA",
                            "children": [
                                {
                                    "type": "text",
                                    "id": "sliced-title",
                                    "content": "PLN Electricity",
                                    "fontSize": 14,
                                    "fill": "#111827"
                                }
                            ]
                        }
                    ]
                }
            ]
        })
        .to_string();

        let shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("broken-mobile"), None).unwrap();
        assert!(
            shot.diagnostics.iter().any(|d| d.contains("Layout (collision)") && d.contains("promo-title") && d.contains("promo-sub")),
            "expected text collision diagnostic, got: {:?}",
            shot.diagnostics
        );
        assert!(
            shot.diagnostics.iter().any(|d| d.contains("Layout (alignment)") && d.contains("filter-pill")),
            "expected top-aligned pill diagnostic, got: {:?}",
            shot.diagnostics
        );
        assert!(
            !shot.diagnostics.iter().any(|d| d.contains("Layout (alignment)") && d.contains("tx-details")),
            "vertical 2-line text stack must not emit pill alignment warning: {:?}",
            shot.diagnostics
        );
        assert!(
            shot.diagnostics.iter().any(|d| d.contains("Layout (clipped)") && d.contains("sliced-row")),
            "expected clipped-row diagnostic on clip:true frame, got: {:?}",
            shot.diagnostics
        );
    }

    #[test]
    fn a_purple_part_is_a_cliche_until_it_says_which_idea_it_serves() {
        let flagged = |on_part: &str, on_screen: &str| {
            let pen = json!({"version": "1.0", "children": [{
                "type": "frame", "id": "home", "name": "Home", "x": 0, "y": 0, "width": 1280, "height": 900, "fill": "#FFFFFF", "context": on_screen,
                "children": [{"type": "frame", "id": "ube", "width": 200, "height": 48, "fill": "#6366F1", "context": on_part}]
            }]})
            .to_string();
            let found = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("home"), None).unwrap().diagnostics;
            found.iter().any(|d| d.contains("Taste (palette)"))
        };
        assert!(flagged("", ""));
        assert!(!flagged("idea: the colour of the ube filling", ""));
        assert!(flagged("", "idea: a bakery seen from inside the oven"), "an idea for the whole screen doesn't explain a stray purple");
    }

    #[test]
    fn a_purple_variable_that_says_its_idea_is_never_a_cliche_wherever_it_is_used() {
        let flagged = |variable: Value| {
            let pen = json!({"version": "1.0", "variables": {"brand": variable}, "children": [{
                "type": "frame", "id": "home", "name": "Home", "x": 0, "y": 0, "width": 1280, "height": 900, "fill": "#FFFFFF",
                "children": [
                    {"type": "frame", "id": "by-name", "width": 200, "height": 48, "fill": "$brand"},
                    {"type": "frame", "id": "by-hex", "width": 200, "height": 48, "fill": "#6366f1"}
                ]
            }]})
            .to_string();
            let found = render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("home"), None).unwrap().diagnostics;
            found.iter().filter(|d| d.contains("Taste (palette)")).count()
        };
        assert_eq!(flagged(json!({"type": "color", "value": "#6366F1"})), 2);
        assert_eq!(flagged(json!({"type": "color", "value": "#6366F1", "context": "idea: the brand's own violet"})), 0);
        assert_eq!(flagged(json!({"type": "color", "value": [{"value": "#6366F1", "theme": {"theme": "light"}}], "context": "idea: the brand's own violet"})), 0);
    }

    #[test]
    fn a_screen_that_says_its_idea_keeps_a_strong_colour_but_not_an_unreadable_one() {
        let screen = |context: Option<&str>, ink: &str| {
            let block = |n: u32| json!({"type": "rectangle", "id": format!("block-{n}"), "width": 200, "height": 100, "fill": "#FF1F3D"});
            let mut frame = json!({
                "type": "frame", "id": "poster", "name": "Poster", "x": 0, "y": 0, "width": 1280, "height": 1800,
                "layout": "vertical", "padding": 24, "gap": 16, "fill": "#0B1F4B",
                "children": [
                    {"type": "text", "id": "title", "content": "Pesta rakyat", "fontSize": 96, "fill": ink},
                    block(1), block(2), block(3), block(4), block(5), block(6)
                ]
            });
            if let Some(context) = context {
                frame["context"] = json!(context);
            }
            let pen = json!({"version": "1.0", "children": [frame]}).to_string();
            render_pen_screenshot(&[("canvas.pen", pen.as_str())], Some("poster"), None).unwrap().diagnostics
        };
        let strong_colour = ["Taste (neon)", "Taste (surface neutrality)", "Taste (accent overuse)"];
        let flagged = |found: &[String], check: &str| found.iter().any(|d| d.contains(check));

        let without_a_reason = screen(None, "#FFFFFF");
        let with_a_reason = screen(Some("idea: the red flags over the square"), "#FFFFFF");
        for check in strong_colour {
            assert!(flagged(&without_a_reason, check), "{check}: {without_a_reason:?}");
            assert!(!flagged(&with_a_reason, check), "{check}: {with_a_reason:?}");
        }
        let unreadable = screen(Some("idea: the red flags over the square"), "#14285A");
        assert!(flagged(&unreadable, "Taste (contrast)"), "{unreadable:?}");
    }

    #[test]
    fn reference_mode_preserves_observed_brand_palette_while_enforcing_contrast_and_layout() {
        let base_doc = |reference_mode: bool, text_color: &str| {
            let mut doc = json!({
                "version": "1.0",
                "themes": { "theme": ["dark"] },
                "children": [
                    {
                        "type": "frame",
                        "id": "brand-hero",
                        "name": "Brand Hero",
                        "x": 0,
                        "y": 0,
                        "width": 390,
                        "height": 400,
                        "layout": "vertical",
                        "padding": 24,
                        "gap": 12,
                        "theme": { "theme": "dark" },
                        "fill": "#031323",
                        "children": [
                            {
                                "type": "ellipse",
                                "id": "dot-blue",
                                "width": 16,
                                "height": 16,
                                "fill": "#4285F4"
                            },
                            {
                                "type": "ellipse",
                                "id": "dot-gold",
                                "width": 16,
                                "height": 16,
                                "fill": "#FBBC05"
                            },
                            {
                                "type": "text",
                                "id": "hero-title",
                                "content": "Observed Brand Headline",
                                "fontSize": 28,
                                "fontWeight": 700,
                                "fill": text_color
                            }
                        ]
                    }
                ]
            });
            if reference_mode {
                doc.as_object_mut()
                    .unwrap()
                    .insert("referenceMode".to_string(), json!(true));
            }
            doc.to_string()
        };

        let ref_ok_pen = base_doc(true, "#FFFFFF");
        let ref_ok = render_pen_screenshot(&[("canvas.pen", ref_ok_pen.as_str())], Some("brand-hero"), None).unwrap();
        assert!(
            !ref_ok.diagnostics.iter().any(|d| d.contains("Taste (neon)")),
            "referenceMode should suppress Taste (neon), got: {:?}",
            ref_ok.diagnostics
        );
        assert!(
            !ref_ok.diagnostics.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "referenceMode should suppress Taste (surface neutrality), got: {:?}",
            ref_ok.diagnostics
        );

        let default_pen = base_doc(false, "#FFFFFF");
        let default_shot = render_pen_screenshot(&[("canvas.pen", default_pen.as_str())], Some("brand-hero"), None).unwrap();
        assert!(
            default_shot.diagnostics.iter().any(|d| d.contains("Taste (neon)")),
            "expected Taste (neon) when referenceMode is omitted, got: {:?}",
            default_shot.diagnostics
        );
        assert!(
            default_shot.diagnostics.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "expected Taste (surface neutrality) when referenceMode is omitted, got: {:?}",
            default_shot.diagnostics
        );

        let low_contrast_pen = base_doc(true, "#1A1D27");
        let low_contrast = render_pen_screenshot(&[("canvas.pen", low_contrast_pen.as_str())], Some("brand-hero"), None).unwrap();
        assert!(
            low_contrast.diagnostics.iter().any(|d| d.contains("Taste (contrast)")),
            "referenceMode must still emit Taste (contrast) for low-contrast text, got: {:?}",
            low_contrast.diagnostics
        );
    }

    #[test]
    fn rounded_rect_path_uses_true_circular_arcs_not_quadratic_parabolas() {
        let pill = rounded_rect_path(0.0, 0.0, 120.0, 36.0, [999.0; 4]);
        assert!(
            pill.contains("A 18.00 18.00 0 0 1"),
            "pill corners should use true circular SVG arcs (A 18.00 18.00), got: {pill}"
        );
        assert!(
            !pill.contains(" Q "),
            "rounded_rect_path must not use quadratic Q parabolas, got: {pill}"
        );

        let sharp = rounded_rect_path(10.0, 20.0, 40.0, 40.0, [0.0; 4]);
        assert!(!sharp.contains(" A "), "zero radius should emit clean lines without arcs: {sharp}");
    }

    #[test]
    fn text_sits_where_its_vertical_alignment_says() {
        let baseline = |alignment: &str| {
            let doc = json!({ "children": [{ "type": "frame", "id": "tombol", "width": 200, "height": 100, "layout": "none", "fill": "#FFFFFF", "children": [
                { "type": "text", "id": "label", "content": "Bayar", "width": 200, "height": 100, "fontSize": 20, "lineHeight": 1.5, "textAlignVertical": alignment, "fill": "#111111" }
            ] }] })
            .to_string();
            let fontdb = crate::fonts::FontCache::global().current_db();
            let (screens, _, _) = layout_pen_screens(&[("canvas.pen", doc.as_str())], None, &HashMap::new(), &fontdb).unwrap();
            let (svg, _, _, _, _, _, _) = render_screen_svg(&screens[0]);
            let text = &svg[svg.find("<text").expect("the label should be drawn")..];
            let y = &text[text.find(" y=\"").unwrap() + 4..];
            y[..y.find('"').unwrap()].parse::<f64>().unwrap()
        };

        assert_eq!(baseline("top"), 21.0);
        assert_eq!(baseline("center"), 56.0);
        assert_eq!(baseline("middle"), 56.0);
        assert_eq!(baseline("bottom"), 91.0);
        assert_eq!(baseline("end"), 91.0);
    }

    #[test]
    fn button_text_uses_optical_half_leading_baseline_centering() {
        let doc = json!({
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "btn-test",
                    "x": 0, "y": 0, "width": 200, "height": 40,
                    "layout": "horizontal", "justifyContent": "center", "alignItems": "center",
                    "cornerRadius": 12, "fill": "#111111",
                    "children": [
                        {
                            "type": "text",
                            "id": "btn-label",
                            "content": "Dine-In",
                            "fontSize": 14,
                            "lineHeight": 1.4,
                            "fill": "#FFFFFF",
                            "width": "fit_content"
                        }
                    ]
                }
            ]
        });
        let doc_str = doc.to_string();
        let fontdb = crate::fonts::FontCache::global().current_db();
        let (screens, _, _) = layout_pen_screens(&[("canvas.pen", doc_str.as_str())], None, &HashMap::new(), &fontdb).unwrap();
        let svg = render_screen_svg(&screens[0]).0;
        let y_start = svg.find("<text ").and_then(|t| svg[t..].find(" y=\"").map(|y| t + y + 4)).expect("svg text y attribute");
        let y_end = svg[y_start..].find('"').unwrap() + y_start;
        let y_val: f64 = svg[y_start..y_end].parse().unwrap();
        // Inside 40px height, 14px text at 1.4 lineHeight (19.6px box starts at y=10.2):
        // half-leading = 2.8px, optical baseline = 10.2 + 2.8 + 14*0.80 = 24.2px (vs old shifted-up 22.1px).
        assert!(
            (23.5..=25.0).contains(&y_val),
            "expected optically centered baseline in [23.5, 25.0], got y={y_val} in svg: {svg}"
        );
    }

    #[test]
    fn space_between_trailing_price_pins_to_end_anchor() {
        let doc = json!({
            "version": "1.0",
            "children": [
                {
                    "type": "frame",
                    "id": "catalog",
                    "x": 0, "y": 0, "width": 400, "height": 120,
                    "layout": "vertical", "padding": 0,
                    "fill": "#FFFFFF",
                    "children": [
                        {
                            "type": "frame",
                            "id": "row-1",
                            "width": "fill_container", "height": 48,
                            "layout": "horizontal", "justifyContent": "space-between", "alignItems": "center",
                            "padding": [0, 16],
                            "children": [
                                { "type": "text", "id": "l1", "content": "Scaling", "fontSize": 14, "fill": "#111111" },
                                { "type": "text", "id": "p1", "content": "Rp 1.250.000", "fontSize": 14, "fill": "#111111", "width": "fit_content" }
                            ]
                        },
                        {
                            "type": "frame",
                            "id": "row-2",
                            "width": "fill_container", "height": 48,
                            "layout": "horizontal", "justifyContent": "space-between", "alignItems": "center",
                            "padding": [0, 16],
                            "children": [
                                { "type": "text", "id": "l2", "content": "Konsultasi", "fontSize": 14, "fill": "#111111" },
                                { "type": "text", "id": "p2", "content": "Rp 250.000", "fontSize": 14, "fill": "#111111", "width": "fit_content" }
                            ]
                        }
                    ]
                }
            ]
        });
        let doc_str = doc.to_string();
        let fontdb = crate::fonts::FontCache::global().current_db();
        let (screens, _, _) = layout_pen_screens(&[("canvas.pen", doc_str.as_str())], None, &HashMap::new(), &fontdb).unwrap();
        let svg = render_screen_svg(&screens[0]).0;
        assert!(
            svg.contains(r#"x="384.0" y=""#) || svg.contains(r#"text-anchor="end""#),
            "trailing price in space-between row must anchor right at exact inner right edge (384.0), got: {svg}"
        );
        let end_count = svg.matches(r#"text-anchor="end""#).count();
        assert_eq!(end_count, 2, "both trailing prices must use text-anchor=end, got {end_count} in: {svg}");
    }

    #[test]
    fn photo_placeholders_are_seen_in_indonesian_too_but_not_in_copy() {
        for placeholder in ["Photo · Coffee cup", "Photo", "Foto kaos", "Foto · Interior", "Gambar produk", "Ilustrasi toko"] {
            assert!(is_photo_placeholder(placeholder), "{placeholder}");
        }
        for copy in ["Fotografer Budi Santoso", "Foto produkmu tampil lebih rapi di toko sendiri", "Gambaran umum", "Photography"] {
            assert!(!is_photo_placeholder(copy), "{copy}");
        }
    }

    #[test]
    fn a_wrapping_label_in_a_hugging_row_is_flagged() {
        let screen = |label: Value| {
            json!({
                "version": "1.0",
                "children": [{
                    "type": "frame", "id": "toko", "layout": "vertical", "width": 400, "height": 300, "padding": 24, "fill": "#FFFFFF",
                    "children": [{"type": "frame", "id": "cta", "layout": "horizontal", "padding": [14, 24], "fill": "#111827", "children": [label]}]
                }]
            })
            .to_string()
        };
        let flagged = |label: Value| {
            let pen = screen(label);
            let shot = render_pen_screenshot(&[("canvas.pen", pen.as_str())], None, None).unwrap();
            shot.diagnostics.iter().any(|d| d.contains("`cta-label`") && d.contains("fit_content"))
        };
        let label = |extra: Value| {
            let mut node = json!({"type": "text", "id": "cta-label", "content": "Shop di Shopify", "fontSize": 16, "fill": "#FFFFFF"});
            node.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            node
        };
        assert!(flagged(label(json!({"textGrowth": "fixed-width", "width": "fit_content"}))));
        assert!(flagged(label(json!({"textGrowth": "fixed-width", "width": "fill_container"}))));
        assert!(!flagged(label(json!({"width": "fit_content"}))));
        assert!(!flagged(label(json!({"textGrowth": "fixed-width", "width": 160}))));
    }
}
