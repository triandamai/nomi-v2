//! Workspace-scoped brand kits: reusable palette, typography, radii, logo, and voice rules
//! injected into coding briefs when no approved design handoff overrides them, and usable for
//! instant zero-LLM Design Studio palette swaps.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

pub const MAX_NAME_CHARS: usize = 120;
pub const MAX_RADII_PX: i32 = 48;
pub const MAX_PROMPT_CHARS: usize = 1000;
pub const MAX_TONE_CHARS: usize = 1000;
pub const MAX_DOS_AND_DONTS_CHARS: usize = 1000;
pub const MAX_SOURCE_URL_CHARS: usize = 2048;
pub const MAX_FONT_CHARS: usize = 120;

const SELECT_COLS: &str = "id, org_id, name, is_default, logo_url, palette, typography, \
    radii_px, tone_notes, dos_and_donts, source_url, created_by, created_at, updated_at";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandKitPaletteSet {
    #[serde(default)]
    pub bg: String,
    #[serde(default)]
    pub surface: String,
    #[serde(default)]
    pub ink: String,
    #[serde(default)]
    pub muted: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub border: String,
}

impl BrandKitPaletteSet {
    pub fn has_any(&self) -> bool {
        [&self.bg, &self.surface, &self.ink, &self.muted, &self.accent, &self.border]
            .iter()
            .any(|v| !v.trim().is_empty())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandKitPalette {
    #[serde(default)]
    pub bg: String,
    #[serde(default)]
    pub surface: String,
    #[serde(default)]
    pub ink: String,
    #[serde(default)]
    pub muted: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub border: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<BrandKitPaletteSet>,
}

impl BrandKitPalette {
    pub fn has_any(&self) -> bool {
        [&self.bg, &self.surface, &self.ink, &self.muted, &self.accent, &self.border]
            .iter()
            .any(|v| !v.trim().is_empty())
            || self.dark.as_ref().is_some_and(BrandKitPaletteSet::has_any)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandKitTypography {
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mono: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandKit {
    pub id: Uuid,
    pub org_id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub logo_url: Option<String>,
    pub palette: BrandKitPalette,
    pub typography: BrandKitTypography,
    pub radii_px: Option<i32>,
    pub tone_notes: String,
    pub dos_and_donts: String,
    pub source_url: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BrandKitInput {
    pub name: Option<String>,
    #[serde(default)]
    pub is_default: Option<bool>,
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub palette: Option<BrandKitPalette>,
    #[serde(default)]
    pub typography: Option<BrandKitTypography>,
    #[serde(default)]
    pub radii_px: Option<i32>,
    #[serde(default)]
    pub tone_notes: Option<String>,
    #[serde(default)]
    pub dos_and_donts: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
}

#[derive(FromRow)]
struct BrandKitRow {
    id: Uuid,
    org_id: Uuid,
    name: String,
    is_default: bool,
    logo_url: Option<String>,
    palette: serde_json::Value,
    typography: serde_json::Value,
    radii_px: Option<i32>,
    tone_notes: String,
    dos_and_donts: String,
    source_url: Option<String>,
    created_by: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<BrandKitRow> for BrandKit {
    fn from(row: BrandKitRow) -> Self {
        Self {
            id: row.id,
            org_id: row.org_id,
            name: row.name,
            is_default: row.is_default,
            logo_url: row.logo_url,
            palette: serde_json::from_value(row.palette).unwrap_or_default(),
            typography: serde_json::from_value(row.typography).unwrap_or_default(),
            radii_px: row.radii_px,
            tone_notes: row.tone_notes,
            dos_and_donts: row.dos_and_donts,
            source_url: row.source_url,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Validates and normalizes a 6-digit `#RRGGBB` hex color to uppercase.
pub fn validate_hex(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let digits = trimmed.strip_prefix('#').unwrap_or_default();
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("\"{trimmed}\" must be a 6-digit hex color like #2563EB"));
    }
    Ok(trimmed.to_uppercase())
}

fn validate_palette_set(set: &BrandKitPaletteSet) -> Result<BrandKitPaletteSet, String> {
    Ok(BrandKitPaletteSet {
        bg: validate_hex(&set.bg)?,
        surface: validate_hex(&set.surface)?,
        ink: validate_hex(&set.ink)?,
        muted: validate_hex(&set.muted)?,
        accent: validate_hex(&set.accent)?,
        border: validate_hex(&set.border)?,
    })
}

/// Validates and uppercases all 6 palette hex tokens plus the optional `dark` set.
pub fn validate_palette_hexes(palette: &BrandKitPalette) -> Result<BrandKitPalette, String> {
    let dark = match palette.dark.as_ref() {
        Some(set) => Some(validate_palette_set(set)?),
        None => None,
    };
    Ok(BrandKitPalette {
        bg: validate_hex(&palette.bg)?,
        surface: validate_hex(&palette.surface)?,
        ink: validate_hex(&palette.ink)?,
        muted: validate_hex(&palette.muted)?,
        accent: validate_hex(&palette.accent)?,
        border: validate_hex(&palette.border)?,
        dark,
    })
}

fn validate_clean_url(raw: &str, label: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_SOURCE_URL_CHARS {
        return Err(format!("{label} can be at most {MAX_SOURCE_URL_CHARS} characters"));
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(format!("{label} must start with https:// or http://"));
    }
    Ok(trimmed.to_string())
}

/// Validates a brand kit payload for creation (`require_name = true`) or update.
pub fn validate_input(input: &BrandKitInput, require_name: bool) -> Result<(), String> {
    match input.name.as_deref() {
        Some(name) => {
            let len = name.trim().chars().count();
            if len == 0 || len > MAX_NAME_CHARS {
                return Err(format!("brand kit name must be between 1 and {MAX_NAME_CHARS} characters"));
            }
        }
        None if require_name => return Err("brand kit name is required".to_string()),
        None => {}
    }
    if let Some(radii) = input.radii_px {
        if !(0..=MAX_RADII_PX).contains(&radii) {
            return Err(format!("radii_px must be between 0 and {MAX_RADII_PX}"));
        }
    }
    if let Some(palette) = input.palette.as_ref() {
        validate_palette_hexes(palette)?;
    }
    if let Some(typo) = input.typography.as_ref() {
        for (label, value) in [
            ("heading font", typo.heading.as_str()),
            ("body font", typo.body.as_str()),
            ("mono font", typo.mono.as_deref().unwrap_or("")),
        ] {
            if value.trim().chars().count() > MAX_FONT_CHARS {
                return Err(format!("{label} can be at most {MAX_FONT_CHARS} characters"));
            }
        }
    }
    if let Some(tone) = input.tone_notes.as_deref() {
        if tone.chars().count() > MAX_TONE_CHARS {
            return Err(format!("tone_notes can be at most {MAX_TONE_CHARS} characters"));
        }
    }
    if let Some(rules) = input.dos_and_donts.as_deref() {
        if rules.chars().count() > MAX_DOS_AND_DONTS_CHARS {
            return Err(format!("dos_and_donts can be at most {MAX_DOS_AND_DONTS_CHARS} characters"));
        }
    }
    if let Some(url) = input.source_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        validate_clean_url(url, "source_url")?;
    }
    Ok(())
}

fn clean_opt(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn clip_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let end = text.char_indices().nth(keep).map(|(i, _)| i).unwrap_or(text.len());
    format!("{}…", text[..end].trim_end())
}

/// Formats a brand kit as a compact prompt block capped at `MAX_PROMPT_CHARS` (~250 tokens).
pub fn format_for_prompt(kit: &BrandKit) -> String {
    let mut lines = Vec::with_capacity(8);
    lines.push("## Workspace Brand Kit".to_string());
    lines.push(format!("- Name: {}", kit.name.trim()));
    if let Some(logo) = kit.logo_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        lines.push(format!("- Logo: {logo}"));
    }
    if kit.palette.has_any() {
        lines.push(format!(
            "- Palette: bg {} surface {} ink {} muted {} accent {} border {}",
            kit.palette.bg, kit.palette.surface, kit.palette.ink, kit.palette.muted, kit.palette.accent, kit.palette.border
        ));
        if let Some(dark) = kit.palette.dark.as_ref().filter(|d| d.has_any()) {
            lines.push(format!(
                "- Dark: bg {} surface {} ink {} muted {} accent {} border {}",
                dark.bg, dark.surface, dark.ink, dark.muted, dark.accent, dark.border
            ));
        }
    }
    let mut fonts = Vec::new();
    if !kit.typography.heading.trim().is_empty() {
        fonts.push(format!("heading {}", kit.typography.heading.trim()));
    }
    if !kit.typography.body.trim().is_empty() {
        fonts.push(format!("body {}", kit.typography.body.trim()));
    }
    if let Some(mono) = kit.typography.mono.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        fonts.push(format!("mono {mono}"));
    }
    if !fonts.is_empty() {
        lines.push(format!("- Type: {}", fonts.join(", ")));
    }
    if let Some(radii) = kit.radii_px {
        lines.push(format!("- Radii: {radii}px"));
    }
    if !kit.tone_notes.trim().is_empty() {
        lines.push(format!("- Tone: {}", clip_chars(kit.tone_notes.trim(), 240)));
    }
    if !kit.dos_and_donts.trim().is_empty() {
        lines.push(format!("- Rules: {}", clip_chars(kit.dos_and_donts.trim(), 240)));
    }
    clip_chars(&lines.join("\n"), MAX_PROMPT_CHARS)
}

/// Lists all brand kits in an organization, default first then newest.
pub async fn list_for_org<'e, E>(executor: E, org_id: Uuid) -> Result<Vec<BrandKit>, sqlx::Error>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM workspace_brand_kits \
         WHERE org_id = $1 ORDER BY is_default DESC, created_at DESC"
    );
    let rows: Vec<BrandKitRow> = sqlx::query_as(&sql).bind(org_id).fetch_all(executor).await?;
    Ok(rows.into_iter().map(BrandKit::from).collect())
}

/// Fetches a single brand kit scoped to `org_id`.
pub async fn get_by_id<'e, E>(executor: E, org_id: Uuid, kit_id: Uuid) -> Result<Option<BrandKit>, sqlx::Error>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM workspace_brand_kits \
         WHERE org_id = $1 AND id = $2"
    );
    let row: Option<BrandKitRow> = sqlx::query_as(&sql).bind(org_id).bind(kit_id).fetch_optional(executor).await?;
    Ok(row.map(BrandKit::from))
}

/// Fetches the active default brand kit for an organization, if any.
pub async fn default_for_org<'e, E>(executor: E, org_id: Uuid) -> Result<Option<BrandKit>, sqlx::Error>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM workspace_brand_kits \
         WHERE org_id = $1 AND is_default = true LIMIT 1"
    );
    let row: Option<BrandKitRow> = sqlx::query_as(&sql).bind(org_id).fetch_optional(executor).await?;
    Ok(row.map(BrandKit::from))
}

/// Creates a brand kit inside a transaction, atomically clearing any previous default when `is_default` is true.
pub async fn create(
    pool: &PgPool,
    org_id: Uuid,
    created_by: Uuid,
    input: &BrandKitInput,
) -> Result<BrandKit, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let is_default = input.is_default.unwrap_or(false);
    if is_default {
        sqlx::query("UPDATE workspace_brand_kits SET is_default = false, updated_at = now() WHERE org_id = $1 AND is_default = true")
            .bind(org_id)
            .execute(&mut *tx)
            .await?;
    }
    let name = input.name.as_deref().unwrap_or("").trim().to_string();
    let palette = match input.palette.as_ref() {
        Some(p) => serde_json::to_value(p).unwrap_or_else(|_| serde_json::json!({})),
        None => serde_json::json!({}),
    };
    let typography = match input.typography.as_ref() {
        Some(t) => serde_json::to_value(t).unwrap_or_else(|_| serde_json::json!({})),
        None => serde_json::json!({}),
    };
    let sql = format!(
        "INSERT INTO workspace_brand_kits \
         (org_id, name, is_default, logo_url, palette, typography, radii_px, tone_notes, dos_and_donts, source_url, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
         RETURNING {SELECT_COLS}"
    );
    let row: BrandKitRow = sqlx::query_as(&sql)
        .bind(org_id)
        .bind(name)
        .bind(is_default)
        .bind(clean_opt(input.logo_url.as_deref()))
        .bind(palette)
        .bind(typography)
        .bind(input.radii_px)
        .bind(input.tone_notes.as_deref().unwrap_or("").trim().to_string())
        .bind(input.dos_and_donts.as_deref().unwrap_or("").trim().to_string())
        .bind(clean_opt(input.source_url.as_deref()))
        .bind(created_by)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row.into())
}

/// Updates a brand kit inside a transaction, atomically clearing any previous default when `is_default` is set to true.
pub async fn update(
    pool: &PgPool,
    org_id: Uuid,
    kit_id: Uuid,
    input: &BrandKitInput,
) -> Result<Option<BrandKit>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let select_sql = format!("SELECT {SELECT_COLS} FROM workspace_brand_kits WHERE org_id = $1 AND id = $2 FOR UPDATE");
    let Some(existing_row) = sqlx::query_as::<_, BrandKitRow>(&select_sql)
        .bind(org_id)
        .bind(kit_id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let existing = BrandKit::from(existing_row);
    let is_default = input.is_default.unwrap_or(existing.is_default);
    if is_default && !existing.is_default {
        sqlx::query(
            "UPDATE workspace_brand_kits SET is_default = false, updated_at = now() \
             WHERE org_id = $1 AND is_default = true AND id <> $2",
        )
        .bind(org_id)
        .bind(kit_id)
        .execute(&mut *tx)
        .await?;
    }
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .map(str::to_string)
        .unwrap_or(existing.name);
    let logo_url = match input.logo_url.as_deref() {
        Some(raw) => clean_opt(Some(raw)),
        None => existing.logo_url,
    };
    let palette = serde_json::to_value(input.palette.as_ref().unwrap_or(&existing.palette))
        .unwrap_or_else(|_| serde_json::json!({}));
    let typography = serde_json::to_value(input.typography.as_ref().unwrap_or(&existing.typography))
        .unwrap_or_else(|_| serde_json::json!({}));
    let radii_px = input.radii_px.or(existing.radii_px);
    let tone_notes = input
        .tone_notes
        .as_deref()
        .map(str::trim)
        .map(str::to_string)
        .unwrap_or(existing.tone_notes);
    let dos_and_donts = input
        .dos_and_donts
        .as_deref()
        .map(str::trim)
        .map(str::to_string)
        .unwrap_or(existing.dos_and_donts);
    let source_url = match input.source_url.as_deref() {
        Some(raw) => clean_opt(Some(raw)),
        None => existing.source_url,
    };
    let update_sql = format!(
        "UPDATE workspace_brand_kits \
         SET name = $3, is_default = $4, logo_url = $5, palette = $6, typography = $7, \
             radii_px = $8, tone_notes = $9, dos_and_donts = $10, source_url = $11, updated_at = now() \
         WHERE org_id = $1 AND id = $2 \
         RETURNING {SELECT_COLS}"
    );
    let updated: BrandKitRow = sqlx::query_as(&update_sql)
        .bind(org_id)
        .bind(kit_id)
        .bind(name)
        .bind(is_default)
        .bind(logo_url)
        .bind(palette)
        .bind(typography)
        .bind(radii_px)
        .bind(tone_notes)
        .bind(dos_and_donts)
        .bind(source_url)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some(updated.into()))
}

/// Deletes a brand kit scoped to `org_id`. Returns `true` if a row was removed.
pub async fn delete(pool: &PgPool, org_id: Uuid, kit_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM workspace_brand_kits WHERE org_id = $1 AND id = $2")
        .bind(org_id)
        .bind(kit_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// Sets the stored logo URL on an existing brand kit scoped to `org_id`.
pub async fn set_logo_url(
    pool: &PgPool,
    org_id: Uuid,
    kit_id: Uuid,
    logo_url: &str,
) -> Result<Option<BrandKit>, sqlx::Error> {
    let sql = format!(
        "UPDATE workspace_brand_kits SET logo_url = $3, updated_at = now() \
         WHERE org_id = $1 AND id = $2 RETURNING {SELECT_COLS}"
    );
    let row: Option<BrandKitRow> = sqlx::query_as(&sql)
        .bind(org_id)
        .bind(kit_id)
        .bind(logo_url)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(BrandKit::from))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_palette() -> BrandKitPalette {
        BrandKitPalette {
            bg: "#faf7f2".into(),
            surface: "#ffffff".into(),
            ink: "#1c1917".into(),
            muted: "#6b6560".into(),
            accent: "#b45309".into(),
            border: "#e7e0d6".into(),
            dark: Some(BrandKitPaletteSet {
                bg: "#0f1115".into(),
                surface: "#171a21".into(),
                ink: "#f4f4f5".into(),
                muted: "#a1a1aa".into(),
                accent: "#f59e0b".into(),
                border: "#272b36".into(),
            }),
        }
    }

    fn sample_kit() -> BrandKit {
        let now = Utc::now();
        BrandKit {
            id: Uuid::new_v4(),
            org_id: Uuid::new_v4(),
            name: "Kopi Nusantara".into(),
            is_default: true,
            logo_url: Some("https://cdn.example.com/logo.png".into()),
            palette: sample_palette(),
            typography: BrandKitTypography {
                heading: "Fraunces".into(),
                body: "Inter".into(),
                mono: Some("JetBrains Mono".into()),
            },
            radii_px: Some(12),
            tone_notes: "Warm, confident, concise Indonesian hospitality copy.".into(),
            dos_and_donts: "Do lead with origin notes. Don't use neon gradients.".into(),
            source_url: Some("https://kopinusantara.id".into()),
            created_by: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn validate_hex_normalizes_valid_six_digit_hex() {
        assert_eq!(validate_hex("#2563eb").unwrap(), "#2563EB");
        assert_eq!(validate_hex("  #AbCdEf  ").unwrap(), "#ABCDEF");
    }

    #[test]
    fn validate_hex_rejects_malformed_values() {
        for bad in ["", "2563EB", "#fff", "#12345", "#1234567", "#GGGGGG", "red"] {
            assert!(validate_hex(bad).is_err(), "expected error for {bad:?}");
        }
    }

    #[test]
    fn validate_palette_hexes_normalizes_light_and_dark() {
        let normalized = validate_palette_hexes(&sample_palette()).unwrap();
        assert_eq!(normalized.bg, "#FAF7F2");
        assert_eq!(normalized.accent, "#B45309");
        assert_eq!(normalized.dark.unwrap().bg, "#0F1115");
    }

    #[test]
    fn validate_palette_hexes_rejects_invalid_dark_color() {
        let mut p = sample_palette();
        p.dark.as_mut().unwrap().accent = "#nothex".into();
        assert!(validate_palette_hexes(&p).is_err());
    }

    #[test]
    fn palette_round_trips_json_with_and_without_dark() {
        let with_dark = sample_palette();
        let json = serde_json::to_string(&with_dark).unwrap();
        let parsed: BrandKitPalette = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, with_dark);

        let without_dark = BrandKitPalette { dark: None, ..with_dark };
        let json = serde_json::to_string(&without_dark).unwrap();
        assert!(!json.contains("\"dark\""));
        let parsed: BrandKitPalette = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.dark, None);

        let empty: BrandKitPalette = serde_json::from_str("{}").unwrap();
        assert_eq!(empty.bg, "");
        assert_eq!(empty.dark, None);
    }

    #[test]
    fn format_for_prompt_includes_key_brand_details() {
        let kit = sample_kit();
        let out = format_for_prompt(&kit);
        assert!(out.starts_with("## Workspace Brand Kit"), "{out}");
        assert!(out.contains("Kopi Nusantara"), "{out}");
        assert!(out.contains("#faf7f2") || out.contains("#FAF7F2"), "{out}");
        assert!(out.contains("Fraunces"), "{out}");
        assert!(out.contains("12px"), "{out}");
        assert!(out.contains("Warm, confident"), "{out}");
        assert!(out.chars().count() <= MAX_PROMPT_CHARS, "len={}", out.chars().count());
    }

    #[test]
    fn format_for_prompt_truncates_safely_within_budget() {
        let mut kit = sample_kit();
        kit.tone_notes = "W".repeat(800);
        kit.dos_and_donts = "🔥".repeat(800);
        let out = format_for_prompt(&kit);
        assert!(out.starts_with("## Workspace Brand Kit"), "{out}");
        assert!(out.chars().count() <= MAX_PROMPT_CHARS, "len={}", out.chars().count());
    }

    #[test]
    fn validate_input_enforces_name_radii_and_source_url() {
        let valid = BrandKitInput {
            name: Some("Acme".into()),
            radii_px: Some(8),
            palette: Some(sample_palette()),
            source_url: Some("https://acme.test".into()),
            ..Default::default()
        };
        assert!(validate_input(&valid, true).is_ok());
        assert!(validate_input(&BrandKitInput::default(), true).is_err());
        assert!(validate_input(&BrandKitInput { radii_px: Some(49), ..Default::default() }, false).is_err());
        assert!(validate_input(&BrandKitInput { source_url: Some("ftp://acme.test".into()), ..Default::default() }, false).is_err());
    }
}
