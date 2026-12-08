//! Pure-Rust 16:9 widescreen OOXML (`.pptx`) deck builder.
//!
//! Packs full-bleed PNG slide screenshots and optional speaker notes into a valid PowerPoint
//! `.pptx` archive using `zip` with zero Node.js or external library dependencies.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Standard 16:9 widescreen PowerPoint slide size in EMUs (13.333 in × 7.5 in = 12192000 × 6858000).
const SLIDE_CX: u64 = 12_192_000;
const SLIDE_CY: u64 = 6_858_000;
/// Exact pixels-to-EMU scale when HTML deck slides are rendered at 1920×1080.
const EMU_PER_PX: f64 = 6350.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PptxTextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct PptxText {
    pub x_px: f64,
    pub y_px: f64,
    pub w_px: f64,
    pub h_px: f64,
    pub text: String,
    pub font_family: String,
    pub font_size_px: f64,
    pub bold: bool,
    pub italic: bool,
    pub color_hex: String,
    pub align: PptxTextAlign,
}

#[derive(Debug, Clone)]
pub struct PptxShape {
    pub x_px: f64,
    pub y_px: f64,
    pub w_px: f64,
    pub h_px: f64,
    pub fill_hex: Option<String>,
    /// OOXML alpha percentage in thousandths of a percent (`100_000` = opaque).
    pub fill_alpha_pct: Option<u32>,
    pub stroke_hex: Option<String>,
    pub stroke_width_px: f64,
    pub rounded_px: f64,
}

#[derive(Debug, Clone)]
pub struct PptxImage {
    pub x_px: f64,
    pub y_px: f64,
    pub w_px: f64,
    pub h_px: f64,
    pub bytes: Vec<u8>,
    pub ext: String,
}

#[derive(Debug, Clone)]
pub struct EditableSlide {
    pub background_hex: String,
    pub shapes: Vec<PptxShape>,
    pub images: Vec<PptxImage>,
    pub texts: Vec<PptxText>,
}

/// One rendered slide ready to pack into a `.pptx` deck.
#[derive(Debug, Clone)]
pub struct PptxSlide {
    /// Raw PNG bytes for the slide fallback (16:9).
    pub png: Vec<u8>,
    /// Optional speaker notes for this slide.
    pub notes: Option<String>,
    /// Native editable OOXML elements extracted from DOM; `None` embeds full-bleed `png` fallback.
    pub editable: Option<EditableSlide>,
}

fn px_to_emu(px: f64) -> i64 {
    (px * EMU_PER_PX).round() as i64
}

fn px_to_ext_emu(px: f64) -> u64 {
    (px.max(1.0) * EMU_PER_PX).round() as u64
}

fn sanitize_hex6(raw: &str, fallback: &str) -> String {
    let hex: String = raw
        .trim()
        .trim_start_matches('#')
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(6)
        .collect();
    if hex.len() == 6 {
        hex.to_ascii_uppercase()
    } else {
        fallback.to_string()
    }
}

fn safe_img_ext(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "jpg",
        "webp" => "webp",
        _ => "png",
    }
}

/// Builds a valid `.pptx` archive from `slides` and an optional presentation `title`.
pub fn build_pptx(title: Option<&str>, slides: &[PptxSlide]) -> Result<Vec<u8>, String> {
    if slides.is_empty() {
        return Err("cannot build a PowerPoint deck with zero slides".to_string());
    }

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

        let write_xml = |z: &mut ZipWriter<&mut Cursor<Vec<u8>>>, path: &str, xml: &str| -> Result<(), String> {
            z.start_file(path, deflated).map_err(|e| format!("pptx zip {path}: {e}"))?;
            z.write_all(xml.as_bytes()).map_err(|e| format!("pptx write {path}: {e}"))?;
            Ok(())
        };

        // 1. [Content_Types].xml
        write_xml(&mut zip, "[Content_Types].xml", &content_types_xml(slides))?;

        // 2. _rels/.rels
        write_xml(&mut zip, "_rels/.rels", ROOT_RELS_XML)?;

        // 3. docProps/core.xml & docProps/app.xml
        write_xml(&mut zip, "docProps/core.xml", &core_props_xml(title.unwrap_or("Presentation")))?;
        write_xml(&mut zip, "docProps/app.xml", &app_props_xml(slides.len()))?;

        // 4. ppt/presentation.xml & ppt/_rels/presentation.xml.rels
        write_xml(&mut zip, "ppt/presentation.xml", &presentation_xml(slides.len()))?;
        write_xml(&mut zip, "ppt/_rels/presentation.xml.rels", &presentation_rels_xml(slides.len()))?;

        // 5. Minimal theme, slideMaster, slideLayout, and notesMaster (if any slide has notes)
        write_xml(&mut zip, "ppt/theme/theme1.xml", THEME_XML)?;
        write_xml(&mut zip, "ppt/slideMasters/slideMaster1.xml", SLIDE_MASTER_XML)?;
        write_xml(&mut zip, "ppt/slideMasters/_rels/slideMaster1.xml.rels", SLIDE_MASTER_RELS_XML)?;
        write_xml(&mut zip, "ppt/slideLayouts/slideLayout1.xml", SLIDE_LAYOUT_XML)?;
        write_xml(&mut zip, "ppt/slideLayouts/_rels/slideLayout1.xml.rels", SLIDE_LAYOUT_RELS_XML)?;

        let has_any_notes = slides.iter().any(|s| s.notes.as_deref().is_some_and(|n| !n.trim().is_empty()));
        if has_any_notes {
            write_xml(&mut zip, "ppt/notesMasters/notesMaster1.xml", NOTES_MASTER_XML)?;
            write_xml(&mut zip, "ppt/notesMasters/_rels/notesMaster1.xml.rels", NOTES_MASTER_RELS_XML)?;
        }

        // 6. Slides, images, and optional speaker notes
        for (idx, slide) in slides.iter().enumerate() {
            let n = idx + 1;
            let has_notes = slide.notes.as_deref().is_some_and(|text| !text.trim().is_empty());

            if let Some(editable) = &slide.editable {
                let mut image_targets = Vec::with_capacity(editable.images.len());
                for (img_idx, img) in editable.images.iter().enumerate() {
                    let ext = safe_img_ext(&img.ext);
                    let file_name = format!("slide{n}_img{img_idx}.{ext}");
                    let zip_path = format!("ppt/media/{file_name}");
                    zip.start_file(&zip_path, stored).map_err(|e| format!("pptx zip {zip_path}: {e}"))?;
                    zip.write_all(&img.bytes).map_err(|e| format!("pptx write {zip_path}: {e}"))?;
                    image_targets.push(format!("../media/{file_name}"));
                }
                write_xml(&mut zip, &format!("ppt/slides/slide{n}.xml"), &editable_slide_xml(editable))?;
                write_xml(
                    &mut zip,
                    &format!("ppt/slides/_rels/slide{n}.xml.rels"),
                    &editable_slide_rels_xml(n, &image_targets, has_notes),
                )?;
            } else {
                let img_path = format!("ppt/media/slide{n}.png");
                zip.start_file(&img_path, stored).map_err(|e| format!("pptx zip {img_path}: {e}"))?;
                zip.write_all(&slide.png).map_err(|e| format!("pptx write {img_path}: {e}"))?;

                write_xml(&mut zip, &format!("ppt/slides/slide{n}.xml"), &slide_xml(n))?;
                write_xml(&mut zip, &format!("ppt/slides/_rels/slide{n}.xml.rels"), &slide_rels_xml(n, has_notes))?;
            }

            if let Some(notes) = slide.notes.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                write_xml(&mut zip, &format!("ppt/notesSlides/notesSlide{n}.xml"), &notes_slide_xml(notes))?;
                write_xml(&mut zip, &format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"), &notes_slide_rels_xml(n))?;
            }
        }

        zip.finish().map_err(|e| format!("pptx finish: {e}"))?;
    }

    Ok(buf.into_inner())
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn content_types_xml(slides: &[PptxSlide]) -> String {
    let mut overrides = String::new();
    let has_any_notes = slides.iter().any(|s| s.notes.as_deref().is_some_and(|n| !n.trim().is_empty()));
    if has_any_notes {
        overrides.push_str(
            r#"<Override PartName="/ppt/notesMasters/notesMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesMaster+xml"/>"#,
        );
    }
    for (idx, slide) in slides.iter().enumerate() {
        let n = idx + 1;
        overrides.push_str(&format!(
            r#"<Override PartName="/ppt/slides/slide{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#
        ));
        if slide.notes.as_deref().is_some_and(|t| !t.trim().is_empty()) {
            overrides.push_str(&format!(
                r#"<Override PartName="/ppt/notesSlides/notesSlide{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml"/>"#
            ));
        }
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="jpg" ContentType="image/jpeg"/>
  <Default Extension="jpeg" ContentType="image/jpeg"/>
  <Default Extension="webp" ContentType="image/webp"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
  {overrides}
</Types>"#
    )
}

const ROOT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#;

fn core_props_xml(title: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>{}</dc:title>
  <dc:creator>Nomi</dc:creator>
</cp:coreProperties>"#,
        escape_xml(title)
    )
}

fn app_props_xml(slide_count: usize) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
  <Application>Nomi</Application>
  <Slides>{slide_count}</Slides>
</Properties>"#
    )
}

fn presentation_xml(slide_count: usize) -> String {
    let mut sld_ids = String::new();
    for i in 0..slide_count {
        let id = 256 + i;
        let rid = i + 2; // rId1 is slideMaster1
        sld_ids.push_str(&format!(r#"<p:sldId id="{id}" r:id="rId{rid}"/>"#));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst>{sld_ids}</p:sldIdLst>
  <p:sldSz cx="{SLIDE_CX}" cy="{SLIDE_CY}"/>
  <p:notesSz cx="{SLIDE_CY}" cy="{SLIDE_CX}"/>
</p:presentation>"#
    )
}

fn presentation_rels_xml(slide_count: usize) -> String {
    let mut rels = String::from(
        r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>"#,
    );
    for i in 0..slide_count {
        let n = i + 1;
        let rid = i + 2;
        rels.push_str(&format!(
            r#"<Relationship Id="rId{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide{n}.xml"/>"#
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    )
}

fn editable_slide_xml(editable: &EditableSlide) -> String {
    let bg_hex = sanitize_hex6(&editable.background_hex, "FFFFFF");
    let mut nodes = String::new();
    let mut shape_id = 2usize;

    for (i, shape) in editable.shapes.iter().enumerate() {
        let x = px_to_emu(shape.x_px);
        let y = px_to_emu(shape.y_px);
        let cx = px_to_ext_emu(shape.w_px);
        let cy = px_to_ext_emu(shape.h_px);
        let geom = if shape.rounded_px > 1.0 {
            let min_side = shape.w_px.min(shape.h_px).max(1.0);
            let adj = ((shape.rounded_px / min_side) * 50000.0).round().clamp(0.0, 50000.0) as u32;
            format!(r#"<a:prstGeom prst="roundRect"><a:avLst><a:gd name="adj" fmla="val {adj}"/></a:avLst></a:prstGeom>"#)
        } else {
            r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#.to_string()
        };
        let fill_xml = match &shape.fill_hex {
            Some(hex) => {
                let c = sanitize_hex6(hex, "FFFFFF");
                let alpha = shape
                    .fill_alpha_pct
                    .filter(|a| *a < 100_000)
                    .map(|a| format!(r#"<a:alpha val="{a}"/>"#))
                    .unwrap_or_default();
                format!(r#"<a:solidFill><a:srgbClr val="{c}">{alpha}</a:srgbClr></a:solidFill>"#)
            }
            None => r#"<a:noFill/>"#.to_string(),
        };
        let stroke_xml = match &shape.stroke_hex {
            Some(hex) if shape.stroke_width_px > 0.0 => {
                let c = sanitize_hex6(hex, "E5E7EB");
                let w_emu = (shape.stroke_width_px * EMU_PER_PX).round().max(6350.0) as u64;
                format!(r#"<a:ln w="{w_emu}"><a:solidFill><a:srgbClr val="{c}"/></a:solidFill></a:ln>"#)
            }
            _ => r#"<a:ln><a:noFill/></a:ln>"#.to_string(),
        };
        nodes.push_str(&format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{shape_id}" name="Shape {}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>{geom}{fill_xml}{stroke_xml}</p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p/></p:txBody></p:sp>"#,
            i + 1
        ));
        shape_id += 1;
    }

    for (k, img) in editable.images.iter().enumerate() {
        let rid = 2 + k;
        let x = px_to_emu(img.x_px);
        let y = px_to_emu(img.y_px);
        let cx = px_to_ext_emu(img.w_px);
        let cy = px_to_ext_emu(img.h_px);
        nodes.push_str(&format!(
            r#"<p:pic><p:nvPicPr><p:cNvPr id="{shape_id}" name="Image {}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId{rid}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#,
            k + 1
        ));
        shape_id += 1;
    }

    for (t_idx, tb) in editable.texts.iter().enumerate() {
        let x = px_to_emu(tb.x_px);
        let y = px_to_emu(tb.y_px);
        let cx = px_to_ext_emu(tb.w_px);
        let cy = px_to_ext_emu(tb.h_px);
        let sz = (tb.font_size_px * 50.0).round().clamp(600.0, 14400.0) as u32;
        let bold = if tb.bold { "1" } else { "0" };
        let italic = if tb.italic { "1" } else { "0" };
        let color = sanitize_hex6(&tb.color_hex, "111827");
        let font = escape_xml(tb.font_family.trim().trim_matches('"').trim_matches('\''));
        let font = if font.is_empty() { "DejaVu Sans".to_string() } else { font };
        let algn = match tb.align {
            PptxTextAlign::Left => "l",
            PptxTextAlign::Center => "ctr",
            PptxTextAlign::Right => "r",
        };
        let mut paragraphs = String::new();
        for line in tb.text.lines() {
            paragraphs.push_str(&format!(
                r#"<a:p><a:pPr algn="{algn}"/><a:r><a:rPr lang="en-US" sz="{sz}" b="{bold}" i="{italic}" dirty="0"><a:solidFill><a:srgbClr val="{color}"/></a:solidFill><a:latin typeface="{font}"/><a:ea typeface="{font}"/><a:cs typeface="{font}"/></a:rPr><a:t>{}</a:t></a:r></a:p>"#,
                escape_xml(line)
            ));
        }
        if paragraphs.is_empty() {
            paragraphs.push_str(r#"<a:p><a:endParaRPr lang="en-US"/></a:p>"#);
        }
        nodes.push_str(&format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{shape_id}" name="Text {}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap="square" lIns="0" tIns="0" rIns="0" bIns="0"/><a:lstStyle/>{paragraphs}</p:txBody></p:sp>"#,
            t_idx + 1
        ));
        shape_id += 1;
    }

    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:bg><p:bgPr><a:solidFill><a:srgbClr val="{bg_hex}"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
      {nodes}
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
    )
}

fn editable_slide_rels_xml(n: usize, image_targets: &[String], has_notes: bool) -> String {
    let mut rels = String::from(
        r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>"#,
    );
    for (k, target) in image_targets.iter().enumerate() {
        let rid = 2 + k;
        rels.push_str(&format!(
            r#"<Relationship Id="rId{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="{target}"/>"#
        ));
    }
    if has_notes {
        let rid = 2 + image_targets.len();
        rels.push_str(&format!(
            r#"<Relationship Id="rId{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide" Target="../notesSlides/notesSlide{n}.xml"/>"#
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    )
}

fn slide_xml(n: usize) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
      <p:pic>
        <p:nvPicPr>
          <p:cNvPr id="2" name="Slide {n}"/>
          <p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr>
          <p:nvPr/>
        </p:nvPicPr>
        <p:blipFill>
          <a:blip r:embed="rId2"/>
          <a:stretch><a:fillRect/></a:stretch>
        </p:blipFill>
        <p:spPr>
          <a:xfrm><a:off x="0" y="0"/><a:ext cx="{SLIDE_CX}" cy="{SLIDE_CY}"/></a:xfrm>
          <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
        </p:spPr>
      </p:pic>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
    )
}

fn slide_rels_xml(n: usize, has_notes: bool) -> String {
    let notes_rel = if has_notes {
        format!(
            r#"<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide" Target="../notesSlides/notesSlide{n}.xml"/>"#
        )
    } else {
        String::new()
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/slide{n}.png"/>
  {notes_rel}
</Relationships>"#
    )
}

fn notes_slide_xml(notes: &str) -> String {
    let mut paragraphs = String::new();
    for line in notes.lines() {
        paragraphs.push_str(&format!(
            r#"<a:p><a:r><a:rPr lang="en-US" dirty="0"/><a:t>{}</a:t></a:r></a:p>"#,
            escape_xml(line)
        ));
    }
    if paragraphs.is_empty() {
        paragraphs.push_str(r#"<a:p><a:endParaRPr lang="en-US"/></a:p>"#);
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:notes xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
      <p:sp>
        <p:nvSpPr><p:cNvPr id="2" name="Notes"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr>
        <p:spPr/>
        <p:txBody><a:bodyPr/><a:lstStyle/>{paragraphs}</p:txBody>
      </p:sp>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:notes>"#
    )
}

fn notes_slide_rels_xml(n: usize) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesMaster" Target="../notesMasters/notesMaster1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="../slides/slide{n}.xml"/>
</Relationships>"#
    )
}

const SLIDE_MASTER_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst>
</p:sldMaster>"#;

const SLIDE_MASTER_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#;

const SLIDE_LAYOUT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank">
  <p:cSld name="Blank">
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sldLayout>"#;

const SLIDE_LAYOUT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#;

const NOTES_MASTER_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:notesMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
</p:notesMaster>"#;

const NOTES_MASTER_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#;

const THEME_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Nomi">
  <a:themeElements>
    <a:clrScheme name="Nomi">
      <a:dk1><a:srgbClr val="111111"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>
      <a:dk2><a:srgbClr val="333333"/></a:dk2><a:lt2><a:srgbClr val="F5F5F5"/></a:lt2>
      <a:accent1><a:srgbClr val="1F6F5C"/></a:accent1><a:accent2><a:srgbClr val="C85A32"/></a:accent2>
      <a:accent3><a:srgbClr val="2563EB"/></a:accent3><a:accent4><a:srgbClr val="7C3AED"/></a:accent4>
      <a:accent5><a:srgbClr val="059669"/></a:accent5><a:accent6><a:srgbClr val="D97706"/></a:accent6>
      <a:hlink><a:srgbClr val="2563EB"/></a:hlink><a:folHlink><a:srgbClr val="7C3AED"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="Nomi">
      <a:majorFont><a:latin typeface="DejaVu Sans"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont>
      <a:minorFont><a:latin typeface="DejaVu Sans"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="Nomi">
      <a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst>
      <a:lnStyleLst><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst>
      <a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>
      <a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
</a:theme>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn builds_valid_pptx_zip_with_slides_and_speaker_notes() {
        let fake_png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
        let bytes = build_pptx(
            Some("Q3 Pitch & Review"),
            &[
                PptxSlide { png: fake_png.clone(), notes: Some("Open with revenue < 10% churn.".into()), editable: None },
                PptxSlide { png: fake_png.clone(), notes: None, editable: None },
            ],
        )
        .unwrap();

        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(archive.by_name("[Content_Types].xml").is_ok());
        assert!(archive.by_name("ppt/presentation.xml").is_ok());
        assert!(archive.by_name("ppt/slides/slide1.xml").is_ok());
        assert!(archive.by_name("ppt/slides/slide2.xml").is_ok());
        assert!(archive.by_name("ppt/media/slide1.png").is_ok());
        assert!(archive.by_name("ppt/media/slide2.png").is_ok());
        assert!(archive.by_name("ppt/notesSlides/notesSlide1.xml").is_ok());
        assert!(archive.by_name("ppt/notesSlides/notesSlide2.xml").is_err());

        let mut core = String::new();
        archive.by_name("docProps/core.xml").unwrap().read_to_string(&mut core).unwrap();
        assert!(core.contains("Q3 Pitch &amp; Review"));

        let mut notes = String::new();
        archive.by_name("ppt/notesSlides/notesSlide1.xml").unwrap().read_to_string(&mut notes).unwrap();
        assert!(notes.contains("revenue &lt; 10% churn."));
    }

    #[test]
    fn builds_editable_ooxml_slides_with_shapes_images_and_text_boxes() {
        let fake_png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
        let fake_jpg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        let editable = EditableSlide {
            background_hex: "#faf8f5".into(),
            shapes: vec![PptxShape {
                x_px: 120.0,
                y_px: 100.0,
                w_px: 600.0,
                h_px: 300.0,
                fill_hex: Some("#FFFFFF".into()),
                fill_alpha_pct: Some(90_000),
                stroke_hex: Some("#E5E7EB".into()),
                stroke_width_px: 2.0,
                rounded_px: 24.0,
            }],
            images: vec![PptxImage {
                x_px: 800.0,
                y_px: 120.0,
                w_px: 500.0,
                h_px: 400.0,
                bytes: fake_jpg,
                ext: "jpeg".into(),
            }],
            texts: vec![PptxText {
                x_px: 160.0,
                y_px: 160.0,
                w_px: 520.0,
                h_px: 120.0,
                text: "Hello Q3".into(),
                font_family: "Fraunces".into(),
                font_size_px: 64.0,
                bold: true,
                italic: false,
                color_hex: "#111827".into(),
                align: PptxTextAlign::Center,
            }],
        };

        let bytes = build_pptx(
            Some("Editable Deck"),
            &[
                PptxSlide { png: Vec::new(), notes: Some("Native notes".into()), editable: Some(editable) },
                PptxSlide { png: fake_png, notes: None, editable: None },
            ],
        )
        .unwrap();

        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(archive.by_name("ppt/media/slide1_img0.jpg").is_ok());
        assert!(archive.by_name("ppt/media/slide1.png").is_err());
        assert!(archive.by_name("ppt/media/slide2.png").is_ok());

        let mut ct = String::new();
        archive.by_name("[Content_Types].xml").unwrap().read_to_string(&mut ct).unwrap();
        assert!(ct.contains(r#"Extension="jpg""#));

        let mut s1 = String::new();
        archive.by_name("ppt/slides/slide1.xml").unwrap().read_to_string(&mut s1).unwrap();
        assert!(s1.contains("<p:bg>") && s1.contains(r#"val="FAF8F5""#));
        assert!(s1.contains(r#"prst="roundRect""#) && s1.contains(r#"val="90000""#));
        assert!(s1.contains(r#"r:embed="rId2""#));
        assert!(s1.contains(r#"txBox="1""#) && s1.contains(r#"sz="3200""#) && s1.contains(r#"algn="ctr""#));
        assert!(s1.contains("Hello Q3"));

        let mut s1_rels = String::new();
        archive.by_name("ppt/slides/_rels/slide1.xml.rels").unwrap().read_to_string(&mut s1_rels).unwrap();
        assert!(s1_rels.contains(r#"Target="../media/slide1_img0.jpg""#));
        assert!(s1_rels.contains(r#"Id="rId3""#) && s1_rels.contains("notesSlide1.xml"));
    }

    #[test]
    fn rejects_empty_slide_list() {
        assert!(build_pptx(None, &[]).is_err());
    }
}
