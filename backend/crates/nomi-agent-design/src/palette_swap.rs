//! Instant zero-LLM palette swap for OpenPencil `.pen` canvases.
//! Mutates `$color-*` / `$d{slot}-*` variables semantically in `< 5ms` with `0` LLM tokens so
//! users can test curated palettes directly on any Design Studio artboard.

use nomi_agent_core::design_artifact::ArtifactFile;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteTokens {
    pub bg: String,
    pub surface: String,
    pub ink: String,
    pub muted: String,
    pub accent: String,
    pub border: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PalettePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub mode: &'static str,
    pub tokens: PaletteTokens,
}

pub fn preset_palettes() -> Vec<PalettePreset> {
    vec![
        PalettePreset {
            id: "warm-editorial",
            name: "Warm Editorial",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#FAF7F2".into(),
                surface: "#FFFFFF".into(),
                ink: "#1C1917".into(),
                muted: "#6B6560".into(),
                accent: "#B45309".into(),
                border: "#E7E0D6".into(),
            },
        },
        PalettePreset {
            id: "clean-swiss",
            name: "Clean Swiss",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#FFFFFF".into(),
                surface: "#F4F4F5".into(),
                ink: "#09090B".into(),
                muted: "#52525B".into(),
                accent: "#2563EB".into(),
                border: "#E4E4E7".into(),
            },
        },
        PalettePreset {
            id: "obsidian-craft",
            name: "Obsidian Craft",
            mode: "dark",
            tokens: PaletteTokens {
                bg: "#0F1115".into(),
                surface: "#171A21".into(),
                ink: "#F4F4F5".into(),
                muted: "#A1A1AA".into(),
                accent: "#F59E0B".into(),
                border: "#272B36".into(),
            },
        },
        PalettePreset {
            id: "botanical-sage",
            name: "Botanical Sage",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#F6F8F5".into(),
                surface: "#FFFFFF".into(),
                ink: "#18241C".into(),
                muted: "#55685C".into(),
                accent: "#2F6F4E".into(),
                border: "#DCE5DC".into(),
            },
        },
        PalettePreset {
            id: "indigo-studio",
            name: "Indigo Studio",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#F8F9FC".into(),
                surface: "#FFFFFF".into(),
                ink: "#111827".into(),
                muted: "#4B5563".into(),
                accent: "#4F46E5".into(),
                border: "#E2E8F0".into(),
            },
        },
        PalettePreset {
            id: "terracotta-warm",
            name: "Terracotta Warm",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#FBF6F0".into(),
                surface: "#FFFDF9".into(),
                ink: "#261C15".into(),
                muted: "#786152".into(),
                accent: "#C2410C".into(),
                border: "#EADCD0".into(),
            },
        },
        PalettePreset {
            id: "nordic-slate",
            name: "Nordic Slate",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#F4F6F8".into(),
                surface: "#FFFFFF".into(),
                ink: "#0F172A".into(),
                muted: "#475569".into(),
                accent: "#0284C7".into(),
                border: "#CBD5E1".into(),
            },
        },
        PalettePreset {
            id: "emerald-fintech",
            name: "Emerald Fintech",
            mode: "light",
            tokens: PaletteTokens {
                bg: "#F7FAF8".into(),
                surface: "#FFFFFF".into(),
                ink: "#0B1F17".into(),
                muted: "#4B6358".into(),
                accent: "#059669".into(),
                border: "#D1E4DC".into(),
            },
        },
    ]
}

pub fn find_preset(id: &str) -> Option<PalettePreset> {
    let needle = id.trim().to_lowercase();
    preset_palettes().into_iter().find(|p| p.id == needle)
}

fn valid_hex(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let digits = trimmed.strip_prefix('#').unwrap_or_default();
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("\"{trimmed}\" must be a 6-digit hex color like #2563EB"));
    }
    Ok(trimmed.to_uppercase())
}

impl PaletteTokens {
    pub fn validate(self) -> Result<Self, String> {
        Ok(Self {
            bg: valid_hex(&self.bg)?,
            surface: valid_hex(&self.surface)?,
            ink: valid_hex(&self.ink)?,
            muted: valid_hex(&self.muted)?,
            accent: valid_hex(&self.accent)?,
            border: valid_hex(&self.border)?,
        })
    }

    fn replacement_for_var<'a>(&'a self, var_name: &str) -> Option<&'a str> {
        let lower = var_name.to_lowercase();
        if lower.contains("border") || lower.contains("line") || lower.contains("stroke") || lower.contains("divider") {
            Some(&self.border)
        } else if lower.contains("accent") || lower.contains("primary") || lower.contains("cta") || lower.contains("brand") {
            Some(&self.accent)
        } else if lower.contains("muted") || lower.contains("secondary") || lower.contains("subtle") || lower.contains("caption") {
            Some(&self.muted)
        } else if lower.contains("surface") || lower.contains("card") || lower.contains("panel") || lower.contains("elevated") {
            Some(&self.surface)
        } else if lower.contains("bg") || lower.contains("paper") || lower.contains("ground") || lower.contains("canvas") {
            Some(&self.bg)
        } else if lower.contains("ink") || lower.contains("text") || lower.contains("fg") || lower.contains("foreground") {
            Some(&self.ink)
        } else {
            None
        }
    }
}

fn slot_prefix_for_screen(screen_id: Option<&str>) -> Option<String> {
    let raw = screen_id?.trim().to_lowercase();
    let num = raw.strip_prefix("design-")?.parse::<usize>().ok()?;
    (num >= 1).then(|| format!("d{num}-"))
}

fn apply_hex_to_var_def(def: &mut Value, new_hex: &str) -> bool {
    if def.is_string() {
        *def = json!(new_hex);
        return true;
    }
    if let Some(obj) = def.as_object_mut() {
        if let Some(val) = obj.get_mut("value") {
            if val.is_string() {
                *val = json!(new_hex);
                return true;
            }
            if let Some(arr) = val.as_array_mut() {
                let mut changed = false;
                for entry in arr.iter_mut() {
                    if let Some(v) = entry.get_mut("value") {
                        if v.is_string() {
                            *v = json!(new_hex);
                            changed = true;
                        }
                    }
                }
                return changed;
            }
        }
    }
    false
}

/// Deterministically swaps palette tokens across `.pen` files (`< 5ms`, `0` LLM tokens).
/// When `screen_id` is `"design-2"` and `d2-*` namespaced variables exist, only that direction's
/// tokens are updated; otherwise all matching semantic color variables are updated.
pub fn swap_pen_palette(
    files: &[ArtifactFile],
    palette: &PaletteTokens,
    screen_id: Option<&str>,
) -> Result<(Vec<ArtifactFile>, usize), String> {
    let palette = palette.clone().validate()?;
    let prefix = slot_prefix_for_screen(screen_id);
    let mut updated_files = Vec::with_capacity(files.len());
    let mut total_updated = 0usize;

    for file in files {
        if !file.path.ends_with(".pen") {
            updated_files.push(file.clone());
            continue;
        }
        let mut doc: Value = serde_json::from_str(file.content.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("{} isn't valid JSON: {e}", file.path))?;

        if let Some(vars) = doc.get_mut("variables").and_then(Value::as_object_mut) {
            let scoped_prefix = prefix.as_deref().filter(|p| vars.keys().any(|k| k.starts_with(p)));
            for (name, def) in vars.iter_mut() {
                if let Some(p) = scoped_prefix {
                    if !name.starts_with(p) {
                        continue;
                    }
                }
                let bare = scoped_prefix.and_then(|p| name.strip_prefix(p)).unwrap_or(name);
                if let Some(new_hex) = palette.replacement_for_var(bare) {
                    if apply_hex_to_var_def(def, new_hex) {
                        total_updated += 1;
                    }
                }
            }
        }

        let serialized = serde_json::to_string(&doc).map_err(|e| format!("failed to serialize {}: {e}", file.path))?;
        updated_files.push(ArtifactFile { path: file.path.clone(), content: serialized });
    }

    if total_updated == 0 {
        return Err("no semantic color variables ($color-* or $d1-*) were found in this preview to swap".to_string());
    }
    Ok((updated_files, total_updated))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_only_selected_direction_slot_leaving_siblings_intact() {
        let pen = json!({
            "version": "1.0",
            "variables": {
                "d1-bg": {"type": "color", "value": "#FAF7F2"},
                "d1-accent": {"type": "color", "value": "#B45309"},
                "d2-bg": {"type": "color", "value": "#FFFFFF"},
                "d2-surface": {"type": "color", "value": "#F4F4F5"},
                "d2-ink": {"type": "color", "value": "#09090B"},
                "d2-accent": {"type": "color", "value": "#2563EB"}
            },
            "children": []
        })
        .to_string();
        let files = vec![ArtifactFile { path: "canvas.pen".into(), content: pen }];
        let preset = find_preset("obsidian-craft").unwrap();
        let (out, count) = swap_pen_palette(&files, &preset.tokens, Some("design-2")).unwrap();
        assert_eq!(count, 4);
        let parsed: Value = serde_json::from_str(&out[0].content).unwrap();
        assert_eq!(parsed["variables"]["d1-accent"]["value"], "#B45309", "design-1 untouched");
        assert_eq!(parsed["variables"]["d2-bg"]["value"], "#0F1115");
        assert_eq!(parsed["variables"]["d2-accent"]["value"], "#F59E0B");
    }

    #[test]
    fn rejects_invalid_hex_colors() {
        let bad = PaletteTokens {
            bg: "not-a-hex".into(),
            surface: "#FFFFFF".into(),
            ink: "#111111".into(),
            muted: "#666666".into(),
            accent: "#2563EB".into(),
            border: "#E5E7EB".into(),
        };
        assert!(bad.validate().is_err());
    }
}
