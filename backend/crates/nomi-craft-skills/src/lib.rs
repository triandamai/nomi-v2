pub mod named_style;

use named_style::Style;

pub struct Reference {
    pub name: &'static str,
    pub text: &'static str,
}

pub struct Skill {
    pub name: &'static str,
    pub text: &'static str,
    pub references: &'static [Reference],
}

include!(concat!(env!("OUT_DIR"), "/skills.rs"));

pub const MAX_SKILL_BYTES: usize = 16_000;
pub const MULTI_SCREEN_THRESHOLD: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Both,
    Koda,
    Sora,
}

impl Audience {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "both" => Some(Self::Both),
            "koda" => Some(Self::Koda),
            "sora" => Some(Self::Sora),
            _ => None,
        }
    }

    pub fn includes(self, target: Self) -> bool {
        self == Self::Both || self == target
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Always,
    AutoWhen,
}

impl Delivery {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "always" => Some(Self::Always),
            "auto_when" => Some(Self::AutoWhen),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frontmatter {
    pub name: String,
    pub audience: Audience,
    pub delivery: Delivery,
    pub description: String,
    pub license: String,
    pub source: String,
}

#[derive(Debug, Clone, Copy)]
pub struct CraftContext<'a> {
    pub audience: Audience,
    pub static_canvas: bool,
    pub is_landing_or_media: bool,
    pub has_approved_design: bool,
    pub is_revision: bool,
    pub page_count: usize,
    pub style: Option<Style>,
    pub request_text: &'a str,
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
    let mut name = String::new();
    let mut audience = None;
    let mut delivery = None;
    let mut description = String::new();
    let mut license = String::new();
    let mut source = String::new();
    for line in rest[..end].lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = unquote(value);
        match key.trim() {
            "name" => name = value,
            "audience" => audience = Audience::parse(&value),
            "delivery" => delivery = Delivery::parse(&value),
            "description" => description = value,
            "license" => license = value,
            "source" => source = value,
            _ => {}
        }
    }
    Some((
        Frontmatter {
            name,
            audience: audience?,
            delivery: delivery?,
            description,
            license,
            source,
        },
        &rest[end + "\n---\n".len()..],
    ))
}

const CANONICAL_ORDER: &[&str] = &[
    "layout",
    "typography",
    "colors",
    "ui",
    "taste",
    "minimalist",
    "professional",
    "elegant",
    "bold",
    "futuristic",
    "soft",
    "editorial",
    "design-system",
    "writing",
    "accessibility",
    "motion",
    "product-showcase",
    "build-from-design",
    "feedback-loop",
];

const FEEDBACK_KEYWORDS: &[&str] = &[
    "feedback",
    "critique",
    "revisi",
    "perbaiki",
    "ganti font",
    "font-nya",
    "gak cocok",
    "tidak cocok",
    "terlalu rame",
    "terlalu penuh",
    "terlalu kaku",
    "jangan diubah",
    "jangan ubah",
    "keep the",
    "don't change",
    "looks like slop",
    "masih slop",
    "too cluttered",
    "too cramped",
    "not suitable",
    "redesign",
    "bikin lebih",
];

const SHOWCASE_KEYWORDS: &[&str] = &[
    "landing",
    "halaman depan",
    "beranda",
    "hero",
    "marketing",
    "showcase",
    "bento",
    "slide",
    "deck",
    "presentasi",
    "video",
    "demo",
    "company profile",
    "profil usaha",
    "profil perusahaan",
    "product shot",
    "mockup",
    "walkthrough",
];

fn matches_any(text: &str, keywords: &[&str]) -> bool {
    let lower = text.to_ascii_lowercase();
    keywords.iter().any(|word| lower.contains(word))
}

fn rank(name: &str) -> usize {
    CANONICAL_ORDER.iter().position(|n| *n == name).unwrap_or(CANONICAL_ORDER.len())
}

fn should_include(skill: &Skill, meta: &Frontmatter, ctx: &CraftContext<'_>) -> bool {
    if !meta.audience.includes(ctx.audience) {
        return false;
    }
    if skill.name == "motion" && ctx.static_canvas {
        return false;
    }
    match meta.delivery {
        Delivery::Always => true,
        Delivery::AutoWhen => match skill.name {
            "product-showcase" => ctx.is_landing_or_media || matches_any(ctx.request_text, SHOWCASE_KEYWORDS),
            "minimalist" => ctx.style == Some(Style::Minimalist) && !ctx.has_approved_design,
            "professional" => ctx.style == Some(Style::Professional) && !ctx.has_approved_design,
            "elegant" => ctx.style == Some(Style::Elegant) && !ctx.has_approved_design,
            "bold" => ctx.style == Some(Style::Bold) && !ctx.has_approved_design,
            "futuristic" => ctx.style == Some(Style::Futuristic) && !ctx.has_approved_design,
            "soft" => ctx.style == Some(Style::Soft) && !ctx.has_approved_design,
            "editorial" => ctx.style == Some(Style::Editorial) && !ctx.has_approved_design,
            "build-from-design" => ctx.has_approved_design,
            "feedback-loop" => ctx.is_revision || matches_any(ctx.request_text, FEEDBACK_KEYWORDS),
            _ => false,
        },
    }
}

pub fn skills_for(ctx: &CraftContext<'_>) -> Vec<&'static Skill> {
    let mut selected: Vec<&'static Skill> = SKILLS
        .iter()
        .filter(|skill| frontmatter(skill.text).is_some_and(|(meta, _)| should_include(skill, &meta, ctx)))
        .collect();
    selected.sort_by_key(|skill| rank(skill.name));
    selected
}

pub fn render_for_brief(ctx: &CraftContext<'_>) -> String {
    skills_for(ctx)
        .into_iter()
        .map(|skill| frontmatter(skill.text).map(|(_, body)| body.trim()).unwrap_or(skill.text.trim()))
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn names(ctx: &CraftContext<'_>) -> Vec<&'static str> {
        skills_for(ctx).into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn every_compiled_skill_has_valid_frontmatter_and_fits_budget() {
        assert_eq!(SKILLS.len(), 19);
        let mut seen = HashSet::new();
        for skill in SKILLS {
            let (meta, body) = frontmatter(skill.text).unwrap_or_else(|| panic!("{} missing frontmatter", skill.name));
            assert_eq!(meta.name, skill.name);
            assert!(seen.insert(skill.name), "duplicate skill {}", skill.name);
            assert!(skill.text.len() <= MAX_SKILL_BYTES, "{} is {} bytes", skill.name, skill.text.len());
            assert!(body.trim_start().starts_with("# "), "{} body must start with heading", skill.name);
            assert!((20..=300).contains(&meta.description.len()), "{} bad description", skill.name);
            assert!(!meta.license.is_empty() && !meta.source.is_empty(), "{} missing attribution", skill.name);
        }
    }

    #[test]
    fn koda_gets_all_seven_core_skills_automatically_on_a_standard_app() {
        let ctx = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Buatkan kasir toko roti dengan daftar produk dan keranjang",
        };
        assert_eq!(
            names(&ctx),
            vec!["layout", "typography", "colors", "ui", "taste", "design-system", "writing", "accessibility", "motion"]
        );
    }

    #[test]
    fn sora_skips_motion_on_static_pen_canvas_and_adds_product_showcase_on_landing() {
        let app_canvas = CraftContext {
            audience: Audience::Sora,
            static_canvas: true,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Dashboard kasir harian",
        };
        assert_eq!(
            names(&app_canvas),
            vec!["layout", "typography", "colors", "ui", "taste", "design-system", "writing", "accessibility"]
        );

        let landing_canvas = CraftContext {
            is_landing_or_media: true,
            ..app_canvas
        };
        assert_eq!(
            names(&landing_canvas),
            vec!["layout", "typography", "colors", "ui", "taste", "design-system", "writing", "accessibility", "product-showcase"]
        );

        let indonesian_landing = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Bikinin halaman depan buat villa keluarga di Sidemen",
        };
        assert!(names(&indonesian_landing).contains(&"product-showcase"));
    }

    #[test]
    fn koda_auto_attaches_role_and_situational_skills_without_slash_commands() {
        let with_design_and_pages = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: true,
            is_revision: false,
            page_count: 4,
            style: None,
            request_text: "Buat landing page profil usaha dengan bento fitur",
        };
        let selected = names(&with_design_and_pages);
        assert!(selected.contains(&"product-showcase"), "{selected:?}");
        assert!(selected.contains(&"build-from-design"), "{selected:?}");
        assert!(selected.contains(&"design-system"), "{selected:?}");
    }

    #[test]
    fn sora_never_receives_koda_only_role_skills() {
        let ctx = CraftContext {
            audience: Audience::Sora,
            static_canvas: false,
            is_landing_or_media: true,
            has_approved_design: true,
            is_revision: false,
            page_count: 6,
            style: None,
            request_text: "design system component kit landing page",
        };
        let selected = names(&ctx);
        assert!(!selected.contains(&"build-from-design"), "{selected:?}");
        assert!(selected.contains(&"design-system"), "{selected:?}");
        assert!(selected.contains(&"motion"), "{selected:?}");
        assert!(selected.contains(&"product-showcase"), "{selected:?}");
    }

    #[test]
    fn rendered_brief_excludes_frontmatter_and_stays_compact() {
        let ctx = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Kasir toko kopi",
        };
        let rendered = render_for_brief(&ctx);
        assert!(!rendered.contains("audience:"), "{rendered}");
        assert!(!rendered.contains("/better-"), "{rendered}");
        assert!(rendered.contains("# Layout") && rendered.contains("# Art Direction & Visual Restraint") && rendered.contains("# Design System Standard") && rendered.contains("# Motion"), "{rendered}");
        assert!(rendered.len() < 22_000, "core bundle too big: {} bytes", rendered.len());
    }

    #[test]
    fn product_design_rules_are_folded_without_double_context_or_figma_react_leaks() {
        let ctx = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Dashboard operasional toko",
        };
        let rendered = render_for_brief(&ctx);
        assert!(rendered.contains("Instrument Serif"), "must explicitly ban Instrument Serif");
        assert!(rendered.contains("initials avatars"), "must ban generic initials avatars");
        assert!(rendered.contains("untinted"), "must enforce untinted neutral greys for text");
        assert!(rendered.contains("@lucide/svelte"), "must keep Lucide icon pack");
        assert!(rendered.contains("vertical dividers"), "must ban vertical dividers between adjacent options");
        assert!(rendered.contains("floating helper text") || rendered.contains("progressively disclose"), "must curb floating helper text");
        assert!(rendered.contains("minor UI elements"), "must drop unnecessary borders on minor UI elements");
        assert!(rendered.contains("prompt") && rendered.contains("flat"), "must keep prompt/search bars flat");
        assert!(rendered.contains("soft gradient") || rendered.contains("soft background gradient"), "must ban soft gradients filling empty backgrounds");
        assert!(rendered.contains("hue family"), "must preserve hue family on redesigns");
        assert!(rendered.contains("Match font personality to the subject"), "must map font personality to the subject");
        assert!(!rendered.contains("figma-check") && !rendered.contains("Auto Layout") && !rendered.contains("kits/lime") && !rendered.contains("kits/coss-ui") && !rendered.contains("kits/bencho"));
        assert!(rendered.len() < 22_000, "core bundle grew past budget: {} bytes", rendered.len());
    }

    #[test]
    fn feedback_loop_attaches_only_on_revision_or_critique_without_growing_v1_bundle() {
        let fresh_v1 = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Buatkan aplikasi kasir warung bakso",
        };
        assert!(!names(&fresh_v1).contains(&"feedback-loop"));
        assert!(render_for_brief(&fresh_v1).len() < 22_000);

        let revision_turn = CraftContext {
            is_revision: true,
            ..fresh_v1
        };
        assert!(names(&revision_turn).contains(&"feedback-loop"));
        let rendered_rev = render_for_brief(&revision_turn);
        assert!(rendered_rev.contains("LOCKED") && rendered_rev.contains("save_design_feedback"));

        let sora_critique = CraftContext {
            audience: Audience::Sora,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "Font-nya gak cocok, bikin lebih tenang tapi header jangan diubah",
        };
        assert!(names(&sora_critique).contains(&"feedback-loop"));
    }

    #[test]
    fn founding_designer_craft_rules_present_within_budget() {
        let ctx = CraftContext {
            audience: Audience::Koda,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: None,
            request_text: "App catatan harian di desktop",
        };
        let rendered = render_for_brief(&ctx);
        assert!(rendered.contains("one thumb") && rendered.contains("app or a website"), "layout must enforce device & format authenticity");
        assert!(rendered.contains("Give each material one job"), "taste must enforce material-one-job discipline");
        assert!(rendered.contains("Compose each screen in one go"), "taste must enforce cohesive composition");
        assert!(rendered.contains("plain version"), "taste must include plain-version benchmark");
        assert!(rendered.len() < 22_000, "core bundle grew past budget: {} bytes", rendered.len());
    }

    #[test]
    fn koda_and_sora_question_every_element_before_showing_it_and_never_cut_what_was_asked_for() {
        for audience in [Audience::Koda, Audience::Sora] {
            let rendered = render_for_brief(&CraftContext {
                audience,
                static_canvas: false,
                is_landing_or_media: false,
                has_approved_design: false,
                is_revision: false,
                page_count: 1,
                style: None,
                request_text: "Layar jadwal barbershop 4 kursi",
            });
            let pass = rendered.split("## Subtract before showing").nth(1).expect("the deletion pass is always there");
            let pass = pass.split("\n## ").next().unwrap();
            for question in ["help the person do", "already say it", "belong at this step"] {
                assert!(pass.contains(question), "{question} is missing: {pass}");
            }
            for kept in ["asked for", "price", "error", "accessible label", "`LOCKED`"] {
                assert!(pass.contains(kept), "{kept} must be safe from cuts: {pass}");
            }
            assert!(pass.contains("no feature nobody asked for"), "{pass}");
            assert!(rendered.len() < 22_000, "core bundle grew past budget: {} bytes", rendered.len());
        }
    }

    fn bundles_for_koda_and_sora() -> [String; 2] {
        [Audience::Koda, Audience::Sora].map(|audience| {
            render_for_brief(&CraftContext {
                audience,
                static_canvas: false,
                is_landing_or_media: true,
                has_approved_design: false,
                is_revision: false,
                page_count: 1,
                style: None,
                request_text: "Undangan nikah digital satu layar",
            })
        })
    }

    #[test]
    fn grounds_are_neutral_greys_and_never_pure_black_white_or_cream() {
        for rendered in bundles_for_koda_and_sora() {
            let ground = rendered.lines().find(|line| line.starts_with("- Ground:")).expect("the ground rule is always there");
            for part in ["untinted greys", "`#000000`", "`#FFFFFF`", "No cream", "reference", "unless the person asks"] {
                assert!(ground.contains(part), "{part} is missing: {ground}");
            }
            assert!(!rendered.contains("keep warm cream"), "no other rule may invite cream back");
            assert!(!rendered.contains("(pure black, white"), "no other rule may invite pure black or white back");
        }
    }

    #[test]
    fn product_shots_are_never_tilted() {
        let showcase = SKILLS.iter().find(|skill| skill.name == "product-showcase").unwrap().text;
        assert!(showcase.contains("Never tilt"));
        assert!(!showcase.contains("subtle tilt"));
    }

    #[test]
    fn no_skill_offers_a_quirky_display_font_by_name() {
        for skill in SKILLS {
            for font in ["Bricolage", "Space Grotesk", "Syne", "Anybody", "Gabarito"] {
                assert!(!skill.text.contains(font), "{} names {font}", skill.name);
            }
        }
        for rendered in bundles_for_koda_and_sora() {
            assert!(rendered.contains("only when the person asks for a playful brand"), "{rendered}");
        }
    }

    fn minimalist_ctx(audience: Audience) -> CraftContext<'static> {
        CraftContext {
            audience,
            static_canvas: false,
            is_landing_or_media: false,
            has_approved_design: false,
            is_revision: false,
            page_count: 1,
            style: Some(Style::Minimalist),
            request_text: "Halaman produk sepatu kulit",
        }
    }

    #[test]
    fn the_minimalist_style_reaches_koda_and_sora_only_when_the_person_asked_for_it() {
        let asked = minimalist_ctx(Audience::Koda);
        assert!(names(&asked).contains(&"minimalist"));
        assert!(!names(&CraftContext { style: None, ..asked }).contains(&"minimalist"));
        assert!(!names(&CraftContext { has_approved_design: true, ..asked }).contains(&"minimalist"), "an approved design decides how the app looks");
        assert!(names(&minimalist_ctx(Audience::Sora)).contains(&"minimalist"));
    }

    #[test]
    fn the_professional_style_reaches_koda_and_sora_only_when_asked_for() {
        let asked = CraftContext { style: Some(Style::Professional), ..minimalist_ctx(Audience::Koda) };
        assert!(names(&asked).contains(&"professional") && !names(&asked).contains(&"minimalist"));
        assert!(!names(&minimalist_ctx(Audience::Koda)).contains(&"professional"));
        assert!(!names(&CraftContext { style: None, ..asked }).contains(&"professional"));
        assert!(!names(&CraftContext { has_approved_design: true, ..asked }).contains(&"professional"), "an approved design decides how the app looks");
        assert!(names(&CraftContext { audience: Audience::Sora, ..asked }).contains(&"professional"));
        let rendered = render_for_brief(&asked);
        let style = rendered.split("# Professional\n").nth(1).expect("the style is there").split("\n# ").next().unwrap();
        for part in ["real product at work", "36-104 px", "like a receipt", "accessibility", "initials"] {
            assert!(style.contains(part), "{part} is missing: {style}");
        }
        for brand in ["Supabase", "Anthropic", "Fresha", "Granola", "Notion"] {
            assert!(!style.contains(brand), "{brand} is someone else's brand");
        }
        assert!(style.len() < 3_800, "{} bytes", style.len());
    }

    #[test]
    fn the_four_styles_from_real_picks_reach_koda_and_sora_only_when_asked_for() {
        for (style, skill, other) in [(Style::Bold, "bold", "futuristic"), (Style::Futuristic, "futuristic", "bold"), (Style::Soft, "soft", "editorial"), (Style::Editorial, "editorial", "soft")] {
            let asked = CraftContext { style: Some(style), ..minimalist_ctx(Audience::Koda) };
            assert!(names(&asked).contains(&skill) && !names(&asked).contains(&other) && !names(&asked).contains(&"minimalist"));
            assert!(names(&CraftContext { audience: Audience::Sora, ..asked }).contains(&skill));
            assert!(!names(&CraftContext { style: None, ..asked }).contains(&skill));
            assert!(!names(&CraftContext { has_approved_design: true, ..asked }).contains(&skill), "an approved design decides how the app looks");
        }
    }

    #[test]
    fn giant_letters_are_a_plain_sans_and_no_font_is_handed_out_by_name() {
        for rendered in bundles_for_koda_and_sora() {
            let typography = rendered.split("# Typography\n").nth(1).expect("typography is always there").split("\n# ").next().unwrap();
            for part in ["above about 100 px use a plain sans", "no coloured full stop", "never touch", "never italic", "narrow serif", "from the style", "brings its own line height", "`leading-[0.9]`", "never tighter than `-0.03em`"] {
                assert!(typography.contains(part), "{part} is missing: {typography}");
            }
        }
        assert!(render_for_brief(&CraftContext { style: Some(Style::Editorial), ..minimalist_ctx(Audience::Koda) }).contains("line height 0.8-1"));
        for style in [Style::Editorial, Style::Elegant] {
            let rendered = render_for_brief(&CraftContext { style: Some(style), ..minimalist_ctx(Audience::Koda) });
            for font in ["Libre Caslon", "Gloock", "Bodoni", "Newsreader", "Fraunces", "Cormorant"] {
                assert!(!rendered.contains(font), "{font} would come back in every build");
            }
        }
    }

    #[test]
    fn no_recipe_sets_heavy_or_serif_letters_so_tight_that_they_touch() {
        for (style, spacing) in [(Style::Bold, "letter spacing -1 to -3%"), (Style::Soft, "letter spacing -1 to -3%")] {
            let rendered = render_for_brief(&CraftContext { style: Some(style), ..minimalist_ctx(Audience::Koda) });
            assert!(rendered.contains(spacing), "{style:?} has no safe letter spacing");
        }
    }

    #[test]
    fn the_elegant_style_reaches_koda_and_sora_only_when_asked_for() {
        let asked = CraftContext { style: Some(Style::Elegant), ..minimalist_ctx(Audience::Koda) };
        assert!(names(&asked).contains(&"elegant") && !names(&asked).contains(&"minimalist"));
        assert!(!names(&minimalist_ctx(Audience::Koda)).contains(&"elegant"));
        assert!(!names(&CraftContext { style: None, ..asked }).contains(&"elegant"));
        assert!(!names(&CraftContext { has_approved_design: true, ..asked }).contains(&"elegant"), "an approved design decides how the app looks");
        assert!(names(&CraftContext { audience: Audience::Sora, ..asked }).contains(&"elegant"));
        let rendered = render_for_brief(&asked);
        let style = rendered.split("# Elegant\n").nth(1).expect("the style is there").split("\n# ").next().unwrap();
        for part in ["One thing leads", "20-90 words", "fine sans", "`cut_out`", "a photo in a box on the right", "never another colour's photo", "neutral grey", "Black with gold", "never hide a price", "accessibility"] {
            assert!(style.contains(part), "{part} is missing: {style}");
        }
        for brand in ["Everlane", "Rosewood", "Oura", "Leica", "Loewe", "Kopi Kenangan", "Heatherwick"] {
            assert!(!style.contains(brand), "{brand} is someone else's brand");
        }
        assert!(style.len() < 3_800, "{} bytes", style.len());
    }

    #[test]
    fn a_landing_page_has_no_fixed_list_of_parts() {
        for rendered in bundles_for_koda_and_sora() {
            assert!(!rendered.contains("Closing CTA"), "the list every template follows is back");
            assert!(rendered.contains("no standard order of parts") && rendered.contains("`## Layout`"), "{rendered}");
        }
    }

    #[test]
    fn koda_and_sora_write_headings_that_carry_a_fact_and_never_a_slogan() {
        for rendered in bundles_for_koda_and_sora() {
            let writing = rendered.split("# Writing\n").nth(1).expect("writing is always there").split("\n# ").next().unwrap();
            for part in [
                "landing pages included",
                "The text below adds what the heading doesn't say",
                "Win people with the exact work it saves them",
                "would the owner say it aloud to a customer",
                "no slogan, wordplay on the name",
                "`tanpa ribet`",
                "`data kamu tetap milik kamu`",
                "no FAQ that repeats the page",
                "tell the person what you assumed",
                "Never invent proof, prices, numbers",
                "`Simpan produk`",
                "`Hapus 3 produk?`",
                "Retry buttons name what is retried",
                "`Reset filter`",
            ] {
                assert!(writing.contains(part), "{part} is missing: {writing}");
            }
            assert!(!writing.contains("in UI chrome"), "slogans are out everywhere, not only in buttons and menus");
            assert!(!writing.contains("German"), "{writing}");
        }
    }

    #[test]
    fn the_minimalist_style_carries_the_measured_target_and_keeps_work_screens_whole() {
        let rendered = render_for_brief(&minimalist_ctx(Audience::Koda));
        let style = rendered.split("# Minimalist and Clean").nth(1).expect("the style is there").split("\n# ").next().unwrap();
        for part in ["at most 45 words", "2-4 text sizes", "one large open area", "fills at least 70%", "any other business", "cashier", "accessibility"] {
            assert!(style.contains(part), "{part} is missing: {style}");
        }
        for brand in ["Leica", "Loewe", "Kinfolk", "Gretel", "Chipperfield"] {
            assert!(!style.contains(brand), "{brand} is someone else's brand");
        }
        assert!(style.len() < 3_000, "{} bytes", style.len());
    }
}
