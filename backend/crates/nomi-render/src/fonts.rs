//! On-demand Google Fonts loader and offline staging for headless Chromium renders.
//!
//! Chromium runs with outbound network blocked (`--proxy-server=127.0.0.1:9`) inside a minimal
//! container that only ships `fonts-dejavu-core`. Before launching Chromium for a PDF, PPTX, MP4,
//! or Deck/Video screenshot inspection, [`stage_local_fonts`] extracts all referenced non-system
//! font families, downloads their `.ttf`/`.otf` font files from Google Fonts (caching on disk and
//! in memory), writes them into `work_dir/_fonts/`, and injects local `@font-face` declarations into
//! `work_dir/index.html` while stripping external Google Fonts URLs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::{RenderError, RenderFile};

const GOOGLE_FONTS_BASE: &str = "https://fonts.googleapis.com";
const LEGACY_TTF_USER_AGENT: &str = "Mozilla/4.0 (compatible; MSIE 8.0; Windows NT 6.0)";
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(600);
const MAX_FAMILIES_PER_DOC: usize = 8;
const MAX_FACES_PER_FAMILY: usize = 6;
const MAX_FONT_FILE_BYTES: usize = 2 * 1024 * 1024;

const SYSTEM_FAMILIES: &[&str] = &[
    "sans-serif",
    "serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
    "arial",
    "helvetica",
    "helvetica neue",
    "georgia",
    "times new roman",
    "courier new",
    "dejavu sans",
    "dejavu serif",
    "dejavu sans mono",
    "sfmono-regular",
    "menlo",
    "consolas",
    "liberation sans",
    "noto color emoji",
    "apple color emoji",
    "segoe ui emoji",
    "inherit",
    "initial",
    "unset",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedFontFace {
    pub family: String,
    pub style: String,
    pub weight: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedFaceMeta {
    family: String,
    style: String,
    weight: String,
    filename: String,
}

#[derive(Debug, Clone)]
struct LoadedFontFace {
    family: String,
    style: String,
    weight: String,
    filename: String,
    bytes: Vec<u8>,
}

/// Extracts unique, non-system Google Font family names referenced across HTML and CSS files.
pub fn extract_html_font_families(files: &[RenderFile]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    let linked_runtime_paths: Vec<String> = files
        .iter()
        .find(|f| f.path == "index.html")
        .map(|index| extract_linked_stylesheet_paths(&index.content))
        .unwrap_or_default();

    for file in files {
        let is_user_html_or_css = !file.path.starts_with("_runtime/")
            && (file.path.ends_with(".html") || file.path.ends_with(".css"));
        let is_linked_runtime = file.path.starts_with("_runtime/")
            && linked_runtime_paths.iter().any(|p| p == &file.path);
        if !is_user_html_or_css && !is_linked_runtime {
            continue;
        }
        extract_google_fonts_links(&file.content, &mut seen, &mut out);
        extract_css_font_families(&file.content, &mut seen, &mut out);
        if out.len() >= MAX_FAMILIES_PER_DOC {
            break;
        }
    }

    out.truncate(MAX_FAMILIES_PER_DOC);
    out
}

fn extract_linked_stylesheet_paths(html: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut idx = 0;
    while let Some(rel) = lower[idx..].find("href=") {
        let after = &html[idx + rel + 5..];
        let trimmed = after.trim_start();
        let Some(quote) = trimmed.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            idx += rel + 5;
            continue;
        };
        if let Some(end) = trimmed[1..].find(quote) {
            let val = trimmed[1..1 + end].trim();
            if let Some(clean) = val.strip_prefix("./") {
                paths.push(clean.to_string());
            } else {
                paths.push(val.to_string());
            }
            idx += rel + 5 + end + 2;
        } else {
            break;
        }
    }
    paths
}

fn extract_google_fonts_links(text: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    let mut rest = text;
    while let Some(pos) = rest.find("fonts.googleapis.com/") {
        rest = &rest[pos..];
        let end = rest
            .find(|c: char| matches!(c, '"' | '\'' | ')' | ' ' | '\n' | '\r' | '\t' | '<' | '>'))
            .unwrap_or(rest.len());
        let url = &rest[..end];
        if let Some((_, query)) = url.split_once('?') {
            for param in query.split('&') {
                let Some((k, v)) = param.split_once('=') else {
                    continue;
                };
                if k.eq_ignore_ascii_case("family") {
                    for fam_spec in v.split('|') {
                        let base = fam_spec.split(':').next().unwrap_or("");
                        let decoded = decode_query_component(base);
                        push_family(&decoded, seen, out);
                    }
                }
            }
        }
        rest = &rest[end..];
    }
}

fn extract_css_font_families(text: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    let lower = text.to_ascii_lowercase();
    let mut offset = 0;
    while offset < lower.len() {
        let rem = &lower[offset..];
        let next_ff = rem.find("font-family:");
        let next_var = rem.find("--font-");
        let match_at = match (next_ff, next_var) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        let Some(rel) = match_at else { break };
        let abs = offset + rel;
        let Some(colon_rel) = lower[abs..].find(':') else {
            break;
        };
        let val_start = abs + colon_rel + 1;
        let val_end_rel = text[val_start..]
            .find([';', '}', '\n', '<'])
            .unwrap_or(text.len() - val_start);
        let raw_val = &text[val_start..val_start + val_end_rel];
        let raw_val = raw_val.split("!important").next().unwrap_or(raw_val);
        for candidate in raw_val.split(',') {
            let trimmed = candidate.trim();
            if trimmed.starts_with("var(") || trimmed.contains('(') {
                continue;
            }
            push_family(trimmed, seen, out);
        }
        offset = val_start + val_end_rel;
    }
}

fn decode_query_component(raw: &str) -> String {
    let plus_spaces = raw.replace('+', " ");
    let mut out = String::with_capacity(plus_spaces.len());
    let bytes = plus_spaces.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte as char);
                    i += 3;
                    continue;
                }
            }
        }
        if let Some(ch) = plus_spaces[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn push_family(raw: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    if out.len() >= MAX_FAMILIES_PER_DOC {
        return;
    }
    let clean = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if clean.is_empty() || clean.starts_with('$') || clean.starts_with("--") || clean.len() > 64 {
        return;
    }
    if !clean
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
    {
        return;
    }
    let lower = clean.to_ascii_lowercase();
    if SYSTEM_FAMILIES.contains(&lower.as_str()) {
        return;
    }
    if seen.insert(lower) {
        out.push(clean.to_string());
    }
}

/// Parses `@font-face` blocks containing `.ttf`/`.otf` URLs from a Google Fonts CSS2 response.
pub fn parse_font_faces(css: &str, default_family: &str) -> Vec<ParsedFontFace> {
    let mut faces = Vec::new();
    let mut seen_keys = HashSet::new();
    let mut rest = css;

    while let Some(idx) = rest.find("@font-face") {
        rest = &rest[idx + "@font-face".len()..];
        let Some(open) = rest.find('{') else { break };
        rest = &rest[open + 1..];
        let Some(close) = rest.find('}') else { break };
        let block = &rest[..close];
        rest = &rest[close + 1..];

        let mut family = default_family.to_string();
        let mut style = "normal".to_string();
        let mut weight = "400".to_string();
        let mut font_url = None;

        for decl in block.split(';') {
            let Some((k, v)) = decl.split_once(':') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match key.as_str() {
                "font-family" => {
                    let clean = val.trim_matches(|c| c == '"' || c == '\'').trim();
                    if !clean.is_empty() {
                        family = clean.to_string();
                    }
                }
                "font-style" => {
                    if !val.is_empty() {
                        style = val.to_ascii_lowercase();
                    }
                }
                "font-weight" => {
                    if !val.is_empty() {
                        weight = val.to_string();
                    }
                }
                "src" => {
                    if let Some(url) = extract_supported_font_url(val) {
                        font_url = Some(url);
                    }
                }
                _ => {}
            }
        }

        if let Some(url) = font_url {
            let dedup = format!("{}|{}|{}", url, style, weight);
            if seen_keys.insert(dedup) {
                faces.push(ParsedFontFace {
                    family,
                    style,
                    weight,
                    url,
                });
                if faces.len() >= MAX_FACES_PER_FAMILY {
                    break;
                }
            }
        }
    }

    faces
}

fn extract_supported_font_url(src: &str) -> Option<String> {
    let mut rest = src;
    while let Some(idx) = rest.find("url(") {
        rest = &rest[idx + 4..];
        let end = rest.find(')')?;
        let candidate = rest[..end].trim().trim_matches(|c| c == '"' || c == '\'');
        rest = &rest[end + 1..];
        let lower = candidate.to_ascii_lowercase();
        let is_http = lower.starts_with("https://") || lower.starts_with("http://");
        let is_supported = lower.ends_with(".ttf") || lower.ends_with(".otf");
        if is_http && is_supported {
            return Some(candidate.to_string());
        }
    }
    None
}

fn family_slug(family: &str) -> String {
    family
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn encode_family_query(family: &str) -> String {
    family.split_whitespace().collect::<Vec<_>>().join("+")
}

struct FontCacheState {
    loaded: HashMap<String, Vec<LoadedFontFace>>,
    failed: HashMap<String, Instant>,
}

/// Process-wide cache of downloaded Google Fonts `.ttf`/`.otf` files for offline HTML rendering.
pub struct HtmlFontCache {
    base_url: String,
    cache_dir: PathBuf,
    http: reqwest::Client,
    state: RwLock<FontCacheState>,
}

impl HtmlFontCache {
    /// Returns the shared process-wide font cache.
    pub fn global() -> &'static Self {
        static CACHE: OnceLock<HtmlFontCache> = OnceLock::new();
        CACHE.get_or_init(|| {
            let base_dir = std::env::var("NOMI_FONT_CACHE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| std::env::temp_dir().join("nomi-font-cache"));
            Self::new_with_base(GOOGLE_FONTS_BASE.to_string(), base_dir.join("html"))
        })
    }

    /// Creates a font cache pointed at `base_url` and `cache_dir` (for tests).
    pub fn new_with_base(base_url: String, cache_dir: PathBuf) -> Self {
        let http = reqwest::Client::builder()
            .timeout(HTTP_TIMEOUT)
            .user_agent(LEGACY_TTF_USER_AGENT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            cache_dir,
            http,
            state: RwLock::new(FontCacheState {
                loaded: HashMap::new(),
                failed: HashMap::new(),
            }),
        }
    }

    async fn load_family(&self, family: &str) -> Vec<LoadedFontFace> {
        let key = family.to_ascii_lowercase();
        {
            let guard = match self.state.read() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            if let Some(faces) = guard.loaded.get(&key) {
                return faces.clone();
            }
            if let Some(ts) = guard.failed.get(&key) {
                if Instant::now().duration_since(*ts) < NEGATIVE_CACHE_TTL {
                    return Vec::new();
                }
            }
        }

        let slug = family_slug(family);
        let fam_dir = self.cache_dir.join(&slug);
        let mut faces = load_disk_cached_faces(&fam_dir);

        if faces.is_empty() {
            faces = self.fetch_google_font(family, &slug, &fam_dir).await;
        }

        let mut guard = match self.state.write() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        if faces.is_empty() {
            guard.failed.insert(key, Instant::now());
        } else {
            guard.failed.remove(&key);
            guard.loaded.insert(key, faces.clone());
        }
        faces
    }

    async fn fetch_google_font(
        &self,
        family: &str,
        slug: &str,
        fam_dir: &Path,
    ) -> Vec<LoadedFontFace> {
        let encoded = encode_family_query(family);
        let candidates = [
            format!("{}/css2?family={encoded}:ital,wght@0,400;0,500;0,600;0,700;0,800;1,400;1,600", self.base_url),
            format!("{}/css2?family={encoded}:wght@400;500;600;700", self.base_url),
            format!("{}/css2?family={encoded}", self.base_url),
        ];

        let mut parsed = Vec::new();
        for css_url in &candidates {
            let Ok(resp) = self.http.get(css_url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(css) = resp.text().await else {
                continue;
            };
            let found = parse_font_faces(&css, family);
            if !found.is_empty() {
                parsed = found;
                break;
            }
        }
        if parsed.is_empty() {
            return Vec::new();
        }

        let _ = std::fs::create_dir_all(fam_dir);
        let mut loaded = Vec::new();
        let mut metas = Vec::new();
        for (idx, face) in parsed.into_iter().enumerate() {
            let Ok(r) = self.http.get(&face.url).send().await else {
                continue;
            };
            if !r.status().is_success() {
                continue;
            }
            let Ok(bytes) = r.bytes().await else {
                continue;
            };
            if bytes.is_empty() || bytes.len() > MAX_FONT_FILE_BYTES {
                continue;
            }
            let ext = if face.url.to_ascii_lowercase().ends_with(".otf") {
                "otf"
            } else {
                "ttf"
            };
            let filename = format!("{slug}-{idx}.{ext}");
            let _ = std::fs::write(fam_dir.join(&filename), &bytes);
            metas.push(CachedFaceMeta {
                family: face.family.clone(),
                style: face.style.clone(),
                weight: face.weight.clone(),
                filename: filename.clone(),
            });
            loaded.push(LoadedFontFace {
                family: face.family,
                style: face.style,
                weight: face.weight,
                filename,
                bytes: bytes.to_vec(),
            });
        }
        if !metas.is_empty() {
            if let Ok(json) = serde_json::to_string(&metas) {
                let _ = std::fs::write(fam_dir.join("manifest.json"), json);
            }
        }
        loaded
    }

    /// Pre-stages local Google Fonts into `work_dir/_fonts/` and injects `@font-face` rules into
    /// `work_dir/index.html`, returning the list of family names successfully staged.
    pub async fn stage_local_fonts_in(
        &self,
        work_dir: &Path,
        files: &[RenderFile],
    ) -> Result<Vec<String>, RenderError> {
        let families = extract_html_font_families(files);
        if families.is_empty() {
            return Ok(Vec::new());
        }

        let mut all_faces = Vec::new();
        let mut staged_families = Vec::new();
        for family in &families {
            let faces = self.load_family(family).await;
            if !faces.is_empty() {
                staged_families.push(family.clone());
                all_faces.extend(faces);
            }
        }

        let fonts_dir = work_dir.join("_fonts");
        if !all_faces.is_empty() {
            tokio::fs::create_dir_all(&fonts_dir)
                .await
                .map_err(|e| RenderError::Internal(format!("create_dir_all _fonts failed: {e}")))?;
            for face in &all_faces {
                tokio::fs::write(fonts_dir.join(&face.filename), &face.bytes)
                    .await
                    .map_err(|e| RenderError::Internal(format!("write font {} failed: {e}", face.filename)))?;
            }
        }

        let css_block = build_font_face_style_tag(&all_faces);
        let index_path = work_dir.join("index.html");
        if index_path.is_file() {
            let html = tokio::fs::read_to_string(&index_path)
                .await
                .map_err(|e| RenderError::Internal(format!("read index.html for fonts failed: {e}")))?;
            let rewritten = rewrite_html_with_local_fonts(&html, &css_block);
            tokio::fs::write(&index_path, rewritten)
                .await
                .map_err(|e| RenderError::Internal(format!("write index.html with local fonts failed: {e}")))?;
        }

        Ok(staged_families)
    }
}

fn load_disk_cached_faces(fam_dir: &Path) -> Vec<LoadedFontFace> {
    let Ok(manifest_text) = std::fs::read_to_string(fam_dir.join("manifest.json")) else {
        return Vec::new();
    };
    let Ok(metas) = serde_json::from_str::<Vec<CachedFaceMeta>>(&manifest_text) else {
        return Vec::new();
    };
    let mut loaded = Vec::new();
    for meta in metas {
        let path = fam_dir.join(&meta.filename);
        let Ok(bytes) = std::fs::read(&path) else {
            return Vec::new();
        };
        if bytes.is_empty() || bytes.len() > MAX_FONT_FILE_BYTES {
            return Vec::new();
        }
        loaded.push(LoadedFontFace {
            family: meta.family,
            style: meta.style,
            weight: meta.weight,
            filename: meta.filename,
            bytes,
        });
    }
    loaded
}

fn build_font_face_style_tag(faces: &[LoadedFontFace]) -> String {
    if faces.is_empty() {
        return String::new();
    }
    let mut rules = String::from("<style data-nomi-local-fonts>\n");
    for face in faces {
        let safe_family = face.family.replace('\'', "");
        let fmt = if face.filename.ends_with(".otf") {
            "opentype"
        } else {
            "truetype"
        };
        rules.push_str(&format!(
            "@font-face {{ font-family: '{safe_family}'; font-style: {}; font-weight: {}; src: url('_fonts/{}') format('{fmt}'); font-display: block; }}\n",
            face.style, face.weight, face.filename
        ));
    }
    rules.push_str("</style>");
    rules
}

fn strip_external_google_fonts(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;

    // Strip <link ... fonts.googleapis.com / fonts.gstatic.com ...> tags.
    while let Some(start) = rest.to_ascii_lowercase().find("<link") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        if let Some(gt) = after.find('>') {
            let tag = &after[..=gt];
            let lower = tag.to_ascii_lowercase();
            if !lower.contains("fonts.googleapis.com") && !lower.contains("fonts.gstatic.com") {
                out.push_str(tag);
            }
            rest = &after[gt + 1..];
        } else {
            out.push_str(after);
            rest = "";
            break;
        }
    }
    out.push_str(rest);

    // Strip CSS @import url(...fonts.googleapis.com...); statements if present in <style>.
    let mut final_out = String::with_capacity(out.len());
    let mut scan = out.as_str();
    while let Some(at) = scan.to_ascii_lowercase().find("@import") {
        final_out.push_str(&scan[..at]);
        let after = &scan[at..];
        if let Some(semi) = after.find(';') {
            let stmt = &after[..=semi];
            if !stmt.to_ascii_lowercase().contains("fonts.googleapis.com") {
                final_out.push_str(stmt);
            }
            scan = &after[semi + 1..];
        } else {
            final_out.push_str(after);
            scan = "";
            break;
        }
    }
    final_out.push_str(scan);
    final_out
}

fn rewrite_html_with_local_fonts(html: &str, style_tag: &str) -> String {
    let cleaned = strip_external_google_fonts(html);
    if style_tag.is_empty() {
        return cleaned;
    }
    let lower = cleaned.to_ascii_lowercase();
    if let Some(pos) = lower.find("</head>") {
        format!("{}{style_tag}\n{}", &cleaned[..pos], &cleaned[pos..])
    } else if let Some(pos) = lower.find("<head>") {
        let insert_at = pos + "<head>".len();
        format!("{}\n{style_tag}{}", &cleaned[..insert_at], &cleaned[insert_at..])
    } else {
        format!("{style_tag}\n{cleaned}")
    }
}

/// Pre-stages local Google Fonts into `work_dir/_fonts/` and injects `@font-face` rules into
/// `work_dir/index.html` using the global [`HtmlFontCache`].
pub async fn stage_local_fonts(
    work_dir: &Path,
    files: &[RenderFile],
) -> Result<Vec<String>, RenderError> {
    HtmlFontCache::global()
        .stage_local_fonts_in(work_dir, files)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn extracts_families_from_google_fonts_links_and_css() {
        let html = r#"<!doctype html>
<html>
<head>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&family=Plus+Jakarta+Sans:wght@400;600;700&display=swap">
  <style>
    :root { --font-heading: 'Fraunces', serif; --font-body: var(--font-sans); }
    body { font-family: "DM Sans", Arial, sans-serif; }
  </style>
</head>
<body></body>
</html>"#;
        let files = vec![
            RenderFile {
                path: "index.html".into(),
                content: html.into(),
            },
            RenderFile {
                path: "_runtime/html-ppt/themes/cyberpunk-neon.css".into(),
                content: ":root { --font-display: 'Space Mono', monospace; }".into(),
            },
        ];
        let families = extract_html_font_families(&files);
        assert_eq!(
            families,
            vec!["Instrument Serif", "Plus Jakarta Sans", "Fraunces", "DM Sans"]
        );
    }

    #[test]
    fn parses_font_faces_with_weight_and_style() {
        let css = r#"
@font-face {
  font-family: 'Fraunces';
  font-style: normal;
  font-weight: 400;
  src: url(https://fonts.gstatic.com/s/fraunces/reg.ttf) format('truetype');
}
@font-face {
  font-family: 'Fraunces';
  font-style: italic;
  font-weight: 600;
  src: url(https://fonts.gstatic.com/s/fraunces/semi-italic.ttf) format('truetype');
}
@font-face {
  font-family: 'Fraunces';
  src: url(https://fonts.gstatic.com/s/fraunces/ignored.woff2) format('woff2');
}
"#;
        let faces = parse_font_faces(css, "Fraunces");
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].weight, "400");
        assert_eq!(faces[0].style, "normal");
        assert_eq!(faces[1].weight, "600");
        assert_eq!(faces[1].style, "italic");
    }

    #[tokio::test]
    async fn stages_cached_fonts_and_rewrites_index_html() {
        let server = MockServer::start().await;
        let ttf_url = format!("{}/fonts/testfont.ttf", server.uri());
        let css_body = format!(
            "@font-face {{ font-family: 'TestGrotesque'; font-style: normal; font-weight: 600; src: url({ttf_url}) format('truetype'); }}"
        );

        Mock::given(method("GET"))
            .and(path("/css2"))
            .respond_with(ResponseTemplate::new(200).set_body_string(css_body))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/fonts/testfont.ttf"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"fake-ttf".to_vec()))
            .expect(1)
            .mount(&server)
            .await;

        let cache_dir = std::env::temp_dir().join(format!("nomi-html-font-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache_dir);
        let cache = HtmlFontCache::new_with_base(server.uri(), cache_dir.clone());

        let work_dir = tempfile::tempdir().unwrap();
        let html = r#"<!doctype html><html><head><link rel="preconnect" href="https://fonts.gstatic.com"><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=TestGrotesque"><style>body { font-family: 'TestGrotesque', sans-serif; }</style></head><body>Hi</body></html>"#;
        std::fs::write(work_dir.path().join("index.html"), html).unwrap();
        let files = vec![RenderFile {
            path: "index.html".into(),
            content: html.into(),
        }];

        let staged1 = cache.stage_local_fonts_in(work_dir.path(), &files).await.unwrap();
        assert_eq!(staged1, vec!["TestGrotesque"]);
        assert!(work_dir.path().join("_fonts/testgrotesque-0.ttf").is_file());
        let rewritten = std::fs::read_to_string(work_dir.path().join("index.html")).unwrap();
        assert!(!rewritten.contains("fonts.googleapis.com"));
        assert!(!rewritten.contains("fonts.gstatic.com"));
        assert!(rewritten.contains("data-nomi-local-fonts"));
        assert!(rewritten.contains("_fonts/testgrotesque-0.ttf"));
        assert!(rewritten.contains("font-weight: 600"));

        // Second call uses in-memory/disk cache and does NOT hit /fonts/testfont.ttf again (expect(1)).
        let work_dir2 = tempfile::tempdir().unwrap();
        std::fs::write(work_dir2.path().join("index.html"), html).unwrap();
        let staged2 = cache.stage_local_fonts_in(work_dir2.path(), &files).await.unwrap();
        assert_eq!(staged2, vec!["TestGrotesque"]);
        assert!(work_dir2.path().join("_fonts/testgrotesque-0.ttf").is_file());

        let _ = std::fs::remove_dir_all(&cache_dir);
    }
}
