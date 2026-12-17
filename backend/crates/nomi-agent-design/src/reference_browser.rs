//! Live Reference Eyes (`browse_reference`): SSRF-safe inspection of a public inspiration URL
//! that extracts a compact visual/CSS digest (title, palette hex tokens, CSS custom properties,
//! Google Fonts / font families, landmarks, and light/dark mode estimate) for Sora.

use std::collections::BTreeSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const MAX_HTML_BYTES: usize = 512 * 1024;
const FETCH_TIMEOUT_SECS: u64 = 15;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceDigest {
    pub url: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub google_fonts: Vec<String>,
    pub font_families: Vec<String>,
    pub palette_hexes: Vec<String>,
    pub css_variables: Vec<String>,
    pub landmarks: Vec<String>,
    pub headings: Vec<String>,
}

impl ReferenceDigest {
    pub fn to_markdown(&self) -> String {
        let mut out = format!("# Live Reference Digest — {}\n", self.url);
        if let Some(title) = &self.title {
            out.push_str(&format!("- **Title:** {title}\n"));
        }
        if let Some(desc) = &self.description {
            out.push_str(&format!("- **Summary:** {desc}\n"));
        }
        if !self.google_fonts.is_empty() {
            out.push_str(&format!("- **Google Fonts:** {}\n", self.google_fonts.join(", ")));
        }
        if !self.font_families.is_empty() {
            out.push_str(&format!("- **Font families:** {}\n", self.font_families.join(", ")));
        }
        if !self.palette_hexes.is_empty() {
            out.push_str(&format!("- **Observed palette hexes:** {}\n", self.palette_hexes.join(", ")));
        }
        if !self.css_variables.is_empty() {
            out.push_str(&format!("- **CSS color variables:** {}\n", self.css_variables.join(", ")));
        }
        if !self.landmarks.is_empty() {
            out.push_str(&format!("- **Layout landmarks:** {}\n", self.landmarks.join(", ")));
        }
        if !self.headings.is_empty() {
            out.push_str(&format!("- **Key headings:** {}\n", self.headings.join(" | ")));
        }
        out.push_str("\nDistill structural cues (spacing rhythm, surface contrast, type hierarchy) into your own original design; never copy third-party brand names or proprietary copy.");
        out
    }
}

/// Validates scheme (`http`/`https`) and blocks private/loopback/link-local hosts via `ensure_public_host`.
pub async fn validate_public_url(raw_url: &str) -> Result<reqwest::Url, String> {
    let trimmed = raw_url.trim();
    let parsed = reqwest::Url::parse(trimmed).map_err(|_| "url must be a valid http:// or https:// address".to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("only http:// and https:// reference URLs are allowed".to_string()),
    }
    let host = parsed.host_str().ok_or_else(|| "url is missing a host".to_string())?;
    let port = parsed.port().unwrap_or(if parsed.scheme() == "http" { 80 } else { 443 });
    nomi_agent_core::web::ensure_public_host(host, port)
        .await
        .map_err(|_| "that URL points to a private, local, or unreachable host and cannot be browsed".to_string())?;
    Ok(parsed)
}

fn between_tags(html: &str, open_tag: &str, close_tag: &str) -> Vec<String> {
    let lower = html.to_lowercase();
    let mut results = Vec::new();
    let mut offset = 0usize;
    while let Some(pos) = lower[offset..].find(open_tag) {
        let start_tag = offset + pos;
        let Some(gt) = lower[start_tag..].find('>') else { break };
        let body_start = start_tag + gt + 1;
        let Some(end_rel) = lower[body_start..].find(close_tag) else { break };
        let raw = &html[body_start..body_start + end_rel];
        let stripped = strip_tags(raw);
        let clean: String = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
        if !clean.is_empty() {
            results.push(clean.chars().take(120).collect());
        }
        offset = body_start + end_rel + close_tag.len();
        if results.len() >= 8 {
            break;
        }
    }
    results
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn extract_meta_description(html: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let idx = lower.find("name=\"description\"").or_else(|| lower.find("name='description'"))?;
    let window_start = idx.saturating_sub(120);
    let window_end = (idx + 320).min(html.len());
    let slice = &html[window_start..window_end];
    let slice_lower = slice.to_lowercase();
    let content_pos = slice_lower.find("content=")?;
    let rest = &slice[content_pos + 8..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let inner = &rest[1..];
    let end = inner.find(quote)?;
    let cleaned: String = inner[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    (!cleaned.is_empty()).then(|| cleaned.chars().take(200).collect())
}

fn extract_google_fonts(html: &str) -> Vec<String> {
    let mut fonts = BTreeSet::new();
    let mut rest = html;
    while let Some(idx) = rest.find("fonts.googleapis.com/css") {
        let slice = &rest[idx..];
        let end = slice.find(|c: char| matches!(c, '"' | '\'' | ')' | ' ' | '>')).unwrap_or(slice.len());
        let url_part = &slice[..end];
        for seg in url_part.split("family=").skip(1) {
            let name_raw = seg.split(['&', ':']).next().unwrap_or_default();
            let decoded = name_raw.replace('+', " ").replace("%20", " ").trim().to_string();
            if !decoded.is_empty() && decoded.len() <= 48 {
                fonts.insert(decoded);
            }
        }
        rest = &slice[end..];
    }
    fonts.into_iter().take(8).collect()
}

fn extract_font_families(html: &str) -> Vec<String> {
    let mut families = BTreeSet::new();
    let lower = html.to_lowercase();
    let mut offset = 0usize;
    while let Some(pos) = lower[offset..].find("font-family:") {
        let start = offset + pos + "font-family:".len();
        let end = html[start..].find([';', '}', '"', '\n']).map(|d| start + d).unwrap_or(html.len());
        let raw = &html[start..end];
        if let Some(first) = raw.split(',').next() {
            let clean = first.trim().trim_matches(|c| c == '\'' || c == '"').trim();
            if !clean.is_empty() && clean.len() <= 40 && !clean.starts_with("var(") {
                families.insert(clean.to_string());
            }
        }
        offset = end;
        if families.len() >= 8 {
            break;
        }
    }
    families.into_iter().collect()
}

fn extract_palette_hexes(html: &str) -> Vec<String> {
    let bytes = html.as_bytes();
    let mut hexes = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() && hexes.len() < 12 {
        if bytes[i] == b'#' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j - (i + 1) == 6 && (j >= bytes.len() || !bytes[j].is_ascii_alphanumeric()) {
                hexes.insert(html[i..j].to_uppercase());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    hexes.into_iter().collect()
}

fn extract_css_color_vars(html: &str) -> Vec<String> {
    let mut vars = BTreeSet::new();
    let mut rest = html;
    while let Some(idx) = rest.find("--") {
        let slice = &rest[idx..];
        let Some(colon) = slice.find(':') else { break };
        if colon <= 36 {
            let name = slice[..colon].trim();
            let valid_name = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            let after = &slice[colon + 1..];
            let end = after.find([';', '}']).unwrap_or(after.len().min(40));
            let val = after[..end].trim();
            if valid_name && (val.starts_with('#') || val.starts_with("rgb") || val.starts_with("hsl")) && val.len() <= 36 {
                vars.insert(format!("{name}: {val}"));
            }
        }
        rest = &slice[2..];
        if vars.len() >= 10 {
            break;
        }
    }
    vars.into_iter().collect()
}

/// Pure deterministic digest extractor from fetched HTML + inline CSS.
pub fn extract_reference_digest(url: &str, html: &str) -> ReferenceDigest {
    let title = between_tags(html, "<title", "</title>").into_iter().next();
    let description = extract_meta_description(html);
    let google_fonts = extract_google_fonts(html);
    let font_families = extract_font_families(html);
    let palette_hexes = extract_palette_hexes(html);
    let css_variables = extract_css_color_vars(html);
    let lower = html.to_lowercase();
    let landmarks = ["header", "nav", "main", "section", "aside", "footer"]
        .into_iter()
        .filter(|tag| lower.contains(&format!("<{tag}")))
        .map(str::to_string)
        .collect();
    let mut headings = between_tags(html, "<h1", "</h1>");
    headings.extend(between_tags(html, "<h2", "</h2>").into_iter().take(4));
    headings.truncate(6);

    ReferenceDigest {
        url: url.to_string(),
        title,
        description,
        google_fonts,
        font_families,
        palette_hexes,
        css_variables,
        landmarks,
        headings,
    }
}

/// Fetches a public reference URL with strict SSRF protection, bounded response size, and timeout,
/// returning a structured visual/CSS digest for Sora.
pub async fn browse_public_reference(raw_url: &str) -> Result<ReferenceDigest, String> {
    let url = validate_public_url(raw_url).await?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(FETCH_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("NomiDesignReference/1.0")
        .build()
        .map_err(|e| format!("couldn't build reference browser client: {e}"))?;

    let mut resp = client
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1")
        .send()
        .await
        .map_err(|e| format!("couldn't load {url}: {e}"))?;

    let status = resp.status();
    if status.is_redirection() {
        if let Some(loc) = resp.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()) {
            let next = url.join(loc).map_err(|_| "invalid redirect location".to_string())?;
            let checked = validate_public_url(next.as_str()).await?;
            resp = client
                .get(checked)
                .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1")
                .send()
                .await
                .map_err(|e| format!("couldn't follow redirect: {e}"))?;
        }
    }
    if !resp.status().is_success() {
        return Err(format!("reference URL returned HTTP {}", resp.status().as_u16()));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("failed reading response: {e}"))? {
        if bytes.len() + chunk.len() > MAX_HTML_BYTES {
            let take = MAX_HTML_BYTES - bytes.len();
            bytes.extend_from_slice(&chunk[..take]);
            break;
        }
        bytes.extend_from_slice(&chunk);
    }
    let html = String::from_utf8_lossy(&bytes);
    Ok(extract_reference_digest(url.as_str(), &html))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn blocks_private_and_non_http_urls() {
        assert!(validate_public_url("http://127.0.0.1:8080/admin").await.is_err());
        assert!(validate_public_url("http://localhost:3000").await.is_err());
        assert!(validate_public_url("file:///etc/passwd").await.is_err());
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data").await.is_err());
    }

    #[test]
    fn extracts_fonts_palette_css_vars_and_landmarks() {
        let html = r#"<!doctype html>
        <html>
          <head>
            <title>Studio Reference</title>
            <meta name="description" content="Minimal coffee roaster landing">
            <link href="https://fonts.googleapis.com/css2?family=Fraunces:wght@600;700&family=Plus+Jakarta+Sans:wght@400;600&display=swap" rel="stylesheet">
            <style>
              :root { --bg: #faf7f2; --ink: #1c1917; --accent: #b45309; }
              h1 { font-family: 'Fraunces', serif; }
            </style>
          </head>
          <body>
            <header><nav>Menu</nav></header>
            <main><section><h1>Fresh Roasts Daily</h1><h2>Origin Stories</h2></section></main>
            <footer>Contact</footer>
          </body>
        </html>"#;
        let digest = extract_reference_digest("https://example.com", html);
        assert_eq!(digest.title.as_deref(), Some("Studio Reference"));
        assert_eq!(digest.description.as_deref(), Some("Minimal coffee roaster landing"));
        assert!(digest.google_fonts.contains(&"Fraunces".to_string()));
        assert!(digest.google_fonts.contains(&"Plus Jakarta Sans".to_string()));
        assert!(digest.palette_hexes.contains(&"#FAF7F2".to_string()));
        assert!(digest.css_variables.iter().any(|v| v.contains("--accent: #b45309")));
        assert!(digest.landmarks.contains(&"header".to_string()) && digest.landmarks.contains(&"footer".to_string()));
        assert_eq!(digest.headings, vec!["Fresh Roasts Daily", "Origin Stories"]);
        let md = digest.to_markdown();
        assert!(md.contains("Studio Reference"));
        assert!(md.contains("Fraunces"));
        assert!(md.contains("#FAF7F2"));
        assert!(md.contains("Fresh Roasts Daily"));
    }

    #[tokio::test]
    async fn rejects_malformed_and_private_urls_in_browser_entrypoint() {
        assert!(validate_public_url("not a url").await.is_err());
        assert!(validate_public_url("http://").await.is_err());
        assert!(browse_public_reference("http://127.0.0.1:8080/internal").await.is_err());
    }
}
