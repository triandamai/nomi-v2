//! On-demand runtime font loader and cache for `.pen` screenshot rendering.
//!
//! Fetches any Google Font referenced in a `.pen` document on first use (via the CSS2 API with a
//! non-WOFF2 User-Agent so Google Fonts serves `.ttf` URLs directly, which `usvg::fontdb` parses
//! natively), caches downloaded `.ttf`/`.otf` files on disk and in memory, and falls back
//! gracefully to system fonts if a family is unavailable or offline.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

use resvg::usvg;
use serde_json::Value;

const GOOGLE_FONTS_BASE: &str = "https://fonts.googleapis.com";
const LEGACY_TTF_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; U; Intel Mac OS X 10_6_8; en-us) AppleWebKit/534.50";
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(600);
const MAX_FAMILIES_PER_DOC: usize = 8;
const MAX_WEIGHTS_PER_FAMILY: usize = 6;
const MAX_FONT_FILE_BYTES: usize = 2 * 1024 * 1024;

const SYSTEM_FAMILIES: &[&str] = &[
    "sans-serif",
    "serif",
    "monospace",
    "system-ui",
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
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
];

/// Extracts unique, valid, non-system font family names from `.pen` JSON files.
pub fn extract_font_families(files: &[(&str, &str)]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for (path, content) in files {
        if !path.ends_with(".pen") {
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<Value>(content) else {
            continue;
        };
        if let Some(vars) = parsed.get("variables").and_then(Value::as_object) {
            for (k, v) in vars {
                if !k.to_ascii_lowercase().contains("font") {
                    continue;
                }
                let val = v.get("value").unwrap_or(v);
                if let Some(s) = val.as_str() {
                    push_family(s, &mut seen, &mut out);
                } else if let Some(arr) = val.as_array() {
                    for entry in arr {
                        if let Some(s) = entry.get("value").and_then(Value::as_str).or_else(|| entry.as_str()) {
                            push_family(s, &mut seen, &mut out);
                        }
                    }
                }
            }
        }
        collect_node_fonts(&parsed, &mut seen, &mut out);
    }

    out.truncate(MAX_FAMILIES_PER_DOC);
    out
}

fn collect_node_fonts(node: &Value, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    if out.len() >= MAX_FAMILIES_PER_DOC {
        return;
    }
    if let Some(fam) = node.get("fontFamily").and_then(Value::as_str) {
        push_family(fam, seen, out);
    }
    if let Some(children) = node.get("children").and_then(Value::as_array) {
        for child in children {
            collect_node_fonts(child, seen, out);
        }
    }
    if let Some(descendants) = node.get("descendants").and_then(Value::as_object) {
        for ov in descendants.values() {
            collect_node_fonts(ov, seen, out);
        }
    }
}

fn push_family(raw: &str, seen: &mut HashSet<String>, out: &mut Vec<String>) {
    if out.len() >= MAX_FAMILIES_PER_DOC {
        return;
    }
    let primary = raw
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(|c| c == '"' || c == '\'');
    if primary.is_empty() || primary.starts_with('$') || primary.len() > 64 {
        return;
    }
    if !primary
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
    {
        return;
    }
    let lower = primary.to_ascii_lowercase();
    if SYSTEM_FAMILIES.contains(&lower.as_str()) {
        return;
    }
    if seen.insert(lower) {
        out.push(primary.to_string());
    }
}

/// Parses `.ttf` / `.otf` `url(...)` links from a Google Fonts CSS2 response.
pub fn parse_font_urls_from_css(css: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut seen = HashSet::new();
    let mut rest = css;
    while let Some(idx) = rest.find("url(") {
        rest = &rest[idx + 4..];
        let Some(end) = rest.find(')') else { break };
        let candidate = rest[..end].trim().trim_matches(|c| c == '"' || c == '\'');
        rest = &rest[end + 1..];
        let lower = candidate.to_ascii_lowercase();
        let is_http = lower.starts_with("https://") || lower.starts_with("http://");
        let is_supported = lower.ends_with(".ttf") || lower.ends_with(".otf");
        if is_http && is_supported && seen.insert(candidate.to_string()) {
            urls.push(candidate.to_string());
            if urls.len() >= MAX_WEIGHTS_PER_FAMILY {
                break;
            }
        }
    }
    urls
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
    family
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("+")
}

fn pick_first_loaded<'a>(
    loaded: &HashSet<String>,
    candidates: &[&'a str],
    fallback: &'a str,
) -> &'a str {
    candidates
        .iter()
        .copied()
        .find(|name| loaded.contains(&name.to_ascii_lowercase()))
        .unwrap_or(fallback)
}

const WEIGHT_NAMES: [(u16, &[&str]); 7] = [
    (100, &["Thin"]),
    (200, &["ExtraLight", "Extra Light"]),
    (300, &["Light"]),
    (500, &["Medium"]),
    (600, &["SemiBold", "Semi Bold"]),
    (800, &["ExtraBold", "Extra Bold"]),
    (900, &["Black"]),
];

fn plain_family_name(family: &str, weight: u16) -> Option<&str> {
    let (_, names) = WEIGHT_NAMES.iter().find(|(w, _)| *w == weight)?;
    names
        .iter()
        .find_map(|name| family.strip_suffix(name)?.strip_suffix(' '))
        .filter(|plain| !plain.is_empty())
}

fn group_under_plain_family(db: &mut usvg::fontdb::Database, face: usvg::fontdb::ID) {
    let Some(mut info) = db.face(face).cloned() else { return };
    let plain: Vec<_> = info
        .families
        .iter()
        .filter_map(|(family, language)| Some((plain_family_name(family, info.weight.0)?.to_string(), *language)))
        .collect();
    if plain.is_empty() {
        return;
    }
    info.families.extend(plain);
    db.remove_face(face);
    db.push_face_info(info);
}

fn build_database(extra_blobs: &[Vec<u8>]) -> (Arc<usvg::fontdb::Database>, HashSet<String>) {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    for blob in extra_blobs {
        for face in db.load_font_source(usvg::fontdb::Source::Binary(Arc::new(blob.clone()))) {
            group_under_plain_family(&mut db, face);
        }
    }
    let loaded: HashSet<String> = db
        .faces()
        .flat_map(|f| f.families.iter().map(|(fam, _)| fam.to_ascii_lowercase()))
        .collect();
    db.set_sans_serif_family(pick_first_loaded(
        &loaded,
        &[
            "Inter",
            "Plus Jakarta Sans",
            "DejaVu Sans",
            "Helvetica Neue",
            "Helvetica",
            "Arial",
            "Liberation Sans",
        ],
        "DejaVu Sans",
    ));
    db.set_serif_family(pick_first_loaded(
        &loaded,
        &[
            "EB Garamond",
            "Fraunces",
            "DejaVu Serif",
            "Georgia",
            "Times New Roman",
            "Liberation Serif",
        ],
        "DejaVu Serif",
    ));
    db.set_monospace_family(pick_first_loaded(
        &loaded,
        &[
            "IBM Plex Mono",
            "JetBrains Mono",
            "DejaVu Sans Mono",
            "Menlo",
            "SF Mono",
            "Courier New",
            "Liberation Mono",
        ],
        "DejaVu Sans Mono",
    ));
    (Arc::new(db), loaded)
}

struct FontCacheState {
    db: Arc<usvg::fontdb::Database>,
    extra_blobs: Vec<Vec<u8>>,
    loaded_families: HashSet<String>,
    failed: HashMap<String, Instant>,
}

/// Process-wide dynamic font loader and cache backed by system fonts + on-demand Google Fonts.
pub struct FontCache {
    base_url: String,
    cache_dir: PathBuf,
    http: reqwest::Client,
    state: RwLock<FontCacheState>,
}

fn weights_cache_dir(root: PathBuf) -> PathBuf {
    root.join("weights-300-800")
}

impl FontCache {
    /// Returns the shared process-wide font cache.
    pub fn global() -> &'static Self {
        static CACHE: OnceLock<FontCache> = OnceLock::new();
        CACHE.get_or_init(|| {
            let cache_dir = std::env::var("NOMI_FONT_CACHE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| std::env::temp_dir().join("nomi-font-cache"));
            Self::new_with_base(GOOGLE_FONTS_BASE.to_string(), weights_cache_dir(cache_dir))
        })
    }

    /// Creates a font cache pointed at a custom base URL and cache directory (used by tests).
    pub fn new_with_base(base_url: String, cache_dir: PathBuf) -> Self {
        let http = reqwest::Client::builder()
            .timeout(HTTP_TIMEOUT)
            .user_agent(LEGACY_TTF_USER_AGENT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        // Preload any `.ttf`/`.otf` files already cached on disk from earlier runs.
        let mut extra_blobs = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&cache_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    load_dir_fonts(&p, &mut extra_blobs);
                }
            }
        }

        let (db, loaded_families) = build_database(&extra_blobs);
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            cache_dir,
            http,
            state: RwLock::new(FontCacheState {
                db,
                extra_blobs,
                loaded_families,
                failed: HashMap::new(),
            }),
        }
    }

    /// Returns the currently loaded font database without performing network I/O.
    pub fn current_db(&self) -> Arc<usvg::fontdb::Database> {
        self.state
            .read()
            .map(|s| Arc::clone(&s.db))
            .unwrap_or_else(|e| Arc::clone(&e.into_inner().db))
    }

    /// Ensures every requested font family is loaded (fetching from Google Fonts into the local
    /// cache if needed) and returns an `Arc<usvg::fontdb::Database>` ready for `resvg`.
    pub async fn ensure_loaded(&self, families: &[String]) -> Arc<usvg::fontdb::Database> {
        if families.is_empty() {
            return self.current_db();
        }

        let missing: Vec<String> = {
            let guard = match self.state.read() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            let now = Instant::now();
            let list: Vec<String> = families
                .iter()
                .filter(|fam| {
                    let key = fam.to_ascii_lowercase();
                    if guard.loaded_families.contains(&key) {
                        return false;
                    }
                    if let Some(ts) = guard.failed.get(&key) {
                        if now.duration_since(*ts) < NEGATIVE_CACHE_TTL {
                            return false;
                        }
                    }
                    true
                })
                .cloned()
                .collect();
            if list.is_empty() {
                return Arc::clone(&guard.db);
            }
            list
        };

        let fetched: Vec<(String, Vec<Vec<u8>>)> = {
            use futures::stream::{self, StreamExt};
            let cache_dir = self.cache_dir.clone();
            let http = self.http.clone();
            let base_url = self.base_url.clone();
            stream::iter(missing)
                .map(|family| {
                    let cache_dir = cache_dir.clone();
                    let http = http.clone();
                    let base_url = base_url.clone();
                    async move {
                        let slug = family_slug(&family);
                        let fam_dir = cache_dir.join(&slug);
                        let mut blobs = Vec::new();
                        load_dir_fonts(&fam_dir, &mut blobs);
                        if blobs.is_empty() {
                            blobs = fetch_google_font_with(&http, &base_url, &family, &fam_dir).await;
                        }
                        (family.to_ascii_lowercase(), blobs)
                    }
                })
                .buffer_unordered(8)
                .collect()
                .await
        };

        let mut newly_loaded: Vec<(String, Vec<Vec<u8>>)> = Vec::new();
        let mut newly_failed: Vec<String> = Vec::new();
        for (key, blobs) in fetched {
            if blobs.is_empty() {
                newly_failed.push(key);
            } else {
                newly_loaded.push((key, blobs));
            }
        }

        let blobs_to_build: Option<Vec<Vec<u8>>> = {
            let mut guard = match self.state.write() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            let now = Instant::now();
            for key in newly_failed {
                guard.failed.insert(key, now);
            }
            if newly_loaded.is_empty() {
                return Arc::clone(&guard.db);
            }
            for (key, blobs) in newly_loaded {
                guard.failed.remove(&key);
                guard.extra_blobs.extend(blobs);
                guard.loaded_families.insert(key);
            }
            Some(guard.extra_blobs.clone())
        };

        if let Some(extra_blobs) = blobs_to_build {
            let built = tokio::task::spawn_blocking(move || build_database(&extra_blobs)).await;
            let mut guard = match self.state.write() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            if let Ok((db, loaded_from_db)) = built {
                guard.db = db;
                guard.loaded_families.extend(loaded_from_db);
            }
            return Arc::clone(&guard.db);
        }

        let guard = match self.state.read() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        Arc::clone(&guard.db)
    }

}

async fn fetch_google_font_with(http: &reqwest::Client, base_url: &str, family: &str, fam_dir: &Path) -> Vec<Vec<u8>> {
    let encoded = encode_family_query(family);
    let css_url = format!("{base_url}/css2?family={encoded}:wght@300;400;500;600;700;800");
    let resp = match http.get(&css_url).send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            tracing::debug!(family, status = %r.status(), "google fonts css2 request did not succeed");
            return Vec::new();
        }
        Err(err) => {
            tracing::debug!(family, error = %err, "google fonts css2 request failed");
            return Vec::new();
        }
    };
    let Ok(css) = resp.text().await else {
        return Vec::new();
    };
    let urls = parse_font_urls_from_css(&css);
    if urls.is_empty() {
        return Vec::new();
    }

    let _ = std::fs::create_dir_all(fam_dir);
    use futures::stream::{self, StreamExt};
    stream::iter(urls.into_iter().enumerate())
        .map(|(idx, url)| {
            let http = http.clone();
            let fam_dir = fam_dir.to_path_buf();
            async move {
                let Ok(r) = http.get(&url).send().await else {
                    return None;
                };
                if !r.status().is_success() {
                    return None;
                }
                let Ok(bytes) = r.bytes().await else {
                    return None;
                };
                if bytes.is_empty() || bytes.len() > MAX_FONT_FILE_BYTES {
                    return None;
                }
                let ext = if url.to_ascii_lowercase().ends_with(".otf") { "otf" } else { "ttf" };
                let _ = std::fs::write(fam_dir.join(format!("w{idx}.{ext}")), &bytes);
                Some(bytes.to_vec())
            }
        })
        .buffer_unordered(4)
        .filter_map(|b| async move { b })
        .collect()
        .await
}

fn load_dir_fonts(dir: &Path, out: &mut Vec<Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext != "ttf" && ext != "otf" {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&p) {
            if !bytes.is_empty() && bytes.len() <= MAX_FONT_FILE_BYTES {
                out.push(bytes);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn extracts_unique_non_system_font_families_from_pen() {
        let pen = json!({
            "version": "1.0",
            "variables": {
                "font-heading": { "type": "string", "value": "Instrument Serif" },
                "font-body": { "type": "string", "value": "Plus Jakarta Sans, sans-serif" },
                "color-bg": { "type": "color", "value": "#FFFFFF" }
            },
            "children": [
                {
                    "type": "frame",
                    "id": "home",
                    "children": [
                        { "type": "text", "id": "t1", "fontFamily": "$font-heading", "content": "Hello" },
                        { "type": "text", "id": "t2", "fontFamily": "Space Grotesk", "content": "World" },
                        { "type": "text", "id": "t3", "fontFamily": "sans-serif", "content": "Ignored" },
                        { "type": "text", "id": "t4", "fontFamily": "Instrument Serif", "content": "Dup" }
                    ]
                }
            ]
        })
        .to_string();

        let families = extract_font_families(&[("canvas.pen", pen.as_str())]);
        assert_eq!(
            families,
            vec!["Plus Jakarta Sans", "Instrument Serif", "Space Grotesk"]
        );
    }

    #[test]
    fn parses_ttf_and_otf_urls_from_google_fonts_css() {
        let css = r#"
@font-face {
  font-family: 'Fraunces';
  font-style: normal;
  font-weight: 400;
  src: url(https://fonts.gstatic.com/s/fraunces/v31/regular.ttf) format('truetype');
}
@font-face {
  font-family: 'Fraunces';
  font-style: normal;
  font-weight: 600;
  src: url(https://fonts.gstatic.com/s/fraunces/v31/semibold.ttf) format('truetype');
}
@font-face {
  font-family: 'Fraunces';
  src: url(https://fonts.gstatic.com/s/fraunces/v31/ignore.woff2) format('woff2');
}
"#;
        let urls = parse_font_urls_from_css(css);
        assert_eq!(
            urls,
            vec![
                "https://fonts.gstatic.com/s/fraunces/v31/regular.ttf",
                "https://fonts.gstatic.com/s/fraunces/v31/semibold.ttf",
            ]
        );
    }

    fn unnamed_face(family: &str, weight: u16) -> usvg::fontdb::FaceInfo {
        usvg::fontdb::FaceInfo {
            id: usvg::fontdb::ID::dummy(),
            source: usvg::fontdb::Source::Binary(Arc::new(Vec::<u8>::new())),
            index: 0,
            families: vec![(family.to_string(), usvg::fontdb::Language::English_UnitedStates)],
            post_script_name: family.replace(' ', ""),
            style: usvg::fontdb::Style::Normal,
            weight: usvg::fontdb::Weight(weight),
            stretch: usvg::fontdb::Stretch::Normal,
            monospaced: false,
        }
    }

    #[test]
    fn every_downloaded_weight_answers_to_the_family_a_design_names() {
        let mut db = usvg::fontdb::Database::new();
        for (family, weight) in [
            ("Plus Jakarta Sans Light", 300),
            ("Plus Jakarta Sans", 400),
            ("Plus Jakarta Sans Medium", 500),
            ("Plus Jakarta Sans SemiBold", 600),
            ("Plus Jakarta Sans", 700),
            ("Plus Jakarta Sans ExtraBold", 800),
        ] {
            let face = db.push_face_info(unnamed_face(family, weight));
            group_under_plain_family(&mut db, face);
        }

        for weight in [300, 400, 500, 600, 700, 800] {
            let face = db
                .query(&usvg::fontdb::Query {
                    families: &[usvg::fontdb::Family::Name("Plus Jakarta Sans")],
                    weight: usvg::fontdb::Weight(weight),
                    stretch: usvg::fontdb::Stretch::Normal,
                    style: usvg::fontdb::Style::Normal,
                })
                .and_then(|id| db.face(id))
                .expect("the family should have a face");
            assert_eq!(face.weight.0, weight);
        }
    }

    #[test]
    fn a_family_whose_own_name_ends_in_a_weight_keeps_it() {
        assert_eq!(plain_family_name("Archivo Black", 400), None);
        assert_eq!(plain_family_name("Fraunces", 700), None);
        assert_eq!(plain_family_name("Fraunces SemiBold", 600), Some("Fraunces"));
        assert_eq!(plain_family_name("Inter Extra Light", 200), Some("Inter"));
        assert_eq!(plain_family_name("Medium", 500), None);
    }

    #[tokio::test]
    async fn fetches_caches_on_disk_and_negative_caches_missing_fonts() {
        let server = MockServer::start().await;
        let ttf_url = format!("{}/fonts/custom.ttf", server.uri());
        let css_body = format!(
            "@font-face {{ font-family: 'NomiTestFont'; font-weight: 400; src: url({ttf_url}) format('truetype'); }}"
        );

        Mock::given(method("GET"))
            .and(path("/css2"))
            .respond_with(move |req: &wiremock::Request| {
                let q = req.url.query().unwrap_or("");
                if q.contains("NomiTestFont") {
                    ResponseTemplate::new(200).set_body_string(css_body.clone())
                } else {
                    ResponseTemplate::new(400)
                }
            })
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/fonts/custom.ttf"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"fake-ttf-bytes".to_vec()))
            .expect(1)
            .mount(&server)
            .await;

        let dir = std::env::temp_dir().join(format!("nomi-font-test-{}", uuid::Uuid::new_v4()));
        let cache = FontCache::new_with_base(server.uri(), dir.clone());

        let _db1 = cache
            .ensure_loaded(&["NomiTestFont".to_string(), "UnknownFontXYZ".to_string()])
            .await;
        // Second call hits memory cache & negative cache (expect(1) on /fonts/custom.ttf enforces no re-fetch).
        let _db2 = cache
            .ensure_loaded(&["NomiTestFont".to_string(), "UnknownFontXYZ".to_string()])
            .await;

        assert!(dir.join("nomitestfont").join("w0.ttf").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fonts_cached_with_fewer_weights_are_fetched_again() {
        let configured = PathBuf::from("/var/cache/nomi-fonts");
        let dir = weights_cache_dir(configured.clone());
        assert!(dir.starts_with(&configured));
        assert_ne!(dir, configured);
        assert_ne!(dir, configured.join("html"));
    }

    #[test]
    fn build_database_sets_valid_host_sans_serif_and_mono_fallbacks() {
        let dir = std::env::temp_dir().join(format!("nomi-font-empty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create temp font cache dir");
        let cache = FontCache::new_with_base("http://127.0.0.1:0".to_string(), dir.clone());
        let db = cache.current_db();

        for (label, family) in [
            ("sans-serif", usvg::fontdb::Family::SansSerif),
            ("serif", usvg::fontdb::Family::Serif),
            ("monospace", usvg::fontdb::Family::Monospace),
        ] {
            let resolved = db.query(&usvg::fontdb::Query {
                families: &[family],
                weight: usvg::fontdb::Weight::NORMAL,
                stretch: usvg::fontdb::Stretch::Normal,
                style: usvg::fontdb::Style::Normal,
            });
            assert!(
                resolved.is_some(),
                "expected {label} fallback family to resolve on host without DejaVu Sans"
            );
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_ttf_user_agent_avoids_msie8_eot_fallback() {
        assert!(!LEGACY_TTF_USER_AGENT.contains("MSIE 8"));
        assert!(LEGACY_TTF_USER_AGENT.contains("AppleWebKit"));
    }
}
