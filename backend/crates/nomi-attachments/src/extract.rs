//! Reads what the server can read itself, right after upload: the text of text files, PDFs,
//! Word / OpenDocument documents, spreadsheets and slides, and a small JPEG of an image (what the
//! chat shows and what models are sent). Images, audio, video and scanned PDFs are left for a
//! model (`needs_model`). Blocking: run it off the async runtime.

use std::io::{Cursor, Read};

use serde_json::{json, Value};

use crate::{made_by_ai, Kind, Sniffed};

/// Text kept per file. Beyond this an agent is told the rest was cut.
pub const MAX_TEXT_CHARS: usize = 2_000_000;
/// Longest side of an image preview, in pixels (what Claude and GPT read at full detail).
pub const PREVIEW_MAX_SIDE: u32 = 1568;
/// Rows read from each sheet of a spreadsheet.
pub const MAX_SHEET_ROWS: usize = 5_000;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Extracted {
    pub text: Option<String>,
    /// Pages, sheets, slides, width and height, or why it couldn't be read.
    pub details: Value,
    pub preview_jpeg: Option<Vec<u8>>,
    /// Only a model can read it (an image, audio, video, a scanned PDF).
    pub needs_model: bool,
}

const GOOD_QUALITY: u8 = 82;
const LOWER_QUALITIES: [u8; 2] = [72, 62];
const SMALLEST_SIDE: u32 = 640;
/// The signature of an OLE container: what a password-protected Office file is saved as.
const OLE_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
/// How far back from a PDF's end its trailer is looked for.
const PDF_TRAILER_WINDOW: usize = 4096;

/// A modern Office file (docx, xlsx, pptx) that is an OLE container instead of a zip: it is
/// password-protected.
fn is_encrypted_office(bytes: &[u8], sniffed: &Sniffed) -> bool {
    matches!(sniffed.kind, Kind::Document | Kind::Spreadsheet | Kind::Presentation) && sniffed.mime.contains("openxmlformats") && bytes.starts_with(&OLE_MAGIC)
}

/// Whether a PDF asks for a password: its trailer names an encryption dictionary.
fn is_encrypted_pdf(bytes: &[u8], document: Option<&lopdf::Document>) -> bool {
    if document.is_some_and(|d| d.is_encrypted()) {
        return true;
    }
    let tail = &bytes[bytes.len().saturating_sub(PDF_TRAILER_WINDOW)..];
    tail.windows(b"/Encrypt".len()).any(|w| w == b"/Encrypt")
}

pub fn extract(bytes: &[u8], sniffed: &Sniffed) -> Extracted {
    if is_encrypted_office(bytes, sniffed) {
        return Extracted { details: json!({ "encrypted": true }), ..Default::default() };
    }
    let result = match sniffed.kind {
        Kind::Text => Ok(text_file(bytes)),
        Kind::Pdf => pdf(bytes),
        Kind::Document => document(bytes, &sniffed.mime),
        Kind::Spreadsheet => spreadsheet(bytes),
        Kind::Presentation => presentation(bytes, &sniffed.mime),
        Kind::Image => Ok(image_preview(bytes)),
        Kind::Audio | Kind::Voice | Kind::Video => Ok(Extracted { needs_model: true, details: json!({}), ..Default::default() }),
        Kind::Other => Ok(Extracted { details: json!({ "unreadable": "Nomi can't read this kind of file." }), ..Default::default() }),
    };
    match result {
        Ok(mut extracted) => {
            if extracted.details.is_null() {
                extracted.details = json!({});
            }
            let total = extracted.text.as_deref().map_or(0, |t| t.trim().chars().count());
            if total > MAX_TEXT_CHARS {
                extracted.details["text_cut"] = json!({ "read": MAX_TEXT_CHARS, "total": total });
            }
            extracted.text = extracted.text.map(cap);
            extracted
        }
        Err(reason) => {
            tracing::info!(mime = %sniffed.mime, reason = %reason, "couldn't read attachment");
            Extracted { details: json!({ "unreadable": reason }), ..Default::default() }
        }
    }
}

fn cap(text: String) -> String {
    let text = text.trim().to_string();
    match text.char_indices().nth(MAX_TEXT_CHARS) {
        Some((cut, _)) => text[..cut].to_string(),
        None => text,
    }
}

fn text_file(bytes: &[u8]) -> Extracted {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let lines = text.lines().count();
    Extracted { text: Some(text), details: json!({ "lines": lines }), ..Default::default() }
}

fn pdf(bytes: &[u8]) -> Result<Extracted, String> {
    let document = lopdf::Document::load_mem(bytes).ok();
    let pages = document.as_ref().map_or(0, |d| d.get_pages().len());
    if is_encrypted_pdf(bytes, document.as_ref()) {
        return Ok(Extracted { details: json!({ "pages": pages, "encrypted": true }), ..Default::default() });
    }
    // pdf-extract panics on some malformed files; a bad PDF must never take the server down.
    let text = std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(bytes))
        .map_err(|_| "This PDF couldn't be opened.".to_string())?
        .unwrap_or_default();
    let text = collapse_blank_lines(&text);
    let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
    // Scanned pages have next to no text layer: a model has to look at them.
    let scanned = letters < 40 * pages.max(1);
    Ok(Extracted {
        text: if letters == 0 { None } else { Some(text) },
        details: json!({ "pages": pages, "scanned": scanned }),
        needs_model: scanned,
        ..Default::default()
    })
}

fn collapse_blank_lines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = 0;
    for line in text.lines() {
        let line = line.trim_end();
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn zip_entry(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<String> {
    let mut file = archive.by_name(name).ok()?;
    let mut xml = String::new();
    file.read_to_string(&mut xml).ok()?;
    Some(xml)
}

/// The text of an Office or OpenDocument XML part: `paragraph` elements end a line, `tab`
/// elements become tabs, `cell` elements are separated by " | ".
fn xml_text(xml: &str, paragraph: &[&[u8]], tab: &[u8], cell: &[u8]) -> String {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut out = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Text(t)) => {
                if let Ok(text) = t.unescape() {
                    out.push_str(&text);
                }
            }
            Ok(Event::Empty(e)) => {
                let name = e.local_name();
                if name.as_ref() == tab {
                    out.push('\t');
                } else if name.as_ref() == b"br" || name.as_ref() == b"line-break" {
                    out.push('\n');
                }
            }
            Ok(Event::End(e)) => {
                let name = e.local_name();
                if paragraph.contains(&name.as_ref()) {
                    out.push('\n');
                } else if name.as_ref() == cell {
                    out.push_str(" | ");
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    collapse_blank_lines(&out)
}

fn document(bytes: &[u8], mime: &str) -> Result<Extracted, String> {
    match mime {
        "application/msword" => Err("Old Word files (.doc) can't be read. Save it as .docx or PDF and attach it again.".to_string()),
        "application/rtf" => Ok(text_file(&strip_rtf(bytes))),
        _ => {
            let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "This document couldn't be opened.".to_string())?;
            let text = if let Some(xml) = zip_entry(&mut archive, "word/document.xml") {
                xml_text(&xml, &[b"p"], b"tab", b"tc")
            } else if let Some(xml) = zip_entry(&mut archive, "content.xml") {
                xml_text(&xml, &[b"p", b"h"], b"tab", b"table-cell")
            } else {
                return Err("This document couldn't be opened.".to_string());
            };
            let words = text.split_whitespace().count();
            Ok(Extracted { text: Some(text), details: json!({ "words": words }), ..Default::default() })
        }
    }
}

/// RTF's text without its control words and groups: rough, but readable.
fn strip_rtf(bytes: &[u8]) -> Vec<u8> {
    let source = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' | '}' => {}
            '\\' => {
                let mut word = String::new();
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_alphabetic() {
                        word.push(n);
                        chars.next();
                    } else {
                        break;
                    }
                }
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_digit() || n == '-' {
                        chars.next();
                    } else {
                        break;
                    }
                }
                if chars.peek() == Some(&' ') {
                    chars.next();
                }
                match word.as_str() {
                    "par" | "line" => out.push('\n'),
                    "tab" => out.push('\t'),
                    "" => {
                        if let Some(n) = chars.next() {
                            if matches!(n, '\\' | '{' | '}') {
                                out.push(n);
                            }
                        }
                    }
                    _ => {}
                }
            }
            '\r' | '\n' => {}
            c => out.push(c),
        }
    }
    out.into_bytes()
}

fn presentation(bytes: &[u8], mime: &str) -> Result<Extracted, String> {
    if mime == "application/vnd.ms-powerpoint" {
        return Err("Old PowerPoint files (.ppt) can't be read. Save it as .pptx or PDF and attach it again.".to_string());
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "This presentation couldn't be opened.".to_string())?;
    if let Some(xml) = zip_entry(&mut archive, "content.xml") {
        let text = xml_text(&xml, &[b"p", b"h"], b"tab", b"table-cell");
        return Ok(Extracted { text: Some(text), details: json!({}), ..Default::default() });
    }
    let mut slides: Vec<(usize, String)> = archive
        .file_names()
        .filter_map(|n| {
            let number = n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()?;
            Some((number, n.to_string()))
        })
        .collect();
    slides.sort();
    let mut text = String::new();
    for (number, name) in &slides {
        if let Some(xml) = zip_entry(&mut archive, name) {
            text.push_str(&format!("## Slide {number}\n"));
            text.push_str(&xml_text(&xml, &[b"p"], b"tab", b"tc"));
            text.push('\n');
        }
    }
    Ok(Extracted { text: Some(text), details: json!({ "slides": slides.len() }), ..Default::default() })
}

fn spreadsheet(bytes: &[u8]) -> Result<Extracted, String> {
    use calamine::Reader;
    let mut workbook = calamine::open_workbook_auto_from_rs(Cursor::new(bytes.to_vec())).map_err(|_| "This spreadsheet couldn't be opened.".to_string())?;
    let mut text = String::new();
    let mut sheets = Vec::new();
    for name in workbook.sheet_names() {
        let Ok(range) = workbook.worksheet_range(&name) else { continue };
        let rows = range.height();
        sheets.push(json!({ "name": name, "rows": rows, "columns": range.width() }));
        text.push_str(&format!("## Sheet: {name}\n"));
        for row in range.rows().take(MAX_SHEET_ROWS) {
            let cells: Vec<String> = row.iter().map(|c| c.to_string().replace(['\t', '\n'], " ")).collect();
            if cells.iter().all(|c| c.is_empty()) {
                continue;
            }
            text.push_str(&cells.join("\t"));
            text.push('\n');
        }
        if rows > MAX_SHEET_ROWS {
            text.push_str(&format!("({} more rows not shown)\n", rows - MAX_SHEET_ROWS));
        }
        text.push('\n');
    }
    Ok(Extracted { text: Some(text), details: json!({ "sheets": sheets }), ..Default::default() })
}

fn as_jpeg(bytes: &[u8], picture: image::DynamicImage, longest_side: u32) -> Option<Vec<u8>> {
    jpeg_of(&fitting(picture, longest_side), GOOD_QUALITY).map(|jpeg| made_by_ai::put_on(jpeg, made_by_ai::label_of(bytes)))
}

fn fitting(picture: image::DynamicImage, longest_side: u32) -> image::DynamicImage {
    if picture.width().max(picture.height()) > longest_side { picture.thumbnail(longest_side, longest_side) } else { picture }
}

pub(crate) fn jpeg_of(picture: &image::DynamicImage, quality: u8) -> Option<Vec<u8>> {
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality).encode_image(&picture.to_rgb8()).ok().map(|_| jpeg)
}

pub fn sides(bytes: &[u8]) -> Option<(u32, u32)> {
    image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_dimensions().ok()
}

pub fn light_jpeg(bytes: &[u8], longest_side: u32, aim_for_bytes: usize) -> Option<Vec<u8>> {
    let mut picture = fitting(image::load_from_memory(bytes).ok()?, longest_side);
    let label = made_by_ai::label_of(bytes);
    let aim_for_bytes = aim_for_bytes.saturating_sub(label.len());
    loop {
        let mut lightest = jpeg_of(&picture, GOOD_QUALITY)?;
        for quality in LOWER_QUALITIES {
            if lightest.len() <= aim_for_bytes {
                break;
            }
            lightest = jpeg_of(&picture, quality)?;
        }
        if lightest.len() <= aim_for_bytes {
            return Some(made_by_ai::put_on(lightest, label));
        }
        let side = picture.width().max(picture.height()) * 4 / 5;
        if side < SMALLEST_SIDE {
            return Some(made_by_ai::put_on(lightest, label));
        }
        picture = picture.thumbnail(side, side);
    }
}

pub fn small_jpeg(bytes: &[u8], longest_side: u32) -> Option<Vec<u8>> {
    as_jpeg(bytes, image::load_from_memory(bytes).ok()?, longest_side)
}

fn image_preview(bytes: &[u8]) -> Extracted {
    let decoded = match image::load_from_memory(bytes) {
        Ok(image) => image,
        // HEIC and other formats this server can't decode: a model still can.
        Err(_) => return Extracted { details: json!({}), needs_model: true, ..Default::default() },
    };
    let (width, height) = (decoded.width(), decoded.height());
    Extracted {
        details: json!({ "width": width, "height": height }),
        preview_jpeg: as_jpeg(bytes, decoded, PREVIEW_MAX_SIDE),
        needs_model: true,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn sniffed(kind: Kind, mime: &str) -> Sniffed {
        Sniffed { kind, mime: mime.to_string() }
    }

    fn zip_with(files: &[(&str, &str)]) -> Vec<u8> {
        let mut buffer = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut buffer);
            for (name, content) in files {
                writer.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                writer.write_all(content.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        buffer.into_inner()
    }

    #[test]
    fn reads_a_word_document() {
        let docx = zip_with(&[(
            "word/document.xml",
            r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t>Trip to Bali</w:t></w:r></w:p><w:p><w:r><w:t>Day 1:</w:t><w:tab/><w:t>Ubud &amp; rice fields</w:t></w:r></w:p></w:body></w:document>"#,
        )]);
        let out = extract(&docx, &sniffed(Kind::Document, "application/vnd.openxmlformats-officedocument.wordprocessingml.document"));
        assert_eq!(out.text.as_deref(), Some("Trip to Bali\nDay 1:\tUbud & rice fields"));
        assert!(!out.needs_model);
    }

    #[test]
    fn reads_slides_in_order() {
        let pptx = zip_with(&[
            ("ppt/slides/slide10.xml", r#"<p:sld xmlns:a="a" xmlns:p="p"><a:p><a:r><a:t>Last</a:t></a:r></a:p></p:sld>"#),
            ("ppt/slides/slide2.xml", r#"<p:sld xmlns:a="a" xmlns:p="p"><a:p><a:r><a:t>Second</a:t></a:r></a:p></p:sld>"#),
        ]);
        let out = extract(&pptx, &sniffed(Kind::Presentation, "application/vnd.openxmlformats-officedocument.presentationml.presentation"));
        let text = out.text.unwrap();
        assert!(text.find("Second").unwrap() < text.find("Last").unwrap(), "{text}");
        assert_eq!(out.details["slides"], 2);
    }

    #[test]
    fn a_picture_is_made_ready_for_a_model_at_the_size_asked_for() {
        let mut webp = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(800, 1600, image::Rgb([10, 120, 80]))).write_to(&mut Cursor::new(&mut webp), image::ImageFormat::WebP).unwrap();
        let ready = image::load_from_memory(&small_jpeg(&webp, 1000).unwrap()).unwrap();
        assert_eq!((ready.width(), ready.height()), (500, 1000));
        assert_eq!(small_jpeg(b"no picture", 1000), None);
    }

    #[test]
    fn makes_a_small_jpeg_of_a_big_image() {
        let image = image::RgbImage::from_pixel(3000, 1000, image::Rgb([200, 30, 30]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(image).write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let out = extract(&png, &sniffed(Kind::Image, "image/png"));
        assert_eq!(out.details["width"], 3000);
        let preview = image::load_from_memory(&out.preview_jpeg.unwrap()).unwrap();
        assert_eq!((preview.width(), preview.height()), (1568, 523));
        assert!(out.needs_model);
    }

    #[test]
    fn says_why_an_old_word_file_cant_be_read() {
        let out = extract(b"\xD0\xCF\x11\xE0", &sniffed(Kind::Document, "application/msword"));
        assert!(out.details["unreadable"].as_str().unwrap().contains(".docx"));
        assert_eq!(out.text, None);
    }

    /// A one-page PDF with a text layer, built the way real PDFs are (with a cross-reference table).
    fn pdf_saying(line: &str) -> Vec<u8> {
        use lopdf::{dictionary, Object, Stream};
        let mut doc = lopdf::Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
        let content = format!("BT /F1 14 Tf 72 700 Td ({line}) Tj ET");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => font_id } },
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1 }));
        let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog_id);
        let mut out = Vec::new();
        doc.save_to(&mut out).unwrap();
        out
    }

    #[test]
    fn reads_a_pdfs_text_layer() {
        let pdf = pdf_saying("Invoice 2291: web hosting for October, total Rp 450.000, due 20 October 2026.");
        let out = extract(&pdf, &sniffed(Kind::Pdf, "application/pdf"));
        assert!(out.text.as_deref().unwrap_or("").contains("Invoice 2291"), "{out:?}");
        assert_eq!(out.details["pages"], 1);
        assert!(!out.needs_model, "a PDF with text doesn't need a model to read it");
    }

    #[test]
    fn a_broken_pdf_is_unreadable_not_a_crash() {
        let out = extract(b"%PDF-1.4 not really", &sniffed(Kind::Pdf, "application/pdf"));
        assert!(out.text.is_none());
    }

    #[test]
    fn reads_rtf_roughly() {
        let out = extract(br"{\rtf1\ansi{\fonttbl\f0 Arial;}\f0 Hello\par World}", &sniffed(Kind::Document, "application/rtf"));
        assert!(out.text.unwrap().contains("Hello\nWorld"));
    }

    #[test]
    fn a_password_protected_pdf_is_marked_encrypted() {
        use lopdf::{dictionary, Object};
        let plain = pdf_saying("Statement");
        let mut doc = lopdf::Document::load_mem(&plain).unwrap();
        doc.trailer.set("Encrypt", Object::Dictionary(dictionary! { "Filter" => "Standard" }));
        let mut locked = Vec::new();
        doc.save_to(&mut locked).unwrap();
        let out = extract(&locked, &sniffed(Kind::Pdf, "application/pdf"));
        assert_eq!(out.details["encrypted"], true, "{out:?}");
        assert_eq!(extract(&plain, &sniffed(Kind::Pdf, "application/pdf")).details.get("encrypted"), None);
    }

    #[test]
    fn an_encrypted_office_file_is_marked_encrypted() {
        // Password-protected Office files are an OLE container, not a zip.
        let mut bytes = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        bytes.extend_from_slice(&[0; 64]);
        let out = extract(&bytes, &sniffed(Kind::Document, "application/vnd.openxmlformats-officedocument.wordprocessingml.document"));
        assert_eq!(out.details["encrypted"], true, "{out:?}");
    }

    #[test]
    fn text_cut_at_the_limit_says_how_much_was_kept() {
        let long = "a".repeat(MAX_TEXT_CHARS + 500);
        let out = extract(long.as_bytes(), &sniffed(Kind::Text, "text/plain"));
        assert_eq!(out.details["text_cut"], json!({ "read": MAX_TEXT_CHARS, "total": MAX_TEXT_CHARS + 500 }));
        let short = extract(b"hello", &sniffed(Kind::Text, "text/plain"));
        assert_eq!(short.details.get("text_cut"), None);
    }
}
