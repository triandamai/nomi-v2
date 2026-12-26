pub const BADGE_START: &str = "<!-- nomi:badge:start -->";
pub const BADGE_END: &str = "<!-- nomi:badge:end -->";
const BODY_ENDS: &str = "</body>";

pub(crate) fn kept(before: &str, after: String) -> String {
    let badge = before.find(BADGE_START).and_then(|start| Some(&before[start..start + before[start..].find(BADGE_END)? + BADGE_END.len()]));
    match (badge, after.rfind(BODY_ENDS)) {
        (Some(badge), Some(at)) if !after.contains(BADGE_START) => format!("{}{badge}\n{}", &after[..at], &after[at..]),
        _ => after,
    }
}
