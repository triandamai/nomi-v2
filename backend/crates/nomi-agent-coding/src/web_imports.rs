use std::sync::LazyLock;

use regex::Regex;

static FROM_THE_WEB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^[ \t]*@import\s+(?:url\(\s*)?['"]?https?://[^\n]*;[ \t]*(?:\n|\z)"#).expect("a valid pattern"));

pub(crate) fn web_imports_first(path: &str, css: String) -> String {
    if !path.ends_with(".css") {
        return css;
    }
    let lines: String = FROM_THE_WEB.find_iter(&css).map(|line| format!("{}\n", line.as_str().trim())).collect();
    if lines.is_empty() || css.starts_with(&lines) {
        return css;
    }
    format!("{lines}{}", FROM_THE_WEB.replace_all(&css, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &str = "@import url('https://fonts.googleapis.com/css2?family=Manrope:wght@400;500&display=swap');";

    #[test]
    fn a_web_font_goes_above_the_lines_that_would_make_the_browser_ignore_it() {
        let css = format!("@import 'tailwindcss';\n@import 'tw-animate-css';\n{FONT}\n\n:root {{ --radius: 1rem; }}\n");
        let saved = web_imports_first("src/routes/layout.css", css);
        assert_eq!(saved, format!("{FONT}\n@import 'tailwindcss';\n@import 'tw-animate-css';\n\n:root {{ --radius: 1rem; }}\n"));
        assert_eq!(web_imports_first("src/routes/layout.css", saved.clone()), saved);
    }

    #[test]
    fn everything_else_is_left_as_written() {
        for (path, text) in [
            ("src/routes/layout.css", "@import 'tailwindcss';\n:root { color: red; }".to_string()),
            ("src/routes/layout.css", format!("{FONT}\n@import 'tailwindcss';\n")),
            ("src/routes/+page.svelte", format!("<p>hi</p>\n{FONT}\n")),
        ] {
            assert_eq!(web_imports_first(path, text.clone()), text);
        }
    }
}
