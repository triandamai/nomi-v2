use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use nomi_i18n::Locale;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};

const SHORTEST_SECRET: usize = 8;
const LARGEST_FILE: usize = 2 * 1024 * 1024;
const STAYS_ON_THE_SERVER: &[&str] = &["server", "api", "functions", "migrations", "scripts", "tests", "test", "node_modules", "nomi", "drizzle", "docs", ".github"];
const NEVER_SERVED: &[&str] = &["dockerfile", "package.json", "package-lock.json", "readme.md", "agents.md", "claude.md"];

static KEY: LazyLock<Regex> = LazyLock::new(|| {
    let shapes = [
        r"\bsk-(?:ant|proj|or-v1|svcacct)-[A-Za-z0-9_-]{16,}",
        r"\bsk-[A-Za-z0-9]{32,}",
        r"\b(?:sk_live|sk_test|rk_live|whsec)_[A-Za-z0-9]{12,}",
        r"\b(?:SB-)?Mid-server-[A-Za-z0-9_-]{8,}",
        r"\bxnd_(?:production|development)_[A-Za-z0-9]{12,}",
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
        r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{30,}",
        r"\bgithub_pat_[A-Za-z0-9_]{30,}",
        r"\bxox[abprs]-[A-Za-z0-9-]{10,}",
        r"\bSG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{16,}",
        r"\bhf_[A-Za-z0-9]{30,}",
        r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    ];
    Regex::new(&shapes.join("|")).expect("key shapes")
});
static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\beyJ[A-Za-z0-9_-]{8,}\.(eyJ[A-Za-z0-9_-]{8,})\.[A-Za-z0-9_-]{8,}").expect("a signed token"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"\n]{8,})"|'([^'\n]{8,})'|`([^`\n]{8,})`|([A-Za-z0-9_\-./+~]{8,})"#).expect("words"));
static BARE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9_\-./+~]{8,}").expect("bare words"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leak {
    pub file: String,
    pub name: Option<String>,
}

impl Leak {
    pub fn for_person(&self, locale: Locale) -> String {
        match &self.name {
            Some(name) => locale.tf("publish_check.named_secret", &[("name", name)]),
            None => locale.t("publish_check.secret"),
        }
    }

    pub fn for_builder(&self) -> String {
        match &self.name {
            Some(name) => format!("{} holds the value of the secret {name}, and every visitor's browser receives that file", self.file),
            None => format!("{} holds a secret key, and every visitor's browser receives that file", self.file),
        }
    }
}

pub fn fingerprint(key: &[u8; 32], value: &str) -> String {
    hex::encode(Sha256::new().chain_update(key).chain_update(b"project-secret").chain_update(value.trim().as_bytes()).finalize())
}

pub fn worth_guarding(name: &str, value: &str) -> bool {
    let for_the_browser = name.contains("PUBLIC") || name.starts_with("VITE_") || name.ends_with("_ANON_KEY") || name.ends_with("_URL") || name.ends_with("CLIENT_ID");
    !for_the_browser && value.trim().len() >= SHORTEST_SECRET
}

fn reaches_a_browser(path: &str) -> bool {
    let path = path.to_lowercase();
    let (folders, file) = path.rsplit_once('/').unwrap_or(("", &path));
    let on_the_server = folders.split('/').any(|folder| STAYS_ON_THE_SERVER.contains(&folder)) || file.contains(".server.") || file.starts_with("+server.") || file.starts_with(".env");
    let for_building = NEVER_SERVED.contains(&file) || file.contains(".config.") || file.contains(".test.") || file.contains(".spec.");
    !on_the_server && !for_building
}

fn opens_everything(token: &str) -> bool {
    let claims = URL_SAFE_NO_PAD.decode(token).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    claims.and_then(|claims| claims["role"].as_str().map(|role| role == "service" || role == "service_role")).unwrap_or(false)
}

fn words(text: &str) -> HashSet<&str> {
    let whole = WORD.captures_iter(text).flat_map(|found| (1..=4).filter_map(move |at| found.get(at)));
    whole.chain(BARE_WORD.find_iter(text)).map(|word| word.as_str()).collect()
}

pub fn leaks(files: &[(String, Vec<u8>)], saved: &HashMap<String, String>, key: &[u8; 32]) -> Vec<Leak> {
    let served = files.iter().filter(|(path, bytes)| bytes.len() <= LARGEST_FILE && reaches_a_browser(path));
    let texts = served.filter_map(|(path, bytes)| Some((path, std::str::from_utf8(bytes).ok()?)));
    texts
        .filter_map(|(path, text)| {
            let named = (!saved.is_empty()).then(|| words(text).into_iter().find_map(|word| saved.get(&fingerprint(key, word)))).flatten();
            let known = || KEY.is_match(text) || TOKEN.captures_iter(text).any(|token| opens_everything(&token[1]));
            (named.is_some() || known()).then(|| Leak { file: path.clone(), name: named.cloned() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];

    fn found(path: &str, text: &str) -> Vec<Leak> {
        let saved = HashMap::from([(fingerprint(&KEY, "kopi senja 12345"), "SMTP_PASSWORD".to_string()), (fingerprint(&KEY, "a1b2c3d4e5f6"), "KASIR_KEY".to_string())]);
        leaks(&[(path.to_string(), text.as_bytes().to_vec())], &saved, &KEY)
    }

    fn token(role: &str) -> String {
        let part = |json: &str| URL_SAFE_NO_PAD.encode(json);
        format!("{}.{}.c2lnbmF0dXJl", part(r#"{"alg":"HS256"}"#), part(&format!(r#"{{"role":"{role}","iss":"relay"}}"#)))
    }

    #[test]
    fn a_saved_secret_is_known_by_name_wherever_it_hides() {
        for text in ["const p = 'kopi senja 12345';", "fetch(`https://x.test/pay?key=a1b2c3d4e5f6&v=1`)", "headers: { authorization: \"Bearer a1b2c3d4e5f6\" }"] {
            let leaks = found("src/lib/pay.ts", text);
            assert_eq!(leaks.len(), 1, "{text}");
            assert!(leaks[0].name.is_some(), "{text}");
        }
    }

    #[test]
    fn a_known_kind_of_key_is_found_without_being_saved() {
        for key in ["SB-Mid-server-AbCdEfGh12345678", "xnd_development_abcDEF1234567890", &format!("sk_live_{}", "a1".repeat(12)), "-----BEGIN RSA PRIVATE KEY-----", &token("service")] {
            assert_eq!(found("static/app.js", &format!("const k = \"{key}\"")), [Leak { file: "static/app.js".into(), name: None }], "{key}");
        }
    }

    #[test]
    fn what_a_browser_may_have_is_left_alone() {
        for fine in ["SB-Mid-client-AbCdEfGh12345678", "xnd_public_development_abcDEF123456", "pk_live_a1b2c3d4e5f6a7b8", "AIzaSyA1234567890abcdefghijklmnopqrstuv", "sk-loading-placeholder-for-the-long-list", &token("anon")] {
            assert_eq!(found("src/lib/pay.ts", &format!("const k = \"{fine}\"")), [], "{fine}");
        }
        for path in ["src/routes/pay/+server.ts", "src/lib/server/pay.ts", "src/routes/+page.server.ts", "nomi/functions/pay.ts", "vite.config.ts", "README.md"] {
            assert_eq!(found(path, "const k = 'a1b2c3d4e5f6'"), [], "{path}");
        }
        assert!(!worth_guarding("PUBLIC_NOMI_KEY", "a1b2c3d4e5f6") && !worth_guarding("NOMI_ANON_KEY", "a1b2c3d4e5f6") && !worth_guarding("PIN", "1234") && worth_guarding("NOMI_SERVICE_KEY", "a1b2c3d4e5f6"));
    }
}
