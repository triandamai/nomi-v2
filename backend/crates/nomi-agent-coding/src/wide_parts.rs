use std::sync::LazyLock;

use futures_util::stream::{self, StreamExt};
use regex::Regex;
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_storage::ProjectStore;

use crate::files::{read_body, FileBody};

const ROOM_ON_A_PHONE: f64 = 358.0;
const PIXELS_IN_A_REM: f64 = 16.0;
const PIXELS_IN_A_STEP: f64 = 4.0;
const FILES_AT_ONCE: usize = 16;
const SCROLLS_OR_IS_NOT_ON_A_PHONE: [&str; 5] = ["overflow-", "hidden", "absolute", "fixed", "<Table"];

static WIDTH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:^|[\s"'`])((min-)?w-(?:\[(\d+(?:\.\d+)?)(rem|px)\]|(\d+)))(?:$|[\s"'`])"#).expect("a valid pattern"));

pub(crate) async fn in_app(conn: &mut PgConnection, storage: &ProjectStore, project_id: Uuid) -> Result<Vec<String>, sqlx::Error> {
    let paths: Vec<String> = sqlx::query_scalar(
        r"SELECT path FROM project_files WHERE project_id = $1 AND path ~ '^src/.*\.(svelte|tsx|jsx|vue)$' AND path NOT LIKE 'src/lib/components/ui/%' AND path NOT LIKE 'src/components/ui/%' ORDER BY path",
    )
    .bind(project_id)
    .fetch_all(conn)
    .await?;
    let read = stream::iter(paths).map(|path| async move {
        match read_body(storage, project_id, &path).await {
            Ok(Some(FileBody::Text(source))) => in_source(&path, &source),
            _ => Vec::new(),
        }
    });
    Ok(read.buffered(FILES_AT_ONCE).concat().await)
}

fn in_source(path: &str, source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let too_wide = lines.iter().enumerate().filter_map(|(at, line)| {
        let (class, pixels) = widest(line)?;
        (!fits_after_all(&lines, at)).then(|| {
            format!("{path} line {}: `{class}` is {pixels}px, wider than a phone, and nothing around it scrolls, so the page runs off the screen as soon as this shows. Let it shrink, or put it in a box with overflow-x-auto.", at + 1)
        })
    });
    too_wide.collect()
}

fn widest(line: &str) -> Option<(&str, f64)> {
    WIDTH.captures_iter(line).find_map(|found| {
        let number = |at: usize| found.get(at).and_then(|number| number.as_str().parse::<f64>().ok());
        let pixels = match found.get(4).map(|unit| unit.as_str()) {
            Some("rem") => number(3)? * PIXELS_IN_A_REM,
            Some(_) => number(3)?,
            None => number(5)? * PIXELS_IN_A_STEP,
        };
        let may_shrink = found.get(2).is_none() && line.contains("max-w-");
        (pixels > ROOM_ON_A_PHONE && !may_shrink).then(|| (found.get(1).expect("the whole class").as_str(), pixels))
    })
}

fn fits_after_all(lines: &[&str], at: usize) -> bool {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut inside = depth(lines[at]) + 1;
    lines[..=at].iter().rev().filter(|line| !matches!(line.trim(), "" | ">")).any(|line| {
        let around = depth(line) < inside || (depth(line) == inside && line.trim_start().starts_with("class="));
        inside = inside.min(depth(line));
        around && SCROLLS_OR_IS_NOT_ON_A_PHONE.iter().any(|word| line.contains(word))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(source: &str) -> usize {
        in_source("src/routes/+page.svelte", source).len()
    }

    #[test]
    fn a_part_wider_than_a_phone_is_named_unless_it_scrolls_shrinks_or_is_for_a_computer() {
        for wide in ["<div class=\"min-w-[30rem]\">", "<div class='w-[420px] p-4'>", "<ul class=\"flex w-96\">", "<div class=\"min-w-[30rem] max-w-full\">"] {
            assert_eq!(told(wide), 1, "{wide}");
        }
        for fine in [
            "<div class=\"w-full max-w-[60rem]\">",
            "<div class=\"w-[420px] max-w-full\">",
            "<div class=\"md:min-w-[30rem] w-64\">",
            "<div class=\"min-w-[20rem]\">",
            "<Table.Root class=\"min-w-[40rem]\">",
            "<aside class=\"hidden w-[26rem] lg:block\">",
        ] {
            assert_eq!(told(fine), 0, "{fine}");
        }
        assert_eq!(told("<div class=\"overflow-x-auto\">\n\t<div class=\"flex min-w-[30rem]\">\n"), 0, "its box scrolls");
        assert_eq!(told("<div\n\tclass=\"overflow-x-auto\"\n>\n\t<div class=\"flex min-w-[30rem]\">\n"), 0, "also when its tag takes three lines");
        assert_eq!(told("<div>\n\t<p class=\"overflow-hidden\">a</p>\n\t<div class=\"flex min-w-[30rem]\">\n"), 1, "a neighbour that scrolls doesn't help");
        assert_eq!(told("<div class=\"overflow-x-auto\">\n\t<p>a</p>\n</div>\n<div>\n\t<div class=\"min-w-[30rem]\">\n"), 1, "nor does an earlier box");
    }
}
