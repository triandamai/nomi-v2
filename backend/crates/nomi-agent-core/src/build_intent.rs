//! Whether a message asks for an app, website or the like to be built: the router sends those to
//! Rena in a project chat, and Rena only brings her app-building playbook to them.

/// Words that ask for something to be made (English and Indonesian).
const MAKE: &[&str] = &[
    "build", "create", "make", "develop", "code", "program", "design", "prototype", "start", "set up", "setup", "generate",
    "bikin", "bikinin", "buat", "buatkan", "buatin", "membuat", "membangun", "bangun", "kembangkan", "rancang",
];

/// Things that are built as a project.
const THINGS: &[&str] = &[
    "app", "apps", "application", "web app", "webapp", "website", "web site", "site", "landing page", "web page", "webpage",
    "homepage", "portfolio", "dashboard", "game", "chrome extension", "extension", "browser extension", "chatbot", "bot",
    "api", "backend", "frontend", "saas", "online store", "online shop", "e-commerce", "ecommerce", "blog", "calculator",
    "todo list", "to-do list", "tracker", "aplikasi", "situs", "halaman web", "laman", "toko online", "permainan",
];

/// Mentions that make it a Google Workspace request instead ("create a Google Doc").
const WORKSPACE: &[&str] = &["google doc", "google sheet", "google slide", "gmail", "google calendar", "google drive", "spreadsheet", "google form"];

/// Whether `phrase` appears in `text` as whole words.
fn has_phrase(text: &str, phrase: &str) -> bool {
    let mut from = 0;
    while let Some(at) = text[from..].find(phrase) {
        let start = from + at;
        let end = start + phrase.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric) {
            return true;
        }
        from = end;
    }
    false
}

/// Whether the message asks for an app, website or the like to be built.
pub fn wants_to_build(text: &str) -> bool {
    let text = text.to_lowercase();
    if WORKSPACE.iter().any(|w| text.contains(w)) {
        return false;
    }
    MAKE.iter().any(|w| has_phrase(&text, w)) && THINGS.iter().any(|w| has_phrase(&text, w))
}

const PLAN_WORDS: &[&str] = &["plan", "rencana", "rencananya", "plannya"];
const MAKE_A_PLAN: &[&str] = &[
    "make", "write", "draft", "create", "give", "show", "buat", "buatkan", "buatin", "bikin", "bikinin", "bikinkan", "susun", "siapkan", "tulis", "kasih",
];
const BEFORE_A_PLAN: &[&str] = &["a", "the", "me", "us", "my", "sebuah", "aku", "saya", "kami", "kita"];
const TO_PLAN: &[&str] = &["plan", "rencanakan", "rencanain", "direncanakan", "direncanain"];
const WHAT_TO_PLAN: &[&str] = &["it", "this", "that", "everything", "ini", "itu", "semuanya"];
const ASKS_TO_PLAN: &[&str] = &["s", "lets", "please", "to", "you", "we", "and", "but", "just", "ayo", "yuk", "tolong", "coba"];
const FIRST: &[&str] = &["first", "dulu", "dahulu"];

pub fn wants_plan(text: &str) -> bool {
    let text = text.to_lowercase();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).collect();
    let is = |at: usize, list: &[&str]| words.get(at).is_some_and(|word| list.contains(word));
    (0..words.len()).filter(|at| is(*at, FIRST) && *at > 0).any(|first| {
        let made = is(first - 1, PLAN_WORDS) && {
            let filler = (0..first - 1).rev().take_while(|at| is(*at, BEFORE_A_PLAN)).count();
            first >= 2 + filler && is(first - 2 - filler, MAKE_A_PLAN)
        };
        let thing = usize::from(is(first - 1, WHAT_TO_PLAN));
        let planned = first > thing && is(first - 1 - thing, TO_PLAN) && {
            let at = first - 1 - thing;
            words[at] != "plan" || thing == 1 || at == 0 || is(at - 1, ASKS_TO_PLAN)
        };
        made || planned || first == 1 && words.len() <= 3 && is(0, PLAN_WORDS)
    })
}

/// Asks to put a project live (English and Indonesian): what the Publish suggestion and button send,
/// and how people say it. Not questions about a publish ("why did the publish fail?").
const PUBLISH: &[&str] = &[
    "publish it", "publish this", "publish now", "publish the app", "publish my app", "publish again", "republish",
    "deploy it", "deploy this", "deploy now", "deploy the app", "deploy my app", "deploy again", "redeploy", "go live",
    "make it live", "update the live app", "terbitkan", "publikasikan", "rilis", "tolong publish", "tolong deploy",
];

/// Whether the message asks for the project to be published (or the live app updated): only Rena
/// and Koda can, so the router hands it to Rena whoever was talking.
pub fn wants_to_publish(text: &str) -> bool {
    let text = text.trim().trim_end_matches(['.', '!']).to_lowercase();
    matches!(text.as_str(), "publish" | "deploy") || PUBLISH.iter().any(|p| has_phrase(&text, p))
}

/// UI surface terms indicating a prompt describes a visual interface to design.
const DESIGN_SURFACES: &[&str] = &[
    "landing", "homepage", "dashboard", "web app", "webapp", "mobile app", "aplikasi",
    "halaman", "pos", "kasir", "saas", "storefront", "checkout", "portal", "website",
];

/// Style, aesthetic, or vertical domain signals that make a design prompt concrete enough
/// to skip discovery and jump straight into visual direction exploration.
const DESIGN_STYLE_OR_DOMAIN: &[&str] = &[
    "editorial", "minimal", "dark", "light", "warm", "swiss", "modern", "clean", "luxury",
    "bento", "kopi", "coffee", "cafe", "klinik", "clinic", "fintech", "wallet", "hotel",
    "bakery", "roti", "resto", "restaurant", "dental", "invoice", "analytics", "crm",
];

/// Non-UI engineering markers that require Rena's planning even when a domain keyword appears.
const NON_UI_REQUEST: &[&str] = &[
    "cli", "command line", "command-line", "script", "scraper", "bot", "chatbot",
    "cron", "daemon", "webhook", "microservice", "rest api", "graphql", "grpc",
    "api server", "database schema", "migration", "backend",
];

/// True when the prompt provides enough screen-type and style/domain detail for Sora to jump
/// straight into `generate_visual_directions` without waiting for Rena's discovery plan.
pub fn is_specific_design_prompt(text: &str) -> bool {
    if text.split_whitespace().count() < 7 {
        return false;
    }
    let lower = text.to_lowercase();
    if NON_UI_REQUEST.iter().any(|t| has_phrase(&lower, t)) {
        return false;
    }
    let has_surface = DESIGN_SURFACES.iter().any(|t| if *t == "pos" { has_phrase(&lower, t) } else { lower.contains(t) });
    let has_style_or_domain = DESIGN_STYLE_OR_DOMAIN.iter().any(|t| lower.contains(t));
    has_surface && has_style_or_domain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asking_for_a_plan_first() {
        for text in [
            "Buat rencana dulu", "bikin aplikasi kasir, tapi buatin rencananya dulu ya", "Rencana dulu ya", "rencanakan dulu sebelum dibangun", "Rencanain ini dulu dong",
            "Make a plan first", "Build a booking site, but write me a plan first.", "Let's plan first", "Can you plan this first?", "plan first",
        ] {
            assert!(wants_plan(text), "{text}");
        }
        for text in [
            "Bikin aplikasi rencana belajar buat anakku", "Buat aplikasi rencana belajar dulu", "Rencana dulu itu sudah lama, sekarang ganti", "Tambah halaman rencana keuangan",
            "Put the yearly plan first", "Bangun sesuai rencana", "Build it as planned", "Ada rencana apa hari ini?", "dulu aku punya toko",
        ] {
            assert!(!wants_plan(text), "{text}");
        }
    }

    #[test]
    fn publish_requests() {
        for text in ["Publish it", "publish", "Deploy!", "please go live", "Update the live app", "tolong publish ya", "terbitkan aplikasinya"] {
            assert!(wants_to_publish(text), "{text}");
        }
        for text in ["why did the publish fail?", "is it published?", "the website is down", "check the deploy logs"] {
            assert!(!wants_to_publish(text), "{text}");
        }
    }

    #[test]
    fn whole_words_only() {
        assert!(!has_phrase("happy", "app"));
        assert!(!has_phrase("websites are fun", "website"));
        assert!(has_phrase("a web app.", "web app"));
    }

    #[test]
    fn specific_design_prompts_require_length_surface_style_and_ui_intent() {
        for text in [
            "Bikin landing page kopi specialty gaya warm editorial untuk brand Kopi Teduh",
            "Design a clean minimal fintech wallet dashboard with dark mode option",
            "Build a modern dental clinic website with warm minimal photography layout",
            "bikinin aplikasi kasir POS modern untuk kedai kopi lokal",
        ] {
            assert!(is_specific_design_prompt(text), "expected specific design prompt: {text}");
        }
        for text in [
            "Help me build an app",
            "Design something cool",
            "Create a web app to track my habits",
            "bikinin aplikasi kasir dong",
            "Write a CLI script to export clean invoice analytics for my SaaS",
            "Build a backend REST API service for our modern hotel bookings",
            "Create a telegram bot for our minimal coffee shop orders",
            "Build a postgres repository layer for our modern bakery brand",
            "Write a Python scraper script for a luxury hotel website",
        ] {
            assert!(!is_specific_design_prompt(text), "expected non-fast-track prompt: {text}");
        }
    }
}
