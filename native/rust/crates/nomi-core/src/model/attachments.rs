use serde::{Deserialize, Serialize};

pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;
pub const MAX_VIDEO_BYTES: u64 = 50 * 1024 * 1024;
const VIDEO_MIME_PREFIX: &str = "video/";
const DEFAULT_NAME: &str = "file";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentKind {
    Text,
    Pdf,
    Document,
    Spreadsheet,
    Presentation,
    Image,
    Audio,
    Voice,
    Video,
    Other,
    InlineText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedAttachment {
    pub name: String,
    pub kind: AttachmentKind,
    pub id: Option<String>,
    pub mime: Option<String>,
    pub size: Option<u64>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentPart {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub mime: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitMessage {
    pub text: String,
    pub files: Vec<ParsedAttachment>,
}

pub fn limit_for_mime(mime: &str) -> u64 {
    if mime.to_ascii_lowercase().starts_with(VIDEO_MIME_PREFIX) {
        MAX_VIDEO_BYTES
    } else {
        MAX_FILE_BYTES
    }
}

fn kind_of(raw: Option<&str>) -> AttachmentKind {
    match raw {
        Some("text") => AttachmentKind::Text,
        Some("pdf") => AttachmentKind::Pdf,
        Some("document") => AttachmentKind::Document,
        Some("spreadsheet") => AttachmentKind::Spreadsheet,
        Some("presentation") => AttachmentKind::Presentation,
        Some("image") => AttachmentKind::Image,
        Some("audio") => AttachmentKind::Audio,
        Some("voice") => AttachmentKind::Voice,
        Some("video") => AttachmentKind::Video,
        _ => AttachmentKind::Other,
    }
}

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Composes the backend wire text combining optional typed message text and uploaded attachment tags.
pub fn compose_message_with_attachments(text: &str, attachments: &[AttachmentPart]) -> String {
    let trimmed = text.trim();
    if attachments.is_empty() {
        return trimmed.to_owned();
    }
    let tags: Vec<String> = attachments
        .iter()
        .map(|a| {
            format!(
                r#"<attachment id="{}" name="{}" kind="{}" mime="{}" size="{}"/>"#,
                escape_attr(&a.id),
                escape_attr(&a.name),
                escape_attr(&a.kind),
                escape_attr(&a.mime),
                a.size
            )
        })
        .collect();
    if trimmed.is_empty() {
        tags.join("\n\n")
    } else {
        format!("{trimmed}\n\n{}", tags.join("\n\n"))
    }
}

fn extract_attr(attrs: &str, key: &str) -> Option<String> {
    let pattern = format!(r#"{key}=""#);
    let mut offset = 0;
    while let Some(pos) = attrs[offset..].find(&pattern) {
        let start = offset + pos;
        let valid_boundary = start == 0 || attrs.as_bytes()[start - 1].is_ascii_whitespace();
        let val_start = start + pattern.len();
        if valid_boundary {
            if let Some(end_rel) = attrs[val_start..].find('"') {
                return Some(attrs[val_start..val_start + end_rel].to_owned());
            }
            return None;
        }
        offset = val_start;
    }
    None
}

/// Splits `<attachment .../>` reference tags and legacy inline `<attachment name="...">...</attachment>`
/// tags out of message content without regex backtracking.
pub fn split_attachments(content: &str) -> SplitMessage {
    if !content.contains("<attachment ") {
        return SplitMessage {
            text: content.to_owned(),
            files: Vec::new(),
        };
    }

    let mut files = Vec::new();
    let mut out = String::with_capacity(content.len());
    let mut cursor = 0;

    while let Some(rel) = content[cursor..].find("<attachment ") {
        let start = cursor + rel;
        out.push_str(&content[cursor..start]);

        let after_prefix = start + "<attachment ".len();
        let Some(gt_rel) = content[after_prefix..].find('>') else {
            out.push_str(&content[start..]);
            cursor = content.len();
            break;
        };
        let gt = after_prefix + gt_rel;
        let tag_body = &content[after_prefix..gt];

        if let Some(attrs) = tag_body.strip_suffix('/') {
            if !attrs.contains('<') {
                if let Some(id) = extract_attr(attrs, "id") {
                    let size = extract_attr(attrs, "size").and_then(|s| s.parse::<u64>().ok());
                    files.push(ParsedAttachment {
                        name: extract_attr(attrs, "name")
                            .unwrap_or_else(|| DEFAULT_NAME.to_owned()),
                        kind: kind_of(extract_attr(attrs, "kind").as_deref()),
                        id: Some(id),
                        mime: extract_attr(attrs, "mime"),
                        size,
                        text: None,
                    });
                    cursor = gt + 1;
                    continue;
                }
            }
        } else if let Some(name) = extract_attr(tag_body, "name") {
            let body_start = gt + 1;
            if content[body_start..].starts_with('\n') {
                let inner_start = body_start + 1;
                if let Some(close_rel) = content[inner_start..].find("\n</attachment>") {
                    let inner = &content[inner_start..inner_start + close_rel];
                    let raw_kind = extract_attr(tag_body, "kind");
                    let inline_kind = if raw_kind.as_deref() == Some("voice") {
                        AttachmentKind::Voice
                    } else {
                        AttachmentKind::InlineText
                    };
                    files.push(ParsedAttachment {
                        name,
                        kind: inline_kind,
                        id: None,
                        mime: None,
                        size: None,
                        text: Some(inner.to_owned()),
                    });
                    cursor = inner_start + close_rel + "\n</attachment>".len();
                    continue;
                }
            }
        }

        out.push_str(&content[start..=gt]);
        cursor = gt + 1;
    }

    if cursor < content.len() {
        out.push_str(&content[cursor..]);
    }

    SplitMessage {
        text: out.trim().to_owned(),
        files,
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * KB;
    if bytes < KB {
        format!("{bytes} B")
    } else if bytes < MB {
        format_scaled(bytes, KB, "KB")
    } else {
        format_scaled(bytes, MB, "MB")
    }
}

fn format_scaled(bytes: u64, unit: u64, label: &str) -> String {
    if bytes >= 10 * unit {
        format!("{} {label}", (bytes + unit / 2) / unit)
    } else {
        let tenths = (bytes * 10 + unit / 2) / unit;
        format!("{}.{} {label}", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_and_splits_reference_attachments() {
        let composed = compose_message_with_attachments(
            "Check this file",
            &[AttachmentPart {
                id: "att-1".into(),
                name: "report.pdf".into(),
                kind: "pdf".into(),
                mime: "application/pdf".into(),
                size: 4096,
            }],
        );
        let split = split_attachments(&composed);
        assert_eq!(split.text, "Check this file");
        assert_eq!(split.files.len(), 1);
        assert_eq!(split.files[0].id.as_deref(), Some("att-1"));
        assert_eq!(split.files[0].kind, AttachmentKind::Pdf);
        assert_eq!(split.files[0].size, Some(4096));
    }

    #[test]
    fn parses_legacy_inline_attachments() {
        let raw =
            "Hello\n<attachment name=\"note.txt\" kind=\"file\">\nline 1\nline 2\n</attachment>";
        let split = split_attachments(raw);
        assert_eq!(split.text, "Hello");
        assert_eq!(split.files[0].kind, AttachmentKind::InlineText);
        assert_eq!(split.files[0].text.as_deref(), Some("line 1\nline 2"));
    }

    #[test]
    fn enforces_mime_size_limits() {
        assert_eq!(limit_for_mime("image/png"), MAX_FILE_BYTES);
        assert_eq!(limit_for_mime("video/mp4"), MAX_VIDEO_BYTES);
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(4300), "4.2 KB");
        assert_eq!(format_bytes(13 * 1024 * 1024), "13 MB");
    }
}
