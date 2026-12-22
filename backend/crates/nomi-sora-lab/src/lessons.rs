use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use nomi_agent_core::design_memory::{normalize_vertical, MAX_SUMMARY_CHARS};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonEntry {
    pub id: String,
    pub vertical: String,
    pub modality: String,
    pub lesson_kind: String,
    pub summary: String,
    pub generation: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonStore {
    pub version: u32,
    pub lessons: Vec<LessonEntry>,
}

const VALID_LESSON_KINDS: &[&str] = &[
    "self_fix",
    "direction_win",
    "feedback_resolved",
    "visual_qa_fix",
];
const VALID_MODALITIES: &[&str] = &["design", "deck", "video", "asset"];
const FORBIDDEN_BRANDS: &[&str] = &["kopi teduh", "nusa sehat", "warung"];

fn utc_timestamp_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn contains_rupiah_token(text: &str) -> bool {
    if text.contains("Rp ") {
        return true;
    }
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut offset = 0;
    while let Some(rel) = lower[offset..].find("rp ") {
        let pos = offset + rel;
        let boundary = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
        if boundary {
            return true;
        }
        offset = pos + 3;
    }
    false
}

fn check_forbidden_tokens(summary: &str) -> Result<(), String> {
    let lower = summary.to_ascii_lowercase();
    if lower.contains("http://") || lower.contains("https://") {
        return Err("lesson summary must not contain URLs".to_string());
    }
    if summary.contains('@') {
        return Err("lesson summary must not contain '@' or email/handle PII".to_string());
    }
    if contains_rupiah_token(summary) {
        return Err("lesson summary must not contain currency/brand token 'Rp '".to_string());
    }
    for brand in FORBIDDEN_BRANDS {
        if lower.contains(brand) {
            return Err(format!("lesson summary must not contain brand token '{brand}'"));
        }
    }
    Ok(())
}

fn normalize_summary_key(summary: &str) -> String {
    summary
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Validates and sanitizes a `global_craft` lesson entry.
pub fn validate_and_sanitize_lesson(mut entry: LessonEntry) -> Result<LessonEntry, String> {
    let raw_vertical = entry.vertical.trim();
    if raw_vertical.is_empty() {
        return Err("vertical is required".to_string());
    }
    entry.vertical = normalize_vertical(raw_vertical).to_string();
    entry.modality = entry.modality.trim().to_ascii_lowercase();
    if !VALID_MODALITIES.contains(&entry.modality.as_str()) {
        return Err(format!(
            "modality must be one of {}, got \"{}\"",
            VALID_MODALITIES.join(", "),
            entry.modality
        ));
    }
    entry.lesson_kind = entry.lesson_kind.trim().to_ascii_lowercase();
    if !VALID_LESSON_KINDS.contains(&entry.lesson_kind.as_str()) {
        return Err(format!(
            "lesson_kind must be one of {}, got \"{}\"",
            VALID_LESSON_KINDS.join(", "),
            entry.lesson_kind
        ));
    }

    let collapsed = entry
        .summary
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed = collapsed.trim();
    if trimmed.is_empty() {
        return Err("lesson summary is empty".to_string());
    }
    if trimmed.chars().count() > MAX_SUMMARY_CHARS {
        return Err(format!(
            "lesson summary exceeds {MAX_SUMMARY_CHARS} chars ({})",
            trimmed.chars().count()
        ));
    }
    check_forbidden_tokens(trimmed)?;
    entry.summary = trimmed.to_string();
    entry.generation = entry.generation.trim().to_string();
    if entry.id.trim().is_empty() {
        entry.id = Uuid::new_v4().to_string();
    }
    if entry.created_at.trim().is_empty() {
        entry.created_at = utc_timestamp_now();
    }
    Ok(entry)
}

fn load_store(store_path: &Path) -> Result<LessonStore, String> {
    if !store_path.exists() {
        return Ok(LessonStore {
            version: 1,
            lessons: Vec::new(),
        });
    }
    let raw = std::fs::read_to_string(store_path)
        .map_err(|e| format!("failed to read {}: {e}", store_path.display()))?;
    serde_json::from_str::<LessonStore>(&raw)
        .map_err(|e| format!("invalid lesson store {}: {e}", store_path.display()))
}

/// Records a sanitized lesson into a JSON store file, deduplicating normalized summaries.
pub fn record_lesson(store_path: &Path, entry: LessonEntry) -> Result<LessonStore, String> {
    let clean = validate_and_sanitize_lesson(entry)?;
    let mut store = load_store(store_path)?;
    let key = normalize_summary_key(&clean.summary);
    if !store
        .lessons
        .iter()
        .any(|existing| normalize_summary_key(&existing.summary) == key)
    {
        store.lessons.push(clean);
    }
    if let Some(parent) = store_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    let body = serde_json::to_string_pretty(&store)
        .map_err(|e| format!("failed to serialize lesson store: {e}"))?;
    std::fs::write(store_path, body)
        .map_err(|e| format!("failed to write {}: {e}", store_path.display()))?;
    Ok(store)
}

fn sql_escape(val: &str) -> String {
    val.replace('\'', "''")
}

fn render_insert_line(lesson: &LessonEntry, suffix: &str) -> String {
    format!(
        "INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) VALUES ('global_craft', NULL, '{}', '{}', '{}', '{}'){suffix};",
        sql_escape(&lesson.vertical),
        sql_escape(&lesson.modality),
        sql_escape(&lesson.lesson_kind),
        sql_escape(&lesson.summary),
    )
}

/// Emits Postgres `INSERT INTO design_memory_lessons` SQL statements for all recorded lessons.
pub fn render_seed_sql(store_path: &Path) -> Result<String, String> {
    let store = load_store(store_path)?;
    Ok(store
        .lessons
        .iter()
        .map(|lesson| render_insert_line(lesson, ""))
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Emits idempotent Postgres `INSERT ... ON CONFLICT DO NOTHING;` statements for all recorded lessons.
pub fn render_idempotent_seed_sql(store_path: &Path) -> Result<String, String> {
    let store = load_store(store_path)?;
    Ok(store
        .lessons
        .iter()
        .map(|lesson| render_insert_line(lesson, " ON CONFLICT DO NOTHING"))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_entry(summary: &str) -> LessonEntry {
        LessonEntry {
            id: String::new(),
            vertical: "fnb".to_string(),
            modality: "design".to_string(),
            lesson_kind: "self_fix".to_string(),
            summary: summary.to_string(),
            generation: "gen-1".to_string(),
            created_at: String::new(),
        }
    }

    #[test]
    fn validates_allowed_fields_and_sanitizes_whitespace() {
        let out = validate_and_sanitize_lesson(sample_entry("  Keep   44px  tap targets\nacross cards.  ")).unwrap();
        assert_eq!(out.summary, "Keep 44px tap targets across cards.");
        assert!(!out.id.is_empty());
        assert!(!out.created_at.is_empty());
    }

    #[test]
    fn every_shipped_lesson_follows_the_rules() {
        for lesson in nomi_agent_core::approved_lessons::shipped().unwrap() {
            let entry = LessonEntry {
                id: lesson.id,
                vertical: lesson.vertical.clone(),
                modality: lesson.modality,
                lesson_kind: lesson.lesson_kind,
                summary: lesson.summary.clone(),
                generation: String::new(),
                created_at: String::new(),
            };
            let clean = validate_and_sanitize_lesson(entry).unwrap_or_else(|problem| panic!("{}: {problem}", lesson.summary));
            assert_eq!((clean.summary, clean.vertical), (lesson.summary, lesson.vertical));
        }
    }

    #[test]
    fn rejects_invalid_lesson_kind_modality_length_and_pii_brand_tokens() {
        let mut bad_vertical = sample_entry("Good rule");
        bad_vertical.vertical = "   ".to_string();
        assert!(validate_and_sanitize_lesson(bad_vertical).is_err());

        let mut bad_kind = sample_entry("Good rule");
        bad_kind.lesson_kind = "guess".to_string();
        assert!(validate_and_sanitize_lesson(bad_kind).is_err());

        let mut bad_mod = sample_entry("Good rule");
        bad_mod.modality = "audio".to_string();
        assert!(validate_and_sanitize_lesson(bad_mod).is_err());

        assert!(validate_and_sanitize_lesson(sample_entry("   ")).is_err());

        let too_long = "a".repeat(nomi_agent_core::design_memory::MAX_SUMMARY_CHARS + 1);
        assert!(validate_and_sanitize_lesson(sample_entry(&too_long)).is_err());

        for forbidden in [
            "Check https://secret.example.com/a",
            "Visit http://internal.local",
            "Contact owner@brand.id",
            "Price Rp 25.000 per cup",
            "Lowercase rp 10000 price",
            "Inspired by Kopi Teduh layout",
            "Match Nusa Sehat header",
            "Use Warung style cards",
        ] {
            assert!(
                validate_and_sanitize_lesson(sample_entry(forbidden)).is_err(),
                "expected rejection for: {forbidden}"
            );
        }

        assert!(validate_and_sanitize_lesson(sample_entry("Use sharp edges on primary buttons")).is_ok());
    }

    #[test]
    fn records_deduplicated_lessons_and_renders_escaped_sql() {
        let dir = tempdir().unwrap();
        let store = dir.path().join("nested").join("lessons.json");

        let s1 = record_lesson(&store, sample_entry("Avoid user's raw text overflow")).unwrap();
        assert_eq!(s1.version, 1);
        assert_eq!(s1.lessons.len(), 1);

        let s2 = record_lesson(&store, sample_entry("  avoid  USER'S raw   text overflow ")).unwrap();
        assert_eq!(s2.lessons.len(), 1, "normalized duplicate must be deduplicated");

        let s3 = record_lesson(&store, LessonEntry {
            id: "custom-id".to_string(),
            vertical: "saas".to_string(),
            modality: "deck".to_string(),
            lesson_kind: "visual_qa_fix".to_string(),
            summary: "Limit each slide to one dominant metric".to_string(),
            generation: "gen-2".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        })
        .unwrap();
        assert_eq!(s3.lessons.len(), 2);

        let sql = render_seed_sql(&store).unwrap();
        assert!(sql.contains("INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) VALUES ('global_craft', NULL, 'fnb', 'design', 'self_fix', 'Avoid user''s raw text overflow');"));
        assert!(sql.contains("VALUES ('global_craft', NULL, 'saas', 'deck', 'visual_qa_fix', 'Limit each slide to one dominant metric');"));
    }

    #[test]
    fn render_seed_sql_handles_missing_and_corrupt_store() {
        let dir = tempdir().unwrap();
        let empty = render_seed_sql(&dir.path().join("missing.json")).unwrap();
        assert_eq!(empty, "");

        let bad_path = dir.path().join("bad.json");
        std::fs::write(&bad_path, "not json").unwrap();
        assert!(render_seed_sql(&bad_path).is_err());

        assert!(record_lesson(dir.path(), sample_entry("Keep 44px hit targets")).is_err());
        assert!(render_seed_sql(dir.path()).is_err());

        let entry = validate_and_sanitize_lesson(sample_entry("Keep 44px hit targets")).unwrap();
        let cloned = entry.clone();
        assert_eq!(entry, cloned);
        assert!(!format!("{entry:?}").is_empty());

        let store_path = dir.path().join("store.json");
        let store = record_lesson(&store_path, entry).unwrap();
        assert_eq!(store, store.clone());
        assert!(!format!("{store:?}").is_empty());
    }

    #[test]
    fn normalizes_vertical_aliases_inside_validation() {
        for (raw, expected) in [
            ("general-ui", "general"),
            ("mobile-app", "general"),
            ("web", "general"),
            ("all", "general"),
            ("coffee", "fnb"),
            ("cafe", "fnb"),
            ("restaurant", "fnb"),
            ("banking", "fintech"),
            ("payments", "fintech"),
            ("dev", "devtools"),
            ("ide", "devtools"),
            ("health", "clinic"),
            ("medical", "clinic"),
            ("shop", "ecommerce"),
            ("retail", "ecommerce"),
            ("  SaAs  ", "saas"),
        ] {
            let mut entry = sample_entry("Keep generous padding around metric cards");
            entry.vertical = raw.to_string();
            let clean = validate_and_sanitize_lesson(entry).unwrap();
            assert_eq!(clean.vertical, expected, "raw vertical: {raw}");
        }
    }

    #[test]
    fn render_idempotent_seed_sql_appends_on_conflict_and_preserves_legacy_output() {
        let dir = tempdir().unwrap();
        let store = dir.path().join("lessons.json");

        assert_eq!(render_idempotent_seed_sql(&dir.path().join("missing.json")).unwrap(), "");

        let mut entry = sample_entry("Avoid user's raw text overflow");
        entry.vertical = "coffee".to_string();
        record_lesson(&store, entry).unwrap();

        let legacy = render_seed_sql(&store).unwrap();
        assert_eq!(
            legacy,
            "INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) VALUES ('global_craft', NULL, 'fnb', 'design', 'self_fix', 'Avoid user''s raw text overflow');"
        );

        let idempotent = render_idempotent_seed_sql(&store).unwrap();
        assert_eq!(
            idempotent,
            "INSERT INTO design_memory_lessons (scope, user_id, vertical, modality, lesson_kind, summary) VALUES ('global_craft', NULL, 'fnb', 'design', 'self_fix', 'Avoid user''s raw text overflow') ON CONFLICT DO NOTHING;"
        );

        let bad_path = dir.path().join("bad.json");
        std::fs::write(&bad_path, "not json").unwrap();
        assert!(render_idempotent_seed_sql(&bad_path).is_err());
    }
}
