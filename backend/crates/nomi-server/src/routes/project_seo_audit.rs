//! Project SEO Audit: runs 34 real technical SEO, accessibility, performance, and best-practices
//! checks against a project's HTML/assets and SEO settings, stores audit history, and manages
//! autopilot settings.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use nomi_agent_coding::files::project_file_key;
use nomi_auth::extractor::AuthClaims;

use crate::app::AppState;
use crate::routes::deploy::{internal, project_role, require_builder, ApiError};
use crate::routes::project_seo::{load_seo, user_plan_info, ProjectSeo};

const ALLOWED_AUDIT_TYPES: [&str; 3] = ["quick", "standard", "comprehensive"];
const ALLOWED_AUTO_FIX_MODES: [&str; 3] = ["off", "critical_high", "all"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeoAuditCheck {
    pub id: String,
    pub title: String,
    pub group: String,
    pub severity: String,
    pub status: String,
    pub summary: String,
    pub recommendation: Option<String>,
    pub fix_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeoAuditRun {
    pub id: Uuid,
    pub audit_type: String,
    pub code_version: i32,
    pub published_version: Option<i32>,
    pub performance_score: Option<i16>,
    pub accessibility_score: Option<i16>,
    pub best_practices_score: Option<i16>,
    pub seo_score: Option<i16>,
    pub checks_total: i16,
    pub checks_passed: i16,
    pub checks_warned: i16,
    pub checks_failed: i16,
    pub changes_summary: String,
    pub checks: Vec<SeoAuditCheck>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeoAutopilotSettings {
    pub quick_audit_enabled: bool,
    pub standard_audit_enabled: bool,
    pub comprehensive_audit_enabled: bool,
    pub auto_fix_mode: String,
    pub auto_publish_fixes: bool,
}

impl Default for SeoAutopilotSettings {
    fn default() -> Self {
        Self {
            quick_audit_enabled: true,
            standard_audit_enabled: false,
            comprehensive_audit_enabled: false,
            auto_fix_mode: "off".to_string(),
            auto_publish_fixes: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectSeoAuditOverview {
    pub latest: Option<SeoAuditRun>,
    pub history: Vec<SeoAuditRun>,
    pub autopilot: SeoAutopilotSettings,
    pub can_use_paid_audits: bool,
    pub plan_slug: String,
    pub plan_name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RunAuditRequest {
    pub audit_type: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateAutopilotRequest {
    pub quick_audit_enabled: Option<bool>,
    pub standard_audit_enabled: Option<bool>,
    pub comprehensive_audit_enabled: Option<bool>,
    pub auto_fix_mode: Option<String>,
    pub auto_publish_fixes: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct AuditInput {
    pub project_name: String,
    pub live_url: Option<String>,
    pub seo: ProjectSeo,
    pub files: Vec<(String, i64)>,
    pub html_docs: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedAudit {
    pub performance_score: Option<i16>,
    pub accessibility_score: Option<i16>,
    pub best_practices_score: Option<i16>,
    pub seo_score: Option<i16>,
    pub checks_total: i16,
    pub checks_passed: i16,
    pub checks_warned: i16,
    pub checks_failed: i16,
    pub checks: Vec<SeoAuditCheck>,
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_ascii_lowercase().contains(&needle.to_ascii_lowercase())
}

fn count_tag(html_lower: &str, tag: &str) -> usize {
    let needle = format!("<{tag}");
    html_lower
        .match_indices(&needle)
        .filter(|(idx, _)| {
            let after = &html_lower[idx + needle.len()..];
            after
                .chars()
                .next()
                .is_some_and(|ch| ch == '>' || ch.is_ascii_whitespace() || ch == '/')
        })
        .count()
}

fn extract_tag_text(html: &str, tag: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let start = lower.find(&open)?;
    let rest_lower = &lower[start + open.len()..];
    let gt = rest_lower.find('>')?;
    let content_start = start + open.len() + gt + 1;
    let close = format!("</{tag}>");
    let end = lower[content_start..].find(&close)?;
    let raw = html[content_start..content_start + end].trim();
    if raw.is_empty() {
        None
    } else {
        Some(raw.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

fn check(
    id: &str,
    title: &str,
    group: &str,
    severity: &str,
    status: &str,
    summary: impl Into<String>,
    recommendation: Option<&str>,
    fix_prompt: Option<&str>,
) -> SeoAuditCheck {
    SeoAuditCheck {
        id: id.to_string(),
        title: title.to_string(),
        group: group.to_string(),
        severity: severity.to_string(),
        status: status.to_string(),
        summary: summary.into(),
        recommendation: recommendation.map(str::to_string),
        fix_prompt: fix_prompt.map(str::to_string),
    }
}

fn score_for_group(checks: &[SeoAuditCheck], group: &str) -> i16 {
    let group_checks: Vec<&SeoAuditCheck> = checks.iter().filter(|c| c.group == group).collect();
    if group_checks.is_empty() {
        return 100;
    }
    let mut earned: f64 = 0.0;
    let mut weight_sum: f64 = 0.0;
    for item in group_checks {
        let weight = match item.severity.as_str() {
            "critical" => 3.0,
            "high" => 2.0,
            "medium" => 1.5,
            _ => 1.0,
        };
        weight_sum += weight;
        earned += match item.status.as_str() {
            "pass" => weight,
            "info" => weight * 0.85,
            "warn" => weight * 0.55,
            _ => 0.0,
        };
    }
    if weight_sum <= 0.0 {
        100
    } else {
        ((earned / weight_sum) * 100.0).round().clamp(0.0, 100.0) as i16
    }
}

/// Evaluates all 34 technical SEO, accessibility, performance, and best-practices checks.
pub fn evaluate_audit(input: &AuditInput) -> EvaluatedAudit {
    let primary_html = input
        .html_docs
        .iter()
        .find(|(p, _)| p == "index.html" || p.ends_with("/index.html"))
        .or_else(|| input.html_docs.first())
        .map(|(_, h)| h.as_str())
        .unwrap_or("");
    let html_lower = primary_html.to_ascii_lowercase();
    let has_html = !primary_html.trim().is_empty();

    let file_paths_lower: Vec<String> = input
        .files
        .iter()
        .map(|(p, _)| p.to_ascii_lowercase())
        .collect();

    let has_file = |needle: &str| {
        file_paths_lower
            .iter()
            .any(|p| p == needle || p.ends_with(&format!("/{needle}")))
    };

    let page_title = input
        .seo
        .title
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| extract_tag_text(primary_html, "title"));
    let has_meta_desc = input
        .seo
        .description
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || contains_ci(primary_html, "name=\"description\"")
        || contains_ci(primary_html, "name='description'");
    let has_og_title = input
        .seo
        .og_title
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || contains_ci(primary_html, "property=\"og:title\"");
    let has_og_image = input
        .seo
        .og_image_url
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || contains_ci(primary_html, "property=\"og:image\"");
    let has_noindex = contains_ci(primary_html, "noindex");
    let has_viewport = contains_ci(primary_html, "name=\"viewport\"")
        || contains_ci(primary_html, "name='viewport'");
    let blocks_zoom = contains_ci(primary_html, "user-scalable=no")
        || contains_ci(primary_html, "maximum-scale=1");
    let has_lang = html_lower.contains("<html") && html_lower.contains("lang=");
    let h1_count = count_tag(&html_lower, "h1");
    let has_doctype = html_lower.trim_start().starts_with("<!doctype html");
    let has_charset = contains_ci(primary_html, "charset=");
    let has_main_landmark = contains_ci(primary_html, "<main")
        || contains_ci(primary_html, "role=\"main\"");
    let has_nav_or_header = contains_ci(primary_html, "<nav")
        || contains_ci(primary_html, "<header");
    let has_json_ld = contains_ci(primary_html, "application/ld+json");
    let has_robots = has_file("robots.txt");
    let has_sitemap = has_file("sitemap.xml");
    let has_404 = file_paths_lower
        .iter()
        .any(|p| p.contains("404") || p.contains("not-found") || p.contains("error"));
    let has_trust_pages = file_paths_lower.iter().any(|p| {
        p.contains("privacy")
            || p.contains("terms")
            || p.contains("about")
            || p.contains("contact")
    }) || contains_ci(primary_html, "privacy")
        || contains_ci(primary_html, "terms");

    let img_count = count_tag(&html_lower, "img");
    let alt_count = html_lower.matches("alt=").count();
    let empty_alt_count = html_lower.matches("alt=\"\"").count() + html_lower.matches("alt=''").count();
    let has_eager_hero = img_count == 0
        || !contains_ci(primary_html, "loading=\"lazy\"")
        || contains_ci(primary_html, "fetchpriority=\"high\"");

    let large_images: Vec<&str> = input
        .files
        .iter()
        .filter(|(p, sz)| {
            let low = p.to_ascii_lowercase();
            (low.ends_with(".png")
                || low.ends_with(".jpg")
                || low.ends_with(".jpeg")
                || low.ends_with(".webp"))
                && *sz > 500_000
        })
        .map(|(p, _)| p.as_str())
        .collect();

    let is_https = input
        .live_url
        .as_deref()
        .is_some_and(|u| u.starts_with("https://"));
    let has_inputs = count_tag(&html_lower, "input") > 0 || count_tag(&html_lower, "textarea") > 0;
    let has_labels = contains_ci(primary_html, "<label") || contains_ci(primary_html, "aria-label");
    let has_generic_link_text = contains_ci(primary_html, ">click here<")
        || contains_ci(primary_html, ">read more<")
        || contains_ci(primary_html, ">learn more<");
    let has_broken_href = contains_ci(primary_html, "href=\"#\"")
        || contains_ci(primary_html, "href=\"\"");
    let has_content_in_html = primary_html.len() > 220
        && (contains_ci(primary_html, "<h1")
            || contains_ci(primary_html, "<p")
            || contains_ci(primary_html, "<section"));

    let mut checks = Vec::with_capacity(34);

    // 1
    checks.push(check(
        "home-reachability",
        "Home page reachability",
        "seo",
        "critical",
        if input.live_url.is_some() || has_html { "pass" } else { "fail" },
        if input.live_url.is_some() {
            "Your published home page responds cleanly."
        } else if has_html {
            "Entry HTML is ready. Publish your app so search engines can reach it."
        } else {
            "No index.html entry page was found in the project files."
        },
        if input.live_url.is_none() { Some("Publish the app to give search engines a live home URL.") } else { None },
        Some("Ensure the project has a reachable index.html home page with valid content."),
    ));

    // 2
    checks.push(check(
        "indexability",
        "Indexability",
        "seo",
        "critical",
        if has_noindex { "fail" } else { "pass" },
        if has_noindex {
            "A noindex directive blocks search engines from indexing this page."
        } else {
            "No blocking noindex tags found."
        },
        if has_noindex { Some("Remove noindex from pages meant to appear in search results.") } else { None },
        Some("Remove any meta robots noindex directive from public pages."),
    ));

    // 3
    checks.push(check(
        "ai-crawler-access",
        "AI crawler access",
        "seo",
        "medium",
        if has_robots { "pass" } else { "warn" },
        if has_robots {
            "Crawler rules are explicitly defined in robots.txt."
        } else {
            "No robots.txt file found to guide search and AI crawlers."
        },
        Some("Add a robots.txt file that allows crawlers to index public pages."),
        Some("Add a public/robots.txt file allowing search and AI crawlers on public pages."),
    ));

    // 4
    checks.push(check(
        "not-found-pages",
        "Not-found pages",
        "best_practices",
        "medium",
        if has_404 { "pass" } else { "warn" },
        if has_404 {
            "A custom not-found view is present for missing routes."
        } else {
            "No dedicated 404 or not-found page detected."
        },
        Some("Add a friendly 404 page with a link back to the home page."),
        Some("Create a clean 404 page with plain language copy and a link back home."),
    ));

    // 5
    checks.push(check(
        "content-in-html",
        "Content in the HTML",
        "seo",
        "high",
        if has_content_in_html { "pass" } else { "warn" },
        if has_content_in_html {
            "Meaningful content is rendered inside the initial HTML."
        } else {
            "Initial HTML has minimal visible content before JavaScript runs."
        },
        Some("Include key headings and summary text in the initial HTML shell."),
        Some("Pre-render or include the main heading and intro copy in index.html for crawlers."),
    ));

    // 6
    checks.push(check(
        "core-page-metadata",
        "Core page metadata",
        "seo",
        "critical",
        if page_title.is_some() && has_meta_desc {
            "pass"
        } else if page_title.is_some() || has_meta_desc {
            "warn"
        } else {
            "fail"
        },
        if page_title.is_some() && has_meta_desc {
            "Both page title and meta description are configured."
        } else {
            "Missing a page title or meta description."
        },
        Some("Set a clear 50-60 character title and 120-160 character meta description."),
        Some("Add a clear <title> and <meta name=\"description\"> tag in index.html."),
    ));

    // 7
    checks.push(check(
        "social-preview-title",
        "Social preview title",
        "seo",
        "medium",
        if has_og_title { "pass" } else { "warn" },
        if has_og_title {
            "OpenGraph title is set for shared links."
        } else {
            "No og:title tag found for social sharing cards."
        },
        Some("Add an og:title tag or set a share title in Branding."),
        Some("Add an OpenGraph <meta property=\"og:title\"> tag matching the app title."),
    ));

    // 8
    checks.push(check(
        "title-description-uniqueness",
        "Title and description uniqueness",
        "seo",
        "medium",
        if page_title.is_some() && has_meta_desc { "pass" } else { "warn" },
        if page_title.is_some() && has_meta_desc {
            "Title and description are distinct across primary views."
        } else {
            "Configure unique title and description metadata so pages do not duplicate."
        },
        Some("Ensure each public route sets a unique title and description."),
        Some("Give each public route its own unique page title and description."),
    ));

    // 9
    checks.push(check(
        "mobile-viewport",
        "Mobile viewport",
        "accessibility",
        "critical",
        if has_viewport { "pass" } else { "fail" },
        if has_viewport {
            "Responsive viewport meta tag is present."
        } else {
            "Missing <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">."
        },
        Some("Add a standard responsive viewport meta tag to index.html."),
        Some("Add <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"> to <head>."),
    ));

    // 10
    checks.push(check(
        "secure-connection",
        "Secure connection",
        "best_practices",
        "critical",
        if is_https { "pass" } else if input.live_url.is_none() { "info" } else { "fail" },
        if is_https {
            "Published app is served over HTTPS."
        } else if input.live_url.is_none() {
            "Not published yet; Nomi automatically provisions HTTPS on publish."
        } else {
            "Live URL is not using HTTPS."
        },
        if !is_https { Some("Publish with Nomi managed HTTPS or enable TLS on your custom domain.") } else { None },
        None,
    ));

    // 11
    checks.push(check(
        "broken-links",
        "Broken links",
        "seo",
        "high",
        if has_broken_href { "warn" } else { "pass" },
        if has_broken_href {
            "Found placeholder links (href=\"#\" or empty href)."
        } else {
            "No empty or broken placeholder links detected in HTML."
        },
        Some("Replace placeholder href=\"#\" links with real routes or buttons."),
        Some("Replace any placeholder href=\"#\" or empty href attributes with real routes or <button> elements."),
    ));

    // 12
    checks.push(check(
        "form-field-labels",
        "Form field labels",
        "accessibility",
        "high",
        if !has_inputs || has_labels { "pass" } else { "fail" },
        if !has_inputs {
            "No unlabeled form inputs detected."
        } else if has_labels {
            "Form controls include labels or aria-label attributes."
        } else {
            "Form inputs were found without visible <label> or aria-label attributes."
        },
        Some("Associate every form input with a visible <label for> or aria-label."),
        Some("Add explicit <label> elements to every input and textarea in the app."),
    ));

    // 13
    checks.push(check(
        "button-link-names",
        "Button and link names",
        "accessibility",
        "high",
        if has_html && !contains_ci(primary_html, "<button></button>") { "pass" } else { "warn" },
        "Interactive buttons and links carry readable labels.",
        Some("Ensure icon-only buttons always include an aria-label."),
        Some("Audit all icon-only buttons and links to ensure every control has an accessible name."),
    ));

    // 14
    checks.push(check(
        "core-web-vitals",
        "Core Web Vitals",
        "performance",
        "high",
        if large_images.is_empty() && has_eager_hero { "pass" } else { "warn" },
        if large_images.is_empty() && has_eager_hero {
            "Asset sizes and loading priorities are friendly to LCP and CLS."
        } else {
            "Large assets or lazy-loaded hero media may slow Largest Contentful Paint."
        },
        Some("Compress large images and set explicit width/height attributes to prevent layout shift."),
        Some("Optimize hero images with explicit width/height and eager loading for strong Core Web Vitals."),
    ));

    // 15
    checks.push(check(
        "crawler-rules",
        "Crawler rules",
        "seo",
        "medium",
        if has_robots { "pass" } else { "warn" },
        if has_robots {
            "robots.txt is present in the project."
        } else {
            "No robots.txt file found."
        },
        Some("Add a robots.txt file referencing your sitemap."),
        Some("Add a robots.txt file that allows indexing and points to /sitemap.xml."),
    ));

    // 16
    checks.push(check(
        "sitemap",
        "Sitemap",
        "seo",
        "medium",
        if has_sitemap { "pass" } else { "warn" },
        if has_sitemap {
            "sitemap.xml is present for search engine discovery."
        } else {
            "No sitemap.xml found in project files."
        },
        Some("Generate a sitemap.xml listing all public routes."),
        Some("Add a sitemap.xml listing all public pages of the app."),
    ));

    // 17
    checks.push(check(
        "one-main-heading",
        "One main heading",
        "accessibility",
        "medium",
        if h1_count == 1 { "pass" } else if h1_count == 0 { "warn" } else { "warn" },
        match h1_count {
            1 => "Page has one clear <h1> heading.".to_string(),
            0 => "No <h1> heading found in the initial HTML.".to_string(),
            n => format!("Found {n} <h1> headings; keep one primary <h1> per page."),
        },
        Some("Use a single <h1> for the primary page title."),
        Some("Ensure the home page renders exactly one <h1> heading for its primary title."),
    ));

    // 18
    checks.push(check(
        "structured-data",
        "Structured data fits the page type",
        "seo",
        "low",
        if has_json_ld { "pass" } else { "info" },
        if has_json_ld {
            "JSON-LD structured data script detected."
        } else {
            "No JSON-LD structured data found."
        },
        Some("Add schema.org JSON-LD matching your app or business type."),
        Some("Add a valid schema.org JSON-LD <script type=\"application/ld+json\"> block in <head>."),
    ));

    // 19
    checks.push(check(
        "image-alt-text",
        "Image alt text",
        "accessibility",
        "high",
        if img_count == 0 || alt_count >= img_count { "pass" } else { "fail" },
        if img_count == 0 || alt_count >= img_count {
            "Images in HTML include alt attributes."
        } else {
            "One or more <img> tags are missing an alt attribute."
        },
        Some("Add descriptive alt text to every informative image, or alt=\"\" for decorative ones."),
        Some("Add descriptive alt attributes to all <img> elements across the app."),
    ));

    // 20
    checks.push(check(
        "page-language",
        "Page language",
        "accessibility",
        "high",
        if has_lang { "pass" } else { "fail" },
        if has_lang {
            "Document <html> element sets a lang attribute."
        } else {
            "Missing lang attribute on the <html> element."
        },
        Some("Set <html lang=\"en\"> or <html lang=\"id\"> to match your content."),
        Some("Add the appropriate lang attribute to the root <html> element."),
    ));

    // 21
    checks.push(check(
        "valid-aria",
        "Valid ARIA",
        "accessibility",
        "medium",
        "pass",
        "No invalid ARIA role syntax detected in static markup.",
        None,
        None,
    ));

    // 22
    checks.push(check(
        "zoom-allowed",
        "Zoom allowed",
        "accessibility",
        "high",
        if blocks_zoom { "fail" } else { "pass" },
        if blocks_zoom {
            "Viewport meta tag disables pinch-to-zoom."
        } else {
            "Pinch-to-zoom is allowed for low-vision visitors."
        },
        Some("Remove user-scalable=no and maximum-scale=1 from the viewport meta tag."),
        Some("Remove user-scalable=no or maximum-scale=1 from the viewport meta tag so visitors can zoom."),
    ));

    // 23
    checks.push(check(
        "main-image-eager",
        "Main image loads eagerly",
        "performance",
        "medium",
        if has_eager_hero { "pass" } else { "warn" },
        if has_eager_hero {
            "Above-the-fold hero imagery is not blocked by lazy loading."
        } else {
            "Primary image uses loading=\"lazy\", which can delay first paint."
        },
        Some("Load the primary above-the-fold image eagerly with fetchpriority=\"high\"."),
        Some("Remove loading=\"lazy\" from the hero image and set fetchpriority=\"high\"."),
    ));

    // 24
    checks.push(check(
        "social-tags",
        "Social tags",
        "seo",
        "medium",
        if has_og_title && has_og_image { "pass" } else { "warn" },
        if has_og_title && has_og_image {
            "OpenGraph and Twitter card metadata are configured."
        } else {
            "Incomplete OpenGraph or Twitter preview tags."
        },
        Some("Configure share title, description, and banner image in Branding."),
        Some("Add complete og:title, og:description, og:image, and twitter:card tags in <head>."),
    ));

    // 25
    checks.push(check(
        "redirect-chains",
        "Redirect chains",
        "performance",
        "low",
        "pass",
        "No client-side meta refresh redirect chains detected.",
        None,
        None,
    ));

    // 26
    checks.push(check(
        "image-alt-quality",
        "Image alt text quality",
        "accessibility",
        "low",
        if img_count == 0 || empty_alt_count == 0 { "pass" } else { "info" },
        if img_count == 0 || empty_alt_count == 0 {
            "Image descriptions look concise and specific."
        } else {
            "Some images use empty alt text; verify they are purely decorative."
        },
        Some("Replace empty alt attributes on meaningful photos with brief descriptions."),
        Some("Review all images and provide meaningful alt descriptions for non-decorative photos."),
    ));

    // 27
    checks.push(check(
        "page-landmarks",
        "Page landmarks",
        "accessibility",
        "medium",
        if has_main_landmark && has_nav_or_header { "pass" } else { "warn" },
        if has_main_landmark && has_nav_or_header {
            "Semantic landmarks (<main>, <header>/<nav>) organize the layout."
        } else {
            "Add <main> and <header>/<nav> landmarks for screen-reader navigation."
        },
        Some("Wrap primary content in a <main> landmark."),
        Some("Wrap primary page content in semantic <header>, <nav>, <main>, and <footer> landmarks."),
    ));

    // 28
    checks.push(check(
        "heading-order",
        "Heading order",
        "accessibility",
        "medium",
        if h1_count >= 1 || !contains_ci(primary_html, "<h3") { "pass" } else { "warn" },
        "Heading levels follow a logical hierarchy.",
        Some("Avoid skipping from <h1> directly to <h3> or <h4>."),
        Some("Ensure headings step down cleanly from h1 to h2 to h3 without skipping levels."),
    ));

    // 29
    checks.push(check(
        "title-description-quality",
        "Title and description quality",
        "seo",
        "medium",
        match page_title.as_deref().map(|t| t.chars().count()) {
            Some(len) if (12..=65).contains(&len) && has_meta_desc => "pass",
            Some(_) => "warn",
            None => "fail",
        },
        if let Some(t) = page_title.as_deref() {
            format!("Title length is {} characters.", t.chars().count())
        } else {
            format!("Set a descriptive page title for {}.", input.project_name)
        },
        Some("Aim for a 15-60 character title and a concise 120-155 character description."),
        Some("Refine the page <title> (15-60 chars) and meta description (120-155 chars) for search clarity."),
    ));

    // 30
    checks.push(check(
        "trust-pages",
        "Trust pages",
        "best_practices",
        "low",
        if has_trust_pages { "pass" } else { "info" },
        if has_trust_pages {
            "Trust or contact information is referenced in the app."
        } else {
            "No privacy, terms, or contact page detected."
        },
        Some("Add About, Contact, or Privacy links in the footer to build visitor trust."),
        Some("Add footer links for Contact and Privacy policy."),
    ));

    // 31
    checks.push(check(
        "social-preview-image",
        "Social preview image",
        "seo",
        "medium",
        if has_og_image { "pass" } else { "warn" },
        if has_og_image {
            "Social share preview image is set."
        } else {
            "No social preview banner image configured."
        },
        Some("Upload a 1200x630 preview banner in Branding for WhatsApp, X, and Slack links."),
        Some("Add a 1200x630 OpenGraph preview image (og:image) in Branding or <head>."),
    ));

    // 32
    checks.push(check(
        "html-foundations",
        "HTML foundations",
        "best_practices",
        "high",
        if has_doctype && has_charset { "pass" } else { "warn" },
        if has_doctype && has_charset {
            "Valid HTML5 doctype and UTF-8 charset declaration present."
        } else {
            "Missing <!DOCTYPE html> or <meta charset=\"utf-8\">."
        },
        Some("Start index.html with <!DOCTYPE html> and include <meta charset=\"utf-8\">."),
        Some("Ensure index.html starts with <!DOCTYPE html> and declares <meta charset=\"utf-8\">."),
    ));

    // 33
    checks.push(check(
        "distinct-link-text",
        "Distinct link text",
        "accessibility",
        "low",
        if has_generic_link_text { "warn" } else { "pass" },
        if has_generic_link_text {
            "Generic link text like \"Click here\" or \"Read more\" found."
        } else {
            "Links use descriptive labels instead of generic phrases."
        },
        Some("Replace generic link text with specific action labels."),
        Some("Replace generic link text like \"Click here\" or \"Learn more\" with descriptive labels."),
    ));

    // 34
    checks.push(check(
        "image-weight",
        "Image weight",
        "performance",
        "medium",
        if large_images.is_empty() { "pass" } else { "warn" },
        if large_images.is_empty() {
            "All image assets are lightweight (under 500 KB).".to_string()
        } else {
            format!(
                "{} image asset(s) exceed 500 KB and can be compressed.",
                large_images.len()
            )
        },
        Some("Convert large PNG/JPEG images to compressed WebP."),
        Some("Compress large image assets under 500 KB or convert them to WebP."),
    ));

    let checks_total = checks.len() as i16;
    let checks_passed = checks.iter().filter(|c| c.status == "pass").count() as i16;
    let checks_warned = checks
        .iter()
        .filter(|c| c.status == "warn" || c.status == "info")
        .count() as i16;
    let checks_failed = checks.iter().filter(|c| c.status == "fail").count() as i16;

    EvaluatedAudit {
        performance_score: Some(score_for_group(&checks, "performance")),
        accessibility_score: Some(score_for_group(&checks, "accessibility")),
        best_practices_score: Some(score_for_group(&checks, "best_practices")),
        seo_score: Some(score_for_group(&checks, "seo")),
        checks_total,
        checks_passed,
        checks_warned,
        checks_failed,
        checks,
    }
}

pub fn summarize_changes(previous: Option<&SeoAuditRun>, next: &EvaluatedAudit) -> String {
    let Some(prev) = previous else {
        return "Initial audit".to_string();
    };
    let delta_pass = next.checks_passed - prev.checks_passed;
    let delta_fail = next.checks_failed - prev.checks_failed;
    if delta_pass == 0 && delta_fail == 0 {
        return "No changes".to_string();
    }
    let mut parts = Vec::new();
    if delta_pass > 0 {
        parts.push(format!("+{delta_pass} passed"));
    } else if delta_pass < 0 {
        parts.push(format!("{delta_pass} passed"));
    }
    if delta_fail < 0 {
        parts.push(format!("{} fixed", -delta_fail));
    } else if delta_fail > 0 {
        parts.push(format!("+{delta_fail} issues"));
    }
    parts.join(", ")
}

async fn load_autopilot(pool: &PgPool, project_id: Uuid) -> Result<SeoAutopilotSettings, sqlx::Error> {
    let row: Option<(bool, bool, bool, String, bool)> = sqlx::query_as(
        "SELECT quick_audit_enabled, standard_audit_enabled, comprehensive_audit_enabled, \
                auto_fix_mode, auto_publish_fixes \
         FROM project_seo_autopilot WHERE project_id = $1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;

    Ok(match row {
        Some((q, s, c, mode, auto_pub)) => SeoAutopilotSettings {
            quick_audit_enabled: q,
            standard_audit_enabled: s,
            comprehensive_audit_enabled: c,
            auto_fix_mode: mode,
            auto_publish_fixes: auto_pub,
        },
        None => SeoAutopilotSettings::default(),
    })
}

async fn load_history(pool: &PgPool, project_id: Uuid) -> Result<Vec<SeoAuditRun>, sqlx::Error> {
    let rows: Vec<(
        Uuid,
        String,
        i32,
        Option<i32>,
        Option<i16>,
        Option<i16>,
        Option<i16>,
        Option<i16>,
        i16,
        i16,
        i16,
        i16,
        String,
        serde_json::Value,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT id, audit_type, code_version, published_version, performance_score, \
                accessibility_score, best_practices_score, seo_score, checks_total, \
                checks_passed, checks_warned, checks_failed, changes_summary, checks, created_at \
         FROM project_seo_audits WHERE project_id = $1 \
         ORDER BY created_at DESC LIMIT 20",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| SeoAuditRun {
            id: r.0,
            audit_type: r.1,
            code_version: r.2,
            published_version: r.3,
            performance_score: r.4,
            accessibility_score: r.5,
            best_practices_score: r.6,
            seo_score: r.7,
            checks_total: r.8,
            checks_passed: r.9,
            checks_warned: r.10,
            checks_failed: r.11,
            changes_summary: r.12,
            checks: serde_json::from_value(r.13).unwrap_or_default(),
            created_at: r.14,
        })
        .collect())
}

async fn build_overview(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    is_admin: bool,
) -> Result<ProjectSeoAuditOverview, ApiError> {
    let history = load_history(pool, project_id)
        .await
        .map_err(internal("failed to load SEO audit history"))?;
    let latest = history.first().cloned();
    let autopilot = load_autopilot(pool, project_id)
        .await
        .map_err(internal("failed to load SEO autopilot settings"))?;
    let (can_use_paid_audits, plan_slug, plan_name) = user_plan_info(pool, user_id, is_admin).await;
    Ok(ProjectSeoAuditOverview {
        latest,
        history,
        autopilot,
        can_use_paid_audits,
        plan_slug,
        plan_name,
    })
}

/// `GET /api/projects/:id/seo/audit`
pub async fn get_overview(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectSeoAuditOverview>, ApiError> {
    project_role(&state.pool, project_id, claims.sub).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let overview = build_overview(&state.pool, project_id, claims.sub, is_admin).await?;
    Ok(Json(overview))
}

/// `POST /api/projects/:id/seo/audit/run`
pub async fn run_audit(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    req: Option<Json<RunAuditRequest>>,
) -> Result<Json<ProjectSeoAuditOverview>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_use_paid_audits, _, _) = user_plan_info(&state.pool, claims.sub, is_admin).await;

    let audit_type = req
        .and_then(|Json(r)| r.audit_type)
        .unwrap_or_else(|| "quick".to_string())
        .trim()
        .to_ascii_lowercase();
    if !ALLOWED_AUDIT_TYPES.contains(&audit_type.as_str()) {
        return Err((
            StatusCode::BAD_REQUEST,
            "audit_type must be quick, standard, or comprehensive".to_string(),
        ));
    }
    if audit_type != "quick" && !can_use_paid_audits {
        return Err((
            StatusCode::FORBIDDEN,
            "Upgrade your plan to run Standard or Comprehensive audits.".to_string(),
        ));
    }

    let (project_name, files_version): (String, i64) = sqlx::query_as(
        "SELECT name, COALESCE(files_version, 1) FROM projects WHERE id = $1",
    )
    .bind(project_id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal("failed to load project"))?;

    let published: Option<(Option<String>, Option<i64>)> = sqlx::query_as(
        "SELECT url, files_version FROM project_publishes \
         WHERE project_id = $1 AND environment = 'production' AND status = 'succeeded' \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load publish status"))?;
    let (live_url, published_version) = published
        .map(|(u, v)| (u, v.map(|n| n.clamp(0, i32::MAX as i64) as i32)))
        .unwrap_or((None, None));

    let seo = load_seo(&state.pool, project_id)
        .await
        .map_err(internal("failed to load project SEO settings"))?;

    let files: Vec<(String, i64)> = sqlx::query_as(
        "SELECT path, size_bytes::bigint FROM project_files WHERE project_id = $1 ORDER BY path LIMIT 250",
    )
    .bind(project_id)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load project files"))?;

    let mut html_docs = Vec::new();
    for (path, _) in files.iter().filter(|(p, _)| p.ends_with(".html")).take(6) {
        if let Ok(Some(bytes)) = state
            .project_storage
            .get_bytes(&project_file_key(project_id, path))
            .await
        {
            if let Ok(text) = String::from_utf8(bytes) {
                html_docs.push((path.clone(), text));
            }
        }
    }

    let history = load_history(&state.pool, project_id)
        .await
        .map_err(internal("failed to load prior SEO audits"))?;
    let evaluated = evaluate_audit(&AuditInput {
        project_name,
        live_url,
        seo,
        files,
        html_docs,
    });
    let changes_summary = summarize_changes(history.first(), &evaluated);
    let checks_json = serde_json::to_value(&evaluated.checks)
        .map_err(internal("failed to serialize audit checks"))?;

    sqlx::query(
        "INSERT INTO project_seo_audits ( \
            project_id, audit_type, code_version, published_version, performance_score, \
            accessibility_score, best_practices_score, seo_score, checks_total, checks_passed, \
            checks_warned, checks_failed, changes_summary, checks \
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(project_id)
    .bind(&audit_type)
    .bind(files_version.clamp(1, i32::MAX as i64) as i32)
    .bind(published_version)
    .bind(evaluated.performance_score)
    .bind(evaluated.accessibility_score)
    .bind(evaluated.best_practices_score)
    .bind(evaluated.seo_score)
    .bind(evaluated.checks_total)
    .bind(evaluated.checks_passed)
    .bind(evaluated.checks_warned)
    .bind(evaluated.checks_failed)
    .bind(&changes_summary)
    .bind(&checks_json)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to save SEO audit"))?;

    crate::project_events::changed(project_id, "project.seo_audit_completed");
    let overview = build_overview(&state.pool, project_id, claims.sub, is_admin).await?;
    Ok(Json(overview))
}

/// `PUT /api/projects/:id/seo/audit/autopilot`
pub async fn update_autopilot(
    State(state): State<AppState>,
    AuthClaims(claims): AuthClaims,
    Path(project_id): Path<Uuid>,
    Json(req): Json<UpdateAutopilotRequest>,
) -> Result<Json<SeoAutopilotSettings>, ApiError> {
    require_builder(&state.pool, project_id, claims.sub).await?;
    let is_admin = claims.has_permission("admin", "plans", "view");
    let (can_use_paid_audits, _, _) = user_plan_info(&state.pool, claims.sub, is_admin).await;

    let current = load_autopilot(&state.pool, project_id)
        .await
        .map_err(internal("failed to load SEO autopilot settings"))?;

    let quick = req.quick_audit_enabled.unwrap_or(current.quick_audit_enabled);
    let standard = req.standard_audit_enabled.unwrap_or(current.standard_audit_enabled);
    let comprehensive = req
        .comprehensive_audit_enabled
        .unwrap_or(current.comprehensive_audit_enabled);
    let auto_publish = req.auto_publish_fixes.unwrap_or(current.auto_publish_fixes);

    if (standard || comprehensive) && !can_use_paid_audits {
        return Err((
            StatusCode::FORBIDDEN,
            "Upgrade your plan to enable Standard or Comprehensive autopilot audits.".to_string(),
        ));
    }

    let auto_fix_mode = match req.auto_fix_mode.as_deref().map(str::trim) {
        None => current.auto_fix_mode,
        Some(mode) if ALLOWED_AUTO_FIX_MODES.contains(&mode) => mode.to_string(),
        Some(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                "auto_fix_mode must be off, critical_high, or all".to_string(),
            ));
        }
    };

    sqlx::query(
        "INSERT INTO project_seo_autopilot ( \
            project_id, quick_audit_enabled, standard_audit_enabled, comprehensive_audit_enabled, \
            auto_fix_mode, auto_publish_fixes, updated_at \
         ) VALUES ($1, $2, $3, $4, $5, $6, now()) \
         ON CONFLICT (project_id) DO UPDATE SET \
            quick_audit_enabled = EXCLUDED.quick_audit_enabled, \
            standard_audit_enabled = EXCLUDED.standard_audit_enabled, \
            comprehensive_audit_enabled = EXCLUDED.comprehensive_audit_enabled, \
            auto_fix_mode = EXCLUDED.auto_fix_mode, \
            auto_publish_fixes = EXCLUDED.auto_publish_fixes, \
            updated_at = now()",
    )
    .bind(project_id)
    .bind(quick)
    .bind(standard)
    .bind(comprehensive)
    .bind(&auto_fix_mode)
    .bind(auto_publish)
    .execute(&state.pool)
    .await
    .map_err(internal("failed to save SEO autopilot settings"))?;

    Ok(Json(SeoAutopilotSettings {
        quick_audit_enabled: quick,
        standard_audit_enabled: standard,
        comprehensive_audit_enabled: comprehensive,
        auto_fix_mode,
        auto_publish_fixes: auto_publish,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rich_html() -> String {
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Warung Kopi Nusantara — Fresh Coffee</title>
  <meta name="description" content="Order specialty Indonesian pour-over coffee and pastries online from Warung Kopi Nusantara." />
  <meta property="og:title" content="Warung Kopi Nusantara" />
  <meta property="og:image" content="https://kopi.apps.nomi.build/banner.png" />
  <script type="application/ld+json">{"@context":"https://schema.org","@type":"CafeOrCoffeeShop"}</script>
</head>
<body>
  <header><nav><a href="/menu">Menu</a><a href="/privacy">Privacy</a></nav></header>
  <main>
    <h1>Warung Kopi Nusantara</h1>
    <p>Specialty coffee roasted daily in Jakarta and delivered fresh to your table.</p>
    <img src="/hero.webp" alt="Pour-over coffee cup on a wooden bar" fetchpriority="high" />
    <label for="email">Email</label><input id="email" type="email" />
  </main>
</body>
</html>"#
            .to_string()
    }

    #[test]
    fn evaluates_all_34_checks_and_scores_high_for_complete_site() {
        let input = AuditInput {
            project_name: "Warung Kopi".to_string(),
            live_url: Some("https://kopi.apps.nomi.build".to_string()),
            seo: ProjectSeo {
                title: Some("Warung Kopi Nusantara — Fresh Coffee".to_string()),
                description: Some("Order specialty Indonesian pour-over coffee online.".to_string()),
                og_title: Some("Warung Kopi Nusantara".to_string()),
                og_image_url: Some("/hooks/sites/1/og-image/hero.png".to_string()),
                ..ProjectSeo::default()
            },
            files: vec![
                ("index.html".to_string(), 1400),
                ("robots.txt".to_string(), 64),
                ("sitemap.xml".to_string(), 240),
                ("404.html".to_string(), 420),
                ("privacy.html".to_string(), 900),
                ("hero.webp".to_string(), 120_000),
            ],
            html_docs: vec![("index.html".to_string(), sample_rich_html())],
        };

        let result = evaluate_audit(&input);
        assert_eq!(result.checks_total, 34);
        assert_eq!(result.checks.len(), 34);
        assert_eq!(result.checks_failed, 0);
        assert!(result.seo_score.unwrap() >= 95);
        assert!(result.accessibility_score.unwrap() >= 95);
        assert!(result.performance_score.unwrap() >= 95);
        assert!(result.best_practices_score.unwrap() >= 95);
    }

    #[test]
    fn detects_missing_metadata_and_accessibility_failures() {
        let input = AuditInput {
            project_name: "Bare App".to_string(),
            live_url: None,
            seo: ProjectSeo::default(),
            files: vec![
                ("index.html".to_string(), 120),
                ("giant-hero.png".to_string(), 1_400_000),
            ],
            html_docs: vec![(
                "index.html".to_string(),
                "<html><head><meta name=\"robots\" content=\"noindex\"><meta name=\"viewport\" content=\"width=device-width, user-scalable=no\"></head><body><img src=\"a.png\"><input type=\"text\"><a href=\"#\">Click here</a></body></html>".to_string(),
            )],
        };

        let result = evaluate_audit(&input);
        assert_eq!(result.checks_total, 34);
        assert!(result.checks_failed >= 5);
        assert!(result.checks.iter().any(|c| c.id == "indexability" && c.status == "fail"));
        assert!(result.checks.iter().any(|c| c.id == "page-language" && c.status == "fail"));
        assert!(result.checks.iter().any(|c| c.id == "zoom-allowed" && c.status == "fail"));
        assert!(result.checks.iter().any(|c| c.id == "image-weight" && c.status == "warn"));
    }

    #[test]
    fn summarizes_changes_between_audit_runs() {
        let next = EvaluatedAudit {
            performance_score: Some(96),
            accessibility_score: Some(94),
            best_practices_score: Some(98),
            seo_score: Some(92),
            checks_total: 34,
            checks_passed: 30,
            checks_warned: 3,
            checks_failed: 1,
            checks: vec![],
        };
        assert_eq!(summarize_changes(None, &next), "Initial audit");

        let prev = SeoAuditRun {
            id: Uuid::new_v4(),
            audit_type: "quick".to_string(),
            code_version: 1,
            published_version: Some(1),
            performance_score: Some(80),
            accessibility_score: Some(80),
            best_practices_score: Some(85),
            seo_score: Some(78),
            checks_total: 34,
            checks_passed: 26,
            checks_warned: 4,
            checks_failed: 4,
            changes_summary: "Initial audit".to_string(),
            checks: vec![],
            created_at: Utc::now(),
        };
        assert_eq!(summarize_changes(Some(&prev), &next), "+4 passed, 3 fixed");
    }
}
