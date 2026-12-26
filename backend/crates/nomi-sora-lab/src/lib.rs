pub mod contact_sheet;
pub mod lessons;
pub mod mcp;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use base64::Engine as _;
use nomi_agent_core::design_artifact::{ArtifactFile, DesignArtifact};
use nomi_agent_core::design_directions::DesignDirections;
use nomi_agent_core::design_handoff::Package;
use nomi_agent_core::design_images;
use nomi_agent_core::design_review::{Review, SourceFile};
use nomi_agent_core::video_runtime;
use nomi_agent_design::adherence::scan_build_adherence;
use nomi_agent_design::directions_engine::{drawing_briefs, looking_prompts, measured_problems, DirectionsJob, DrawingBrief, ScreenType};
use nomi_agent_design::fonts::{extract_font_families, FontCache};
use nomi_agent_design::library::{read_design_skill, MAX_SKILL_BYTES};
use nomi_agent_design::reference_browser::browse_public_reference;
use nomi_agent_design::render::render_pen_screenshot_with_assets;
use nomi_agent_design::tools::apply_pen_patch;
use serde_json::{json, Value};

use crate::contact_sheet::{render_contact_sheet_png, ContactSheetItem};
use crate::lessons::{record_lesson, render_seed_sql, LessonEntry};
use nomi_agent_design::taste_lint::lint_pen_files;

fn strip_frontmatter(text: &str) -> &str {
    if let Some(rest) = text.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---\n") {
            return rest[end + "\n---\n".len()..].trim();
        }
    }
    if let Some(rest) = text.strip_prefix("---\r\n") {
        if let Some(end) = rest.find("\r\n---\r\n") {
            return rest[end + "\r\n---\r\n".len()..].trim();
        }
    }
    text.trim()
}

/// Loads Sora's prompt markdown from `worktree/backend/crates/nomi-soul/seed/agents/design*.md`.
pub fn load_prompt_bundle(worktree: &Path, stage: &str) -> Result<String, String> {
    let stage_norm = stage.trim().to_ascii_lowercase();
    let files: &[&str] = match stage_norm.as_str() {
        "core" => &["design.md"],
        "references" => &["design-references-rules.md"],
        "preview" => &["design-preview-rules.md"],
        "change" => &["design-change-rules.md"],
        "handoff" => &["design-handoff-rules.md"],
        "media" => &["design-media-rules.md"],
        "all" | "" => &[
            "design.md",
            "design-preview-rules.md",
            "design-change-rules.md",
            "design-handoff-rules.md",
            "design-media-rules.md",
        ],
        other => {
            return Err(format!(
                "unknown prompt stage \"{other}\" (use all, core, references, preview, change, handoff, or media)"
            ))
        }
    };

    let agents_dir = worktree.join("backend/crates/nomi-soul/seed/agents");
    let mut parts = Vec::with_capacity(files.len());
    for file in files {
        let path = agents_dir.join(file);
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        parts.push(strip_frontmatter(&raw).to_string());
    }
    Ok(parts.join("\n\n"))
}

fn find_worktree_skill_dir(worktree: &Path, skill_name: &str) -> Option<PathBuf> {
    let lib_dir = worktree.join("backend/crates/nomi-agent-design/library");
    let areas = std::fs::read_dir(&lib_dir).ok()?;
    for area in areas.flatten() {
        let area_path = area.path();
        if !area_path.is_dir() {
            continue;
        }
        let candidate = area_path.join(skill_name);
        if candidate.join("SKILL.md").is_file() {
            return Some(candidate);
        }
    }
    None
}

fn list_reference_stems(skill_dir: &Path) -> Vec<String> {
    let refs_dir = skill_dir.join("references");
    let Ok(entries) = std::fs::read_dir(refs_dir) else {
        return Vec::new();
    };
    let mut stems: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("md") {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase())
            } else {
                None
            }
        })
        .collect();
    stems.sort();
    stems
}

fn read_worktree_skill(skill_dir: &Path, topic: &str, reference: Option<&str>) -> Result<String, String> {
    let stems = list_reference_stems(skill_dir);
    if let Some(wanted) = reference.map(|r| r.trim().to_ascii_lowercase()).filter(|r| !r.is_empty()) {
        let refs_dir = skill_dir.join("references");
        let matched = std::fs::read_dir(&refs_dir).ok().and_then(|entries| {
            entries.flatten().find_map(|e| {
                let p = e.path();
                let stem = p.file_stem().and_then(|s| s.to_str())?;
                if p.is_file()
                    && p.extension().and_then(|s| s.to_str()) == Some("md")
                    && stem.eq_ignore_ascii_case(&wanted)
                {
                    Some(p)
                } else {
                    None
                }
            })
        });
        let Some(ref_path) = matched else {
            return Err(format!(
                "{topic} has no reference \"{wanted}\": it has {}",
                stems.join(", ")
            ));
        };
        let text = std::fs::read_to_string(&ref_path)
            .map_err(|e| format!("failed to read {}: {e}", ref_path.display()))?;
        return Ok(text.chars().take(MAX_SKILL_BYTES).collect());
    }

    let skill_text = std::fs::read_to_string(skill_dir.join("SKILL.md"))
        .map_err(|e| format!("failed to read SKILL.md for {topic}: {e}"))?;
    let body = strip_frontmatter(&skill_text);
    let out = if stems.is_empty() {
        body.to_string()
    } else if stems.len() > 30 {
        format!(
            "{body}\n\nSearch all {} references with read_design_skill(topic: \"search:<vertical mood>\") or read one directly with reference: \"<slug>\".",
            stems.len()
        )
    } else {
        format!(
            "{body}\n\nMore in this skill (read_design_skill with reference): {}",
            stems.join(", ")
        )
    };
    Ok(out.chars().take(MAX_SKILL_BYTES).collect())
}

/// Reads a skill from the candidate `worktree` library first, falling back to compiled skills.
pub fn read_skill(worktree: &Path, topic: &str, reference: Option<&str>) -> Result<String, String> {
    let topic_norm = topic.trim().to_ascii_lowercase();
    let ref_norm = reference.map(|r| r.trim().to_string()).filter(|r| !r.is_empty());

    let delegates_to_compiled = topic_norm.is_empty()
        || topic_norm == "index"
        || topic_norm.starts_with("index:")
        || topic_norm.starts_with("search:")
        || ref_norm
            .as_deref()
            .is_some_and(|r| r.to_ascii_lowercase().starts_with("search:"));

    if !delegates_to_compiled {
        if let Some(skill_dir) = find_worktree_skill_dir(worktree, &topic_norm) {
            return read_worktree_skill(&skill_dir, &topic_norm, ref_norm.as_deref());
        }
    }

    read_design_skill(&json!({
        "topic": topic,
        "reference": ref_norm,
    }))
}

/// Validates proposed design directions JSON against `DesignDirections::parse`.
pub fn validate_directions_json(raw_json: &str) -> Result<Value, String> {
    let val: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("invalid directions JSON: {e}"))?;
    let parsed = DesignDirections::parse(&val)?;
    Ok(json!({
        "valid": true,
        "count": parsed.directions.len(),
        "directions": parsed.directions,
        "markdown": parsed.to_markdown(1),
    }))
}

fn screen_type_of(input: &Value) -> ScreenType {
    ScreenType::parse(input.get("screen_type").and_then(Value::as_str))
}

pub fn live_drawing_briefs(input: &Value) -> Result<Vec<DrawingBrief>, String> {
    let set = DesignDirections::parse(input)?;
    let slugs: Vec<Option<String>> = input["directions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|direction| direction.get("taste_card_slug").and_then(Value::as_str).map(str::to_string))
        .collect();
    Ok(drawing_briefs(DirectionsJob {
        session_id: uuid::Uuid::nil(),
        user_id: uuid::Uuid::nil(),
        directions: &set.directions,
        screen_type: screen_type_of(input),
        shared_copy: input.get("shared_copy").unwrap_or(&Value::Null),
        hero_image: input.get("hero_image").and_then(Value::as_str),
        photos: &[],
        inline_pens: &[],
        taste_slugs: &slugs,
        moodboards: &[],
        rag_memory: None,
        live: None,
    }))
}

pub fn live_looking_brief(input: &Value, pen: &str) -> Result<Value, String> {
    let set = DesignDirections::parse(input)?;
    let wanted = input.get("direction_id").and_then(Value::as_str).ok_or("direction_id is required")?;
    let direction = set.directions.iter().find(|direction| direction.id == wanted).ok_or_else(|| format!("there is no direction \"{wanted}\""))?;
    let problems = measured_problems(pen);
    let (system, prompt) = looking_prompts(direction, screen_type_of(input), pen, &problems);
    Ok(json!({ "system": system, "prompt": prompt, "measured_problems": problems }))
}

/// Fetches and digests a public reference URL using `browse_public_reference`.
pub async fn browse_reference(url: &str) -> Result<Value, String> {
    let digest = browse_public_reference(url).await?;
    let markdown = digest.to_markdown();
    Ok(json!({
        "digest": digest,
        "markdown": markdown,
    }))
}

fn target_slug(raw: &str) -> String {
    let slug: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "target".to_string()
    } else {
        trimmed.to_string()
    }
}

fn load_images_from_dir(images_dir: &Path, images: &mut HashMap<String, String>) {
    let Ok(entries) = std::fs::read_dir(images_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let key = format!("{}{name}", design_images::PREFIX);
        if images.contains_key(&key) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&path) {
            let mime = design_images::content_type(name);
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            images.insert(key, format!("data:{mime};base64,{encoded}"));
        }
    }
}

fn collect_images(files: &[(&str, &str)], extra_dirs: &[PathBuf]) -> HashMap<String, String> {
    let mut images = HashMap::new();
    for (path, content) in files {
        if path.starts_with(design_images::PREFIX) {
            if content.starts_with("data:") {
                images.insert((*path).to_string(), (*content).to_string());
            } else {
                let name = path.trim_start_matches(design_images::PREFIX);
                let mime = design_images::content_type(name);
                let encoded = base64::engine::general_purpose::STANDARD.encode(content.as_bytes());
                images.insert((*path).to_string(), format!("data:{mime};base64,{encoded}"));
            }
        }
        let p = Path::new(path);
        if let Some(parent) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
            let candidate = parent.join("_images");
            if candidate.is_dir() {
                load_images_from_dir(&candidate, &mut images);
            }
        }
    }
    for dir in extra_dirs {
        let candidate = dir.join("_images");
        if candidate.is_dir() {
            load_images_from_dir(&candidate, &mut images);
        }
    }
    images
}

fn apply_reference_mode(files: &[(&str, &str)], reference_mode: bool) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::with_capacity(files.len());
    for &(path, content) in files {
        if reference_mode && path.ends_with(".pen") {
            let mut val: Value = serde_json::from_str(content)
                .map_err(|e| format!("{path} is not valid JSON: {e}"))?;
            if let Some(obj) = val.as_object_mut() {
                obj.insert("referenceMode".to_string(), Value::Bool(true));
            }
            let updated = serde_json::to_string(&val)
                .map_err(|e| format!("failed to serialize {path}: {e}"))?;
            out.push((path.to_string(), updated));
        } else {
            out.push((path.to_string(), content.to_string()));
        }
    }
    Ok(out)
}

async fn render_pen_with_search_dirs(
    files: &[(&str, &str)],
    out_dir: &Path,
    target: Option<&str>,
    theme: Option<&str>,
    offline: bool,
    reference_mode: bool,
    extra_dirs: &[PathBuf],
) -> Result<Value, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create output dir {}: {e}", out_dir.display()))?;

    let prepared = apply_reference_mode(files, reference_mode)?;
    let prepared_refs: Vec<(&str, &str)> = prepared
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();

    let images = collect_images(&prepared_refs, extra_dirs);
    let fontdb = if offline {
        FontCache::global().current_db()
    } else {
        let families = extract_font_families(&prepared_refs);
        FontCache::global().ensure_loaded(&families).await
    };

    let primary = render_pen_screenshot_with_assets(&prepared_refs, target, theme, &images, fontdb.clone())?;
    let mut rendered_files = Vec::new();

    let requested = target
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("all"));

    let primary_name = match requested {
        None => "overview.png".to_string(),
        Some(q) => format!("{}.png", target_slug(q)),
    };
    let primary_bytes = base64::engine::general_purpose::STANDARD
        .decode(&primary.png_base64)
        .map_err(|e| format!("failed to decode overview PNG: {e}"))?;
    let primary_path = out_dir.join(&primary_name);
    std::fs::write(&primary_path, primary_bytes)
        .map_err(|e| format!("failed to write {}: {e}", primary_path.display()))?;
    rendered_files.push(primary_name);

    if requested.is_none() {
        for screen in &primary.screens {
            let shot = render_pen_screenshot_with_assets(
                &prepared_refs,
                Some(&screen.id),
                theme,
                &images,
                fontdb.clone(),
            )?;
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&shot.png_base64)
                .map_err(|e| format!("failed to decode screen PNG {}: {e}", screen.id))?;
            let filename = format!("screen-{}.png", target_slug(&screen.id));
            let path = out_dir.join(&filename);
            std::fs::write(&path, bytes)
                .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
            rendered_files.push(filename);
        }
    }

    let taste_lint = lint_pen_files(&prepared_refs);
    let screens: Vec<Value> = primary
        .screens
        .iter()
        .map(|s| {
            json!({
                "id": s.id,
                "name": s.name,
                "width": s.width,
                "height": s.height,
                "theme": s.theme,
            })
        })
        .collect();
    let elements: Vec<Value> = primary
        .elements
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "kind": e.kind,
                "x": e.x,
                "y": e.y,
                "width": e.width,
                "height": e.height,
            })
        })
        .collect();

    let report = json!({
        "target_label": primary.target_label,
        "target_kind": primary.target_kind,
        "theme": primary.theme,
        "offline": offline,
        "reference_mode": reference_mode,
        "width": primary.width,
        "height": primary.height,
        "screens": screens,
        "elements": elements,
        "diagnostics": primary.diagnostics,
        "balance": primary.balance,
        "taste_lint": taste_lint,
        "rendered_files": rendered_files,
    });

    let report_path = out_dir.join("render-report.json");
    let report_json = serde_json::to_string_pretty(&report)
        .map_err(|e| format!("failed to serialize render report: {e}"))?;
    std::fs::write(&report_path, report_json)
        .map_err(|e| format!("failed to write {}: {e}", report_path.display()))?;

    Ok(report)
}

/// Renders `.pen` files to overview + per-screen PNGs and `render-report.json` in `out_dir`.
pub async fn render_pen_to_dir(
    files: &[(&str, &str)],
    out_dir: &Path,
    target: Option<&str>,
    theme: Option<&str>,
    offline: bool,
) -> Result<Value, String> {
    render_pen_to_dir_with_reference_mode(files, out_dir, target, theme, offline, false).await
}

/// Renders `.pen` files to `out_dir` with optional reference-mode palette preservation.
pub async fn render_pen_to_dir_with_reference_mode(
    files: &[(&str, &str)],
    out_dir: &Path,
    target: Option<&str>,
    theme: Option<&str>,
    offline: bool,
    reference_mode: bool,
) -> Result<Value, String> {
    let extra_dirs = out_dir
        .parent()
        .map(|p| vec![p.to_path_buf()])
        .unwrap_or_default();
    render_pen_with_search_dirs(files, out_dir, target, theme, offline, reference_mode, &extra_dirs).await
}

/// Applies surgical JSON patch ops to `.pen` files and renders the updated result to `out_dir`.
pub async fn patch_pen_and_render(
    files: &[ArtifactFile],
    ops: &[Value],
    out_dir: &Path,
    offline: bool,
) -> Result<Value, String> {
    patch_pen_and_render_with_reference_mode(files, ops, out_dir, offline, false).await
}

/// Applies surgical JSON patch ops to `.pen` files and renders the updated result with optional reference mode.
pub async fn patch_pen_and_render_with_reference_mode(
    files: &[ArtifactFile],
    ops: &[Value],
    out_dir: &Path,
    offline: bool,
    reference_mode: bool,
) -> Result<Value, String> {
    let updated = apply_pen_patch(files, ops)?;
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;

    let mut written = Vec::new();
    for file in &updated {
        let rel = Path::new(&file.path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("canvas.pen");
        let dest = out_dir.join(rel);
        std::fs::write(&dest, &file.content)
            .map_err(|e| format!("failed to write {}: {e}", dest.display()))?;
        written.push(rel.to_string());
    }

    let refs: Vec<(&str, &str)> = updated
        .iter()
        .map(|f| (f.path.as_str(), f.content.as_str()))
        .collect();
    let render = render_pen_to_dir_with_reference_mode(&refs, out_dir, None, None, offline, reference_mode).await?;
    Ok(json!({
        "patched_files": written,
        "render": render,
    }))
}

/// Runs deterministic adherence scanning on built frontend source files against a handoff package.
pub fn check_adherence(package_json: &str, sources: &[SourceFile]) -> Result<Value, String> {
    let package: Package = serde_json::from_str(package_json)
        .map_err(|e| format!("invalid handoff package JSON: {e}"))?;
    let report = scan_build_adherence(&package, sources);
    let review = Review::of(&package, sources);
    Ok(json!({
        "passed": report.passed(),
        "adherence": report,
        "markdown": report.to_markdown(),
        "review": review,
    }))
}

/// Validates deck, video, or asset artifact files against runtime and Zero-Weed rules.
pub fn validate_media(kind: &str, files: &[ArtifactFile]) -> Result<Value, String> {
    let kind_norm = kind.trim().to_ascii_lowercase();
    if !matches!(kind_norm.as_str(), "deck" | "video" | "asset") {
        return Err(format!(
            "validate_media kind must be deck, video, or asset, got \"{kind}\""
        ));
    }

    let file_values: Vec<Value> = files
        .iter()
        .map(|f| json!({ "path": f.path, "content": f.content }))
        .collect();
    DesignArtifact::parse(&json!({
        "direction_id": "lab-check",
        "kind": kind_norm,
        "title": "Lab Media Check",
        "files": file_values,
    }))?;

    let mut errors = Vec::new();
    let entry_html = files
        .iter()
        .find(|f| f.path == "index.html")
        .map(|f| f.content.as_str());

    match kind_norm.as_str() {
        "deck" => {
            let html = entry_html.ok_or_else(|| "deck requires index.html".to_string())?;
            let lower = html.to_ascii_lowercase();
            if !lower.contains("_runtime/html-ppt/") {
                errors.push("deck index.html must link _runtime/html-ppt/ runtime or themes".to_string());
            }
            if !html.contains("data-design-id") {
                errors.push("deck slides must carry data-design-id attributes".to_string());
            }
            for weed in ["backdrop-filter", "text-fill-color", "fx-runtime.js", "__timelines"] {
                if lower.contains(weed) {
                    errors.push(format!("deck contains banned Zero-Weed pattern: {weed}"));
                }
            }
        }
        "video" => {
            let html = entry_html.ok_or_else(|| "video requires index.html".to_string())?;
            let lower = html.to_ascii_lowercase();
            if !video_runtime::is_composition(html) {
                errors.push("video index.html must include data-composition-id and data-duration".to_string());
            }
            for attr in ["data-start", "data-width", "data-height"] {
                if !lower.contains(attr) {
                    errors.push(format!("video composition missing {attr} attribute"));
                }
            }
            let has_seek_or_runtime = lower.contains("_runtime/video/nomi-video.js")
                || lower.contains("_runtime/video/runtime.js")
                || html.contains("window.__nomiSeek");
            if !has_seek_or_runtime {
                errors.push("video must link _runtime/video/nomi-video.js or expose window.__nomiSeek".to_string());
            }
            for weed in ["gsap", "npx hyperframes", "@hyperframes", "__timelines", "data-composition-src"] {
                if lower.contains(weed) {
                    errors.push(format!("video contains banned Zero-Weed pattern: {weed}"));
                }
            }
            let bundled = video_runtime::bundle(files);
            if !bundled.iter().any(|f| f.path == "_runtime/video/nomi-video.js") {
                errors.push("video runtime bundle missing _runtime/video/nomi-video.js".to_string());
            }
        }
        "asset" => {
            let refs: Vec<(&str, &str)> = files
                .iter()
                .map(|f| (f.path.as_str(), f.content.as_str()))
                .collect();
            let lint = lint_pen_files(&refs);
            if !lint.passed {
                for issue in lint.issues {
                    errors.push(format!("{}: {}", issue.rule, issue.detail));
                }
            }
            if let Some(html) = entry_html {
                let lower = html.to_ascii_lowercase();
                for weed in ["gsap", "fx-runtime.js"] {
                    if lower.contains(weed) {
                        errors.push(format!("asset contains banned pattern: {weed}"));
                    }
                }
            }
        }
        _ => {}
    }

    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    Ok(json!({
        "valid": true,
        "kind": kind_norm,
        "files_checked": files.len(),
    }))
}

fn collect_artifact_files_from_path(input: &Path, filter_ext: Option<&str>) -> Result<(Vec<ArtifactFile>, Vec<PathBuf>), String> {
    if input.is_file() {
        let name = input
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("canvas.pen")
            .to_string();
        let content = std::fs::read_to_string(input)
            .map_err(|e| format!("failed to read {}: {e}", input.display()))?;
        let extra = input
            .parent()
            .map(|p| vec![p.to_path_buf()])
            .unwrap_or_default();
        return Ok((vec![ArtifactFile { path: name, content }], extra));
    }
    if input.is_dir() {
        let mut files = Vec::new();
        collect_dir_files(input, input, filter_ext, &mut files)?;
        files.sort_by(|a, b| a.path.cmp(&b.path));
        if files.is_empty() {
            return Err(format!("no matching files found in {}", input.display()));
        }
        return Ok((files, vec![input.to_path_buf()]));
    }
    Err(format!("input path does not exist: {}", input.display()))
}

fn collect_dir_files(
    root: &Path,
    dir: &Path,
    filter_ext: Option<&str>,
    out: &mut Vec<ArtifactFile>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("failed to read directory {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.starts_with('.') || name == "_images" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            collect_dir_files(root, &path, filter_ext, out)?;
        } else if path.is_file() {
            if let Some(ext) = filter_ext {
                if path.extension().and_then(|s| s.to_str()) != Some(ext) {
                    continue;
                }
            }
            if let Ok(content) = std::fs::read_to_string(&path) {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push(ArtifactFile { path: rel, content });
            }
        }
    }
    Ok(())
}

fn flag_value(args: &[String], flag: &str) -> Result<Option<String>, String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            let val = args
                .get(i + 1)
                .ok_or_else(|| format!("missing value for {flag}"))?;
            return Ok(Some(val.clone()));
        }
        i += 1;
    }
    Ok(None)
}

fn required_flag(args: &[String], flag: &str) -> Result<String, String> {
    flag_value(args, flag)?.ok_or_else(|| format!("missing required flag {flag}"))
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn default_worktree(args: &[String]) -> Result<PathBuf, String> {
    match flag_value(args, "--worktree")? {
        Some(dir) => Ok(PathBuf::from(dir)),
        None => std::env::current_dir().map_err(|e| format!("failed to get cwd: {e}")),
    }
}

fn multi_flag_values(args: &[String], flag: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            let mut j = i + 1;
            while j < args.len() && !args[j].starts_with("--") {
                out.push(args[j].clone());
                j += 1;
            }
            if out.is_empty() {
                return Err(format!("missing value(s) for {flag}"));
            }
            return Ok(out);
        }
        i += 1;
    }
    Ok(out)
}

const SYNONYM_GROUPS: &[&[&str]] = &[
    &["fun", "playful"],
    &["dark", "obsidian"],
    &["minimal", "quiet"],
    &["editorial", "serif"],
    &["terminal", "cli", "gpu"],
    &["fintech", "banking"],
    &["ai", "agent"],
    &["glass", "frosted"],
    &["bento", "grid"],
];

fn expand_synonyms(term: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    for group in SYNONYM_GROUPS {
        if group.contains(&term) {
            for &word in *group {
                if word != term && !out.contains(&word) {
                    out.push(word);
                }
            }
        }
    }
    out
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn value_strings(val: &Value) -> Vec<String> {
    match val {
        Value::String(s) => vec![s.to_ascii_lowercase()],
        Value::Array(arr) => arr
            .iter()
            .filter_map(Value::as_str)
            .map(|s| s.to_ascii_lowercase())
            .collect(),
        _ => Vec::new(),
    }
}

fn non_empty_str<'a>(entry: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|k| entry.get(*k).and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn effective_mode(entry: &Value) -> &str {
    entry["mode"]
        .as_str()
        .or_else(|| entry["overview"]["mode"].as_str())
        .map(str::trim)
        .unwrap_or("")
}

fn font_value<'a>(entry: &'a Value, flat_key: &str, nested_key: &str) -> Option<&'a str> {
    entry
        .get(flat_key)
        .and_then(Value::as_str)
        .or_else(|| entry["typography"]["highlights"].get(flat_key).and_then(Value::as_str))
        .or_else(|| entry["fonts"].get(nested_key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn entry_matches_vertical(entry: &Value, vertical: &str) -> bool {
    let needle = vertical.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return true;
    }
    for key in ["vertical", "industry", "category", "tags", "keywords"] {
        if value_strings(&entry[key]).iter().any(|s| s.contains(&needle)) {
            return true;
        }
    }
    false
}

fn field_matches_term(text: &str, term: &str) -> bool {
    if text.is_empty() || term.is_empty() {
        return false;
    }
    if term.len() <= 3 {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|tok| tok == term)
    } else {
        text.contains(term)
    }
}

fn collect_joined_fields(entry: &Value, keys: &[&str]) -> String {
    keys.iter()
        .flat_map(|k| value_strings(&entry[*k]))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quality_and_richness_bonus(entry: &Value) -> (f64, Vec<&'static str>) {
    let mut bonus = 0.0;
    let mut notes = Vec::new();

    if let Some(human_mu) = entry["human_mu"].as_f64().filter(|n| n.is_finite()) {
        bonus += ((human_mu - 1500.0) / 50.0).clamp(-2.0, 6.0) + 5.0;
        notes.push("human-rated");
    } else if entry["is_golden"].as_bool() == Some(true) {
        bonus += 4.0;
        notes.push("golden");
    } else if let Some(glicko_mu) = entry["glicko_mu"].as_f64().filter(|n| n.is_finite()) {
        bonus += ((glicko_mu - 1500.0) / 150.0).clamp(-2.0, 2.0);
    }

    if entry["schema_version"].as_u64().unwrap_or(1) >= 2 {
        bonus += 0.5;
    }
    if entry["llm_enriched"].as_bool() == Some(true) {
        bonus += 0.75;
    }
    (bonus, notes)
}

fn tier_rank(tier: &str) -> f64 {
    match tier.trim().to_ascii_lowercase().as_str() {
        "strong" => 2.0,
        "good" => 1.5,
        "related" => 1.0,
        "discovery" => 0.5,
        _ => 0.0,
    }
}

fn score_reference_v2(entry: &Value, terms: &[String]) -> (f64, String, String) {
    let (quality_bonus, mut reasons) = quality_and_richness_bonus(entry);
    let legacy_tier = tier_rank(entry["tier"].as_str().unwrap_or(""));

    if terms.is_empty() {
        let score = round2(10.0 + legacy_tier + quality_bonus);
        let tier = if score >= 14.0 {
            "strong"
        } else if score >= 11.0 {
            "good"
        } else {
            "related"
        };
        let why = if reasons.is_empty() {
            "browse index".to_string()
        } else {
            reasons.join(", ")
        };
        return (score, tier.to_string(), why);
    }

    let identity = collect_joined_fields(entry, &["brand_name", "title", "name", "slug"]);
    let taxonomy = collect_joined_fields(
        entry,
        &[
            "vertical",
            "industry",
            "category",
            "archetype",
            "mode",
            "style_primary",
            "style_secondary",
            "tags",
            "keywords",
        ],
    );
    let typography = [
        font_value(entry, "display_font", "display").unwrap_or(""),
        font_value(entry, "body_font", "body").unwrap_or(""),
        font_value(entry, "mono_font", "mono").unwrap_or(""),
    ]
    .join(" ")
    .to_ascii_lowercase();
    let details = collect_joined_fields(
        entry,
        &[
            "copy_tone",
            "motion_patterns",
            "component_types",
            "best_for",
            "summary",
            "description",
            "mood",
        ],
    );

    let field_groups = [
        ("identity", identity.as_str(), 6.0_f64),
        ("taxonomy", taxonomy.as_str(), 4.0_f64),
        ("typography", typography.as_str(), 3.0_f64),
        ("details", details.as_str(), 2.0_f64),
    ];

    let mut text_score = 0.0_f64;
    let mut matched_notes: Vec<String> = Vec::new();
    for term in terms {
        let mut exact_hit = false;
        for (label, text, weight) in field_groups {
            if field_matches_term(text, term) {
                text_score += weight;
                exact_hit = true;
                matched_notes.push(format!("{term} ({label})"));
            }
        }
        if !exact_hit {
            let mut best_syn: Option<(&str, &str, f64)> = None;
            for syn in expand_synonyms(term) {
                for (label, text, weight) in field_groups {
                    if field_matches_term(text, syn)
                        && best_syn.is_none_or(|(_, _, prev_w)| weight > prev_w)
                    {
                        best_syn = Some((syn, label, weight));
                    }
                }
            }
            if let Some((syn, label, weight)) = best_syn {
                text_score += weight * 0.5;
                matched_notes.push(format!("{syn} (via {term}, {label})"));
            }
        }
    }

    if text_score == 0.0 {
        return (0.0, String::new(), String::new());
    }

    let total = round2(text_score + legacy_tier + quality_bonus);
    let tier = if total >= 12.0 {
        "strong"
    } else if total >= 6.0 {
        "good"
    } else {
        "related"
    };
    let mut why_parts = matched_notes;
    for note in reasons.drain(..) {
        why_parts.push(note.to_string());
    }
    (total, tier.to_string(), format!("matched: {}", why_parts.join(", ")))
}

fn extract_palette_5(entry: &Value) -> Vec<String> {
    if let Some(arr) = entry["palette_5"].as_array() {
        let colors: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .take(5)
            .map(ToString::to_string)
            .collect();
        if !colors.is_empty() {
            return colors;
        }
    }
    ["ground_hex", "surface_hex", "ink_hex", "accent_hex"]
        .iter()
        .filter_map(|k| entry.get(*k).and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn extract_similar_slugs(entry: &Value) -> Vec<String> {
    entry["similar_slugs"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .take(6)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn summarize_reference_entry(
    entry: &Value,
    score: f64,
    match_tier: &str,
    why_it_matches: &str,
) -> Value {
    let slug = non_empty_str(entry, &["slug"]).unwrap_or("");
    let brand_name = entry
        .get("brand_name")
        .and_then(Value::as_str)
        .or_else(|| entry["profile"]["brand_name"].as_str())
        .or_else(|| entry["overview"]["brand_name"].as_str())
        .or_else(|| entry.get("title").and_then(Value::as_str))
        .or_else(|| entry.get("name").and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(slug);
    let title = non_empty_str(entry, &["title", "brand_name", "name"]).unwrap_or(slug);
    let source_url = entry
        .get("source_url")
        .and_then(Value::as_str)
        .or_else(|| entry.get("url").and_then(Value::as_str))
        .or_else(|| entry["overview"]["url"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let mode = effective_mode(entry);
    let vertical = non_empty_str(entry, &["vertical", "category"]);
    let style_primary = non_empty_str(entry, &["style_primary"]);
    let hero_image_url = non_empty_str(entry, &["hero_image_url", "hero_url", "thumbnail_url"]);

    json!({
        "slug": slug,
        "brand_name": brand_name,
        "title": title,
        "source_url": source_url,
        "mode": if mode.is_empty() { Value::Null } else { json!(mode) },
        "vertical": vertical,
        "style_primary": style_primary,
        "display_font": font_value(entry, "display_font", "display"),
        "body_font": font_value(entry, "body_font", "body"),
        "mono_font": font_value(entry, "mono_font", "mono"),
        "palette_5": extract_palette_5(entry),
        "why_it_matches": why_it_matches,
        "match_tier": match_tier,
        "score": round2(score),
        "glicko_mu": entry["glicko_mu"].as_f64().filter(|n| n.is_finite()),
        "is_golden": entry["is_golden"].as_bool().unwrap_or(false),
        "similar_slugs": extract_similar_slugs(entry),
        "hero_image_url": hero_image_url,
    })
}

fn pick_discovery_neighbor<'a>(
    main_entries: &[&'a Value],
    entries_by_slug: &HashMap<&'a str, &'a Value>,
    selected_slugs: &HashSet<String>,
    mode_filter: Option<&str>,
) -> Option<(&'a Value, Value)> {
    for source in main_entries {
        let source_slug = source["slug"].as_str().unwrap_or("").trim();
        for neighbor_slug in extract_similar_slugs(source) {
            if selected_slugs.contains(&neighbor_slug) {
                continue;
            }
            let Some(&candidate) = entries_by_slug.get(neighbor_slug.as_str()) else {
                continue;
            };
            if let Some(m) = mode_filter {
                if !effective_mode(candidate).eq_ignore_ascii_case(m) {
                    continue;
                }
            }
            let (quality, _) = quality_and_richness_bonus(candidate);
            let why = format!("style-graph neighbor of {source_slug}");
            let summary = summarize_reference_entry(candidate, quality, "discovery", &why);
            return Some((candidate, summary));
        }
    }
    None
}

fn validate_reference_slug(slug: &str) -> Result<&str, String> {
    let trimmed = slug.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('.')
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(format!("invalid reference slug \"{slug}\""));
    }
    Ok(trimmed)
}

fn normalize_extract_module(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "colors" => "colours".to_string(),
        "assets" => "media".to_string(),
        "sections" => "page_sections".to_string(),
        other => other.to_string(),
    }
}

/// Reads and optionally module-slices a reference's `brand-system.json` extract.
pub fn get_reference_extract(
    references_dir: &Path,
    slug: &str,
    modules: Option<&[String]>,
    include_taste_card: bool,
) -> Result<Value, String> {
    let safe_slug = validate_reference_slug(slug)?;
    let canonical_root = std::fs::canonicalize(references_dir)
        .map_err(|e| format!("failed to access references dir {}: {e}", references_dir.display()))?;
    let ref_dir = references_dir.join(safe_slug);
    let canonical_ref = std::fs::canonicalize(&ref_dir)
        .map_err(|e| format!("reference \"{safe_slug}\" not found: {e}"))?;
    if !canonical_ref.starts_with(&canonical_root) {
        return Err(format!("invalid reference slug \"{slug}\""));
    }

    let brand_path = canonical_ref.join("brand-system.json");
    let raw = std::fs::read_to_string(&brand_path)
        .map_err(|e| format!("failed to read {}: {e}", brand_path.display()))?;
    let parsed: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid brand-system.json for \"{safe_slug}\": {e}"))?;
    let Some(brand_obj) = parsed.as_object() else {
        return Err(format!("brand-system.json for \"{safe_slug}\" must be a JSON object"));
    };

    let requested: Vec<(String, String)> = modules
        .unwrap_or(&[])
        .iter()
        .map(|m| (m.trim().to_ascii_lowercase(), normalize_extract_module(m)))
        .filter(|(_, norm)| !norm.is_empty())
        .collect();
    let slice_requested = !requested.is_empty() && !requested.iter().any(|(_, norm)| norm == "all");

    let mut out = if slice_requested {
        let mut map = serde_json::Map::new();
        map.insert("slug".to_string(), json!(safe_slug));
        map.insert(
            "schema_version".to_string(),
            brand_obj.get("schema_version").cloned().unwrap_or_else(|| json!(1)),
        );
        map.insert(
            "llm_enriched".to_string(),
            brand_obj.get("llm_enriched").cloned().unwrap_or_else(|| json!(false)),
        );
        map.insert(
            "vision_model".to_string(),
            brand_obj.get("vision_model").cloned().unwrap_or(Value::Null),
        );
        for (raw_key, canonical_key) in requested {
            if let Some(val) = brand_obj.get(&canonical_key).or_else(|| brand_obj.get(&raw_key)) {
                map.insert(canonical_key, val.clone());
            }
        }
        map
    } else {
        let mut map = brand_obj.clone();
        map.entry("slug".to_string()).or_insert_with(|| json!(safe_slug));
        map
    };

    if include_taste_card {
        let taste_path = canonical_ref.join("taste-card.md");
        if taste_path.is_file() {
            if let Ok(md) = std::fs::read_to_string(&taste_path) {
                out.insert("taste_card".to_string(), Value::String(md));
            }
        }
    }

    Ok(Value::Object(out))
}

fn resolve_thumbnail_path(entry: &Value, index_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(raw) = ["thumbnail_path", "thumbnail", "screenshot"]
        .iter()
        .find_map(|k| entry[*k].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let p = PathBuf::from(raw);
        if p.is_absolute() || p.is_file() {
            return Some(p);
        }
        if let Some(dir) = index_dir {
            return Some(dir.join(&p));
        }
        return Some(p);
    }
    if let Some(dir) = index_dir {
        if let Some(slug) = entry["slug"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
            for rel in ["crawl/hero.png", "crawl/mobile.png"] {
                let candidate = dir.join(slug).join(rel);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

/// Searches a references index JSON (v1 or v2) with weighted scoring, synonym expansion, mode filter, quality prior, and optional discovery pick.
#[allow(clippy::too_many_arguments)]
pub fn search_references_v2(
    index_path: &Path,
    query: &str,
    tier: Option<&str>,
    vertical: Option<&str>,
    mode_filter: Option<&str>,
    include_discovery: bool,
    limit: usize,
    contact_sheet_out: Option<&Path>,
) -> Result<Value, String> {
    let raw = std::fs::read_to_string(index_path)
        .map_err(|e| format!("failed to read references index {}: {e}", index_path.display()))?;
    let parsed: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid references index JSON: {e}"))?;

    let entries: &[Value] = if let Some(arr) = parsed.as_array() {
        arr
    } else if let Some(arr) = parsed["references"].as_array() {
        arr
    } else if let Some(arr) = parsed["items"].as_array() {
        arr
    } else if let Some(arr) = parsed["entries"].as_array() {
        arr
    } else {
        return Err("references index must be a JSON array or object with references/items/entries".to_string());
    };

    let tier_filter = tier.map(str::trim).filter(|s| !s.is_empty());
    let vertical_filter = vertical.map(str::trim).filter(|s| !s.is_empty());
    let mode_norm = mode_filter.map(str::trim).filter(|s| !s.is_empty());
    let terms: Vec<String> = query
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.len() >= 2)
        .collect();

    let mut entries_by_slug: HashMap<&str, &Value> = HashMap::new();
    let mut scored: Vec<(f64, String, &Value, String, String)> = Vec::new();
    for entry in entries {
        if let Some(slug) = entry["slug"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
            entries_by_slug.insert(slug, entry);
        }
        if let Some(t) = tier_filter {
            if !entry["tier"].as_str().unwrap_or("").eq_ignore_ascii_case(t) {
                continue;
            }
        }
        if let Some(v) = vertical_filter {
            if !entry_matches_vertical(entry, v) {
                continue;
            }
        }
        if let Some(m) = mode_norm {
            if !effective_mode(entry).eq_ignore_ascii_case(m) {
                continue;
            }
        }
        let (score, match_tier, why) = score_reference_v2(entry, &terms);
        if score > 0.0 {
            let slug = entry["slug"].as_str().unwrap_or("").to_string();
            scored.push((score, slug, entry, match_tier, why));
        }
    }

    scored.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.truncate(limit);

    let mut selected_slugs: HashSet<String> = HashSet::new();
    let mut raw_selected: Vec<&Value> = Vec::with_capacity(scored.len() + 1);
    let mut results: Vec<Value> = Vec::with_capacity(scored.len() + 1);
    for (score, slug, entry, match_tier, why) in scored {
        if !slug.is_empty() {
            selected_slugs.insert(slug);
        }
        raw_selected.push(entry);
        results.push(summarize_reference_entry(entry, score, &match_tier, &why));
    }

    if include_discovery && !raw_selected.is_empty() {
        if let Some((neighbor_entry, neighbor_summary)) =
            pick_discovery_neighbor(&raw_selected, &entries_by_slug, &selected_slugs, mode_norm)
        {
            raw_selected.push(neighbor_entry);
            results.push(neighbor_summary);
        }
    }

    let index_dir = index_path.parent();
    let contact_sheet = if let Some(out_path) = contact_sheet_out {
        let sheet_items: Vec<ContactSheetItem> = raw_selected
            .iter()
            .zip(results.iter())
            .take(12)
            .map(|(entry, summary)| ContactSheetItem {
                slug: summary["slug"].as_str().unwrap_or("unknown").to_string(),
                title: summary["title"]
                    .as_str()
                    .or_else(|| summary["brand_name"].as_str())
                    .unwrap_or("")
                    .to_string(),
                tier: summary["match_tier"]
                    .as_str()
                    .or_else(|| entry["tier"].as_str())
                    .unwrap_or("related")
                    .to_string(),
                thumbnail_path: resolve_thumbnail_path(entry, index_dir),
            })
            .collect();
        Some(render_contact_sheet_png(&sheet_items, out_path)?)
    } else {
        None
    };

    let mut out = json!({
        "query": query,
        "total_indexed": entries.len(),
        "matched_count": results.len(),
        "results": results,
    });
    if let Some(sheet) = contact_sheet {
        out["contact_sheet"] = sheet;
    }
    Ok(out)
}

/// Searches a references index JSON by query, tier, and vertical, optionally rendering a 4x3 PNG contact sheet.
pub fn search_references(
    index_path: &Path,
    query: &str,
    tier: Option<&str>,
    vertical: Option<&str>,
    limit: usize,
    contact_sheet_out: Option<&Path>,
) -> Result<Value, String> {
    search_references_v2(
        index_path,
        query,
        tier,
        vertical,
        None,
        true,
        limit,
        contact_sheet_out,
    )
}

pub use nomi_agent_design::verifier::verify_design_specs;
#[cfg(test)]
pub(crate) use nomi_agent_design::verifier::delta_e_2000;

fn format_json(val: &Value) -> Result<String, String> {
    serde_json::to_string_pretty(val).map_err(|e| format!("failed to serialize JSON: {e}"))
}

/// Dispatches CLI commands for `sora-lab`.
pub async fn run_cli(args: &[String]) -> Result<String, String> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err("usage: sora-lab <prompt|skill|browse|directions|render|patch|adherence|validate-media|lessons|search-references|get-reference-extract|contact-sheet|verify-spec|mcp> [flags]".to_string());
    };

    match cmd.as_str() {
        "prompt" => {
            let worktree = default_worktree(rest)?;
            let stage = flag_value(rest, "--stage")?.unwrap_or_else(|| "all".to_string());
            load_prompt_bundle(&worktree, &stage)
        }
        "skill" => {
            let worktree = default_worktree(rest)?;
            let topic = required_flag(rest, "--topic")?;
            let reference = flag_value(rest, "--reference")?;
            read_skill(&worktree, &topic, reference.as_deref())
        }
        "browse" => {
            let url = required_flag(rest, "--url")?;
            let val = browse_reference(&url).await?;
            let json = format_json(&val)?;
            if let Some(out_path) = flag_value(rest, "--out")? {
                std::fs::write(&out_path, &json)
                    .map_err(|e| format!("failed to write {out_path}: {e}"))?;
            }
            Ok(json)
        }
        "directions" => {
            let input = required_flag(rest, "--input")?;
            let raw = std::fs::read_to_string(&input)
                .map_err(|e| format!("failed to read {input}: {e}"))?;
            let val = validate_directions_json(&raw)?;
            format_json(&val)
        }
        "render" => {
            let input = required_flag(rest, "--input")?;
            let out = required_flag(rest, "--out")?;
            let target = flag_value(rest, "--target")?;
            let theme = flag_value(rest, "--theme")?;
            let offline = has_flag(rest, "--offline");
            let reference_mode = has_flag(rest, "--reference-mode");
            let (files, extra_dirs) = collect_artifact_files_from_path(Path::new(&input), Some("pen"))?;
            let refs: Vec<(&str, &str)> = files
                .iter()
                .map(|f| (f.path.as_str(), f.content.as_str()))
                .collect();
            let val = render_pen_with_search_dirs(
                &refs,
                Path::new(&out),
                target.as_deref(),
                theme.as_deref(),
                offline,
                reference_mode,
                &extra_dirs,
            )
            .await?;
            format_json(&val)
        }
        "patch" => {
            let input = required_flag(rest, "--input")?;
            let ops_arg = required_flag(rest, "--ops")?;
            let out = required_flag(rest, "--out")?;
            let offline = has_flag(rest, "--offline");
            let reference_mode = has_flag(rest, "--reference-mode");
            let (files, _) = collect_artifact_files_from_path(Path::new(&input), Some("pen"))?;
            let ops_raw = if Path::new(&ops_arg).is_file() {
                std::fs::read_to_string(&ops_arg)
                    .map_err(|e| format!("failed to read {ops_arg}: {e}"))?
            } else {
                ops_arg
            };
            let ops: Vec<Value> = serde_json::from_str(&ops_raw)
                .map_err(|e| format!("invalid ops JSON array: {e}"))?;
            let val = patch_pen_and_render_with_reference_mode(&files, &ops, Path::new(&out), offline, reference_mode).await?;
            format_json(&val)
        }
        "adherence" => {
            let package_path = required_flag(rest, "--package")?;
            let source_paths = multi_flag_values(rest, "--sources")?;
            if source_paths.is_empty() {
                return Err("missing required flag --sources".to_string());
            }
            let package_json = std::fs::read_to_string(&package_path)
                .map_err(|e| format!("failed to read {package_path}: {e}"))?;
            let mut sources = Vec::new();
            for p in source_paths {
                let path = Path::new(&p);
                if path.is_dir() {
                    let (found, _) = collect_artifact_files_from_path(path, None)?;
                    for f in found {
                        sources.push(SourceFile {
                            path: f.path,
                            content: f.content,
                        });
                    }
                } else {
                    let content = std::fs::read_to_string(path)
                        .map_err(|e| format!("failed to read {p}: {e}"))?;
                    sources.push(SourceFile { path: p, content });
                }
            }
            let val = check_adherence(&package_json, &sources)?;
            format_json(&val)
        }
        "validate-media" => {
            let kind = required_flag(rest, "--kind")?;
            let input = required_flag(rest, "--input")?;
            let (files, _) = collect_artifact_files_from_path(Path::new(&input), None)?;
            let val = validate_media(&kind, &files)?;
            format_json(&val)
        }
        "lessons" => {
            let Some((sub, sub_rest)) = rest.split_first() else {
                return Err("usage: sora-lab lessons <record|sql> ...".to_string());
            };
            match sub.as_str() {
                "record" => {
                    let store = required_flag(sub_rest, "--store")?;
                    let vertical = required_flag(sub_rest, "--vertical")?;
                    let modality = required_flag(sub_rest, "--modality")?;
                    let lesson_kind = required_flag(sub_rest, "--kind")?;
                    let summary = required_flag(sub_rest, "--summary")?;
                    let generation = flag_value(sub_rest, "--generation")?.unwrap_or_default();
                    let entry = LessonEntry {
                        id: flag_value(sub_rest, "--id")?.unwrap_or_default(),
                        vertical,
                        modality,
                        lesson_kind,
                        summary,
                        generation,
                        created_at: String::new(),
                    };
                    let updated = record_lesson(Path::new(&store), entry)?;
                    format_json(&json!(updated))
                }
                "sql" => {
                    let store = required_flag(sub_rest, "--store")?;
                    let sql = render_seed_sql(Path::new(&store))?;
                    if let Some(out_path) = flag_value(sub_rest, "--out")? {
                        std::fs::write(&out_path, &sql)
                            .map_err(|e| format!("failed to write {out_path}: {e}"))?;
                    }
                    Ok(sql)
                }
                other => Err(format!("unknown lessons subcommand \"{other}\"")),
            }
        }
        "search-references" => {
            let index_path = required_flag(rest, "--index")?;
            let query = flag_value(rest, "--query")?.unwrap_or_default();
            let tier = flag_value(rest, "--tier")?;
            let vertical = flag_value(rest, "--vertical")?;
            let mode = flag_value(rest, "--mode")?;
            let include_discovery = !has_flag(rest, "--no-discovery");
            let limit = flag_value(rest, "--limit")?
                .map(|s| s.parse::<usize>().map_err(|e| format!("invalid --limit: {e}")))
                .transpose()?
                .unwrap_or(12);
            let out = flag_value(rest, "--out")?;
            let val = search_references_v2(
                Path::new(&index_path),
                &query,
                tier.as_deref(),
                vertical.as_deref(),
                mode.as_deref(),
                include_discovery,
                limit,
                out.as_deref().map(Path::new),
            )?;
            format_json(&val)
        }
        "get-reference-extract" => {
            let references_dir = required_flag(rest, "--references-dir")?;
            let slug = required_flag(rest, "--slug")?;
            let modules: Option<Vec<String>> = flag_value(rest, "--modules")?.map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            });
            let include_taste_card = has_flag(rest, "--include-taste-card");
            let val = get_reference_extract(
                Path::new(&references_dir),
                &slug,
                modules.as_deref(),
                include_taste_card,
            )?;
            format_json(&val)
        }
        "contact-sheet" => {
            let out = required_flag(rest, "--out")?;
            if let Some(index_path) = flag_value(rest, "--index")? {
                let query = flag_value(rest, "--query")?.unwrap_or_default();
                let tier = flag_value(rest, "--tier")?;
                let vertical = flag_value(rest, "--vertical")?;
                let mode = flag_value(rest, "--mode")?;
                let include_discovery = !has_flag(rest, "--no-discovery");
                let limit = flag_value(rest, "--limit")?
                    .map(|s| s.parse::<usize>().map_err(|e| format!("invalid --limit: {e}")))
                    .transpose()?
                    .unwrap_or(12);
                let val = search_references_v2(
                    Path::new(&index_path),
                    &query,
                    tier.as_deref(),
                    vertical.as_deref(),
                    mode.as_deref(),
                    include_discovery,
                    limit,
                    Some(Path::new(&out)),
                )?;
                format_json(&val)
            } else {
                let input = required_flag(rest, "--input")?;
                let raw = std::fs::read_to_string(&input)
                    .map_err(|e| format!("failed to read {input}: {e}"))?;
                let parsed: Value = serde_json::from_str(&raw)
                    .map_err(|e| format!("invalid contact-sheet JSON: {e}"))?;
                let items_val = if parsed.is_array() { &parsed } else { &parsed["items"] };
                let items: Vec<ContactSheetItem> = serde_json::from_value(items_val.clone())
                    .map_err(|e| format!("invalid contact-sheet items array: {e}"))?;
                let val = render_contact_sheet_png(&items, Path::new(&out))?;
                format_json(&val)
            }
        }
        "verify-spec" => {
            let ref_path = required_flag(rest, "--reference")?;
            let cand_path = required_flag(rest, "--candidate")?;
            let mode = flag_value(rest, "--mode")?.unwrap_or_else(|| "clone".to_string());
            let ref_json = std::fs::read_to_string(&ref_path)
                .map_err(|e| format!("failed to read {ref_path}: {e}"))?;
            let cand_p = Path::new(&cand_path);
            let cand_val = if cand_p.is_dir() || cand_path.ends_with(".pen") {
                let (files, _) = collect_artifact_files_from_path(cand_p, Some("pen"))?;
                json!({ "files": files })
            } else {
                let raw = std::fs::read_to_string(cand_p)
                    .map_err(|e| format!("failed to read {cand_path}: {e}"))?;
                serde_json::from_str(&raw)
                    .map_err(|e| format!("invalid candidate JSON: {e}"))?
            };
            let val = verify_design_specs(&ref_json, &cand_val, &mode)?;
            let out_json = format_json(&val)?;
            if let Some(out_path) = flag_value(rest, "--out")? {
                std::fs::write(&out_path, &out_json)
                    .map_err(|e| format!("failed to write {out_path}: {e}"))?;
            }
            Ok(out_json)
        }
        "mcp" => {
            let worktree = default_worktree(rest)?;
            mcp::serve_stdio(worktree).await;
            Ok(String::new())
        }
        other => Err(format!("unknown command \"{other}\"")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .unwrap()
    }

    fn sample_pen() -> &'static str {
        r##"{
            "variables": {
                "bg": { "value": "#FAF7F2" },
                "ink": { "value": "#1C1917" },
                "accent": { "value": "#B45309" }
            },
            "children": [
                {
                    "id": "home",
                    "type": "frame",
                    "name": "Home",
                    "width": 390,
                    "height": 844,
                    "fill": "$bg",
                    "children": [
                        { "id": "headline", "type": "text", "content": "Kopi Pagi", "fontSize": 28, "fill": "$ink" }
                    ]
                },
                {
                    "id": "menu",
                    "type": "frame",
                    "name": "Menu",
                    "width": 390,
                    "height": 844,
                    "fill": "$bg",
                    "children": [
                        { "id": "item", "type": "text", "content": "Espresso", "fontSize": 18, "fill": "$ink" }
                    ]
                }
            ]
        }"##
    }

    fn sample_directions_json() -> String {
        json!({
            "directions": [
                {
                    "id": "warm-paper",
                    "name": "Warm Paper",
                    "summary": "Sunlit roastery ledger on cream stock.",
                    "rationale": "Fits artisan coffee hospitality.",
                    "trade_offs": ["Low-contrast photos need crisp framing"],
                    "palette": [
                        {"name": "Paper", "hex": "#FAF7F2"},
                        {"name": "Ink", "hex": "#1C1917"}
                    ],
                    "typography": {"heading": "Fraunces", "body": "Plus Jakarta Sans"},
                    "layout": "Single editorial column with sticky order bar",
                    "recommended": true
                },
                {
                    "id": "slate-counter",
                    "name": "Slate Counter",
                    "summary": "High-contrast espresso bar board.",
                    "rationale": "Fast scanability at counter distance.",
                    "trade_offs": ["Dark surface needs bright accent"],
                    "palette": [
                        {"name": "Slate", "hex": "#111827"},
                        {"name": "Cream", "hex": "#F9FAFB"}
                    ],
                    "typography": {"heading": "Space Grotesk", "body": "Inter"},
                    "layout": "Two-column menu rail and ticket summary"
                }
            ]
        })
        .to_string()
    }

    fn sample_package_json() -> String {
        json!({
            "spec": {
                "design_system": {
                    "colors": [
                        {"name": "Paper", "value": "#FAF7F2"},
                        {"name": "Ink", "value": "#1C1917"},
                        {"name": "Accent", "value": "#B45309"}
                    ],
                    "typography": [
                        {"role": "Heading", "font": "Fraunces"},
                        {"role": "Body", "font": "Plus Jakarta Sans"}
                    ]
                },
                "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
                "user_flows": [{"name": "Order", "steps": ["Open", "Order"]}],
                "pages": [{"path": "index.html", "purpose": "Home", "sections": ["hero"]}],
                "components": [{"id": "hero", "name": "Hero", "description": "Hero"}],
                "responsive": ["Single column under 720px"],
                "accessibility": ["Contrast >= 4.5:1"],
                "decisions": [{"decision": "Warm Paper", "reason": "Selected"}]
            },
            "artifact_version": 1,
            "direction_id": "warm-paper",
            "studio_link": "/chat/s1/design?version=1",
            "published_url": null,
            "brief_version": null,
            "brief": null,
            "feedback": []
        })
        .to_string()
    }

    #[test]
    fn loads_prompt_bundles_by_stage_and_rejects_unknown_stage() {
        let root = workspace_root();
        let core = load_prompt_bundle(&root, "core").unwrap();
        assert!(core.contains("Sora"));
        assert!(!core.starts_with("---\n"));

        let all = load_prompt_bundle(&root, "all").unwrap();
        assert!(all.contains("Sora"));
        assert!(all.contains("Decks, videos and assets"));

        assert!(load_prompt_bundle(&root, "preview").is_ok());
        assert!(load_prompt_bundle(&root, "change").is_ok());
        assert!(load_prompt_bundle(&root, "handoff").is_ok());
        assert!(load_prompt_bundle(&root, "media").is_ok());
        assert!(load_prompt_bundle(&root, "bogus").is_err());
    }

    #[test]
    fn reads_skills_with_worktree_override_and_compiled_fallback() {
        let root = workspace_root();
        let compiled_index = read_skill(&root, "index", None).unwrap();
        assert!(compiled_index.contains("areas"));

        let search = read_skill(&root, "search:fintech", None).unwrap();
        assert!(search.contains("read_design_skill"));

        let fake_wt = tempdir().unwrap();
        let skill_dir = fake_wt
            .path()
            .join("backend/crates/nomi-agent-design/library/taste/sora-critique");
        std::fs::create_dir_all(skill_dir.join("references")).unwrap();
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: sora-critique\ndescription: Custom override\nlicense: MIT\nsource: test\n---\n# Override Critique\n\nHot-reloaded body.",
        )
        .unwrap();
        std::fs::write(skill_dir.join("references/checklist.md"), "# Checklist\n\nItem 1").unwrap();

        let body = read_skill(fake_wt.path(), "sora-critique", None).unwrap();
        assert!(body.starts_with("# Override Critique"));
        assert!(body.contains("checklist"));

        let ref_body = read_skill(fake_wt.path(), "sora-critique", Some("checklist")).unwrap();
        assert_eq!(ref_body, "# Checklist\n\nItem 1");
        assert!(read_skill(fake_wt.path(), "sora-critique", Some("missing")).is_err());

        let fallback = read_skill(fake_wt.path(), "pen-format", None).unwrap();
        assert!(fallback.contains("The Canvas Format (.pen)"));
    }

    #[test]
    fn validates_directions_and_checks_adherence() {
        let dir_ok = validate_directions_json(&sample_directions_json()).unwrap();
        assert_eq!(dir_ok["count"], 2);
        assert!(validate_directions_json("{}").is_err());
        assert!(validate_directions_json("not json").is_err());

        let pkg_json = sample_package_json();
        let clean = vec![SourceFile {
            path: "src/app.css".into(),
            content: ":root { --color-paper: #FAF7F2; --color-ink: #1C1917; --color-accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; }".into(),
        }];
        let adh = check_adherence(&pkg_json, &clean).unwrap();
        assert_eq!(adh["passed"], true);
        assert!(check_adherence("bad json", &clean).is_err());
    }

    #[tokio::test]
    async fn browse_reference_rejects_private_or_invalid_urls() {
        assert!(browse_reference("http://127.0.0.1:8080/secret").await.is_err());
        assert!(browse_reference("not a url").await.is_err());
    }

    #[tokio::test]
    async fn renders_pen_to_dir_with_target_and_patches_offline() {
        let out = tempdir().unwrap();
        let report = render_pen_to_dir(&[("canvas.pen", sample_pen())], out.path(), None, Some("light"), true)
            .await
            .unwrap();
        assert!(out.path().join("overview.png").is_file());
        assert!(out.path().join("screen-home.png").is_file());
        assert!(out.path().join("screen-menu.png").is_file());
        assert!(out.path().join("render-report.json").is_file());
        assert_eq!(report["screens"].as_array().unwrap().len(), 2);

        let target_out = tempdir().unwrap();
        let target_report = render_pen_to_dir(
            &[("canvas.pen", sample_pen())],
            target_out.path(),
            Some("home"),
            Some("dark"),
            true,
        )
        .await
        .unwrap();
        assert!(target_out.path().join("home.png").is_file());
        assert_eq!(target_report["rendered_files"], json!(["home.png"]));

        let patch_out = tempdir().unwrap();
        let files = vec![ArtifactFile {
            path: "canvas.pen".into(),
            content: sample_pen().to_string(),
        }];
        let ops = vec![json!({"op": "update", "id": "headline", "props": {"content": "Kopi Sore"}})];
        let patched = patch_pen_and_render(&files, &ops, patch_out.path(), true).await.unwrap();
        assert!(patch_out.path().join("overview.png").is_file());
        assert!(patch_out.path().join("canvas.pen").is_file());
        let saved_pen = std::fs::read_to_string(patch_out.path().join("canvas.pen")).unwrap();
        assert!(saved_pen.contains("Kopi Sore"));
        assert!(patched["render"]["screens"].is_array());
    }

    #[tokio::test]
    async fn renders_pen_autoloading_sibling_images_dir() {
        let dir = tempdir().unwrap();
        let img_dir = dir.path().join("_images");
        std::fs::create_dir_all(&img_dir).unwrap();
        // 1x1 transparent PNG bytes
        let png_1x1 = base64::engine::general_purpose::STANDARD
            .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=")
            .unwrap();
        std::fs::write(img_dir.join("hero.png"), png_1x1).unwrap();

        let pen_path = dir.path().join("canvas.pen");
        let pen = r##"{
            "variables": { "bg": { "value": "#FAF7F2" } },
            "children": [
                {
                    "id": "home",
                    "type": "frame",
                    "name": "Home",
                    "width": 390,
                    "height": 400,
                    "fill": "$bg",
                    "children": [
                        { "id": "photo", "type": "rectangle", "width": 200, "height": 150, "fill": { "type": "image", "url": "_images/hero.png" } }
                    ]
                }
            ]
        }"##;
        std::fs::write(&pen_path, pen).unwrap();
        let out_dir = dir.path().join("out");
        let out = run_cli(&[
            "render".into(),
            "--input".into(),
            pen_path.to_string_lossy().into_owned(),
            "--out".into(),
            out_dir.to_string_lossy().into_owned(),
            "--offline".into(),
        ])
        .await
        .unwrap();
        assert!(out.contains("overview.png"));
        assert!(out_dir.join("overview.png").is_file());
    }

    #[test]
    fn validates_media_for_deck_video_and_asset() {
        let deck_ok = vec![ArtifactFile {
            path: "index.html".into(),
            content: "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width\"><link rel=\"stylesheet\" href=\"_runtime/html-ppt/themes/editorial-serif.css\"></head><body><div class=\"deck\"><section class=\"slide\" data-design-id=\"cover\">Hi</section></div><script src=\"_runtime/html-ppt/runtime.js\"></script></body></html>".into(),
        }];
        assert!(validate_media("deck", &deck_ok).is_ok());

        let deck_bad = vec![ArtifactFile {
            path: "index.html".into(),
            content: "<html><head><meta name=\"viewport\" content=\"width=device-width\"></head><body><div class=\"deck\"><section class=\"slide\">Hi</section></div><script src=\"fx-runtime.js\"></script></body></html>".into(),
        }];
        assert!(validate_media("deck", &deck_bad).is_err());

        let video_ok = vec![ArtifactFile {
            path: "index.html".into(),
            content: "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width\"><link rel=\"stylesheet\" href=\"_runtime/video/nomi-video.css\"></head><body><div data-composition-id=\"main\" data-start=\"0\" data-width=\"1080\" data-height=\"1920\" data-duration=\"4\">Hi</div><script src=\"_runtime/video/nomi-video.js\"></script></body></html>".into(),
        }];
        assert!(validate_media("video", &video_ok).is_ok());

        let video_gsap = vec![ArtifactFile {
            path: "index.html".into(),
            content: "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width\"></head><body><div data-composition-id=\"main\" data-start=\"0\" data-width=\"1080\" data-height=\"1920\" data-duration=\"4\"></div><script>gsap.to('.x', {})</script></body></html>".into(),
        }];
        assert!(validate_media("video", &video_gsap).is_err());

        let asset_ok = vec![ArtifactFile {
            path: "canvas.pen".into(),
            content: sample_pen().to_string(),
        }];
        assert!(validate_media("asset", &asset_ok).is_ok());

        let asset_bad = vec![ArtifactFile {
            path: "canvas.pen".into(),
            content: r##"{ "children": [{ "id": "s", "type": "text", "content": "Lorem ipsum" }] }"##.into(),
        }];
        assert!(validate_media("asset", &asset_bad).is_err());
        assert!(validate_media("podcast", &asset_ok).is_err());
    }

    #[tokio::test]
    async fn run_cli_dispatches_all_subcommands_and_error_cases() {
        let root = workspace_root();
        let tmp = tempdir().unwrap();

        let prompt_out = run_cli(&[
            "prompt".into(),
            "--worktree".into(),
            root.to_string_lossy().into_owned(),
            "--stage".into(),
            "core".into(),
        ])
        .await
        .unwrap();
        assert!(prompt_out.contains("Sora"));

        let skill_out = run_cli(&[
            "skill".into(),
            "--worktree".into(),
            root.to_string_lossy().into_owned(),
            "--topic".into(),
            "sora-critique".into(),
        ])
        .await
        .unwrap();
        assert!(!skill_out.is_empty());

        let dir_file = tmp.path().join("dirs.json");
        std::fs::write(&dir_file, sample_directions_json()).unwrap();
        let dir_out = run_cli(&["directions".into(), "--input".into(), dir_file.to_string_lossy().into_owned()])
            .await
            .unwrap();
        assert!(dir_out.contains("warm-paper"));

        let pen_file = tmp.path().join("canvas.pen");
        std::fs::write(&pen_file, sample_pen()).unwrap();
        let render_out_dir = tmp.path().join("render-out");
        let render_out = run_cli(&[
            "render".into(),
            "--input".into(),
            pen_file.to_string_lossy().into_owned(),
            "--out".into(),
            render_out_dir.to_string_lossy().into_owned(),
            "--offline".into(),
        ])
        .await
        .unwrap();
        assert!(render_out.contains("overview.png"));

        let patch_out_dir = tmp.path().join("patch-out");
        let ops_file = tmp.path().join("ops.json");
        std::fs::write(&ops_file, r#"[{"op":"update","id":"headline","props":{"content":"Kopi Malam"}}]"#).unwrap();
        let patch_out = run_cli(&[
            "patch".into(),
            "--input".into(),
            pen_file.to_string_lossy().into_owned(),
            "--ops".into(),
            ops_file.to_string_lossy().into_owned(),
            "--out".into(),
            patch_out_dir.to_string_lossy().into_owned(),
            "--offline".into(),
        ])
        .await
        .unwrap();
        assert!(patch_out.contains("patched_files"));

        let pkg_file = tmp.path().join("package.json");
        std::fs::write(&pkg_file, sample_package_json()).unwrap();
        let css_file = tmp.path().join("app.css");
        std::fs::write(
            &css_file,
            ":root { --color-paper: #FAF7F2; --color-ink: #1C1917; --color-accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; }",
        )
        .unwrap();
        let adh_out = run_cli(&[
            "adherence".into(),
            "--package".into(),
            pkg_file.to_string_lossy().into_owned(),
            "--sources".into(),
            css_file.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(adh_out.contains("\"passed\": true"));

        let deck_file = tmp.path().join("index.html");
        std::fs::write(
            &deck_file,
            "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width\"><link rel=\"stylesheet\" href=\"_runtime/html-ppt/themes/editorial-serif.css\"></head><body><div class=\"deck\"><section class=\"slide\" data-design-id=\"cover\">Hi</section></div></body></html>",
        )
        .unwrap();
        let media_out = run_cli(&[
            "validate-media".into(),
            "--kind".into(),
            "deck".into(),
            "--input".into(),
            deck_file.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(media_out.contains("\"valid\": true"));

        let store_file = tmp.path().join("lessons.json");
        let rec_out = run_cli(&[
            "lessons".into(),
            "record".into(),
            "--store".into(),
            store_file.to_string_lossy().into_owned(),
            "--vertical".into(),
            "fnb".into(),
            "--modality".into(),
            "design".into(),
            "--kind".into(),
            "self_fix".into(),
            "--summary".into(),
            "Keep CTA labels concise".into(),
        ])
        .await
        .unwrap();
        assert!(rec_out.contains("Keep CTA labels concise"));

        let sql_out_file = tmp.path().join("seed.sql");
        let sql_out = run_cli(&[
            "lessons".into(),
            "sql".into(),
            "--store".into(),
            store_file.to_string_lossy().into_owned(),
            "--out".into(),
            sql_out_file.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(sql_out.contains("INSERT INTO design_memory_lessons"));
        assert!(sql_out_file.is_file());

        assert!(run_cli(&[]).await.is_err());
        assert!(run_cli(&["unknown".into()]).await.is_err());
        assert!(run_cli(&["lessons".into()]).await.is_err());
        assert!(run_cli(&["lessons".into(), "bogus".into()]).await.is_err());
        assert!(run_cli(&["browse".into(), "--url".into(), "http://127.0.0.1".into()]).await.is_err());
        assert!(run_cli(&["skill".into()]).await.is_err());

        let dir_render_out = tmp.path().join("dir-render-out");
        let pen_dir = tmp.path().join("pen-dir");
        std::fs::create_dir_all(&pen_dir).unwrap();
        std::fs::write(pen_dir.join("canvas.pen"), sample_pen()).unwrap();
        let dir_render = run_cli(&[
            "render".into(),
            "--input".into(),
            pen_dir.to_string_lossy().into_owned(),
            "--out".into(),
            dir_render_out.to_string_lossy().into_owned(),
            "--offline".into(),
        ])
        .await
        .unwrap();
        assert!(dir_render.contains("overview.png"));

        let inline_patch_out = tmp.path().join("inline-patch-out");
        let inline_patch = run_cli(&[
            "patch".into(),
            "--input".into(),
            pen_file.to_string_lossy().into_owned(),
            "--ops".into(),
            r#"[{"op":"update","id":"headline","props":{"content":"Kopi Subuh"}}]"#.into(),
            "--out".into(),
            inline_patch_out.to_string_lossy().into_owned(),
            "--offline".into(),
        ])
        .await
        .unwrap();
        assert!(inline_patch.contains("patched_files"));

        let src_dir = tmp.path().join("src-dir");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(
            src_dir.join("app.css"),
            ":root { --color-paper: #FAF7F2; --color-ink: #1C1917; --color-accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; }",
        )
        .unwrap();
        let adh_dir_out = run_cli(&[
            "adherence".into(),
            "--package".into(),
            pkg_file.to_string_lossy().into_owned(),
            "--sources".into(),
            src_dir.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(adh_dir_out.contains("\"passed\": true"));
    }

    #[tokio::test]
    async fn cli_render_and_patch_support_reference_mode_flag() {
        let tmp = tempdir().unwrap();
        let pen_file = tmp.path().join("brand.pen");
        let brand_pen = r##"{
            "version": "1.0",
            "themes": { "theme": ["dark"] },
            "variables": { "bg": { "value": "#031323" }, "ink": { "value": "#FFFFFF" } },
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
                    "fill": "$bg",
                    "children": [
                        { "type": "ellipse", "id": "dot-blue", "width": 16, "height": 16, "fill": "#4285F4" },
                        { "type": "ellipse", "id": "dot-gold", "width": 16, "height": 16, "fill": "#FBBC05" },
                        { "type": "text", "id": "hero-title", "content": "Brand Hero", "fontSize": 28, "fontWeight": 700, "fill": "$ink" }
                    ]
                }
            ]
        }"##;
        std::fs::write(&pen_file, brand_pen).unwrap();

        let default_out = tmp.path().join("default-render");
        let default_json: Value = serde_json::from_str(
            &run_cli(&[
                "render".into(),
                "--input".into(),
                pen_file.to_string_lossy().into_owned(),
                "--out".into(),
                default_out.to_string_lossy().into_owned(),
                "--offline".into(),
            ])
            .await
            .unwrap(),
        )
        .unwrap();
        let default_diags: Vec<&str> = default_json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            default_diags.iter().any(|d| d.contains("Taste (neon)")),
            "expected Taste (neon) without --reference-mode, got: {default_diags:?}"
        );
        assert!(
            default_diags.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "expected Taste (surface neutrality) without --reference-mode, got: {default_diags:?}"
        );

        let ref_out = tmp.path().join("ref-render");
        let ref_json: Value = serde_json::from_str(
            &run_cli(&[
                "render".into(),
                "--input".into(),
                pen_file.to_string_lossy().into_owned(),
                "--out".into(),
                ref_out.to_string_lossy().into_owned(),
                "--offline".into(),
                "--reference-mode".into(),
            ])
            .await
            .unwrap(),
        )
        .unwrap();
        let ref_diags: Vec<&str> = ref_json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            !ref_diags.iter().any(|d| d.contains("Taste (neon)")),
            "--reference-mode should suppress Taste (neon), got: {ref_diags:?}"
        );
        assert!(
            !ref_diags.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "--reference-mode should suppress Taste (surface neutrality), got: {ref_diags:?}"
        );

        let patch_out = tmp.path().join("ref-patch");
        let patch_json: Value = serde_json::from_str(
            &run_cli(&[
                "patch".into(),
                "--input".into(),
                pen_file.to_string_lossy().into_owned(),
                "--ops".into(),
                r#"[{"op":"update","id":"hero-title","props":{"content":"Updated Brand"}}]"#.into(),
                "--out".into(),
                patch_out.to_string_lossy().into_owned(),
                "--offline".into(),
                "--reference-mode".into(),
            ])
            .await
            .unwrap(),
        )
        .unwrap();
        let patch_diags: Vec<&str> = patch_json["render"]["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            !patch_diags.iter().any(|d| d.contains("Taste (neon)")),
            "patch --reference-mode should suppress Taste (neon), got: {patch_diags:?}"
        );
        assert!(
            !patch_diags.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "patch --reference-mode should suppress Taste (surface neutrality), got: {patch_diags:?}"
        );
    }

    #[tokio::test]
    async fn covers_skill_reading_and_cli_error_branches() {
        let tmp = tempdir().unwrap();

        assert!(load_prompt_bundle(tmp.path(), "core").is_err());

        let skill_dir = tmp
            .path()
            .join("backend/crates/nomi-agent-design/library/styles/custom-many");
        let refs_dir = skill_dir.join("references");
        std::fs::create_dir_all(&refs_dir).unwrap();
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\r\ntitle: Many Refs\r\n---\r\nMain Skill Body",
        )
        .unwrap();
        for idx in 0..32 {
            std::fs::write(refs_dir.join(format!("Ref-{idx:02}.md")), format!("Ref {idx}")).unwrap();
        }

        let many = read_skill(tmp.path(), "custom-many", None).unwrap();
        assert!(many.contains("Main Skill Body"));
        assert!(many.contains("Search all 32 references"));

        let specific = read_skill(tmp.path(), "custom-many", Some("ref-05")).unwrap();
        assert_eq!(specific, "Ref 5");

        let missing_ref = read_skill(tmp.path(), "custom-many", Some("nope")).unwrap_err();
        assert!(missing_ref.contains("has no reference"));

        let broken_skill = tmp
            .path()
            .join("backend/crates/nomi-agent-design/library/styles/broken-skill");
        std::fs::create_dir_all(&broken_skill).unwrap();
        assert!(read_skill(tmp.path(), "broken-skill", None).is_err());

        let search_out = read_skill(&workspace_root(), "taste-references", Some("search:dark")).unwrap();
        assert!(!search_out.is_empty());

        assert!(validate_directions_json("{bad json").is_err());
        assert!(check_adherence("{bad json", &[]).is_err());
        assert!(apply_reference_mode(&[("a.pen", "{bad json")], true).is_err());
        assert!(validate_media("deck", &[]).is_err());

        let empty_dir = tmp.path().join("empty");
        std::fs::create_dir_all(&empty_dir).unwrap();
        assert!(collect_artifact_files_from_path(&empty_dir, Some("pen")).is_err());
        assert!(collect_artifact_files_from_path(&tmp.path().join("missing"), None).is_err());

        assert!(run_cli(&[]).await.is_err());
        assert!(run_cli(&["unknown-cmd".into()]).await.is_err());
        assert!(run_cli(&["prompt".into(), "--stage".into()]).await.is_err());
        assert!(run_cli(&["skill".into()]).await.is_err());
        assert!(run_cli(&["lessons".into()]).await.is_err());
        assert!(run_cli(&["lessons".into(), "bogus".into()]).await.is_err());
        assert!(run_cli(&["adherence".into(), "--package".into(), tmp.path().join("missing.json").to_string_lossy().into_owned(), "--sources".into()]).await.is_err());
        assert!(run_cli(&["directions".into(), "--input".into(), tmp.path().join("missing.json").to_string_lossy().into_owned()]).await.is_err());
        assert!(run_cli(&["patch".into(), "--input".into(), tmp.path().to_string_lossy().into_owned(), "--ops".into(), "not-json".into(), "--out".into(), tmp.path().to_string_lossy().into_owned()]).await.is_err());
        assert!(default_worktree(&[]).is_ok());

        let _ = target_slug("hello@world");
    }

    #[tokio::test]
    async fn searches_references_renders_contact_sheet_and_verifies_design_specs() {
        let tmp = tempdir().unwrap();
        let thumb_path = tmp.path().join("thumb.png");
        let mut pix = resvg::tiny_skia::Pixmap::new(40, 30).unwrap();
        pix.fill(resvg::tiny_skia::Color::from_rgba8(0, 142, 88, 255));
        std::fs::write(&thumb_path, pix.encode_png().unwrap()).unwrap();

        let index_path = tmp.path().join("references-index.json");
        std::fs::write(
            &index_path,
            serde_json::to_string_pretty(&json!({
                "references": [
                    {
                        "slug": "emerald-fintech",
                        "title": "Emerald Fintech Ledger",
                        "tier": "strong",
                        "vertical": "fintech",
                        "tags": ["emerald", "ledger", "clean"],
                        "thumbnail_path": "thumb.png"
                    },
                    {
                        "slug": "warm-cafe",
                        "title": "Warm Cafe Menu",
                        "tier": "good",
                        "vertical": "fnb",
                        "tags": ["coffee", "editorial"],
                        "thumbnail_path": "missing.png"
                    }
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let sheet_out = tmp.path().join("sheet.png");
        let search_res = search_references(
            &index_path,
            "fintech ledger",
            Some("strong"),
            Some("fintech"),
            12,
            Some(&sheet_out),
        )
        .unwrap();
        assert_eq!(search_res["matched_count"], 1);
        assert_eq!(search_res["results"][0]["slug"], "emerald-fintech");
        assert!(sheet_out.is_file());

        let ref_json = serde_json::to_string(&json!({
            "colours": { "palette": [{ "hex": "#FAF8F5", "role": "ground" }, { "hex": "#635BFF", "role": "accent" }] },
            "typography": { "fonts": [{ "family": "Inter", "role": "body" }], "scaleRatio": 3.5 },
            "layout": { "widths": [1280], "gaps": [24], "directions": ["vertical"] },
            "surfaces": { "radii": [16], "borders": [{ "thickness": 1, "fill": "#E6E2DC" }], "gradients": [] },
            "elevation": { "shadows": [{ "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 }] }
        }))
        .unwrap();

        let cand_pen = json!({
            "variables": { "ground": { "value": "#FAF8F5" }, "accent": { "value": "#008E58" } },
            "children": [{
                "id": "home",
                "type": "frame",
                "width": 1280,
                "height": 800,
                "layout": "vertical",
                "gap": 24,
                "fill": "$ground",
                "cornerRadius": 16,
                "stroke": { "thickness": 1, "fill": "#E6E2DC" },
                "effect": { "type": "shadow", "offset": { "x": 0, "y": 8 }, "blur": 24, "spread": 0 },
                "children": [
                    { "id": "h1", "type": "text", "content": "Hi", "fontFamily": "Geist", "fontSize": 56, "fill": "#141413" },
                    { "id": "p", "type": "text", "content": "Body", "fontFamily": "Geist", "fontSize": 16, "fill": "#141413" },
                    { "id": "btn", "type": "frame", "fill": "$accent", "children": [] }
                ]
            }]
        });

        let clone_res = verify_design_specs(&ref_json, &cand_pen, "clone").unwrap();
        assert!(clone_res["dimensions"]["colours"]["aligned_pct"].as_u64().unwrap() < 90);

        let inspired_res = verify_design_specs(&ref_json, &cand_pen, "inspired_layout").unwrap();
        assert!(inspired_res["dimensions"]["colours"]["aligned_pct"].as_u64().unwrap() >= 90);
        assert!(inspired_res["dimensions"]["typography"]["aligned_pct"].as_u64().unwrap() >= 90);

        let cli_sheet_out = tmp.path().join("cli-sheet.png");
        let cli_sheet = run_cli(&[
            "contact-sheet".into(),
            "--index".into(),
            index_path.to_string_lossy().into_owned(),
            "--query".into(),
            "fintech".into(),
            "--out".into(),
            cli_sheet_out.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(cli_sheet.contains("emerald-fintech"));
        assert!(cli_sheet_out.is_file());

        let ref_file = tmp.path().join("ref.json");
        let cand_file = tmp.path().join("cand.pen");
        std::fs::write(&ref_file, &ref_json).unwrap();
        std::fs::write(&cand_file, serde_json::to_string(&cand_pen).unwrap()).unwrap();
        let cli_verify = run_cli(&[
            "verify-spec".into(),
            "--reference".into(),
            ref_file.to_string_lossy().into_owned(),
            "--candidate".into(),
            cand_file.to_string_lossy().into_owned(),
            "--mode".into(),
            "inspired_layout".into(),
            "--out".into(),
            tmp.path().join("verify-out.json").to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(cli_verify.contains("inspired_layout"));
        assert!(tmp.path().join("verify-out.json").is_file());

        let items_json = tmp.path().join("items.json");
        std::fs::write(
            &items_json,
            r#"[{"slug":"item-1","title":"Item One","tier":"discovery"}]"#,
        )
        .unwrap();
        let direct_sheet_out = tmp.path().join("direct-sheet.png");
        let direct_sheet = run_cli(&[
            "contact-sheet".into(),
            "--input".into(),
            items_json.to_string_lossy().into_owned(),
            "--out".into(),
            direct_sheet_out.to_string_lossy().into_owned(),
        ])
        .await
        .unwrap();
        assert!(direct_sheet.contains("item-1"));
        assert!(direct_sheet_out.is_file());

        let empty_query = search_references(&index_path, "", None, None, 10, None).unwrap();
        assert_eq!(empty_query["matched_count"], 2);

        let arr_index = tmp.path().join("arr-index.json");
        std::fs::write(&arr_index, r#"[{"slug":"a","tier":"related","vertical":"ops"}]"#).unwrap();
        let arr_res = search_references(&arr_index, "zzzz", None, None, 10, None).unwrap();
        assert_eq!(arr_res["matched_count"], 0);

        let entries_index = tmp.path().join("entries-index.json");
        let slug_crawl = tmp.path().join("obsidian-test").join("crawl");
        std::fs::create_dir_all(&slug_crawl).unwrap();
        std::fs::write(&entries_index, r#"{"entries":[{"slug":"obsidian-test","title":"Obsidian","tier":"good","vertical":"saas"}]}"#).unwrap();
        let entries_res = search_references(&entries_index, "obsidian", None, None, 5, None).unwrap();
        assert_eq!(entries_res["matched_count"], 1);

        let bad_index = tmp.path().join("bad-index.json");
        std::fs::write(&bad_index, r#"{"nope":true}"#).unwrap();
        assert!(search_references(&bad_index, "a", None, None, 5, None).is_err());

        assert!(verify_design_specs(&ref_json, &cand_pen, "bogus").is_err());
        assert!(verify_design_specs("{bad", &cand_pen, "clone").is_err());
        assert_eq!(delta_e_2000("#fff", "#ffffff80"), Some(0.0));
        assert_eq!(delta_e_2000("nope", "#fff"), None);

        let cand_with_drifts = json!({
            "files": [{
                "path": "a.pen",
                "content": r##"{
                    "variables": { "font-display": { "type": "string", "value": "Space Grotesk" } },
                    "children": [{
                        "id": "root",
                        "type": "frame",
                        "width": 960,
                        "layout": "horizontal",
                        "gap": 64,
                        "cornerRadius": 2,
                        "fill": { "type": "linear", "angle": 90, "stops": [] },
                        "effect": [{ "type": "shadow", "offset": { "x": 0, "y": 20 }, "blur": 50 }],
                        "children": [
                            { "id": "t1", "type": "text", "content": "A", "fontSize": 18, "fill": "#111" },
                            { "id": "t2", "type": "text", "content": "B", "fontSize": 16, "fill": "#222" }
                        ]
                    }]
                }"##
            }]
        });
        let drift_res = verify_design_specs(&ref_json, &cand_with_drifts, "clone").unwrap();
        assert!(drift_res["dimensions"]["surfaces"]["aligned_pct"].as_u64().unwrap() < 90);
        assert!(drift_res["dimensions"]["elevation"]["aligned_pct"].as_u64().unwrap() < 90);
        assert!(!drift_res["visual_identity"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn search_references_v2_scores_synonyms_mode_quality_and_discovery() {
        let tmp = tempdir().unwrap();
        let index_path = tmp.path().join("index.json");
        std::fs::write(
            &index_path,
            serde_json::to_string_pretty(&json!({
                "schema_version": 2,
                "references": [
                    {
                        "slug": "glicko-terminal",
                        "brand_name": "Warp",
                        "title": "Warp Terminal",
                        "source_url": "https://warp.dev",
                        "tier": "good",
                        "vertical": "devtool",
                        "industry": "developer-tools",
                        "archetype": "product-launch",
                        "mode": "dark",
                        "style_primary": "terminal",
                        "style_secondary": "minimal",
                        "display_font": "Berkeley Mono",
                        "body_font": "Inter",
                        "mono_font": "Berkeley Mono",
                        "palette_5": ["#0A0A0C", "#16161A", "#F4F4F6", "#00E5A0", "#71717A"],
                        "keywords": ["cli", "gpu"],
                        "copy_tone": "sharp",
                        "motion_patterns": ["spring"],
                        "component_types": ["command-palette"],
                        "best_for": "Developer workspaces",
                        "tags": ["obsidian", "dev"],
                        "schema_version": 2,
                        "llm_enriched": true,
                        "glicko_mu": 1580.0,
                        "is_golden": false,
                        "similar_slugs": ["graphite-neighbor", "light-paper"],
                        "hero_image_url": "/media/warp.webp",
                        "brand_system": { "huge_blob": "must-not-leak" }
                    },
                    {
                        "slug": "golden-terminal",
                        "brand_name": "Ghostty",
                        "title": "Ghostty Terminal",
                        "source_url": "https://ghostty.org",
                        "tier": "good",
                        "vertical": "devtool",
                        "mode": "dark",
                        "style_primary": "terminal",
                        "keywords": ["cli"],
                        "schema_version": 2,
                        "llm_enriched": true,
                        "glicko_mu": 1500.0,
                        "is_golden": true,
                        "similar_slugs": ["graphite-neighbor"]
                    },
                    {
                        "slug": "human-terminal",
                        "brand_name": "Kitty",
                        "title": "Kitty Terminal",
                        "source_url": "https://sw.kovidgoyal.net/kitty/",
                        "tier": "good",
                        "vertical": "devtool",
                        "mode": "dark",
                        "style_primary": "terminal",
                        "keywords": ["cli"],
                        "schema_version": 2,
                        "llm_enriched": true,
                        "human_mu": 1760.0,
                        "glicko_mu": 1490.0,
                        "is_golden": false,
                        "similar_slugs": ["graphite-neighbor"]
                    },
                    {
                        "slug": "graphite-neighbor",
                        "brand_name": "Linear Graph",
                        "title": "Linear Graph Neighbor",
                        "source_url": "https://linear.app",
                        "tier": "strong",
                        "vertical": "devtool",
                        "mode": "dark",
                        "style_primary": "quiet",
                        "palette_5": ["#09090B", "#141418", "#FFFFFF", "#5E6AD2", "#71717A"]
                    },
                    {
                        "slug": "fun-studio",
                        "brand_name": "Playground",
                        "title": "Playground Bento",
                        "source_url": "https://playground.example",
                        "tier": "good",
                        "vertical": "design",
                        "mode": "light",
                        "style_primary": "bento",
                        "keywords": ["grid", "frosted"],
                        "copy_tone": "playful",
                        "tags": ["creative"],
                        "brand_system": { "should_omit": true }
                    },
                    {
                        "slug": "light-paper",
                        "brand_name": "Paper Notes",
                        "title": "Paper Notes Editorial",
                        "source_url": "https://paper.example",
                        "tier": "good",
                        "vertical": "publishing",
                        "mode": "light",
                        "style_primary": "serif",
                        "keywords": ["quiet", "tailwind", "container"],
                        "copy_tone": "calm"
                    }
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let dark_res = search_references_v2(
            &index_path,
            "terminal cli",
            None,
            None,
            Some("dark"),
            true,
            3,
            None,
        )
        .unwrap();
        let results = dark_res["results"].as_array().unwrap();
        assert_eq!(results.len(), 4);
        assert_eq!(results[0]["slug"], "human-terminal");
        assert_eq!(results[1]["slug"], "golden-terminal");
        assert_eq!(results[2]["slug"], "glicko-terminal");
        assert_eq!(results[3]["slug"], "graphite-neighbor");
        assert_eq!(results[3]["match_tier"], "discovery");
        assert!(results[3]["why_it_matches"].as_str().unwrap().contains("human-terminal"));

        let warp = &results[2];
        assert_eq!(warp["brand_name"], "Warp");
        assert_eq!(warp["display_font"], "Berkeley Mono");
        assert_eq!(warp["body_font"], "Inter");
        assert_eq!(warp["mono_font"], "Berkeley Mono");
        assert_eq!(warp["hero_image_url"], "/media/warp.webp");
        assert_eq!(warp["palette_5"].as_array().unwrap().len(), 5);
        assert!(warp.get("brand_system").is_none());
        assert!(warp["score"].as_f64().unwrap() > 0.0);
        assert!(warp["glicko_mu"].as_f64().is_some());
        assert_eq!(warp["is_golden"], false);
        assert!(warp["similar_slugs"].is_array());
        assert!(!warp["why_it_matches"].as_str().unwrap().is_empty());

        let syn_res = search_references_v2(
            &index_path,
            "fun glass",
            None,
            None,
            Some("light"),
            false,
            5,
            None,
        )
        .unwrap();
        let syn_items = syn_res["results"].as_array().unwrap();
        assert_eq!(syn_items.len(), 1);
        assert_eq!(syn_items[0]["slug"], "fun-studio");
        assert!(syn_items[0].get("brand_system").is_none());

        let editorial_res = search_references_v2(&index_path, "editorial", None, None, None, false, 5, None).unwrap();
        assert_eq!(editorial_res["results"][0]["slug"], "light-paper");

        let minimal_res = search_references_v2(&index_path, "minimal", None, None, Some("dark"), false, 5, None).unwrap();
        assert_eq!(minimal_res["results"][0]["slug"], "glicko-terminal");
        assert_eq!(minimal_res["results"][1]["slug"], "graphite-neighbor");

        let ai_res = search_references_v2(&index_path, "ai", None, None, None, false, 5, None).unwrap();
        assert_eq!(ai_res["matched_count"], 0);

        for multi_query in ["spring", "berkeley", "command-palette", "product-launch", "sharp"] {
            let mf_res = search_references_v2(&index_path, multi_query, None, None, None, false, 5, None).unwrap();
            assert_eq!(
                mf_res["results"][0]["slug"], "glicko-terminal",
                "expected glicko-terminal to match field query {multi_query:?}"
            );
        }

        let cli_out = run_cli(&[
            "search-references".into(),
            "--index".into(),
            index_path.to_string_lossy().into_owned(),
            "--query".into(),
            "terminal cli".into(),
            "--mode".into(),
            "dark".into(),
            "--no-discovery".into(),
        ])
        .await
        .unwrap();
        let cli_json: Value = serde_json::from_str(&cli_out).unwrap();
        assert_eq!(cli_json["matched_count"], 3);
        assert!(cli_json["results"].as_array().unwrap().iter().all(|r| r["match_tier"] != "discovery"));
    }

    #[tokio::test]
    async fn get_reference_extract_slices_modules_blocks_traversal_and_preserves_identity() {
        let tmp = tempdir().unwrap();
        let refs_dir = tmp.path();
        let brand_dir = refs_dir.join("stripe-press");
        std::fs::create_dir_all(&brand_dir).unwrap();
        std::fs::write(
            brand_dir.join("brand-system.json"),
            serde_json::to_string_pretty(&json!({
                "schema_version": 2,
                "llm_enriched": true,
                "vision_model": "gemini-2.5-pro",
                "profile": {
                    "brand_name": "Stripe Press",
                    "archetype": "editorial"
                },
                "colours": {
                    "baseline": { "ground": "#FAF7F2", "ink": "#141413" }
                },
                "typography": {
                    "fonts": [{ "family": "Sohne Breit", "role": "display" }]
                },
                "media": {
                    "hero": "crawl/hero.png"
                },
                "page_sections": [
                    { "name": "Hero", "layout": "split" }
                ],
                "motion": {
                    "easing": "cubic-bezier(0.2, 0, 0, 1)"
                }
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(brand_dir.join("taste-card.md"), "# Stripe Press\n\nCrisp editorial press.\n").unwrap();

        let requested = vec![
            "colors".to_string(),
            "assets".to_string(),
            "sections".to_string(),
            "typography".to_string(),
            "profile".to_string(),
        ];
        let sliced = get_reference_extract(refs_dir, "stripe-press", Some(&requested), true).unwrap();
        assert_eq!(sliced["slug"], "stripe-press");
        assert_eq!(sliced["schema_version"], 2);
        assert_eq!(sliced["llm_enriched"], true);
        assert_eq!(sliced["vision_model"], "gemini-2.5-pro");
        assert_eq!(sliced["profile"]["brand_name"], "Stripe Press");
        assert_eq!(sliced["typography"]["fonts"][0]["family"], "Sohne Breit");
        assert!(sliced.get("colours").is_some());
        assert!(sliced.get("media").is_some());
        assert!(sliced.get("page_sections").is_some());
        assert!(sliced.get("motion").is_none());
        assert!(sliced["taste_card"].as_str().unwrap().contains("Crisp editorial press"));

        let full = get_reference_extract(refs_dir, "stripe-press", Some(&["all".to_string()]), false).unwrap();
        assert!(full.get("motion").is_some());
        assert!(full.get("taste_card").is_none());

        for bad_slug in ["../etc/passwd", "a/b", "a\\b", ".hidden", "..", ""] {
            assert!(
                get_reference_extract(refs_dir, bad_slug, None, false).is_err(),
                "expected traversal/invalid slug error for {bad_slug:?}"
            );
        }

        let cli_out = run_cli(&[
            "get-reference-extract".into(),
            "--references-dir".into(),
            refs_dir.to_string_lossy().into_owned(),
            "--slug".into(),
            "stripe-press".into(),
            "--modules".into(),
            "colors,typography".into(),
            "--include-taste-card".into(),
        ])
        .await
        .unwrap();
        let cli_json: Value = serde_json::from_str(&cli_out).unwrap();
        assert!(cli_json.get("colours").is_some());
        assert!(cli_json.get("typography").is_some());
        assert!(cli_json.get("motion").is_none());
        assert!(cli_json["taste_card"].as_str().unwrap().contains("Stripe Press"));
    }
}
