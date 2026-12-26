use std::collections::{BTreeMap, HashMap, HashSet};

use crate::scaffolds::ScaffoldFile;

const PARTS_FOLDER: &str = "src/lib/components/ui/";
const EVERY_PART_HAS: [&str; 5] = ["ref", "class", "children", "type", "disabled"];
const SCREEN_SIZES: [&str; 3] = ["sm:", "md:", "lg:"];
const SAYS_NOTHING_ABOUT_SPACE: [&str; 6] = ["outline-none", "transition", "animate", "peer", "select-none", "cursor-"];
const PLACED_FOR_YOU: [&str; 2] = ["Overlay", "Portal"];

pub fn list(starter: &[ScaffoldFile], project: &HashMap<&str, i32>) -> String {
    let mut parts: BTreeMap<&str, Vec<&ScaffoldFile>> = BTreeMap::new();
    for file in starter {
        if let Some((part, _)) = in_a_part(&file.path) {
            parts.entry(part).or_default().push(file);
        }
    }
    if parts.is_empty() {
        return String::new();
    }
    let mut lines: BTreeMap<&str, String> = project.keys().filter_map(|path| in_a_part(path)).map(|(part, _)| (part, String::new())).collect();
    for (part, files) in &parts {
        let as_the_starter_has_it = files.iter().all(|file| project.get(file.path.as_str()) == Some(&(file.content.len() as i32)));
        if as_the_starter_has_it {
            lines.insert(part, described(files));
        }
    }
    lines
        .into_iter()
        .map(|(part, said)| match said.is_empty() {
            true => format!("- {part}: not as the starter has it, open it before you use it\n"),
            false => format!("- {part}: {said}\n"),
        })
        .collect()
}

fn in_a_part(path: &str) -> Option<(&str, &str)> {
    path.strip_prefix(PARTS_FOLDER)?.split_once('/')
}

fn described(files: &[&ScaffoldFile]) -> String {
    let exports = files.iter().find(|file| file.path.ends_with("/index.ts")).map(|file| exported(&file.content)).unwrap_or_default();
    let mut named = HashSet::new();
    let mut said = Vec::new();
    for file in files.iter().filter(|file| file.path.ends_with(".svelte")) {
        let own_name = component_name(&file.path);
        let Some(name) = exports.iter().find(|name| **name == own_name).or_else(|| exports.first().filter(|_| exports.len() == 1)) else { continue };
        named.insert(*name);
        if !PLACED_FOR_YOU.iter().any(|placed| name.ends_with(placed)) {
            said.push(one_component(name, &file.content));
        }
    }
    said.sort_by_key(|line| exports.iter().position(|name| line.split(' ').next() == Some(name)));
    let others: Vec<&str> = exports.iter().copied().filter(|name| !named.contains(name) && !PLACED_FOR_YOU.iter().any(|placed| name.ends_with(placed))).collect();
    if !others.is_empty() {
        said.push(format!("also {}", others.join(", ")));
    }
    said.join("; ")
}

fn component_name(path: &str) -> String {
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".svelte");
    stem.split('-').map(|word| word[..1].to_uppercase() + &word[1..]).collect()
}

fn exported(index: &str) -> Vec<&str> {
    let Some((_, inside)) = index.split_once("export {") else { return Vec::new() };
    let items: Vec<&str> = inside.split('}').next().unwrap_or_default().split(',').map(str::trim).filter(|item| !item.is_empty() && !item.starts_with("type ")).collect();
    let renamed: HashSet<&str> = items.iter().filter_map(|item| item.split_once(" as ").map(|(original, _)| original)).collect();
    items.iter().filter_map(|item| item.split_once(" as ").map(|(_, name)| name).or_else(|| (!renamed.contains(item)).then_some(*item))).collect()
}

fn one_component(name: &str, source: &str) -> String {
    let choices = choices(source);
    let classes = first_text_after(source, "base:").or_else(|| first_text_after(source, "cn(")).map(own_space).filter(|classes| !classes.is_empty());
    let settings: Vec<String> = own_props(source).into_iter().filter(|prop| !choices.iter().any(|(group, _)| prop.split([' ', ':']).any(|word| word == *group))).collect();
    let mut said = name.to_string();
    if let Some(classes) = classes {
        said.push_str(&format!(" [{classes}]"));
    }
    let options: Vec<String> = choices.into_iter().map(|(group, options)| format!("{group}: {}", options.join("|"))).chain(settings).collect();
    if !options.is_empty() {
        said.push_str(&format!(" ({})", options.join(", ")));
    }
    said
}

fn own_props(source: &str) -> Vec<String> {
    let Some(inside) = source.split_once("let {").and_then(|(_, rest)| rest.split_once('}')).map(|(inside, _)| inside) else { return Vec::new() };
    inside
        .split(',')
        .map(str::trim)
        .filter(|prop| !prop.is_empty() && !prop.starts_with("..."))
        .filter_map(|prop| {
            let name = prop.split([':', ' ']).next()?;
            if EVERY_PART_HAS.contains(&name) {
                return None;
            }
            Some(match prop.split_once(" = ") {
                Some((_, start)) if start.starts_with("$bindable") => format!("bind:{name}"),
                Some((_, "undefined")) | None => name.to_string(),
                Some((_, start)) => format!("{name} = {start}"),
            })
        })
        .collect()
}

fn choices(source: &str) -> Vec<(&str, Vec<String>)> {
    let Some((_, inside)) = source.split_once("variants: {") else { return Vec::new() };
    let mut groups: Vec<(&str, Vec<String>)> = Vec::new();
    let mut in_a_group = false;
    for line in inside.lines().map(str::trim) {
        if let Some(group) = line.strip_suffix(": {") {
            groups.push((group, Vec::new()));
            in_a_group = true;
        } else if line.starts_with('}') {
            if !in_a_group {
                break;
            }
            in_a_group = false;
        } else if let (Some((choice, _)), Some((group, options))) = (line.split_once(':'), groups.last_mut()) {
            let space = first_text_after(line, ":").map(own_space).unwrap_or_default();
            options.push(if *group == "size" { format!("{choice} ({space})") } else { choice.to_string() });
        }
    }
    groups
}

fn first_text_after<'a>(source: &'a str, mark: &str) -> Option<&'a str> {
    let rest = source.split_once(mark)?.1.trim_start();
    let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    rest[1..].split_once(quote).map(|(text, _)| text)
}

fn own_space(classes: &str) -> String {
    classes
        .split_whitespace()
        .filter(|class| !class.contains(':') || SCREEN_SIZES.iter().any(|size| class.starts_with(size)))
        .filter(|class| !SAYS_NOTHING_ABOUT_SPACE.iter().any(|word| class.starts_with(word)))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffolds::default_scaffold;

    fn starter() -> Vec<ScaffoldFile> {
        default_scaffold("sveltekit").unwrap().files
    }

    fn sizes(files: &[ScaffoldFile]) -> HashMap<&str, i32> {
        files.iter().map(|file| (file.path.as_str(), file.content.len() as i32)).collect()
    }

    fn line_of<'a>(list: &'a str, part: &str) -> &'a str {
        list.lines().find(|line| line.starts_with(&format!("- {part}: "))).unwrap_or_else(|| panic!("no {part} in\n{list}"))
    }

    #[test]
    fn every_part_of_every_starter_is_named_with_what_it_exports() {
        for stack in ["sveltekit", crate::scaffolds::SVELTEKIT_RELAY_STACK] {
            let files = default_scaffold(stack).unwrap().files;
            let said = list(&files, &sizes(&files));
            let folders: std::collections::BTreeSet<&str> = files.iter().filter_map(|file| file.path.strip_prefix(PARTS_FOLDER)?.split_once('/').map(|(folder, _)| folder)).collect();
            assert!(folders.len() >= 17, "{stack}: {folders:?}");
            for folder in folders {
                line_of(&said, folder);
            }
            for name in ["Button", "buttonVariants", "CardFooter", "DialogDescription", "DropdownMenuItem", "SheetContent", "SelectTrigger", "TabsList", "TableCell", "Toaster", "Textarea"] {
                assert!(said.contains(name), "{stack}: {name}");
            }
        }
    }

    #[test]
    fn a_part_comes_with_its_choices_and_its_own_settings() {
        let files = starter();
        let said = list(&files, &sizes(&files));
        let button = line_of(&said, "button");
        assert!(button.contains("variant: default|destructive|outline|secondary|ghost|link"), "{button}");
        assert!(button.contains("size: default (h-9 px-4 py-2)|sm (h-8 gap-1.5 rounded-md px-3)|lg (h-10 rounded-md px-6)|icon (size-9)"), "{button}");
        assert!(line_of(&said, "sheet").contains("side: top|bottom|left|right"), "{}", line_of(&said, "sheet"));
        assert!(line_of(&said, "dialog").contains("showCloseButton = true"), "{}", line_of(&said, "dialog"));
        assert!(line_of(&said, "switch").contains("bind:checked"), "{}", line_of(&said, "switch"));
        assert!(line_of(&said, "input").contains("bind:value"), "{}", line_of(&said, "input"));
    }

    #[test]
    fn a_chart_is_ready_in_every_starter_that_has_parts() {
        for stack in ["sveltekit", crate::scaffolds::SVELTEKIT_RELAY_STACK] {
            let files = default_scaffold(stack).unwrap().files;
            let said = list(&files, &sizes(&files));
            let bars = line_of(&said, "bars");
            assert!(bars.contains("TimeBars") && bars.contains("TopBars") && bars.contains("(bars, label)"), "{stack}: {bars}");
        }
    }

    #[test]
    fn a_part_comes_with_the_space_it_already_has() {
        let files = starter();
        let said = list(&files, &sizes(&files));
        assert!(line_of(&said, "card").contains("Card [flex flex-col gap-4 rounded-xl border bg-card py-4 text-card-foreground shadow-xs]"), "{}", line_of(&said, "card"));
        assert!(line_of(&said, "dialog").contains("p-6"), "{}", line_of(&said, "dialog"));
        for state in ["focus-visible:", "disabled:", "data-[", "aria-", "dark:", "hover:", "animate-", "outline-none"] {
            assert!(!said.contains(state), "{state} only makes it longer:\n{said}");
        }
    }

    #[test]
    fn a_part_changed_in_the_project_is_to_be_opened_first() {
        let files = starter();
        let mut project = sizes(&files);
        project.insert("src/lib/components/ui/card/card.svelte", 12);
        project.remove("src/lib/components/ui/table/table-row.svelte");
        project.insert("src/lib/components/ui/popover/index.ts", 40);
        let said = list(&files, &project);
        for part in ["card", "table", "popover"] {
            assert_eq!(line_of(&said, part), format!("- {part}: not as the starter has it, open it before you use it"));
        }
        assert!(line_of(&said, "button").contains("buttonVariants"));
    }

    #[test]
    fn the_list_is_short() {
        let files = starter();
        let said = list(&files, &sizes(&files));
        assert!(said.len() < 7_000, "{} characters go with every step\n{said}", said.len());
    }

    #[test]
    fn a_starter_without_parts_has_no_list() {
        let files = default_scaffold("vue").unwrap().files;
        assert_eq!(list(&files, &sizes(&files)), "");
    }
}
