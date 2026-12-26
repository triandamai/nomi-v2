//! Sora's design library: what she knows about design, compiled into the binary and read one
//! skill at a time with `read_design_skill`, so her instructions stay short.
//!
//! It follows the Agent Skills convention (SKILL.md): each skill is a folder
//! `library/<area>/<skill>/` with a `SKILL.md` (frontmatter `name`, `description`, `license`,
//! `source`, then the body) and, when it has more than one read's worth, `references/*.md` read on
//! demand. `build.rs` lists the folders, so adding a skill is adding its folder. Taste Skill is her
//! rulebook. Where each skill came from, and under which licence, is in `library/SOURCES.md`.

use std::collections::HashSet;

use serde_json::Value;

/// One reference file of a skill, read on demand.
pub struct Reference {
    pub name: &'static str,
    pub text: &'static str,
}

/// One skill: its area (the parent folder), its name (its folder) and its SKILL.md.
pub struct Skill {
    pub area: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub references: &'static [Reference],
}

include!(concat!(env!("OUT_DIR"), "/library.rs"));

/// The longest a SKILL.md or a reference may be: a read puts the whole of it in front of Sora.
pub const MAX_SKILL_BYTES: usize = 16_000;

pub const AREAS: &[(&str, &str)] = &[
    ("taste", "sora-taste (the idea, 26 ways to build a design, 40 fonts), then Taste Skill 2.6 house craft & critique rulebook (3-second clarity, Operate/Persuade/Read modes, DS v4 precision) and taste-copywriting plain UI copy"),
    ("styles", "eight curated 2026 directions, starter token systems, and Local Taste Library (447 product cards + 168 named Internet Aesthetics via search:<keywords>)"),
    ("canvas", "OpenPencil .pen schema with gold exemplars, brand-extract, and reverse-engineer-web (Observed/Inferred/Substituted URL-to-design recreation)"),
    ("components", "Koda shadcn-svelte design-system handoff and REA-Web 3-layer motion/widget specs (micro-interactions, web-animations, interactive-showcases)"),
    ("decks", "studio-grade HTML slide decks, full-height slide layout, 10-theme runtime contract, and storytelling arcs"),
    ("video", "Nomi video composition contract (window.__nomiSeek + WAAPI), safe zones, and DS v4 motion craft"),
    ("images", "Nomi House Art Direction (8 recipes for generate_image) and posters/carousels/social assets"),
    ("templates", "screen and document architecture for marketing websites and Indonesian business docs"),
];

const SHORT_WORD: usize = 3;

pub const START_HERE: &[&str] = &["sora-taste", "sora-craft", "sora-critique", "styles-index", "pen-format", "image-art-direction"];

/// A skill's frontmatter.
#[derive(Debug, Clone, PartialEq)]
pub struct Frontmatter {
    pub name: String,
    pub description: String,
    pub license: String,
    pub source: String,
}

/// A value as written after `key:`, without the quotes around it.
fn unquote(value: &str) -> String {
    let value = value.trim();
    match value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        Some(inner) => inner.replace("\\\"", "\"").replace("\\\\", "\\"),
        None => value.to_string(),
    }
}

/// The frontmatter between the leading `---` lines, and the body after it; `None` without one.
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

fn area_names() -> String {
    AREAS.iter().map(|(area, _)| *area).filter(|area| LIBRARY.iter().any(|s| s.area == *area)).collect::<Vec<_>>().join(", ")
}

/// What the tool lists: the areas with how many skills each holds, then the skills to start with.
pub fn tool_index() -> String {
    let areas: Vec<String> = AREAS
        .iter()
        .filter_map(|(area, holds)| {
            let count = LIBRARY.iter().filter(|s| s.area == *area).count();
            (count > 0).then(|| format!("{area} ({count}): {holds}"))
        })
        .collect();
    let start: Vec<String> = START_HERE
        .iter()
        .filter_map(|name| LIBRARY.iter().find(|s| s.name == *name))
        .map(|s| format!("- {}: {}", s.name, description(s)))
        .collect();
    format!("Areas (read index:<area> for its skills, or search:<keywords> to find Taste References):\n{}\n\nStart with:\n{}", areas.join("\n"), start.join("\n"))
}

/// One area's skills, one line each; `None` for an area with none.
pub fn area_index(area: &str) -> Option<String> {
    let lines: Vec<String> = LIBRARY.iter().filter(|s| s.area == area).map(|s| format!("- {}: {}", s.name, description(s))).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// A skill's body, followed by the names of its references; or one reference, whole.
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
    } else if skill.references.len() > 30 {
        Ok(format!(
            "{body}\n\nSearch all {} references with read_design_skill(topic: \"search:<vertical mood>\") or read one directly with reference: \"<slug>\".",
            skill.references.len()
        ))
    } else {
        Ok(format!("{body}\n\nMore in this skill (read_design_skill with reference): {}", names()))
    }
}

fn expand_query_synonyms(term: &str) -> &'static [&'static str] {
    match term {
        "pos" => &["commerce", "merchant", "retail"],
        "kasir" => &["cashier", "pos", "commerce", "retail"],
        "kos" | "kost" | "indekos" => &["boarding", "room", "rental", "property"],
        "clinic" | "klinik" | "medical" | "health" | "dokter" | "gigi" | "kesehatan" | "apotek" => &["clinic", "clinical", "health", "wellness", "telehealth", "biometric"],
        "cafe" | "coffee" | "kopi" | "kedai" | "bakery" | "restaurant" => &["coffee", "roastery", "hospitality", "editorial"],
        "makanan" | "warung" | "katering" | "kuliner" | "roti" | "kue" | "resto" | "restoran" => &["restaurant", "food", "bakery", "hospitality"],
        "toko" | "belanja" | "jualan" => &["retail", "commerce", "storefront"],
        "baju" | "kaos" | "busana" | "batik" | "hijab" | "sepatu" | "tas" => &["fashion", "apparel", "retail", "storefront"],
        "sekolah" | "kursus" | "belajar" | "kampus" | "pelatihan" | "school" | "course" => &["education", "school", "learning"],
        "properti" | "rumah" | "perumahan" | "apartemen" | "kontrakan" | "property" => &["property", "estate", "home", "interior"],
        "salon" | "kecantikan" | "spa" | "skincare" => &["beauty", "skincare", "wellness"],
        "bank" | "wallet" | "payment" | "crypto" | "billing" => &["fintech", "treasury", "banking"],
        "hotel" | "travel" | "booking" | "penginapan" | "wisata" | "villa" => &["hotel", "hospitality", "stays", "travel", "scheduling"],
        "music" | "podcast" => &["audio", "media"],
        "car" | "ev" | "auto" => &["automotive", "mobility"],
        "dashboard" | "admin" => &["console", "saas", "analytics"],
        _ => &[],
    }
}

fn has_word(text: &str, word: &str) -> bool {
    let longest_ending = if word.len() <= SHORT_WORD { 1 } else { 3 };
    text.match_indices(word).any(|(at, _)| {
        let starts_here = !text[..at].ends_with(|c: char| c.is_alphanumeric());
        let rest = &text[at + word.len()..];
        let ending: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
        let fits = ending.chars().count() <= longest_ending && (word.len() > SHORT_WORD || ending.is_empty() || ending == "s");
        starts_here && fits
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    fn suits(self, card: &str) -> bool {
        let named = card.split_once("**Mode:**").and_then(|(_, rest)| rest.split_whitespace().next()).unwrap_or_default();
        named == "hybrid" || named == match self { Mode::Light => "light", Mode::Dark => "dark" }
    }
}

const TASTE_CARDS: &str = "taste-references";
const HEADER_LINES: usize = 3;
const LONG_ENOUGH_TO_MEAN_SOMETHING: usize = 4;
const TOO_COMMON_SHARE: f64 = 0.3;
const SUBJECT_OVER_MOOD: f64 = 3.0;
const JOINING_WORDS: &[&str] = &["with", "from", "that", "this", "your", "into", "over", "dari", "yang", "untuk", "dengan", "pada"];

fn taste_cards() -> &'static [Reference] {
    LIBRARY.iter().find(|skill| skill.name == TASTE_CARDS).map_or(&[], |skill| skill.references)
}

pub fn taste_card(slug: &str) -> Option<&'static Reference> {
    taste_cards().iter().find(|card| card.name == slug)
}

fn telling_words(text: &str) -> HashSet<String> {
    let words: HashSet<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| (word.len() >= LONG_ENOUGH_TO_MEAN_SOMETHING || !expand_query_synonyms(word).is_empty()) && !JOINING_WORDS.contains(&word.as_str()))
        .collect();
    let related: Vec<String> = words.iter().flat_map(|word| expand_query_synonyms(word)).map(|word| word.to_string()).collect();
    words.into_iter().chain(related).collect()
}

pub fn closest_reference(subject: &str, mood: &str, mode: Mode, already_used: &[&str]) -> Option<&'static Reference> {
    let cards: Vec<(&Reference, String)> = taste_cards()
        .iter()
        .filter(|card| mode.suits(card.text))
        .map(|card| (card, card.text.lines().take(HEADER_LINES).collect::<Vec<_>>().join(" ").to_lowercase()))
        .collect();
    let (subject, mood) = (telling_words(subject), telling_words(mood));
    let weighted = subject.iter().map(|word| (word, SUBJECT_OVER_MOOD)).chain(mood.difference(&subject).map(|word| (word, 1.0)));

    let total = cards.len() as f64;
    let mut scores = vec![0.0; cards.len()];
    for (word, weight) in weighted {
        let holders: Vec<usize> = cards.iter().enumerate().filter(|(_, (_, header))| has_word(header, word)).map(|(at, _)| at).collect();
        let share = holders.len() as f64 / total;
        if share <= TOO_COMMON_SHARE {
            holders.iter().for_each(|&at| scores[at] += weight * -share.ln());
        }
    }
    cards
        .iter()
        .zip(scores)
        .filter(|((card, _), score)| *score > 0.0 && !already_used.contains(&card.name))
        .max_by(|((a, _), left), ((b, _), right)| left.total_cmp(right).then_with(|| b.name.cmp(a.name)))
        .map(|((card, _), _)| *card)
}

/// Keyword search across all references (prioritizing curated `taste-references`) and skills.
pub fn search_library(query: &str, only_skill: Option<&str>) -> String {
    let terms: Vec<String> = query
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| t.len() >= 2)
        .collect();
    if terms.is_empty() {
        return "Provide 1–4 keywords after `search:`, e.g. `search:fintech dark` or `search:telehealth olive`.".into();
    }

    let mut scored: Vec<(usize, String, String)> = Vec::new();
    for skill in LIBRARY {
        if let Some(filter) = only_skill {
            if skill.name != filter {
                continue;
            }
        }
        for reference in skill.references {
            let lower_name = reference.name.to_ascii_lowercase();
            let lower_text = reference.text.to_ascii_lowercase();
            let header: String = reference.text.lines().take(5).collect::<Vec<_>>().join(" ");
            let lower_header = header.to_ascii_lowercase();
            let mut score = 0usize;
            for term in &terms {
                if has_word(&lower_name, term) {
                    score += 14;
                }
                if has_word(&lower_header, term) {
                    score += 10;
                }
                if has_word(&lower_text, term) {
                    score += 3;
                }
                for syn in expand_query_synonyms(term) {
                    if has_word(&lower_header, syn) {
                        score += 5;
                    } else if has_word(&lower_text, syn) {
                        score += 1;
                    }
                }
            }
            if score > 0 {
                if skill.name == "taste-references" {
                    score += 4;
                }
                let title = reference.text.lines().next().unwrap_or(reference.name).trim_start_matches('#').trim();
                let meta = reference.text.lines().nth(1).unwrap_or("").trim();
                let best_for = reference.text.lines().nth(2).unwrap_or("").trim();
                let summary = match (meta.is_empty(), best_for.is_empty()) {
                    (false, false) => format!("{title} — {meta} | {best_for}"),
                    (false, true) => format!("{title} — {meta}"),
                    _ => title.to_string(),
                };
                scored.push((score, format!("topic: \"{}\", reference: \"{}\"", skill.name, reference.name), summary));
            }
        }
        if only_skill.is_none() {
            let lower_name = skill.name.to_ascii_lowercase();
            let lower_desc = description(skill).to_ascii_lowercase();
            let mut score = 0usize;
            for term in &terms {
                if has_word(&lower_name, term) {
                    score += 10;
                }
                if has_word(&lower_desc, term) {
                    score += 5;
                }
            }
            if score > 0 {
                scored.push((score, format!("topic: \"{}\"", skill.name), description(skill)));
            }
        }
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.truncate(6);
    if scored.is_empty() {
        return format!("No library match for \"{query}\". Read `taste-references` or `index` to browse all directions and skills.");
    }
    let lines: Vec<String> = scored
        .into_iter()
        .map(|(_, call, summary)| format!("- `{call}`: {summary}"))
        .collect();
    format!("Top library matches for \"{query}\" (call read_design_skill with the matching topic/reference):\n{}", lines.join("\n"))
}

/// `read_design_skill`: a skill (or one of its references), an area's index (`index:<area>`),
/// a keyword search (`search:<keywords>`), or the list of areas (`index`).
pub fn taste_fonts() -> Vec<String> {
    let Ok(table) = read_design_skill(&serde_json::json!({ "topic": "sora-taste", "reference": "fonts" })) else { return Vec::new() };
    let rows = table.lines().filter_map(|line| line.strip_prefix("| ")?.split('|').next());
    rows.map(str::trim).filter(|font| *font != "Font").map(str::to_string).collect()
}

pub fn read_design_skill(input: &Value) -> Result<String, String> {
    let text = |field: &str| input.get(field).and_then(Value::as_str).map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty());
    let Some(topic) = text("topic") else {
        return Err(format!("topic is required: a skill's name, search:<keywords>, index:<area> (areas: {}) or index", area_names()));
    };
    if let Some(query) = topic.strip_prefix("search:") {
        return Ok(search_library(query.trim(), None));
    }
    if topic == "index" {
        let lines: Vec<String> = AREAS
            .iter()
            .filter(|(area, _)| LIBRARY.iter().any(|s| s.area == *area))
            .map(|(area, holds)| format!("- {area}: {holds}"))
            .collect();
        return Ok(format!("The library's areas (read index:<area> for its skills):\n{}", lines.join("\n")));
    }
    if let Some(area) = topic.strip_prefix("index:") {
        return area_index(area.trim()).ok_or_else(|| format!("there is no area \"{}\": the areas are {}", area.trim(), area_names()));
    }
    let skill = LIBRARY
        .iter()
        .find(|s| s.name == topic)
        .ok_or_else(|| format!("there is no design skill \"{topic}\": read index (or index:<area>) for the skills there are"))?;
    if let Some(ref_val) = text("reference") {
        if let Some(query) = ref_val.strip_prefix("search:") {
            return Ok(search_library(query.trim(), Some(skill.name)));
        }
    }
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

    #[test]
    fn a_closest_reference_shares_the_mode_and_the_subject_and_is_not_used_twice() {
        let first = closest_reference("coffee roastery", "warm editorial photography", Mode::Light, &[]).unwrap();
        let second = closest_reference("coffee roastery", "warm editorial photography", Mode::Light, &[first.name]).unwrap();
        assert_ne!(first.name, second.name);
        for card in [first, second] {
            assert!(card.text.contains("**Mode:** light"), "{}", card.name);
        }
        let dark = closest_reference("developer console", "", Mode::Dark, &[]).unwrap();
        assert!(dark.text.contains("**Mode:** dark"), "{}", dark.name);
    }

    #[test]
    fn an_indonesian_subject_counts_for_more_than_the_mood() {
        let mood = "Clean Utility. Precise white grid with modular cards and crisp type";
        for (subject, fits) in [
            ("Kedai kopi di Bandung", &["coffee", "roastery", "hospitality"][..]),
            ("Klinik gigi di Bandung", &["clinic", "wellness", "health"]),
            ("Toko baju dan kaos harian", &["fashion", "retail", "commerce", "storefront"]),
            ("Penginapan dan hotel di Ubud", &["hotel", "hospitality", "travel", "stay"]),
        ] {
            let card = closest_reference(subject, mood, Mode::Light, &[]).unwrap();
            let header = card.text.lines().take(HEADER_LINES).collect::<Vec<_>>().join(" ").to_lowercase();
            assert!(fits.iter().any(|word| header.contains(word)), "{subject}: {header}");
        }
    }

    #[test]
    fn small_words_do_not_pick_a_reference() {
        assert!(closest_reference("the and with for dari yang", "", Mode::Light, &[]).is_none());
    }

    /// Every `<area>/<skill>/SKILL.md` on disk, as (area, skill).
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
        assert_eq!(LIBRARY.len(), 19, "expected 19 consolidated Nomi skills (incl. sora-taste, taste-references, taste-copywriting, reverse-engineer-web), got {}", LIBRARY.len());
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
            assert!(AREAS.iter().any(|(area, _)| *area == skill.area), "{} is in a known area", skill.area);
            assert!(body.trim_start().starts_with("# "), "{}'s body starts with its title", skill.name);
        }
    }

    #[test]
    fn frontmatter_is_read_from_the_lines_between_the_dashes() {
        let text = "---\nname: sora-craft\ndescription: \"Read first: the house rules.\"\nlicense: MIT\nsource: https://example.com/a\n---\n# Taste\n\nBody";
        let (meta, body) = frontmatter(text).unwrap();
        assert_eq!(meta.name, "sora-craft");
        assert_eq!(meta.description, "Read first: the house rules.", "a colon inside the value and quotes around it are fine");
        assert_eq!(meta.license, "MIT");
        assert_eq!(meta.source, "https://example.com/a");
        assert_eq!(body, "# Taste\n\nBody");
        assert!(frontmatter("# No frontmatter").is_none());
        assert!(frontmatter("---\nname: x\n").is_none(), "an unclosed block isn't frontmatter");
    }

    #[test]
    fn a_skill_and_each_of_its_references_fit_in_one_read() {
        let mut total = 0;
        for skill in LIBRARY {
            assert!(skill.text.len() <= MAX_SKILL_BYTES, "{} is {} bytes", skill.name, skill.text.len());
            total += skill.text.len();
            for reference in skill.references {
                assert!(reference.text.len() <= MAX_SKILL_BYTES, "{}/{} is {} bytes", skill.name, reference.name, reference.text.len());
                assert!(reference.text.trim_start().starts_with("# "), "{}/{} starts with its title", skill.name, reference.name);
                total += reference.text.len();
            }
        }
        assert!(total <= 1_100_000, "the library grew past 1.1 MB: {total} bytes");
        let taste_refs = LIBRARY.iter().find(|s| s.name == "taste-references").expect("taste-references exists");
        assert!(taste_refs.references.len() >= 160, "expected >= 160 Local Taste Library references, got {}", taste_refs.references.len());
    }

    #[test]
    fn no_stale_or_contradictory_weeds_in_library() {
        let banned = [
            "fills are solid",
            "solid fills only",
            "no gradients",
            "tone-filled placeholder",
            "can't make the photo",
            "cannot make the photo",
            "doesn't draw images",
            "gen_image.py",
            "cannot run yourself",
            "npx hyperframes",
            "data-composition-src",
            "__timelines",
            "fx-runtime.js",
            "editable pptx",
            "swiftui",
            "apple hig",
            "remotion",
        ];
        for skill in LIBRARY {
            let mut texts = vec![(skill.name.to_string(), skill.text)];
            for reference in skill.references {
                texts.push((format!("{}/{}", skill.name, reference.name), reference.text));
            }
            for (label, text) in texts {
                let lower = text.to_ascii_lowercase();
                for weed in banned {
                    assert!(!lower.contains(weed), "{label} contains banned stale weed {weed:?}");
                }
            }
            if skill.area == "video" {
                assert!(skill.text.contains("window.__nomiSeek"), "video skill {} must document window.__nomiSeek", skill.name);
            }
        }
    }

    #[test]
    fn reading_a_skill_gives_its_body_and_names_its_references() {
        let critique = LIBRARY.iter().find(|s| s.name == "sora-critique").expect("sora-critique is in the library");
        let read = read_design_skill(&json!({"topic": " Sora-Critique "})).unwrap();
        assert!(read.starts_with("# "), "the frontmatter isn't read out: {}", &read[..40]);
        assert_eq!(read.trim(), frontmatter(critique.text).unwrap().1.trim(), "no references, so only the body");
        let craft_read = read_design_skill(&json!({"topic": " Sora-Craft "})).unwrap();
        assert!(craft_read.contains("More in this skill (read_design_skill with reference):"), "{craft_read}");
        assert!(read_design_skill(&json!({"topic": "sora-craft", "reference": "surfaces-and-color"})).unwrap().starts_with("# Surfaces"));
        let pen_read = read_design_skill(&json!({"topic": " Pen-Format "})).unwrap();
        assert!(pen_read.contains("More in this skill (read_design_skill with reference):"), "{pen_read}");
        assert!(read_design_skill(&json!({"topic": "pen-format", "reference": "app-pos-light"})).unwrap().starts_with("# Gold Exemplar"));
        let with_refs = Skill { area: "canvas", name: "demo", text: "---\nname: demo\ndescription: A demo skill for the test here.\nlicense: MIT\nsource: Nomi\n---\n# Demo\n\nBody", references: &[Reference { name: "palettes", text: "# Palettes\n\nRows" }] };
        let read = read_skill(&with_refs, None).unwrap();
        assert!(read.ends_with("More in this skill (read_design_skill with reference): palettes"), "{read}");
        assert_eq!(read_skill(&with_refs, Some("Palettes")).unwrap(), "# Palettes\n\nRows");
        assert!(read_skill(&with_refs, Some("nope")).unwrap_err().contains("palettes"));
    }

    #[test]
    fn a_search_matches_whole_words_and_their_endings_not_the_middle_of_other_words() {
        assert!(has_word("clinics, booking pages", "clinic"));
        assert!(has_word("pos-commerce", "pos"));
        assert!(!has_word("composed main maison", "pos") && !has_word("composed main maison", "ai"));
        assert!(!has_word("paint", "ai") && !has_word("aim", "ai"));
    }

    #[test]
    fn sora_finds_references_for_small_indonesian_businesses() {
        for (search, expected) in [
            ("search:coffee chain menu", "grab-go-coffee-chain-id"),
            ("search:indonesian payment", "indonesia-checkout-infra"),
            ("search:e-wallet consumer qr", "everyday-ewallet-consumer"),
            ("search:online school coding", "indonesian-coding-academy"),
            ("search:private school", "nature-led-private-school"),
            ("search:boarding house students", "boarding-room-search-id"),
            ("search:property listing home loan", "home-finder-blue-portal-id"),
            ("search:doctor clinic indonesia", "clinic-network-indonesia"),
            ("search:cashier small shop", "small-business-cashier-software-id"),
            ("search:modest fashion", "modest-fashion-scarf-store-id"),
            ("search:heritage textile", "heritage-textile-fashion-id"),
            ("search:kos mahasiswa", "boarding-room-search-id"),
            ("search:aplikasi kasir", "small-business-cashier-software-id"),
        ] {
            let found = read_design_skill(&json!({ "topic": search })).unwrap();
            assert!(found.contains(expected), "{search}: {found}");
        }
    }

    #[test]
    fn measured_references_hold_only_measured_colours_and_name_no_company() {
        let references = LIBRARY.iter().find(|s| s.name == "taste-references").unwrap().references;
        let measured: Vec<&Reference> = references.iter().filter(|r| r.text.contains("## Type (closest open fonts)")).collect();
        assert!(measured.len() >= 270, "{} measured references", measured.len());
        for card in &measured {
            assert!(card.text.contains("--taste-ground: #") && card.text.contains("--taste-ink: #") && card.text.contains("- **Best For:** "), "{}", card.name);
            assert!(!card.text.contains("http") && !card.text.contains('"') && card.text.len() <= 3_000, "{}", card.name);
        }
        for card in references {
            for disguised in ["Stripi", "Shopifi", "Spasex", "Slacc", "Supabaze", "Superhumon", "Sentri's", "Elon Musk", "Cavallino", "Rosso Corsa", "DualSense", "PS5", "Binance", "Rausch", "MarkForMC", "Condé Nast", "Quest VR", "WiredDisplay"] {
                assert!(!card.text.contains(disguised), "{} says {disguised}", card.name);
            }
        }
    }

    #[test]
    fn an_unknown_or_missing_topic_says_where_to_look() {
        let unknown = read_design_skill(&json!({"topic": "cobol"})).unwrap_err();
        assert!(unknown.contains("no design skill \"cobol\"") && unknown.contains("index"), "{unknown}");
        let missing = read_design_skill(&json!({})).unwrap_err();
        assert!(missing.contains("topic is required") && missing.contains("index"), "{missing}");
        assert!(read_design_skill(&json!({"topic": "index:nowhere"})).unwrap_err().contains("taste"), "names the areas there are");
    }

    #[test]
    fn the_tool_index_is_short_names_every_area_and_the_skills_to_start_with() {
        let index = tool_index();
        assert!(index.len() <= 4_000, "the tool index is {} bytes", index.len());
        for (area, _) in AREAS {
            let count = LIBRARY.iter().filter(|s| s.area == *area).count();
            if count > 0 {
                assert!(index.contains(&format!("{area} ({count})")), "{area} is listed with its count");
            }
        }
        for name in START_HERE {
            let skill = LIBRARY.iter().find(|s| s.name == *name).unwrap_or_else(|| panic!("{name} exists"));
            assert!(index.contains(&format!("- {name}: {}", frontmatter(skill.text).unwrap().0.description)), "{name}");
        }
    }

    #[test]
    fn an_area_index_lists_every_skill_in_it_with_its_description() {
        let taste = read_design_skill(&json!({"topic": "index:taste"})).unwrap();
        for skill in LIBRARY.iter().filter(|s| s.area == "taste") {
            assert!(taste.contains(&format!("- {}: {}", skill.name, frontmatter(skill.text).unwrap().0.description)), "{}", skill.name);
        }
        let all = read_design_skill(&json!({"topic": "index"})).unwrap();
        for (area, holds) in AREAS.iter().filter(|(a, _)| LIBRARY.iter().any(|s| s.area == *a)) {
            assert!(all.contains(area) && all.contains(holds), "{area}");
        }
        for (area, _) in AREAS {
            let listed = area_index(area).unwrap_or_default();
            assert!(listed.len() <= MAX_SKILL_BYTES, "{area}'s index is {} bytes", listed.len());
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
    fn the_sources_name_every_library_and_its_licence() {
        let sources = std::fs::read_to_string(library_dir().join("SOURCES.md")).unwrap();
        for said in ["Taste Skill", "2.6.0", "taste-copywriting", "Leonxlnx/taste-skill", "Atharvsinh-codez/REA-Web", "arla6ka/design.how", "mengto/skills", "shadcn", "shadcn-svelte", "beUI", "Beautiful UI", "rare-ui", "MIT", "Commons Clause"] {
            assert!(sources.contains(said), "SOURCES.md names {said:?}");
        }
        assert!(sources.contains("reference only"), "rare-ui is only a reference");
    }

    #[test]
    fn searching_returns_ranked_taste_references_and_skills() {
        let fintech = read_design_skill(&json!({"topic": "search:periwinkle fintech"})).unwrap();
        assert!(fintech.contains("taste-references") && fintech.contains("periwinkle-yield"), "{fintech}");
        let clinic = read_design_skill(&json!({"topic": "taste-references", "reference": "search:telehealth olive"})).unwrap();
        assert!(clinic.contains("clinical-olive-minimal"), "{clinic}");
        let card = read_design_skill(&json!({"topic": "taste-references", "reference": "clinical-olive-minimal"})).unwrap();
        assert!(card.contains("# Taste Card:") && card.contains("## Measured Tokens"), "{card}");
        let miss = read_design_skill(&json!({"topic": "search:zzzznotamatch999"})).unwrap();
        assert!(miss.contains("No library match"), "{miss}");
    }

    #[test]
    fn example_screens_only_use_the_spacing_steps() {
        const STEPS: [f64; 8] = [2.0, 4.0, 8.0, 16.0, 24.0, 40.0, 64.0, 96.0];
        for name in ["app-pos-light", "app-mobile-consumer", "app-saas-dark", "web-editorial-landing"] {
            let text = read_design_skill(&json!({"topic": "pen-format", "reference": name})).unwrap();
            let used: Vec<f64> = text.split("\"gap\":").skip(1).map(|rest| rest.split([',', '}', '\n']).next().unwrap().trim().parse().unwrap()).collect();
            assert!(!used.is_empty(), "{name} sets its spacing with gap");
            let between: Vec<&f64> = used.iter().filter(|gap| !STEPS.contains(gap)).collect();
            assert!(between.is_empty(), "{name} uses spaces between the steps: {between:?}");
        }
    }

    fn taste_guide(reference: Option<&str>) -> String {
        read_design_skill(&json!({"topic": "sora-taste", "reference": reference.unwrap_or_default()})).unwrap()
    }

    #[test]
    fn sora_starts_from_her_taste_guide() {
        assert_eq!(START_HERE[0], "sora-taste");
        let guide = taste_guide(None);
        for said in ["one idea", "floor, not a ceiling", "needs a reason", "in one sentence", "Ready to send", "The last 20%", "the person's own brand"] {
            assert!(guide.contains(said), "the taste guide says {said:?}");
        }
        assert!(guide.len() <= 9_000, "every drawing worker carries it, so it stays short: {} bytes", guide.len());
    }

    #[test]
    fn the_taste_guide_offers_26_ways_to_build_a_design() {
        let moves = taste_guide(Some("moves"));
        assert_eq!(moves.lines().filter(|line| line.starts_with("**")).count(), 26);
    }

    #[test]
    fn the_taste_guide_offers_40_fonts_with_their_weights() {
        let fonts = taste_guide(Some("fonts"));
        let rows: Vec<Vec<&str>> = fonts.lines().filter(|line| line.starts_with("| ") && !line.starts_with("| Font")).map(|line| line.trim_matches('|').split('|').map(str::trim).collect()).collect();
        assert_eq!(rows.len(), 40);
        for row in &rows {
            assert!(row.len() == 4 && row.iter().all(|cell| !cell.is_empty()), "{row:?}");
            assert!(row[1].starts_with(|c: char| c.is_ascii_digit()), "{row:?} says which weights it has");
        }
        let names: HashSet<&str> = rows.iter().map(|row| row[0]).collect();
        assert_eq!(names.len(), 40, "no font is listed twice");
        assert_eq!(taste_fonts(), rows.iter().map(|row| row[0]).collect::<Vec<_>>());
        assert!(fonts.contains("Use Google Fonts only"));
    }

    #[test]
    fn the_taste_guide_names_no_person_company_or_collected_picture() {
        for text in [taste_guide(None), taste_guide(Some("moves")), taste_guide(Some("fonts"))] {
            for private in ["Mario", "Pinterest", "Replicas", "HEX", "Sumble", "Julius", "QuizGecko", "Barsky", "Pins:", "[guess]", "http"] {
                assert!(!text.contains(private), "the guide says {private:?}");
            }
        }
    }

    #[test]
    fn fonts_and_colours_come_from_the_idea_not_from_a_short_list() {
        let craft = read_design_skill(&json!({"topic": "sora-craft"})).unwrap();
        assert!(!craft.contains("Pick ONE Google Fonts pairing") && !craft.contains("Pick ONE committed palette below"), "{craft}");
        assert!(!craft.contains("White Link Blue"), "ready-made palettes aren't the first thing she sees");
        let palettes = read_design_skill(&json!({"topic": "sora-craft", "reference": "worked-palettes"})).unwrap();
        assert!(palettes.contains("White Link Blue") && palettes.contains("examples"), "{palettes}");
    }

    #[test]
    fn no_guide_asks_for_a_number_of_sections() {
        for skill in ["sora-craft", "templates-web"] {
            let guide = read_design_skill(&json!({"topic": skill})).unwrap();
            for quota in [">= 8", ">=8", "At least 8"] {
                assert!(!guide.contains(quota), "{skill} fills a page to reach a count: {quota}");
            }
        }
    }

    #[test]
    fn a_look_is_only_ruled_out_when_nothing_in_the_idea_asks_for_it() {
        for skill in ["sora-craft", "sora-critique", "styles-index"] {
            let guide = read_design_skill(&json!({"topic": skill})).unwrap();
            for line in guide.lines().filter(|line| line.contains("uppercase mono labels") || line.contains("card trios") || line.contains("serif type")) {
                assert!(line.contains("idea"), "{skill} rules out a look without asking for a reason: {line}");
            }
        }
    }

    #[test]
    fn taste_26_and_rea_web_skills_are_readable_and_upgraded() {
        let copy = read_design_skill(&json!({"topic": "taste-copywriting"})).unwrap();
        assert!(copy.contains("three seconds"), "taste-copywriting covers 3-second opening clarity");
        let rea = read_design_skill(&json!({"topic": "reverse-engineer-web"})).unwrap();
        assert!(rea.contains("Observed") && rea.contains("Inferred") && rea.contains("Substituted"), "reverse-engineer-web requires evidence tags");
        let craft = read_design_skill(&json!({"topic": "sora-craft"})).unwrap();
        assert!(craft.contains("3 seconds") || craft.contains("three seconds"), "sora-craft includes Taste Skill 2.6 opening clarity");
        let layout = read_design_skill(&json!({"topic": "sora-craft", "reference": "typography-and-layout"})).unwrap();
        assert!(layout.contains("`space-and-boxes`"), "the layout guide points at the one table of gaps");
        let space = read_design_skill(&json!({"topic": "sora-craft", "reference": "space-and-boxes"})).unwrap();
        for relationship in ["Two parts of one fact", "One labels the other", "Siblings in one group", "Different groups", "Different sections", "Different regions of the page"] {
            assert!(space.contains(relationship), "the space guide covers {relationship:?}");
            assert!(!layout.contains(relationship), "and is the only one that holds it");
        }
        assert!(!layout.contains("gap: 12"), "the layout guide agrees with the spacing steps");
        let handoff = read_design_skill(&json!({"topic": "components-handoff"})).unwrap();
        assert!(handoff.contains("interactive-showcases"), "components-handoff links interactive-showcases reference");
        let showcases = read_design_skill(&json!({"topic": "components-handoff", "reference": "interactive-showcases"})).unwrap();
        assert!(showcases.starts_with("# "), "interactive-showcases reference starts with title");
    }
}
