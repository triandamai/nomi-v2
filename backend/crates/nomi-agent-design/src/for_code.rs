use crate::library::{frontmatter, read_skill, search_library, Skill, LIBRARY};
use crate::tools::READ_DESIGN_SKILL;

const STUDIO_AREAS: &[&str] = &["canvas", "decks", "images", "video"];
const STUDIO_SKILLS: &[&str] = &["styles-index"];
const STUDIO_SECTIONS: &[&str] = &[
    "Three directions are three ideas",
    "On the canvas",
    "4. Collision-Free `.pen` Execution & Speed",
    "5. Surgical `patch_preview` Steering Moves",
];
const READ_GUIDE: &str = "read_guide";

const CANVAS_WORDS: &[(&str, &str)] = &[
    ("fill_container", "`w-full`, or `min-w-0 flex-1` in a row"),
    ("fit_content", "no fixed size"),
    ("textGrowth", "text that may wrap, so no fixed height"),
    ("cornerRadius", "`rounded-*`"),
    ("tabularNums", "`tabular-nums`"),
    ("{\"bottom\": 1}", "`border-b`"),
    ("\"context\"", "a note for the canvas checks, not needed in code"),
    ("$color-", "the colour variables in `layout.css`"),
    ("$space-", "the gap classes"),
    ("$radius-", "`rounded-*`"),
    (".pen", "the page you write"),
    ("_images/", "a picture in the project"),
    ("generate_image", "`make_pictures` when you have that tool, else the pictures the person gave or a layout that needs none"),
    ("browse_reference", "Sora's step, skip it"),
    ("propose_directions", "Sora's step, skip it"),
    ("save_preview", "writing the page"),
    ("patch_preview", "one small `edit_file`"),
    ("screenshot_preview", "`open_app_page`"),
    ("create_handoff", "the approved design Sora gives you"),
];

pub fn skills_for_code() -> impl Iterator<Item = &'static Skill> {
    LIBRARY.iter().filter(|skill| !STUDIO_AREAS.contains(&skill.area) && !STUDIO_SKILLS.contains(&skill.name))
}

fn skill_for_code(topic: &str) -> Option<&'static Skill> {
    skills_for_code().find(|skill| skill.name == topic)
}

fn without_studio_sections(text: &str) -> String {
    let mut skipping = false;
    let kept = text.split_inclusive('\n').filter(|line| {
        if let Some(heading) = line.strip_prefix("## ") {
            skipping = STUDIO_SECTIONS.contains(&heading.trim_end());
        }
        !skipping
    });
    kept.collect()
}

fn with_canvas_words_explained(text: String) -> String {
    let words = CANVAS_WORDS.iter().filter(|(word, _)| text.contains(word)).map(|(word, in_code)| format!("`{word}` is {in_code}"));
    let only_hers = LIBRARY.iter().map(|skill| format!("`{}`", skill.name)).filter(|name| text.contains(name) && skill_for_code(name.trim_matches('`')).is_none());
    let met: Vec<String> = words.chain(only_hers.map(|name| format!("{name} is Sora's own guide, skip it"))).collect();
    if met.is_empty() {
        return text;
    }
    format!("Sora reads this too, so it names things on her canvas. In code: {}.\n\n{text}", met.join("; "))
}

pub fn read_for_code(topic: &str, reference: Option<&str>) -> Result<String, String> {
    let skill = skill_for_code(topic).ok_or_else(|| {
        let names: Vec<&str> = skills_for_code().map(|skill| skill.name).collect();
        format!("there is no design guide \"{topic}\"; there are: {}", names.join(", "))
    })?;
    let read = match reference.and_then(|reference| reference.trim().strip_prefix("search:")) {
        Some(words) => search_library(words.trim(), Some(skill.name)),
        None => read_skill(skill, reference)?,
    };
    Ok(with_canvas_words_explained(without_studio_sections(&read)).replace(READ_DESIGN_SKILL, READ_GUIDE))
}

pub fn part_for_code(name: &str) -> Option<String> {
    let (place, heading) = name.split_once('#').map_or((name, None), |(place, heading)| (place, Some(heading)));
    let (topic, reference) = place.split_once('/').map_or((place, None), |(topic, reference)| (topic, Some(reference)));
    let skill = skill_for_code(topic)?;
    let whole = match reference {
        Some(wanted) => skill.references.iter().find(|reference| reference.name == wanted)?.text,
        None => frontmatter(skill.text)?.1,
    };
    let kept = without_studio_sections(whole.trim());
    let (_title, words) = kept.split_once('\n')?;
    let words = match heading {
        Some(heading) => words.split("\n## ").find(|section| section.starts_with(heading))?.split_once('\n')?.1,
        None => words,
    };
    let lower: Vec<String> = words.trim().lines().map(|line| if line.starts_with("##") { format!("#{line}") } else { line.to_string() }).collect();
    Some(lower.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{frontmatter, read_design_skill};
    use crate::tools;
    use serde_json::json;

    fn names() -> Vec<&'static str> {
        skills_for_code().map(|skill| skill.name).collect()
    }

    #[test]
    fn koda_reads_taste_craft_critique_writing_working_parts_pages_and_references() {
        let names = names();
        for wanted in ["sora-taste", "sora-craft", "sora-critique", "taste-copywriting", "components-handoff", "templates-web", "templates-documents", "starter-systems", "taste-references"] {
            assert!(names.contains(&wanted), "{wanted} is missing from {names:?}");
        }
        for studio_only in ["pen-format", "brand-extract", "reverse-engineer-web", "decks-html-ppt", "video-composition", "visual-assets", "styles-index"] {
            assert!(!names.contains(&studio_only), "{studio_only} needs Sora's tools");
        }
    }

    #[test]
    fn koda_reads_the_words_sora_reads() {
        let sora = read_design_skill(&json!({"topic": "taste-copywriting"})).unwrap();
        assert_eq!(read_for_code("taste-copywriting", None).unwrap().trim(), sora.trim());
        let fonts = read_design_skill(&json!({"topic": "sora-taste", "reference": "fonts"})).unwrap();
        assert_eq!(read_for_code("sora-taste", Some("fonts")).unwrap().trim(), fonts.trim());
        assert!(read_for_code("sora-critique", None).unwrap().contains("## 1. Impact-Ranked Audit Order"));
    }

    #[test]
    fn what_only_the_canvas_needs_stays_with_sora() {
        for skill in skills_for_code() {
            let read = read_for_code(skill.name, None).unwrap();
            for section in STUDIO_SECTIONS {
                assert!(!read.contains(&format!("\n## {section}")), "{} still has {section:?}", skill.name);
            }
        }
        for section in STUDIO_SECTIONS {
            let heading = format!("\n## {section}\n");
            assert!(LIBRARY.iter().any(|skill| skill.text.contains(&heading)), "no skill has a section {section:?} any more");
        }
    }

    #[test]
    fn a_canvas_word_is_explained_where_koda_meets_it_and_nowhere_else() {
        let craft = read_for_code("sora-craft", None).unwrap();
        let (note, body) = craft.split_once("\n\n").unwrap();
        assert!(note.contains("`tabularNums`") && note.contains("tabular-nums"), "{note}");
        for (word, _) in CANVAS_WORDS {
            assert_eq!(note.contains(&format!("`{word}`")), body.contains(word), "{word}: {note}");
        }
        assert!(read_for_code("sora-taste", Some("fonts")).unwrap().starts_with("# Fonts"), "a text without canvas words has no note");
    }

    #[test]
    fn koda_is_never_sent_to_a_tool_he_does_not_have_without_being_told() {
        let sora_tools = [tools::BROWSE_REFERENCE, tools::GENERATE_IMAGE, tools::PROPOSE_DIRECTIONS, tools::SAVE_PREVIEW, tools::PATCH_PREVIEW, tools::READ_PREVIEW, tools::SCREENSHOT_PREVIEW, tools::CREATE_HANDOFF];
        for skill in skills_for_code() {
            let references = skill.references.iter().filter(|_| skill.name != "taste-references").map(|reference| Some(reference.name));
            for reference in references.chain([None]) {
                let read = read_for_code(skill.name, reference).unwrap();
                assert!(!read.contains(tools::READ_DESIGN_SKILL), "{} {reference:?} names Sora's reading tool", skill.name);
                for tool in sora_tools.iter().filter(|tool| read.contains(**tool)) {
                    assert!(CANVAS_WORDS.iter().any(|(word, _)| word == tool), "{} {reference:?} names {tool}", skill.name);
                }
            }
        }
    }

    #[test]
    fn a_guide_koda_cannot_open_is_named_as_soras_own() {
        let studio: Vec<&str> = LIBRARY.iter().filter(|skill| !names().contains(&skill.name)).map(|skill| skill.name).collect();
        for skill in skills_for_code() {
            let read = read_for_code(skill.name, None).unwrap();
            let (note, body) = read.split_once("\n\n").unwrap();
            for name in studio.iter().filter(|name| body.contains(&format!("`{name}`"))) {
                assert!(note.contains(&format!("`{name}`")) && note.contains("Sora's own"), "{} sends him to {name}: {note}", skill.name);
            }
        }
    }

    #[test]
    fn koda_searches_the_reference_cards_only() {
        let found = read_for_code("taste-references", Some("search:warung kopi")).unwrap();
        assert!(found.contains("taste-references") && found.contains("read_guide"), "{found}");
        assert!(!found.contains("pen-format"), "{found}");
    }

    #[test]
    fn a_part_is_the_words_without_the_title_one_heading_lower() {
        let taste = part_for_code("sora-taste").unwrap();
        assert!(taste.starts_with("You work in many styles"), "{}", &taste[..60]);
        assert!(taste.contains("\n### Idea first, style second\n") && !taste.contains("\n## "), "{taste}");
        let space = part_for_code("sora-craft/space-and-boxes").unwrap();
        assert!(space.contains("\n### 1. Every box keeps space inside\n") && space.contains("| Relationship | Gap |"), "{space}");
        let refuse = part_for_code("sora-critique#2. The Refuse List").unwrap();
        assert!(refuse.contains("eyebrows") && !refuse.contains("#"), "{refuse}");
        assert!(part_for_code("sora-critique#nope").is_none() && part_for_code("nope").is_none() && part_for_code("sora-craft/nope").is_none());
    }

    #[test]
    fn the_parts_that_go_into_kodas_guide_use_no_canvas_words() {
        for name in ["sora-taste", "sora-craft/space-and-boxes", "sora-critique#2. The Refuse List"] {
            let part = part_for_code(name).unwrap();
            for (word, _) in CANVAS_WORDS {
                assert!(!part.contains(word), "{name} says {word}");
            }
        }
        assert!(frontmatter(LIBRARY.iter().find(|s| s.name == "sora-taste").unwrap().text).unwrap().1.contains("## On the canvas"));
    }
}
