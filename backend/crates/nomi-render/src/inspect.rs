//! Visual screenshot inspection + DOM diagnostics for Sora's HTML decks and HTML video
//! compositions so `screenshot_preview` works across all modalities, not just `.pen`.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::cdp::{CdpNetworkPolicy, CdpPage, UrlGuard};
use crate::RenderError;

const DEFAULT_DESKTOP_W: u32 = 1280;
const DEFAULT_DESKTOP_H: u32 = 800;
const DEFAULT_MOBILE_W: u32 = 390;
const DEFAULT_MOBILE_H: u32 = 844;
const PUBLIC_NAV_TIMEOUT: Duration = Duration::from_secs(20);

const SLIDE_W: u32 = 1920;
const SLIDE_H: u32 = 1080;
const MAX_OVERVIEW_SLIDES: usize = 8;
const MAX_AUDIT_SLIDES: usize = 20;

const HIDE_DECK_CHROME_JS: &str = r#"(async () => {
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
        new Promise((r) => setTimeout(r, 3000))
    ]);
    return true;
})()"#;

const DECK_METADATA_JS: &str = r#"(() => {
    const deck = document.querySelector('.deck');
    const dr = deck ? deck.getBoundingClientRect() : null;
    const slides = [...document.querySelectorAll('.deck > section.slide')];
    return slides.map((s, idx) => {
        const heading = s.querySelector('h1, h2, h3');
        const id = (s.getAttribute('data-design-id') || s.id || `slide-${idx + 1}`).trim();
        const title = (s.getAttribute('data-title') || (heading ? heading.textContent : '') || `Slide ${idx + 1}`).trim();
        return {
            index: idx,
            id,
            title,
            width: Math.round((dr && dr.width > 0) ? dr.width : 1920),
            height: Math.round((dr && dr.height > 0) ? dr.height : 1080)
        };
    });
})()"#;

const AUDIT_SLIDE_JS: &str = r#"((idx) => {
    const slides = [...document.querySelectorAll('.deck > section.slide')];
    const active = slides[idx] || slides.find((s) => s.style.display !== 'none' && getComputedStyle(s).display !== 'none' && parseFloat(getComputedStyle(s).opacity) > 0.05) || slides[0];
    if (!active) return { empty: true };
    const sr = active.getBoundingClientRect();
    const w = active.clientWidth || Math.round(sr.width) || 1920;
    const h = active.clientHeight || Math.round(sr.height) || 1080;
    const overflowX = active.scrollWidth > w + 6;
    const overflowY = active.scrollHeight > h + 6;

    const brokenImages = [];
    for (const img of active.querySelectorAll('img')) {
        if (!img.complete || img.naturalWidth === 0) {
            brokenImages.push(img.getAttribute('src') || '(empty src)');
        }
    }

    let words = 0;
    let minFontPx = 999;
    let bottomMarginViolation = false;
    let outsideChildren = 0;

    for (const el of active.querySelectorAll('*')) {
        if (el.closest('.notes, aside.notes, .speaker-notes, .deck-header, .deck-footer, .progress-bar')) continue;
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.05) continue;
        const r = el.getBoundingClientRect();
        if (r.width < 1 || r.height < 1) continue;
        if (r.right - sr.left > w + 12 || r.bottom - sr.top > h + 12 || r.left - sr.left < -12 || r.top - sr.top < -12) {
            outsideChildren++;
        }
        const ownText = [...el.childNodes]
            .filter((n) => n.nodeType === 3)
            .map((n) => n.textContent.trim())
            .filter(Boolean)
            .join(' ');
        if (ownText.length > 0) {
            words += ownText.split(/\s+/).filter(Boolean).length;
            const fs = parseFloat(st.fontSize);
            if (Number.isFinite(fs) && fs > 0 && fs < minFontPx) minFontPx = fs;
            if (r.bottom - sr.top > h - 42) bottomMarginViolation = true;
        }
    }

    return {
        empty: false,
        overflowX,
        overflowY,
        outsideChildren,
        bottomMarginViolation,
        brokenImages,
        words,
        minFontPx: minFontPx < 999 ? minFontPx : null
    };
})"#;

const VIDEO_METADATA_JS: &str = r#"(() => {
    const root = document.querySelector('[data-composition-id]') || document.body;
    const num = (attr, fallback) => {
        const v = Number(root && root.getAttribute ? root.getAttribute(attr) : NaN);
        return Number.isFinite(v) && v > 0 ? v : fallback;
    };
    return {
        id: (root && root.getAttribute && root.getAttribute('data-composition-id')) || 'main',
        width: num('data-width', 1280),
        height: num('data-height', 720),
        duration: num('data-duration', 5),
        fps: num('data-fps', 30)
    };
})()"#;

const AUDIT_VIDEO_FRAME_JS: &str = r#"(({ w, h }) => {
    const root = document.querySelector('[data-composition-id]') || document.body;
    const rr = root.getBoundingClientRect();
    const brokenImages = [];
    for (const img of root.querySelectorAll('img')) {
        const st = getComputedStyle(img);
        if (st.display === 'none' || st.visibility === 'hidden' || img.closest('[data-nomi-hidden="1"]')) continue;
        if (!img.complete || img.naturalWidth === 0) {
            brokenImages.push(img.getAttribute('src') || '(empty src)');
        }
    }

    const portrait = h > w;
    let visibleElements = 0;
    let safeBandViolations = 0;
    let horizontalSafeViolations = 0;

    for (const el of root.querySelectorAll('*')) {
        if (el === root || el.closest('.nomi-safe-zone')) continue;
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.03) continue;
        if (el.closest('[data-nomi-hidden="1"]')) continue;
        const r = el.getBoundingClientRect();
        if (r.width < 1 || r.height < 1) continue;
        const tag = el.tagName.toLowerCase();
        const ownText = [...el.childNodes]
            .filter((n) => n.nodeType === 3)
            .map((n) => n.textContent.trim())
            .filter(Boolean)
            .join(' ');
        if (ownText.length > 0 || tag === 'img' || tag === 'svg' || tag === 'canvas' || tag === 'video') {
            visibleElements++;
        }
        if (ownText.length > 0) {
            const topRel = r.top - rr.top;
            const botRel = r.bottom - rr.top;
            const leftRel = r.left - rr.left;
            const rightRel = r.right - rr.left;
            if (portrait && (topRel < 190 || botRel > h - 250)) {
                safeBandViolations++;
            }
            if (leftRel < w * 0.04 || rightRel > w * 0.96) {
                horizontalSafeViolations++;
            }
        }
    }

    return { brokenImages, visibleElements, safeBandViolations, horizontalSafeViolations };
})"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectItem {
    pub id: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct InspectOutput {
    pub target_label: String,
    pub target_kind: String,
    pub width: u32,
    pub height: u32,
    pub png: Vec<u8>,
    pub items: Vec<InspectItem>,
    pub diagnostics: Vec<String>,
}

struct CapturedTile {
    title: String,
    subtitle: String,
    png: Vec<u8>,
}

/// Area-weighted semantic colour roles extracted from computed styles.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleColors {
    pub ground: Option<String>,
    pub surface: Option<String>,
    pub ink: Option<String>,
    pub muted: Option<String>,
    pub accent: Option<String>,
}

/// Bounding box of an element annotated with `data-design-id`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignIdBox {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Structured CSSOM/DOM visual audit captured from a rendered web page.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebPageAudit {
    pub title: Option<String>,
    pub description: Option<String>,
    pub url: String,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub palette_hexes: Vec<String>,
    pub role_colors: RoleColors,
    pub font_families: Vec<String>,
    pub google_fonts: Vec<String>,
    pub css_variables: Vec<String>,
    pub headings: Vec<String>,
    pub landmarks: Vec<String>,
    pub interactive_widgets: Vec<String>,
    pub motion_cues: Vec<String>,
    pub heading_body_ratio: Option<f64>,
    pub radii_px: Vec<f64>,
    pub shadow_tokens: Vec<String>,
    pub horizontal_overflow_px: f64,
    pub broken_images: Vec<String>,
    pub design_id_boxes: Vec<DesignIdBox>,
    pub bot_challenge_detected: bool,
}

/// Rendered public page audit paired with its viewport PNG capture.
#[derive(Debug, Clone)]
pub struct WebPageCapture {
    pub audit: WebPageAudit,
    pub screenshot_png: Vec<u8>,
}

/// Target for [`inspect_app`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppInspectTarget {
    PublicUrl(String),
    LoopbackUrl(String),
    StaticHtmlDir(PathBuf),
}

/// Desktop + optional mobile audit and contact-sheet PNG returned by [`inspect_app`].
#[derive(Debug, Clone)]
pub struct AppInspectOutput {
    pub desktop_audit: WebPageAudit,
    pub mobile_audit: Option<WebPageAudit>,
    pub contact_sheet_png: Vec<u8>,
    pub desktop_png: Vec<u8>,
    pub mobile_png: Option<Vec<u8>>,
}

const SETTLE_FONTS_JS: &str = r#"(async () => {
    if (document.fonts && document.fonts.ready) {
        await Promise.race([
            document.fonts.ready.catch(() => {}),
            new Promise((r) => setTimeout(r, 3000))
        ]);
    }
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    return true;
})()"#;

const WEB_PAGE_AUDIT_JS: &str = r#"(() => {
    const rgbToHex = (colorStr) => {
        if (!colorStr) return null;
        const m = colorStr.match(/rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)(?:[,\s/]+([\d.]+))?\s*\)/i);
        if (!m) return null;
        const a = m[4] === undefined ? 1 : Number(m[4]);
        if (!Number.isFinite(a) || a <= 0.01) return null;
        const toHex = (v) => Math.max(0, Math.min(255, Number(v))).toString(16).padStart(2, '0').toUpperCase();
        return {
            hex: `#${toHex(m[1])}${toHex(m[2])}${toHex(m[3])}`,
            r: Number(m[1]),
            g: Number(m[2]),
            b: Number(m[3]),
        };
    };

    const isColorValue = (v) => {
        const l = (v || '').trim().toLowerCase();
        return /^#[0-9a-f]{3,8}$/.test(l) || l.startsWith('rgb(') || l.startsWith('rgba(') || l.startsWith('hsl(') || l.startsWith('hsla(');
    };

    const rootStyle = getComputedStyle(document.documentElement);
    const cssVariables = [];
    const seenVars = new Set();
    for (let i = 0; i < rootStyle.length && cssVariables.length < 10; i++) {
        const prop = rootStyle[i];
        if (!prop || !prop.startsWith('--')) continue;
        const val = rootStyle.getPropertyValue(prop).trim();
        const key = prop.toLowerCase();
        if (val && val.length <= 36 && isColorValue(val) && !seenVars.has(key)) {
            seenVars.add(key);
            cssVariables.push(`${prop}: ${val}`);
        }
    }

    const motionSet = new Set();
    const shadowSet = new Set();
    const radiusSet = new Set();
    for (const sheet of Array.from(document.styleSheets || [])) {
        let rules;
        try { rules = sheet.cssRules; } catch { continue; }
        if (!rules) continue;
        for (const rule of Array.from(rules)) {
            if (rule.type === CSSRule.KEYFRAMES_RULE) {
                motionSet.add('CSS @keyframes');
            } else if (rule.type === CSSRule.STYLE_RULE && rule.style) {
                const st = rule.style;
                if (st.transition && st.transition !== 'none' && st.transition !== 'all 0s ease 0s') motionSet.add('CSS transition');
                if (st.animationName && st.animationName !== 'none') motionSet.add('CSS animation');
                if (st.boxShadow && st.boxShadow !== 'none' && shadowSet.size < 6) shadowSet.add(st.boxShadow);
            }
        }
    }

    const colorStats = new Map();
    const recordColor = (parsed, area, roleHint) => {
        if (!parsed) return;
        const entry = colorStats.get(parsed.hex) || {
            hex: parsed.hex,
            count: 0,
            area: 0,
            roleHints: { ground: 0, surface: 0, ink: 0, accent: 0 },
        };
        entry.count += 1;
        entry.area += area;
        if (roleHint) entry.roleHints[roleHint] = (entry.roleHints[roleHint] || 0) + 1;
        colorStats.set(parsed.hex, entry);
    };

    const bodyBg = rgbToHex(getComputedStyle(document.body || document.documentElement).backgroundColor);
    if (bodyBg) recordColor(bodyBg, window.innerWidth * window.innerHeight, 'ground');

    const fontSet = new Set();
    const fontFamilies = [];
    const headingSizes = [];
    const bodySizes = [];
    const allEls = Array.from(document.querySelectorAll('body, header, nav, main, section, article, aside, footer, div, h1, h2, h3, p, a, button, span, code')).slice(0, 600);
    for (const el of allEls) {
        const rect = el.getBoundingClientRect();
        if (rect.width <= 0 || rect.height <= 0) continue;
        const cs = getComputedStyle(el);
        const area = Math.min(rect.width * rect.height, window.innerWidth * window.innerHeight);
        const bg = rgbToHex(cs.backgroundColor);
        const fg = rgbToHex(cs.color);
        if (bg) {
            const hint = area > 200000 ? 'ground' : area > 8000 ? 'surface' : 'accent';
            recordColor(bg, area, hint);
        }
        if (fg) recordColor(fg, Math.min(area * 0.2, 10000), 'ink');
        if (cs.transition && cs.transition !== 'none' && cs.transition !== 'all 0s ease 0s') motionSet.add('CSS transition');
        if (cs.animationName && cs.animationName !== 'none') motionSet.add('CSS animation');
        if (cs.boxShadow && cs.boxShadow !== 'none' && shadowSet.size < 6) shadowSet.add(cs.boxShadow);
        const br = parseFloat(cs.borderTopLeftRadius);
        if (Number.isFinite(br) && br > 0 && br <= 200 && radiusSet.size < 16) {
            radiusSet.add(Math.round(br * 10) / 10);
        }
        const firstFam = (cs.fontFamily || '').split(',')[0].trim().replace(/^['"]|['"]$/g, '').trim();
        const famKey = firstFam.toLowerCase();
        if (firstFam && firstFam.length <= 40 && !fontSet.has(famKey) && fontFamilies.length < 8) {
            fontSet.add(famKey);
            fontFamilies.push(firstFam);
        }
        const tag = el.tagName.toLowerCase();
        const fs = parseFloat(cs.fontSize);
        if (Number.isFinite(fs) && fs > 0) {
            if (tag === 'h1' || tag === 'h2') headingSizes.push(fs);
            else if (tag === 'p' || tag === 'body') bodySizes.push(fs);
        }
    }

    const sortedColors = Array.from(colorStats.values())
        .sort((a, b) => (b.area + b.count * 2500) - (a.area + a.count * 2500))
        .slice(0, 12);
    const paletteHexes = sortedColors.map((c) => c.hex);
    let ground = bodyBg ? bodyBg.hex : (sortedColors[0] ? sortedColors[0].hex : null);
    let surface = null;
    let ink = null;
    let muted = null;
    let accent = null;
    for (const c of sortedColors) {
        if (c.hex === ground) continue;
        if (!surface && c.roleHints.surface >= c.roleHints.ink && c.roleHints.surface >= c.roleHints.accent && c.roleHints.surface > 0) {
            surface = c.hex;
        } else if (!ink && c.roleHints.ink >= c.roleHints.surface && c.roleHints.ink >= c.roleHints.accent && c.roleHints.ink > 0) {
            ink = c.hex;
        } else if (!muted && c.roleHints.ink > 0 && c.hex !== ink) {
            muted = c.hex;
        } else if (!accent && c.roleHints.accent > 0) {
            accent = c.hex;
        }
    }

    const googleFonts = [];
    const seenGf = new Set();
    for (const link of Array.from(document.querySelectorAll('link[href*="fonts.googleapis.com/css"]'))) {
        const href = link.getAttribute('href') || '';
        for (const match of href.matchAll(/family=([^&:"']+)/gi)) {
            const name = decodeURIComponent(match[1].replace(/\+/g, ' ')).trim();
            const key = name.toLowerCase();
            if (name && name.length <= 48 && !seenGf.has(key) && googleFonts.length < 8) {
                seenGf.add(key);
                googleFonts.push(name);
            }
        }
    }

    const landmarks = ['header', 'nav', 'main', 'section', 'aside', 'footer'].filter((tag) => document.querySelector(tag));
    const headings = Array.from(document.querySelectorAll('h1, h2'))
        .map((el) => (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 120))
        .filter(Boolean)
        .slice(0, 6);

    const interactiveWidgets = [];
    if (document.querySelector('[role="tablist"]')) interactiveWidgets.push('tabs (role=tablist)');
    else if (document.querySelector('[role="tab"]')) interactiveWidgets.push('tabs (role=tab)');
    if (document.querySelector('details')) interactiveWidgets.push('accordion/disclosure (<details>)');
    if (document.querySelector('dialog')) interactiveWidgets.push('modal/dialog (<dialog>)');
    if (document.querySelector('[aria-expanded]')) interactiveWidgets.push('expandable control (aria-expanded)');
    if (document.querySelector('[role="switch"]')) interactiveWidgets.push('toggle switch (role=switch)');
    if (document.querySelector('[class*="carousel"], [class*="swiper"], [class*="slider"], [data-slide]')) interactiveWidgets.push('carousel/slider');
    if (document.querySelector('input[type="range"]')) interactiveWidgets.push('range slider (<input type="range">)');

    const scriptSrcs = Array.from(document.querySelectorAll('script[src]')).map((s) => (s.getAttribute('src') || '').toLowerCase()).join(' ');
    if (scriptSrcs.includes('gsap') || scriptSrcs.includes('scrolltrigger') || window.gsap) motionSet.add('GSAP / ScrollTrigger');
    if (scriptSrcs.includes('framer') || scriptSrcs.includes('motion') || document.querySelector('[data-framer-appear-id]')) motionSet.add('Motion / Framer Motion');
    if (scriptSrcs.includes('lottie') || window.lottie) motionSet.add('Lottie');
    if (scriptSrcs.includes('swiper') || window.Swiper) motionSet.add('Swiper');

    const maxHeading = headingSizes.length ? Math.max(...headingSizes) : null;
    const bodyBase = bodySizes.length ? bodySizes[0] : null;
    const headingBodyRatio = (maxHeading && bodyBase && bodyBase > 0) ? Math.round((maxHeading / bodyBase) * 100) / 100 : null;

    const brokenImages = [];
    for (const img of Array.from(document.querySelectorAll('img')).slice(0, 100)) {
        if (!img.complete || img.naturalWidth === 0) {
            brokenImages.push(img.getAttribute('src') || '(empty src)');
            if (brokenImages.length >= 20) break;
        }
    }

    const designIdBoxes = [];
    for (const el of Array.from(document.querySelectorAll('[data-design-id]')).slice(0, 60)) {
        const r = el.getBoundingClientRect();
        designIdBoxes.push({
            id: (el.getAttribute('data-design-id') || '').trim(),
            x: Math.round(r.x * 10) / 10,
            y: Math.round(r.y * 10) / 10,
            width: Math.round(r.width * 10) / 10,
            height: Math.round(r.height * 10) / 10,
        });
    }

    const title = (document.title || '').trim() || null;
    const metaDescEl = document.querySelector('meta[name="description" i]');
    const description = metaDescEl ? ((metaDescEl.getAttribute('content') || '').trim().slice(0, 200) || null) : null;
    const botChallengeDetected = Boolean(
        document.querySelector('iframe[src*="challenges.cloudflare.com"], .cf-turnstile, #cf-challenge-running, iframe[src*="recaptcha"], .g-recaptcha, iframe[src*="hcaptcha.com"], .h-captcha')
        || (title && /just a moment|attention required|verify you are human/i.test(title))
    );

    const overflowPx = Math.max(0, (document.documentElement ? document.documentElement.scrollWidth : 0) - window.innerWidth);
    const radiiPx = Array.from(radiusSet).sort((a, b) => a - b).slice(0, 8);

    return {
        title,
        description,
        url: location.href,
        palette_hexes: paletteHexes,
        role_colors: { ground, surface, ink, muted, accent },
        font_families: fontFamilies,
        google_fonts: googleFonts,
        css_variables: cssVariables,
        headings,
        landmarks,
        interactive_widgets: interactiveWidgets,
        motion_cues: Array.from(motionSet).slice(0, 10),
        heading_body_ratio: headingBodyRatio,
        radii_px: radiiPx,
        shadow_tokens: Array.from(shadowSet).slice(0, 6),
        horizontal_overflow_px: Math.round(overflowPx * 10) / 10,
        broken_images: brokenImages,
        design_id_boxes: designIdBoxes,
        bot_challenge_detected: botChallengeDetected,
    };
})()"#;

/// Detects Cloudflare Turnstile, reCAPTCHA, or hCaptcha challenge signals in page title/HTML.
pub fn detect_bot_challenge_text(title: Option<&str>, html: &str) -> bool {
    if let Some(t) = title {
        let lt = t.to_ascii_lowercase();
        if lt.contains("just a moment")
            || lt.contains("attention required")
            || lt.contains("verify you are human")
        {
            return true;
        }
    }
    let lower = html.to_ascii_lowercase();
    [
        "challenges.cloudflare.com",
        "cf-turnstile",
        "cf-challenge-running",
        "g-recaptcha",
        "www.google.com/recaptcha",
        "hcaptcha.com",
        "h-captcha",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Parses the JSON returned by `WEB_PAGE_AUDIT_JS` into a typed [`WebPageAudit`].
pub fn parse_web_page_audit(
    raw: &Value,
    fallback_url: &str,
    viewport_width: u32,
    viewport_height: u32,
) -> Result<WebPageAudit, RenderError> {
    if !raw.is_object() {
        return Err(RenderError::Failed("web page audit returned non-object JSON".into()));
    }
    let str_vec = |key: &str| -> Vec<String> {
        raw.get(key)
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    };
    let opt_str = |key: &str| -> Option<String> {
        raw.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let rc_opt = |key: &str| -> Option<String> {
        raw.get("role_colors")
            .and_then(|v| v.get(key))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let radii_px = raw
        .get("radii_px")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    let design_id_boxes = raw
        .get("design_id_boxes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let id = item.get("id").and_then(Value::as_str)?.to_string();
                    if id.is_empty() {
                        return None;
                    }
                    Some(DesignIdBox {
                        id,
                        x: item.get("x").and_then(Value::as_f64).unwrap_or(0.0),
                        y: item.get("y").and_then(Value::as_f64).unwrap_or(0.0),
                        width: item.get("width").and_then(Value::as_f64).unwrap_or(0.0),
                        height: item.get("height").and_then(Value::as_f64).unwrap_or(0.0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(WebPageAudit {
        title: opt_str("title"),
        description: opt_str("description"),
        url: opt_str("url").unwrap_or_else(|| fallback_url.to_string()),
        viewport_width,
        viewport_height,
        palette_hexes: str_vec("palette_hexes"),
        role_colors: RoleColors {
            ground: rc_opt("ground"),
            surface: rc_opt("surface"),
            ink: rc_opt("ink"),
            muted: rc_opt("muted"),
            accent: rc_opt("accent"),
        },
        font_families: str_vec("font_families"),
        google_fonts: str_vec("google_fonts"),
        css_variables: str_vec("css_variables"),
        headings: str_vec("headings"),
        landmarks: str_vec("landmarks"),
        interactive_widgets: str_vec("interactive_widgets"),
        motion_cues: str_vec("motion_cues"),
        heading_body_ratio: raw.get("heading_body_ratio").and_then(Value::as_f64),
        radii_px,
        shadow_tokens: str_vec("shadow_tokens"),
        horizontal_overflow_px: raw.get("horizontal_overflow_px").and_then(Value::as_f64).unwrap_or(0.0),
        broken_images: str_vec("broken_images"),
        design_id_boxes,
        bot_challenge_detected: raw
            .get("bot_challenge_detected")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Parses a requested video timestamp target like `"t=2.5"`, `"2.5s"`, `"1500ms"`, or `"2.5"`.
pub fn parse_video_timestamp_target(raw: &str, duration: f64) -> Result<f64, RenderError> {
    let clean = raw.trim().to_ascii_lowercase();
    let stripped = clean.strip_prefix("t=").unwrap_or(&clean).trim();
    let secs = if let Some(ms) = stripped.strip_suffix("ms") {
        ms.trim()
            .parse::<f64>()
            .map(|v| v / 1000.0)
            .map_err(|_| RenderError::InvalidInput(format!("invalid video timestamp target \"{raw}\"")))?
    } else if let Some(s) = stripped.strip_suffix('s') {
        s.trim()
            .parse::<f64>()
            .map_err(|_| RenderError::InvalidInput(format!("invalid video timestamp target \"{raw}\"")))?
    } else {
        stripped
            .parse::<f64>()
            .map_err(|_| RenderError::InvalidInput(format!("video screenshot target must be 'all' or a timestamp like 't=2.5', not \"{raw}\"")))?
    };
    if !secs.is_finite() || secs < 0.0 {
        return Err(RenderError::InvalidInput(format!("invalid video timestamp \"{raw}\"")));
    }
    Ok(secs.clamp(0.0, duration))
}

fn build_contact_sheet_html(
    heading: &str,
    tile_w: u32,
    tile_h: u32,
    cols: usize,
    tiles: &[CapturedTile],
) -> (u32, u32, String) {
    use base64::Engine as _;

    let cols = cols.max(1).min(tiles.len().max(1));
    let rows = tiles.len().div_ceil(cols);
    let pad = 28u32;
    let gap = 20u32;
    let header_h = 56u32;
    let card_label_h = 34u32;
    let sheet_w = pad * 2 + (cols as u32) * tile_w + ((cols as u32).saturating_sub(1)) * gap;
    let sheet_h =
        pad * 2 + header_h + (rows as u32) * (tile_h + card_label_h) + ((rows as u32).saturating_sub(1)) * gap;

    let mut cards_html = String::new();
    for tile in tiles {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&tile.png);
        let _ = write!(
            cards_html,
            r#"<div class="card">
  <div class="meta"><span class="title">{}</span><span class="sub">{}</span></div>
  <div class="shot"><img src="data:image/png;base64,{b64}" width="{tile_w}" height="{tile_h}" alt=""></div>
</div>"#,
            escape_html(&tile.title),
            escape_html(&tile.subtitle),
        );
    }

    let html = format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #111216;
    color: #F4F4F5;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    padding: {pad}px;
    width: {sheet_w}px;
  }}
  header {{
    height: {header_h}px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 16px;
    font-weight: 600;
    color: #E4E4E7;
    padding-bottom: 14px;
  }}
  .grid {{
    display: grid;
    grid-template-columns: repeat({cols}, {tile_w}px);
    gap: {gap}px;
  }}
  .card {{
    background: #18181B;
    border: 1px solid #27272A;
    border-radius: 10px;
    overflow: hidden;
  }}
  .meta {{
    height: {card_label_h}px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    font-size: 12px;
    border-bottom: 1px solid #27272A;
  }}
  .title {{ color: #FAFAFA; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 72%; }}
  .sub {{ color: #A1A1AA; font-family: monospace; font-size: 11px; }}
  .shot {{ width: {tile_w}px; height: {tile_h}px; background: #09090B; display: flex; align-items: center; justify-content: center; }}
  .shot img {{ width: {tile_w}px; height: {tile_h}px; object-fit: contain; display: block; }}
</style>
</head>
<body>
  <header><span>{}</span><span style="color:#A1A1AA;font-size:13px;">Nomi Studio Inspect</span></header>
  <div class="grid">{cards_html}</div>
</body>
</html>"#,
        escape_html(heading)
    );

    (sheet_w, sheet_h, html)
}

async fn render_contact_sheet(
    page: &mut CdpPage,
    work_dir: &Path,
    heading: &str,
    tile_w: u32,
    tile_h: u32,
    cols: usize,
    tiles: &[CapturedTile],
) -> Result<(u32, u32, Vec<u8>), RenderError> {
    let (sheet_w, sheet_h, html) = build_contact_sheet_html(heading, tile_w, tile_h, cols, tiles);
    let sheet_path = work_dir.join("_nomi_contact_sheet.html");
    tokio::fs::write(&sheet_path, html)
        .await
        .map_err(|e| RenderError::Internal(format!("write contact sheet html: {e}")))?;

    page.set_viewport(sheet_w, sheet_h).await?;
    page.navigate(&file_url(&sheet_path)).await?;
    page.eval_json(
        "(async () => { await Promise.all([...document.images].map((img) => img.complete ? Promise.resolve() : new Promise((r) => { img.onload = r; img.onerror = r; }))); return true; })()",
    )
    .await?;
    let png = page.screenshot_png(sheet_w, sheet_h).await?;
    Ok((sheet_w, sheet_h, png))
}

/// Captures screenshots (overview contact sheet or targeted slide) + DOM diagnostics of an HTML deck.
pub async fn inspect_deck(
    chromium: &Path,
    work_dir: &Path,
    target: Option<&str>,
) -> Result<InspectOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let base_url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, SLIDE_W, SLIDE_H, true).await?;

    let result = async {
        page.navigate(&base_url).await?;
        page.eval_json(HIDE_DECK_CHROME_JS).await?;
        let raw_meta = page.eval_json(DECK_METADATA_JS).await?;
        let slides = raw_meta
            .as_array()
            .ok_or_else(|| RenderError::Failed("could not inspect deck slides".into()))?;
        if slides.is_empty() {
            return Err(RenderError::Failed("the deck has no slides (.deck > section.slide)".into()));
        }

        let items: Vec<InspectItem> = slides
            .iter()
            .enumerate()
            .map(|(_i, s)| InspectItem {
                id: s.get("id").and_then(Value::as_str).unwrap_or("slide").to_string(),
                label: s.get("title").and_then(Value::as_str).unwrap_or("Slide").to_string(),
                width: s.get("width").and_then(Value::as_u64).unwrap_or(u64::from(SLIDE_W)) as u32,
                height: s.get("height").and_then(Value::as_u64).unwrap_or(u64::from(SLIDE_H)) as u32,
            })
            .collect();

        let clean_target = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all") && !t.eq_ignore_ascii_case("overview"));
        let selected_idx = if let Some(t) = clean_target {
            let found = items.iter().position(|it| it.id.eq_ignore_ascii_case(t) || it.label.eq_ignore_ascii_case(t))
                .or_else(|| {
                    let num_str = t.strip_prefix("slide-").unwrap_or(t);
                    num_str.parse::<usize>().ok().filter(|n| *n >= 1 && *n <= items.len()).map(|n| n - 1)
                });
            let Some(idx) = found else {
                let known: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
                return Err(RenderError::InvalidInput(format!(
                    "no slide matching \"{t}\"; slides are: {}",
                    known.join(", ")
                )));
            };
            Some(idx)
        } else {
            None
        };

        let mut diagnostics = Vec::new();
        let mut tiles = Vec::new();

        let indices: Vec<usize> = match selected_idx {
            Some(idx) => vec![idx],
            None => (0..items.len().min(MAX_AUDIT_SLIDES)).collect(),
        };

        for idx in indices {
            let item = &items[idx];
            let slide_num = idx + 1;
            let slide_w = item.width.clamp(320, 2560);
            let slide_h = item.height.clamp(240, 2560);
            page.set_viewport(slide_w, slide_h).await?;
            page.navigate(&format!("{base_url}?preview={slide_num}")).await?;
            page.eval_json(HIDE_DECK_CHROME_JS).await?;
            let _ = page
                .eval_json(&format!(
                    "(() => {{ const s = document.querySelectorAll('.deck > section.slide'); \
                     if (s.length > 1) {{ s.forEach((el, i) => {{ el.style.display = i === {idx} ? '' : 'none'; }}); }} return true; }})()"
                ))
                .await;

            let audit = page.eval_json(&format!("({AUDIT_SLIDE_JS})({idx})")).await?;
            if audit.get("overflowX").and_then(Value::as_bool) == Some(true)
                || audit.get("overflowY").and_then(Value::as_bool) == Some(true)
                || audit.get("outsideChildren").and_then(Value::as_u64).unwrap_or(0) > 0
            {
                diagnostics.push(format!(
                    "Deck overflow: Slide {slide_num} (`{}`) overflows the slide canvas — trim copy or adjust layout.",
                    item.id
                ));
            }
            if audit.get("bottomMarginViolation").and_then(Value::as_bool) == Some(true) {
                diagnostics.push(format!(
                    "Deck safe margin: Slide {slide_num} (`{}`) places text within 42px of the bottom edge.",
                    item.id
                ));
            }
            if let Some(broken) = audit.get("brokenImages").and_then(Value::as_array) {
                for src in broken.iter().filter_map(Value::as_str) {
                    diagnostics.push(format!(
                        "Broken image: Slide {slide_num} (`{}`) failed to load `{src}`.",
                        item.id
                    ));
                }
            }
            let words = audit.get("words").and_then(Value::as_u64).unwrap_or(0);
            if words > 85 {
                diagnostics.push(format!(
                    "Deck density: Slide {slide_num} (`{}`) has {words} visible words (keep live slides <= 40 words, read-alone <= 80).",
                    item.id
                ));
            }
            if let Some(min_px) = audit.get("minFontPx").and_then(Value::as_f64) {
                if slide_w >= 1600 && min_px < 18.0 {
                    diagnostics.push(format!(
                        "Deck type floor: Slide {slide_num} (`{}`) sets readable text at {min_px:.0}px (floor on 1920x1080 is 22px).",
                        item.id
                    ));
                }
            }

            if selected_idx.is_some() || tiles.len() < MAX_OVERVIEW_SLIDES {
                let scale = if selected_idx.is_some() {
                    (1280.0 / f64::from(slide_w)).min(1.0)
                } else {
                    560.0 / f64::from(slide_w)
                };
                let png = page.screenshot_png_scaled(slide_w, slide_h, scale).await?;
                tiles.push(CapturedTile {
                    title: format!("Slide {slide_num} · {}", item.label),
                    subtitle: item.id.clone(),
                    png,
                });
            }
        }

        if let Some(idx) = selected_idx {
            let item = &items[idx];
            let out_w = item.width.min(1280);
            let out_h = ((f64::from(item.height) * f64::from(out_w)) / f64::from(item.width.max(1))).round() as u32;
            let png = tiles.pop().map(|t| t.png).unwrap_or_default();
            return Ok(InspectOutput {
                target_label: format!("Slide {} ({})", idx + 1, item.label),
                target_kind: "slide".to_string(),
                width: out_w,
                height: out_h,
                png,
                items,
                diagnostics,
            });
        }

        let tile_w = 560u32;
        let first_w = items[0].width.max(1);
        let first_h = items[0].height.max(1);
        let tile_h = ((f64::from(tile_w) * f64::from(first_h)) / f64::from(first_w)).round() as u32;
        let cols = if tiles.len() == 1 { 1 } else { 2 };
        let heading = format!("Deck overview ({} slides)", items.len());
        let (sheet_w, sheet_h, sheet_png) =
            render_contact_sheet(&mut page, work_dir, &heading, tile_w, tile_h, cols, &tiles).await?;

        Ok(InspectOutput {
            target_label: format!("Deck overview ({} slides)", items.len()),
            target_kind: "deck overview".to_string(),
            width: sheet_w,
            height: sheet_h,
            png: sheet_png,
            items,
            diagnostics,
        })
    }
    .await;

    page.close().await;
    result
}

/// Captures screenshots (5-keyframe contact sheet or single timestamp) + motion/safe-zone diagnostics
/// of an HTML/CSS/WAAPI video composition.
pub async fn inspect_video(
    chromium: &Path,
    work_dir: &Path,
    target: Option<&str>,
) -> Result<InspectOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a video composition needs an index.html entry file".into()));
    }
    let url = format!("{}?render=1", file_url(&index));
    let mut page = CdpPage::launch(chromium, work_dir, 1280, 720, false).await?;

    let result = async {
        page.navigate(&url).await?;
        let meta = page.eval_json(VIDEO_METADATA_JS).await?;
        let width = (meta.get("width").and_then(Value::as_u64).unwrap_or(1280) as u32).clamp(320, 1920);
        let height = (meta.get("height").and_then(Value::as_u64).unwrap_or(720) as u32).clamp(240, 1920);
        let duration = meta.get("duration").and_then(Value::as_f64).unwrap_or(5.0).clamp(0.5, 60.0);
        page.set_viewport(width, height).await?;
        page.eval_json("(async () => { if (document.fonts && document.fonts.ready) await document.fonts.ready; return true; })()")
            .await?;

        let clean_target = target.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all") && !t.eq_ignore_ascii_case("overview"));
        let single_time = clean_target.map(|t| parse_video_timestamp_target(t, duration)).transpose()?;
        let timestamps: Vec<f64> = match single_time {
            Some(ts) => vec![ts],
            None => vec![
                (duration * 0.05).min(0.1),
                duration * 0.25,
                duration * 0.50,
                duration * 0.75,
                duration * 0.95,
            ],
        };

        let mut tiles = Vec::new();
        let mut items = Vec::new();
        let mut broken_seen = HashSet::new();
        let mut safe_band_frames = Vec::new();
        let mut hsafe_frames = Vec::new();
        let mut empty_mid_frames = Vec::new();
        let mut diagnostics = Vec::new();

        for (i, &t_sec) in timestamps.iter().enumerate() {
            let t_ms = t_sec * 1000.0;
            page.eval_json(&format!(
                "(async () => {{ \
                    if (typeof window.__nomiSeek === 'function') {{ window.__nomiSeek({t_ms:.3}); }} \
                    else if (document.getAnimations) {{ for (const a of document.getAnimations()) {{ a.pause(); a.currentTime = {t_ms:.3}; }} }} \
                    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))); \
                    return true; \
                }})()"
            ))
            .await?;

            let audit = page
                .eval_json(&format!("{AUDIT_VIDEO_FRAME_JS}({{ w: {width}, h: {height} }})"))
                .await?;
            if let Some(broken) = audit.get("brokenImages").and_then(Value::as_array) {
                for src in broken.iter().filter_map(Value::as_str) {
                    if broken_seen.insert(src.to_string()) {
                        diagnostics.push(format!(
                            "Broken image: Video frame at t={t_sec:.2}s failed to load `{src}`."
                        ));
                    }
                }
            }
            if audit.get("safeBandViolations").and_then(Value::as_u64).unwrap_or(0) > 0 {
                safe_band_frames.push(format!("{t_sec:.2}s"));
            }
            if audit.get("horizontalSafeViolations").and_then(Value::as_u64).unwrap_or(0) > 0 {
                hsafe_frames.push(format!("{t_sec:.2}s"));
            }
            if i > 0 && audit.get("visibleElements").and_then(Value::as_u64).unwrap_or(0) == 0 {
                empty_mid_frames.push(format!("{t_sec:.2}s"));
            }

            let scale = if single_time.is_some() {
                (960.0 / f64::from(width)).min(1.0)
            } else {
                420.0 / f64::from(width)
            };
            let png = page.screenshot_png_scaled(width, height, scale).await?;
            items.push(InspectItem {
                id: format!("t-{:.2}s", t_sec),
                label: format!("t = {t_sec:.2}s"),
                width,
                height,
            });
            tiles.push(CapturedTile {
                title: format!("Frame {}", i + 1),
                subtitle: format!("{t_sec:.2}s / {duration:.1}s"),
                png,
            });
        }

        if !safe_band_frames.is_empty() {
            diagnostics.push(format!(
                "Video safe zone: 9:16 portrait text enters top/bottom app chrome bands at {}.",
                safe_band_frames.join(", ")
            ));
        }
        if !hsafe_frames.is_empty() {
            diagnostics.push(format!(
                "Video safe zone: text comes within 4% of horizontal edge at {}.",
                hsafe_frames.join(", ")
            ));
        }
        if !empty_mid_frames.is_empty() {
            diagnostics.push(format!(
                "Video blank frames: no visible text or media at {}; check [data-start]/[data-duration] windows.",
                empty_mid_frames.join(", ")
            ));
        }
        if tiles.len() >= 2 && tiles.windows(2).all(|w| w[0].png == w[1].png) {
            diagnostics.push(
                "Video motion: all sampled keyframes are identical — ensure animations use CSS @keyframes / WAAPI or window.__nomiRenderFrame.".to_string(),
            );
        }

        if let Some(ts) = single_time {
            let scale = (960.0 / f64::from(width)).min(1.0);
            let out_w = (f64::from(width) * scale).round() as u32;
            let out_h = (f64::from(height) * scale).round() as u32;
            let png = tiles.pop().map(|t| t.png).unwrap_or_default();
            return Ok(InspectOutput {
                target_label: format!("Video frame at {ts:.2}s"),
                target_kind: "video frame".to_string(),
                width: out_w,
                height: out_h,
                png,
                items,
                diagnostics,
            });
        }

        let tile_w = 420u32;
        let tile_h = ((f64::from(tile_w) * f64::from(height)) / f64::from(width.max(1))).round() as u32;
        let cols = if height > width { 5 } else { 3 };
        let heading = format!("Video keyframes ({width}x{height}, {duration:.1}s)");
        let (sheet_w, sheet_h, sheet_png) =
            render_contact_sheet(&mut page, work_dir, &heading, tile_w, tile_h, cols, &tiles).await?;

        Ok(InspectOutput {
            target_label: format!("Video keyframes ({width}x{height}, {duration:.1}s)"),
            target_kind: "video contact sheet".to_string(),
            width: sheet_w,
            height: sheet_h,
            png: sheet_png,
            items,
            diagnostics,
        })
    }
    .await;

    page.close().await;
    result
}

/// Captures a CSSOM/DOM audit and scaled viewport PNG (960×600) of a public web page using
/// SSRF-guarded CDP `Fetch.requestPaused` interception.
pub async fn inspect_public_page(
    chromium: &Path,
    work_dir: &Path,
    url: &str,
    url_guard: UrlGuard,
) -> Result<WebPageCapture, RenderError> {
    let mut page = CdpPage::launch_with_policy(
        chromium,
        work_dir,
        DEFAULT_DESKTOP_W,
        DEFAULT_DESKTOP_H,
        true,
        CdpNetworkPolicy::PublicOnly,
        Some(url_guard),
    )
    .await?;

    let result = async {
        page.navigate_with_timeout(url, PUBLIC_NAV_TIMEOUT).await?;
        let _ = page.eval_json(SETTLE_FONTS_JS).await;
        let raw_audit = page.eval_json(WEB_PAGE_AUDIT_JS).await?;
        let audit = parse_web_page_audit(&raw_audit, url, DEFAULT_DESKTOP_W, DEFAULT_DESKTOP_H)?;
        let screenshot_png = page
            .screenshot_png_scaled(DEFAULT_DESKTOP_W, DEFAULT_DESKTOP_H, 0.75)
            .await?;
        Ok(WebPageCapture { audit, screenshot_png })
    }
    .await;

    page.close().await;
    result
}

/// Inspects a web app across viewports (default Desktop 1280×800 and Mobile 390×844) and
/// composites a contact-sheet PNG via an isolated offline Chromium instance.
pub async fn inspect_app(
    chromium: &Path,
    work_dir: &Path,
    target: AppInspectTarget,
    viewports: &[(u32, u32)],
    url_guard: UrlGuard,
) -> Result<AppInspectOutput, RenderError> {
    let (nav_url, policy, guard_opt) = match target {
        AppInspectTarget::PublicUrl(ref u) | AppInspectTarget::LoopbackUrl(ref u) => {
            (u.clone(), CdpNetworkPolicy::PublicOnly, Some(url_guard))
        }
        AppInspectTarget::StaticHtmlDir(ref dir) => {
            let index = dir.join("index.html");
            if !index.is_file() {
                return Err(RenderError::InvalidInput(
                    "a static app directory needs an index.html entry file".into(),
                ));
            }
            (file_url(&index), CdpNetworkPolicy::Offline, None)
        }
    };

    let resolved_vps: Vec<(u32, u32)> = if viewports.is_empty() {
        vec![(DEFAULT_DESKTOP_W, DEFAULT_DESKTOP_H), (DEFAULT_MOBILE_W, DEFAULT_MOBILE_H)]
    } else {
        viewports.to_vec()
    };

    let (first_w, first_h) = resolved_vps[0];
    let mut page = CdpPage::launch_with_policy(
        chromium,
        work_dir,
        first_w,
        first_h,
        true,
        policy,
        guard_opt,
    )
    .await?;

    let captured = async {
        let mut results: Vec<(WebPageAudit, Vec<u8>)> = Vec::with_capacity(resolved_vps.len());
        for &(vw, vh) in &resolved_vps {
            let mobile = vw <= 600;
            page.set_viewport_with_mobile(vw, vh, mobile).await?;
            page.navigate_with_timeout(&nav_url, PUBLIC_NAV_TIMEOUT).await?;
            let _ = page.eval_json(SETTLE_FONTS_JS).await;
            let raw_audit = page.eval_json(WEB_PAGE_AUDIT_JS).await?;
            let audit = parse_web_page_audit(&raw_audit, &nav_url, vw, vh)?;
            let scale = if mobile { 1.0 } else { 0.75 };
            let png = page.screenshot_png_scaled(vw, vh, scale).await?;
            results.push((audit, png));
        }
        Ok::<_, RenderError>(results)
    }
    .await;

    page.close().await;
    let mut results = captured?;

    let (desktop_audit, desktop_png) = results.remove(0);
    let (mobile_audit, mobile_png) = if !results.is_empty() {
        let (ma, mp) = results.remove(0);
        (Some(ma), Some(mp))
    } else {
        (None, None)
    };

    let mut tiles = vec![CapturedTile {
        title: format!("Desktop ({}x{})", desktop_audit.viewport_width, desktop_audit.viewport_height),
        subtitle: desktop_audit.title.clone().unwrap_or_else(|| "viewport".into()),
        png: desktop_png.clone(),
    }];
    if let (Some(ref ma), Some(ref mp)) = (&mobile_audit, &mobile_png) {
        tiles.push(CapturedTile {
            title: format!("Mobile ({}x{})", ma.viewport_width, ma.viewport_height),
            subtitle: if ma.horizontal_overflow_px > 1.0 {
                format!("overflow {:.0}px", ma.horizontal_overflow_px)
            } else {
                "no overflow".into()
            },
            png: mp.clone(),
        });
    }

    let mut sheet_page = CdpPage::launch(chromium, work_dir, 1024, 600, true).await?;
    let sheet_res = render_contact_sheet(
        &mut sheet_page,
        work_dir,
        "App visual inspection",
        640,
        420,
        tiles.len().min(2),
        &tiles,
    )
    .await;
    sheet_page.close().await;
    let (_, _, contact_sheet_png) = sheet_res?;

    Ok(AppInspectOutput {
        desktop_audit,
        mobile_audit,
        contact_sheet_png,
        desktop_png,
        mobile_png,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_video_timestamp_targets_cleanly() {
        assert_eq!(parse_video_timestamp_target("t=2.5", 10.0).unwrap(), 2.5);
        assert_eq!(parse_video_timestamp_target("1500ms", 10.0).unwrap(), 1.5);
        assert_eq!(parse_video_timestamp_target("4s", 10.0).unwrap(), 4.0);
        assert_eq!(parse_video_timestamp_target("15", 10.0).unwrap(), 10.0);
        assert!(parse_video_timestamp_target("bad-time", 10.0).is_err());
    }

    #[test]
    fn parses_web_page_audit_json_cleanly() {
        let raw = serde_json::json!({
            "title": "Roaster Studio",
            "description": "Specialty coffee",
            "url": "https://roaster.example",
            "palette_hexes": ["#FAF7F2", "#1C1917", "#B45309"],
            "role_colors": {
                "ground": "#FAF7F2",
                "surface": "#FFFFFF",
                "ink": "#1C1917",
                "muted": "#78716C",
                "accent": "#B45309"
            },
            "font_families": ["Fraunces", "Plus Jakarta Sans"],
            "google_fonts": ["Fraunces"],
            "css_variables": ["--bg: #faf7f2"],
            "headings": ["Fresh Roasts"],
            "landmarks": ["header", "main", "footer"],
            "interactive_widgets": ["tabs (role=tablist)"],
            "motion_cues": ["CSS transition"],
            "heading_body_ratio": 3.0,
            "radii_px": [8.0, 12.0],
            "shadow_tokens": ["rgba(0, 0, 0, 0.08) 0px 4px 12px 0px"],
            "horizontal_overflow_px": 0.0,
            "broken_images": ["https://roaster.example/404.png"],
            "design_id_boxes": [{ "id": "hero", "x": 0.0, "y": 0.0, "width": 1280.0, "height": 640.0 }],
            "bot_challenge_detected": false
        });
        let audit = parse_web_page_audit(&raw, "https://fallback.example", 1280, 800).unwrap();
        assert_eq!(audit.title.as_deref(), Some("Roaster Studio"));
        assert_eq!(audit.url, "https://roaster.example");
        assert_eq!(audit.viewport_width, 1280);
        assert_eq!(audit.viewport_height, 800);
        assert_eq!(audit.role_colors.ground.as_deref(), Some("#FAF7F2"));
        assert_eq!(audit.role_colors.accent.as_deref(), Some("#B45309"));
        assert_eq!(audit.heading_body_ratio, Some(3.0));
        assert_eq!(audit.radii_px, vec![8.0, 12.0]);
        assert_eq!(audit.broken_images, vec!["https://roaster.example/404.png"]);
        assert_eq!(audit.design_id_boxes.len(), 1);
        assert_eq!(audit.design_id_boxes[0].id, "hero");
        assert!(!audit.bot_challenge_detected);
    }

    #[test]
    fn detects_bot_challenge_signals_without_bypassing() {
        assert!(detect_bot_challenge_text(Some("Just a moment..."), "<html></html>"));
        assert!(detect_bot_challenge_text(None, r#"<div class="cf-turnstile"></div>"#));
        assert!(detect_bot_challenge_text(None, r#"<iframe src="https://challenges.cloudflare.com/cdn-cgi/challenge-platform"></iframe>"#));
        assert!(detect_bot_challenge_text(None, r#"<div class="g-recaptcha"></div>"#));
        assert!(detect_bot_challenge_text(None, r#"<iframe src="https://hcaptcha.com/captcha/v1"></iframe>"#));
        assert!(!detect_bot_challenge_text(Some("Studio Coffee"), "<html><body><h1>Fresh Roasts</h1></body></html>"));
    }

    #[test]
    fn builds_contact_sheet_html_with_expected_dimensions_and_escaping() {
        let tiles = vec![
            CapturedTile { title: "Desktop <1280>".into(), subtitle: "1280x800".into(), png: b"\x89PNG-d".to_vec() },
            CapturedTile { title: "Mobile".into(), subtitle: "390x844".into(), png: b"\x89PNG-m".to_vec() },
        ];
        let (w, h, html) = build_contact_sheet_html("App & Preview", 640, 400, 2, &tiles);
        assert_eq!(w, 28 * 2 + 640 * 2 + 20);
        assert_eq!(h, 28 * 2 + 56 + (400 + 34));
        assert!(html.contains("App &amp; Preview"));
        assert!(html.contains("Desktop &lt;1280&gt;"));
        assert!(html.contains("data:image/png;base64,"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn inspect_public_page_and_inspect_app_capture_audits_and_contact_sheet_over_mock_cdp() {
        use base64::Engine as _;
        use futures_util::{SinkExt, StreamExt};
        use serde_json::json;
        use std::os::unix::fs::PermissionsExt;
        use tokio_tungstenite::tungstenite::Message;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let ws_url = format!("ws://{addr}/devtools/browser/inspect-mock");

        let server = tokio::spawn(async move {
            let fake_png = base64::engine::general_purpose::STANDARD.encode(b"\x89PNG\r\n\x1a\nMOCK");
            for _ in 0..5 {
                let Ok((stream, _)) = listener.accept().await else {
                    break;
                };
                let png = fake_png.clone();
                tokio::spawn(async move {
                    let Ok(mut ws) = tokio_tungstenite::accept_async(stream).await else {
                        return;
                    };
                    while let Some(Ok(Message::Text(text))) = ws.next().await {
                        let req: Value = serde_json::from_str(&text).unwrap();
                        let id = req["id"].as_u64().unwrap();
                        let method = req["method"].as_str().unwrap_or("");
                        let resp = match method {
                            "Target.createTarget" => json!({ "id": id, "result": { "targetId": "t1" } }),
                            "Target.attachToTarget" => json!({ "id": id, "result": { "sessionId": "s1" } }),
                            "Page.enable" | "Fetch.enable" | "Emulation.setDeviceMetricsOverride" | "Emulation.setEmulatedMedia" => {
                                json!({ "id": id, "result": {} })
                            }
                            "Page.navigate" => {
                                let reply = json!({ "id": id, "result": { "frameId": "f1" } });
                                let _ = ws.send(Message::Text(reply.to_string().into())).await;
                                let loaded = json!({ "method": "Page.loadEventFired", "params": { "timestamp": 1 } });
                                let _ = ws.send(Message::Text(loaded.to_string().into())).await;
                                continue;
                            }
                            "Runtime.evaluate" => {
                                let audit = json!({
                                    "title": "Mock Studio",
                                    "description": "Clean mock page",
                                    "url": "https://example.com",
                                    "palette_hexes": ["#FFFFFF", "#111827", "#008E58"],
                                    "role_colors": {
                                        "ground": "#FFFFFF",
                                        "surface": "#F8FAFC",
                                        "ink": "#111827",
                                        "muted": "#64748B",
                                        "accent": "#008E58"
                                    },
                                    "font_families": ["Inter"],
                                    "google_fonts": ["Inter"],
                                    "css_variables": ["--bg: #fff"],
                                    "headings": ["Hello"],
                                    "landmarks": ["main"],
                                    "interactive_widgets": [],
                                    "motion_cues": [],
                                    "heading_body_ratio": 2.5,
                                    "radii_px": [8.0],
                                    "shadow_tokens": [],
                                    "horizontal_overflow_px": 0.0,
                                    "broken_images": [],
                                    "design_id_boxes": [],
                                    "bot_challenge_detected": false
                                });
                                json!({ "id": id, "result": { "result": { "value": audit } } })
                            }
                            "Page.captureScreenshot" => {
                                json!({ "id": id, "result": { "data": png } })
                            }
                            _ => break,
                        };
                        if ws.send(Message::Text(resp.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                });
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let fake_chrome = tmp.path().join("fake-chrome.sh");
        let body = format!("#!/bin/sh\necho \"DevTools listening on {ws_url}\" >&2\nsleep 30\n");
        std::fs::write(&fake_chrome, body).unwrap();
        std::fs::set_permissions(&fake_chrome, std::fs::Permissions::from_mode(0o755)).unwrap();

        let allow_all: UrlGuard = std::sync::Arc::new(|_| Box::pin(async { Ok(()) }));
        let capture = inspect_public_page(&fake_chrome, tmp.path(), "https://example.com", allow_all.clone())
            .await
            .unwrap();
        assert_eq!(capture.audit.title.as_deref(), Some("Mock Studio"));
        assert_eq!(capture.audit.role_colors.accent.as_deref(), Some("#008E58"));
        assert!(capture.screenshot_png.starts_with(b"\x89PNG"));

        let app_out = inspect_app(
            &fake_chrome,
            tmp.path(),
            AppInspectTarget::PublicUrl("https://example.com".into()),
            &[],
            allow_all.clone(),
        )
        .await
        .unwrap();
        assert_eq!(app_out.desktop_audit.title.as_deref(), Some("Mock Studio"));
        assert!(app_out.mobile_audit.is_some());
        assert!(app_out.desktop_png.starts_with(b"\x89PNG"));
        assert!(app_out.mobile_png.as_deref().unwrap().starts_with(b"\x89PNG"));
        assert!(app_out.contact_sheet_png.starts_with(b"\x89PNG"));

        let empty_dir = tmp.path().join("empty-static");
        std::fs::create_dir_all(&empty_dir).unwrap();
        let err = inspect_app(
            &fake_chrome,
            tmp.path(),
            AppInspectTarget::StaticHtmlDir(empty_dir),
            &[],
            allow_all.clone(),
        )
        .await
        .err()
        .unwrap();
        assert!(matches!(err, RenderError::InvalidInput(_)));

        let static_dir = tmp.path().join("valid-static");
        std::fs::create_dir_all(&static_dir).unwrap();
        std::fs::write(static_dir.join("index.html"), "<h1>Hi</h1>").unwrap();
        let static_out = inspect_app(
            &fake_chrome,
            tmp.path(),
            AppInspectTarget::StaticHtmlDir(static_dir),
            &[(1280, 800)],
            allow_all,
        )
        .await
        .unwrap();
        assert!(static_out.mobile_audit.is_none());
        assert!(static_out.contact_sheet_png.starts_with(b"\x89PNG"));

        server.abort();
    }
}
