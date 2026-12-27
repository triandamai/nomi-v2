use serde_json::Value;

pub struct Reference {
    pub name: &'static str,
    pub text: &'static str,
}

pub struct Skill {
    pub area: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub references: &'static [Reference],
}

include!(concat!(env!("OUT_DIR"), "/library.rs"));

pub const MAX_SKILL_BYTES: usize = 16_000;

#[derive(Debug, Clone, PartialEq)]
pub struct Frontmatter {
    pub name: String,
    pub description: String,
    pub license: String,
    pub source: String,
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    match value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        Some(inner) => inner.replace("\\\"", "\"").replace("\\\\", "\\"),
        None => value.to_string(),
    }
}

pub fn frontmatter(text: &str) -> Option<(Frontmatter, &str)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    let mut meta = Frontmatter { name: String::new(), description: String::new(), license: String::new(), source: String::new() };
    for line in rest[..end].lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = unquote(value);
        match key.trim() {
            "name" => meta.name = value,
            "description" => meta.description = value,
            "license" => meta.license = value,
            "source" => meta.source = value,
            _ => {}
        }
    }
    Some((meta, &rest[end + "\n---\n".len()..]))
}

fn description(skill: &Skill) -> String {
    frontmatter(skill.text).map(|(meta, _)| meta.description).unwrap_or_default()
}

fn names() -> String {
    LIBRARY.iter().map(|skill| skill.name).collect::<Vec<_>>().join(", ")
}

pub fn tool_index() -> String {
    LIBRARY.iter().map(|skill| format!("- {}: {}", skill.name, description(skill))).collect::<Vec<_>>().join("\n")
}

pub fn read_skill(skill: &Skill, reference: Option<&str>) -> Result<String, String> {
    let names = || skill.references.iter().map(|r| r.name).collect::<Vec<_>>().join(", ");
    if let Some(wanted) = reference.map(|r| r.trim().to_lowercase()).filter(|r| !r.is_empty()) {
        return skill
            .references
            .iter()
            .find(|r| r.name == wanted)
            .map(|r| r.text.to_string())
            .ok_or_else(|| format!("{} has no reference \"{wanted}\": it has {}", skill.name, names()));
    }
    let body = frontmatter(skill.text).map(|(_, body)| body).unwrap_or(skill.text).trim();
    if skill.references.is_empty() {
        Ok(body.to_string())
    } else {
        Ok(format!("{body}\n\nMore in this skill (read_design_skill with reference): {}", names()))
    }
}

pub fn read_design_skill(input: &Value) -> Result<String, String> {
    let text = |field: &str| input.get(field).and_then(Value::as_str).map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty());
    let topic = text("topic").ok_or_else(|| format!("topic is required: one of {}", names()))?;
    if topic == "index" {
        return Ok(tool_index());
    }
    let skill = LIBRARY.iter().find(|s| s.name == topic).ok_or_else(|| format!("there is no guide \"{topic}\": there are {}", names()))?;
    read_skill(skill, text("reference").as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::{Path, PathBuf};

    fn library_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("library")
    }

    fn skill_folders() -> Vec<(String, String)> {
        let mut found = Vec::new();
        for area in std::fs::read_dir(library_dir()).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()) {
            for skill in std::fs::read_dir(&area).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()) {
                if skill.join("SKILL.md").is_file() {
                    let name = |p: &Path| p.file_name().unwrap().to_string_lossy().into_owned();
                    found.push((name(&area), name(&skill)));
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn every_skill_folder_on_disk_is_in_the_library() {
        let mut listed: Vec<(String, String)> = LIBRARY.iter().map(|s| (s.area.to_string(), s.name.to_string())).collect();
        listed.sort();
        assert_eq!(listed, skill_folders());
    }

    #[test]
    fn a_skill_is_named_like_its_folder_and_says_when_to_use_it_and_where_it_came_from() {
        let mut seen = std::collections::HashSet::new();
        for skill in LIBRARY {
            let (meta, body) = frontmatter(skill.text).unwrap_or_else(|| panic!("{} has frontmatter", skill.name));
            assert_eq!(meta.name, skill.name, "the frontmatter name is the folder's");
            assert!(seen.insert(skill.name), "{} is in two areas", skill.name);
            assert!(skill.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", skill.name);
            assert!((20..=1024).contains(&meta.description.len()), "{}: {:?}", skill.name, meta.description);
            assert!(!meta.license.is_empty() && !meta.source.is_empty(), "{} names its licence and source", skill.name);
            assert!(body.trim_start().starts_with("# "), "{}'s body starts with its title", skill.name);
        }
    }

    #[test]
    fn frontmatter_is_read_from_the_lines_between_the_dashes() {
        let text = "---\nname: pen-format\ndescription: \"Read first: the format.\"\nlicense: MIT\nsource: https://example.com/a\n---\n# Canvas\n\nBody";
        let (meta, body) = frontmatter(text).unwrap();
        assert_eq!(meta.name, "pen-format");
        assert_eq!(meta.description, "Read first: the format.", "a colon inside the value and quotes around it are fine");
        assert_eq!(meta.license, "MIT");
        assert_eq!(meta.source, "https://example.com/a");
        assert_eq!(body, "# Canvas\n\nBody");
        assert!(frontmatter("# No frontmatter").is_none());
        assert!(frontmatter("---\nname: x\n").is_none(), "an unclosed block isn't frontmatter");
    }

    #[test]
    fn a_guide_fits_in_one_read() {
        for skill in LIBRARY {
            assert!(skill.text.len() <= MAX_SKILL_BYTES, "{} is {} bytes", skill.name, skill.text.len());
        }
    }

    #[test]
    fn reading_a_guide_gives_its_body_without_the_frontmatter() {
        let guide = LIBRARY.iter().find(|s| s.name == "pen-format").unwrap();
        let read = read_design_skill(&json!({"topic": " Pen-Format "})).unwrap();
        assert!(read.starts_with("# "), "{}", &read[..40]);
        assert_eq!(read, frontmatter(guide.text).unwrap().1.trim());
    }

    #[test]
    fn a_reference_is_read_by_its_name() {
        let with_refs = Skill { area: "canvas", name: "demo", text: "---\nname: demo\ndescription: A demo skill for the test here.\nlicense: MIT\nsource: Nomi\n---\n# Demo\n\nBody", references: &[Reference { name: "palettes", text: "# Palettes\n\nRows" }] };
        assert!(read_skill(&with_refs, None).unwrap().ends_with("More in this skill (read_design_skill with reference): palettes"));
        assert_eq!(read_skill(&with_refs, Some("Palettes")).unwrap(), "# Palettes\n\nRows");
        assert!(read_skill(&with_refs, Some("nope")).unwrap_err().contains("palettes"));
    }

    #[test]
    fn an_unknown_or_missing_topic_says_what_there_is() {
        for refused in [json!({"topic": "sora-taste"}), json!({})] {
            assert!(read_design_skill(&refused).unwrap_err().contains("pen-format, decks-html-ppt, video-composition"), "{refused}");
        }
        assert_eq!(read_design_skill(&json!({"topic": "index"})).unwrap(), tool_index());
    }

    #[test]
    fn the_tool_lists_every_guide_with_what_it_is_for() {
        for skill in LIBRARY {
            assert!(tool_index().contains(&format!("- {}: {}", skill.name, description(skill))), "{}", skill.name);
        }
    }

    #[test]
    fn the_canvas_format_guide_says_what_the_studio_can_draw() {
        let pen = read_design_skill(&json!({"topic": "pen-format"})).unwrap();
        for said in [
            "\"type\": \"frame\"", "rectangle", "ellipse", "\"text\"", "path", "\"ref\"", "reusable", "descendants",
            "fill_container", "fit_content", "justifyContent", "alignItems", "space-between", "padding", "gap",
            "cornerRadius", "stroke", "shadow", "textGrowth", "fixed-width", "lineHeight", "themes", "\"theme\"",
            "solid", "lowercase", "1500", "canvas.pen",
        ] {
            assert!(pen.contains(said), "the format guide says {said:?}");
        }
    }

    #[test]
    fn the_sources_name_every_guide_and_its_licence() {
        let sources = std::fs::read_to_string(library_dir().join("SOURCES.md")).unwrap();
        for skill in LIBRARY {
            assert!(sources.contains(&format!("`{}/{}`", skill.area, skill.name)), "{}", skill.name);
        }
        assert!(sources.contains("html-ppt-skill") && sources.contains("## The MIT notice"));
    }
}
