//! Koda's built-in coding knowledge: one guide per stack (checked against real installs and
//! builds), plus the database (Drizzle), Relay and preview guides. They're compiled in and read on demand with
//! read_guide, so the system prompt stays short.

use std::sync::OnceLock;

use serde_json::{json, Value};

use nomi_agent_design::for_code::{part_for_code, read_for_code, skills_for_code};
use nomi_llm::ToolDefinition;

const DESIGN_GUIDE: &str = "design";
const FROM_THE_LIBRARY: (&str, &str) = ("{{", "}}");

/// (topic, what it covers, content).
pub const GUIDES: &[(&str, &str, &str)] = &[
    ("sveltekit", "SvelteKit 3 + Svelte 5: full-stack apps (the default)", include_str!("../guides/sveltekit.md")),
    ("design", "How every project should look: taste, space and boxes, what never to do, how that is built in code, and what else is in the library (an approved design from Sora wins over it)", include_str!("../guides/design.md")),
    ("components", "Building the UI with shadcn-svelte (shadcn/ui in React): setup, theming from the design tokens, adding components without the CLI, and Sora's component names", include_str!("../guides/components.md")),
    ("database", "Drizzle with Postgres or SQLite, and how the preview runs them (projects not on Relay)", include_str!("../guides/database.md")),
    ("relay", "Nomi Relay: migrations with row-level security, the nomi-relay client, sign-in, files, live changes and hosted functions (projects on Relay)", include_str!("../guides/relay.md")),
    ("payments-id", "Getting paid in Indonesia (projects on Relay): QRIS with the business's own Midtrans account, test mode first, what to do when the payment message never comes, and a WhatsApp button with the order filled in", include_str!("../guides/payments-id.md")),
    ("staff-roles", "Owner and cashier or other staff (projects on Relay): who may see and change what, kept in the data rules and not only hidden on the screen", include_str!("../guides/staff-roles.md")),
    ("own-data", "Turning the menu photo, price list, Excel or CSV the person attached into the app's first real rows, and saying what couldn't be read", include_str!("../guides/own-data.md")),
    ("preview", "How Nomi runs the project in the browser, and what can't run there", include_str!("../guides/preview.md")),
    ("sandbox", "How it differs when the project runs in a sandbox on Nomi's servers", include_str!("../guides/sandbox.md")),
    ("react", "React 19 + Vite single-page apps", include_str!("../guides/react.md")),
    ("vue", "Vue 3 + Vite single-page apps", include_str!("../guides/vue.md")),
    ("astro", "Astro 7 content sites with Svelte islands", include_str!("../guides/astro.md")),
];

/// The guide for a project's stack, if it has one.
pub fn guide_for_stack(stack: &str) -> Option<&'static str> {
    match stack {
        "sveltekit" | "svelte" => Some("sveltekit"),
        "react" => Some("react"),
        "vue" => Some("vue"),
        "astro" => Some("astro"),
        _ => None,
    }
}

fn with_the_librarys_words(guide: &str) -> String {
    let lines = guide.lines().map(|line| {
        let part = line.strip_prefix(FROM_THE_LIBRARY.0).and_then(|line| line.strip_suffix(FROM_THE_LIBRARY.1));
        part.and_then(part_for_code).unwrap_or_else(|| line.to_string())
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn design_guide(own: &str) -> String {
    static GUIDE: OnceLock<String> = OnceLock::new();
    GUIDE.get_or_init(|| with_the_librarys_words(own)).clone()
}

pub fn read_guide_tool_definition() -> ToolDefinition {
    let library: Vec<&str> = skills_for_code().map(|skill| skill.name).collect();
    let topics: Vec<&str> = GUIDES.iter().map(|(topic, _, _)| *topic).chain(library.iter().copied()).collect();
    let listing = GUIDES.iter().map(|(topic, about, _)| format!("{topic}: {about}")).collect::<Vec<_>>().join("; ");
    ToolDefinition {
        name: "read_guide".to_string(),
        description: format!(
            "Read one of your coding guides: exact package versions, config files and conventions that are known to work in Nomi. Read the stack's guide before writing a project's first files, the design guide and (in SvelteKit or React) the components guide before writing any UI, and the database guide before adding a database. Guides: {listing}. The design library you share with Sora opens here too: {}. The design guide says when each of them helps; some hold more parts, opened with reference.",
            library.join(", ")
        ),
        input_schema: json!({
            "type": "object",
            "properties": {
                "topic": {"type": "string", "enum": topics},
                "reference": {"type": "string", "description": "Only for the design library: one part of that guide by its name, or search:<words> in taste-references"}
            },
            "required": ["topic"]
        }),
    }
}

pub fn read_guide(input: &Value) -> Result<String, String> {
    let topic = input.get("topic").and_then(|v| v.as_str()).ok_or("topic is required")?.trim().to_lowercase();
    if let Some((name, _, content)) = GUIDES.iter().find(|(name, _, _)| *name == topic) {
        return Ok(if *name == DESIGN_GUIDE { design_guide(content) } else { content.to_string() });
    }
    if skills_for_code().any(|skill| skill.name == topic) {
        return read_for_code(&topic, input.get("reference").and_then(Value::as_str));
    }
    let names: Vec<&str> = GUIDES.iter().map(|guide| guide.0).chain(skills_for_code().map(|skill| skill.name)).collect();
    Err(format!("no guide called {topic}; there are: {}", names.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stack_with_a_guide_points_at_a_real_one() {
        for stack in ["sveltekit", "svelte", "react", "vue", "astro"] {
            let topic = guide_for_stack(stack).unwrap();
            assert!(read_guide(&json!({ "topic": topic })).unwrap().len() > 500, "{stack}");
        }
        assert!(guide_for_stack("static").is_none());
        assert!(read_guide(&json!({ "topic": "cobol" })).is_err());
    }

    fn design_guide() -> String {
        read_guide(&json!({ "topic": "design" })).unwrap()
    }

    #[test]
    fn the_design_guide_holds_soras_own_taste_space_and_refuse_list() {
        let guide = design_guide();
        for part in ["sora-taste", "sora-craft/space-and-boxes", "sora-critique#2. The Refuse List"] {
            let words = part_for_code(part).unwrap();
            assert!(guide.contains(&words), "{part} is in it word for word");
        }
        assert!(!guide.contains("{{") && !guide.contains("}}"), "{guide}");
        assert!(guide.contains("@theme") && guide.contains("complete_task"));
        assert!(guide.len() < 20_000, "{} bytes is too much to read before every page", guide.len());
    }

    #[test]
    fn a_report_is_drawn_with_the_starters_own_bars() {
        let guide = design_guide();
        for wanted in ["#lib/components/ui/bars/index.ts", "TimeBars", "TopBars", "says:"] {
            assert!(guide.contains(wanted), "{wanted}");
        }
    }

    #[test]
    fn koda_has_no_styles_fonts_or_colours_of_his_own_to_fall_back_on() {
        let both = design_guide() + &read_guide(&json!({ "topic": "components" })).unwrap();
        for own in ["Swiss utility", "Soft tactile", "Bold graphic", "Fraunces", "Inter Tight", "oklch(98.5% 0.008 85)", "~8 distinct sections"] {
            assert!(!both.contains(own), "{own}");
        }
    }

    #[test]
    fn koda_opens_soras_library_with_his_own_tool() {
        let tool = read_guide_tool_definition();
        let topics: Vec<&str> = tool.input_schema["properties"]["topic"]["enum"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        let guide = design_guide();
        let library = &guide[guide.find("## The rest of the library").unwrap()..];
        for skill in skills_for_code() {
            assert!(topics.contains(&skill.name), "{} can't be asked for", skill.name);
            assert!(library.contains(&format!("`{}`", skill.name)), "the design guide says when to open {}", skill.name);
            assert_eq!(read_guide(&json!({ "topic": skill.name })), read_for_code(skill.name, None));
        }
        assert!(read_guide(&json!({ "topic": "sora-taste", "reference": "fonts" })).unwrap().contains("Bricolage Grotesque"));
        assert!(read_guide(&json!({ "topic": "taste-references", "reference": "search:warung kopi" })).unwrap().contains("taste-references"));
        let wrong = read_guide(&json!({ "topic": "cobol" })).unwrap_err();
        assert!(wrong.contains("sveltekit") && wrong.contains("sora-craft"), "{wrong}");
    }

    #[test]
    fn every_library_name_in_the_design_guide_can_be_opened() {
        let guide = design_guide();
        let library = &guide[guide.find("## The rest of the library").unwrap()..guide.find("## Before you call complete_task").unwrap()];
        for line in library.lines().filter(|line| line.starts_with("- `")) {
            let names: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
            let topic = names[0];
            for reference in &names[1..] {
                let asked = reference.replace("<kind of app and mood>", "kasir");
                read_guide(&json!({ "topic": topic, "reference": asked })).unwrap_or_else(|why| panic!("{line}: {why}"));
            }
        }
    }

    #[test]
    fn the_guides_say_how_a_box_keeps_its_space_in_code() {
        let guide = design_guide();
        let code = &guide[guide.find("## In code").unwrap()..];
        assert!(code.contains("`px-6`") && code.contains("overflow-y-auto") && code.contains("min-h-"), "{code}");
        let components = read_guide(&json!({ "topic": "components" })).unwrap();
        assert!(components.contains("Any box: panel, tile, empty state"), "{components}");
    }

    #[test]
    fn the_sandbox_guide_says_where_it_runs_and_keeps_the_browser_rules() {
        let guide = read_guide(&json!({ "topic": "sandbox" })).unwrap();
        assert!(guide.contains("sandbox on Nomi's servers"), "{guide}");
        assert!(guide.contains("doesn't need the project open"), "{guide}");
        assert!(guide.contains("still starting") && guide.contains("couldn't start"), "{guide}");
        assert!(guide.contains("back to the browser"), "the preview guide's rules still hold: {guide}");
        let preview = read_guide(&json!({ "topic": "preview" })).unwrap();
        assert!(preview.contains("sandbox guide"), "the preview guide points at it: {preview}");
    }

    #[test]
    fn the_components_guide_builds_with_shadcn_svelte_and_says_how_to_add_its_parts() {
        let guide = read_guide(&json!({ "topic": "components" })).unwrap();
        assert!(guide.contains("shadcn-svelte") && guide.contains("shadcn/ui"), "{guide}");
        assert!(guide.contains("npx shadcn-svelte@latest init") && guide.contains("npx shadcn-svelte@latest add"), "names the real CLI: {guide}");
        assert!(guide.contains("don't come back into the project"), "says why the CLI isn't used in Nomi: {guide}");
        assert!(guide.contains("https://shadcn-svelte.com/registry/") && guide.contains("write_files"), "and how to add components instead: {guide}");
        assert!(guide.contains("#lib/components/ui/button/index.ts") && guide.contains("#lib/utils.ts"), "with SvelteKit 3's #lib imports: {guide}");
        assert!(guide.contains("@theme inline") && guide.contains("--primary-foreground"), "themed from the design tokens: {guide}");
    }

    #[test]
    fn the_components_guide_maps_soras_component_names_and_keeps_off_rare_ui_and_beui() {
        let guide = read_guide(&json!({ "topic": "components" })).unwrap();
        assert!(guide.contains("<Area> / <Thing> / <State>") && guide.contains("data-design-id"), "{guide}");
        for name in ["Button", "Card", "Dialog", "Sheet", "Sonner", "Tabs", "Select", "Table", "Badge", "Avatar"] {
            assert!(guide.contains(name), "maps {name}: {guide}");
        }
        assert!(guide.contains("variant=\"outline\"") && guide.contains("destructive") && guide.contains("ghost"), "{guide}");
        assert!(guide.contains("rare-ui") && guide.contains("beUI") && guide.contains("Commons Clause"), "{guide}");
    }

    #[test]
    fn koda_is_told_to_read_the_components_guide_and_the_preview_guide_allows_it() {
        let tool = read_guide_tool_definition();
        assert!(tool.description.contains("the components guide before writing any UI"), "{}", tool.description);
        let preview = read_guide(&json!({ "topic": "preview" })).unwrap();
        assert!(!preview.contains("No other CSS frameworks or component kits"), "{preview}");
        assert!(preview.contains("components guide"), "{preview}");
    }

    #[test]
    fn the_design_guide_lets_an_approved_design_win_over_every_rule_including_its_refuse_list() {
        let guide = design_guide();
        let wins = guide.find("that design wins over every rule in this guide, the refuse list included").expect("says the approved design wins");
        assert!(guide.contains("The list counts only when there is no approved design"), "{guide}");
        assert!(wins < guide.find("## The refuse list").unwrap(), "said before the list: {guide}");
        let checklist = &guide[guide.find("## Before you call complete_task").unwrap()..];
        assert!(checklist.contains("approved design"), "the checklist doesn't undo it: {checklist}");
    }

    #[test]
    fn a_shop_finds_how_to_get_paid_who_may_do_what_and_what_to_do_with_its_own_list() {
        let tool = read_guide_tool_definition();
        let wanted = [
            ("payments-id", ["MIDTRANS_SANDBOX_KEY", "never comes", "wa.me", "You never switch it on yourself"]),
            ("staff-roles", ["staff_role()", "security_invoker", "never let the first", "`private` in `build_ready`"]),
            ("own-data", ["Never guess", "belum\nterbaca", "200 rows", "no owner column"]),
        ];
        for (topic, sayings) in wanted {
            assert!(tool.description.contains(topic), "{}", tool.description);
            let guide = read_guide(&json!({ "topic": topic })).unwrap();
            sayings.iter().for_each(|saying| assert!(guide.contains(saying), "{topic} says {saying}"));
        }
    }

    #[test]
    fn the_sveltekit_guide_teaches_version_3() {
        let guide = read_guide(&json!({ "topic": "sveltekit" })).unwrap();
        assert!(guide.contains("$app/env/private") && guide.contains("#lib/server/db/index.ts"));
    }
}
