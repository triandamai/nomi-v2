use std::sync::LazyLock;

use regex::Regex;

static LOADS_CSS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^[ \t]*import\s+['"]([^'"]+\.(?:css|scss|sass|less))['"];?[ \t]*$"#).expect("a valid pattern"));
static SCRIPT_STARTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<script(?:\s[^>]*)?>\n?").expect("a valid pattern"));
const WITH_A_SCRIPT: [&str; 2] = [".svelte", ".vue"];
const ALL_SCRIPT: [&str; 6] = [".ts", ".tsx", ".js", ".jsx", ".mts", ".mjs"];

pub(crate) struct DesignLine<'a> {
    line: &'a str,
    pub loads: &'a str,
}

pub(crate) fn lost<'a>(before: &'a str, after: &str) -> Option<DesignLine<'a>> {
    if LOADS_CSS.is_match(after) {
        return None;
    }
    let found = LOADS_CSS.captures(before)?;
    Some(DesignLine { line: found.get(0)?.as_str(), loads: found.get(1)?.as_str() })
}

impl DesignLine<'_> {
    pub fn put_back(&self, path: &str, after: String) -> String {
        let line = self.line;
        if ALL_SCRIPT.iter().any(|ending| path.ends_with(ending)) {
            return format!("{line}\n{after}");
        }
        if !WITH_A_SCRIPT.iter().any(|ending| path.ends_with(ending)) {
            return after;
        }
        match SCRIPT_STARTS.find(&after) {
            Some(script) => format!("{}{line}\n{}", &after[..script.end()], &after[script.end()..]),
            None => format!("<script>\n{line}\n</script>\n\n{after}"),
        }
    }
}

pub(crate) fn file_it_loads(from: &str, loads: &str) -> Option<String> {
    if !loads.starts_with('.') {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in loads.split('/') {
        match part {
            "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}
