use serde::Deserialize;

const SCRIPT: &str = include_str!("code_check.mjs");
const FOUND: &str = "WRONG ";

#[derive(Deserialize)]
struct Mistake {
    file: String,
    line: Option<u32>,
    says: String,
}

pub fn command() -> Vec<String> {
    ["node", "--input-type=module", "-e", SCRIPT].map(String::from).to_vec()
}

pub fn mistakes(printed: &str) -> Vec<String> {
    let found = printed.lines().filter_map(|line| serde_json::from_str::<Mistake>(line.strip_prefix(FOUND)?).ok());
    found
        .map(|Mistake { file, line, says }| match line {
            Some(line) => format!("{file} line {line}: {says}"),
            None => format!("{file}: {says}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_wrong_in_the_code_is_said_with_its_place() {
        let printed = "(node:12) ExperimentalWarning: something\n\
            WRONG {\"file\":\"src/lib/checkout-dialog.svelte\",\"line\":47,\"says\":\"You are referencing `globalThis.onsubmit`. Did you forget to declare a variable with that name?\"}\n\
            WRONG {\"file\":\"src/routes/+page.svelte\",\"says\":\"Unexpected end of input\"}\n\
            WRONG not json\n";
        assert_eq!(
            mistakes(printed),
            ["src/lib/checkout-dialog.svelte line 47: You are referencing `globalThis.onsubmit`. Did you forget to declare a variable with that name?", "src/routes/+page.svelte: Unexpected end of input"]
        );
        assert!(mistakes("").is_empty());
    }
}
