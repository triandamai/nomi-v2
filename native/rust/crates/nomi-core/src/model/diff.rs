use serde::{Deserialize, Serialize};

const MAX_DIFF_CELLS: usize = 160_000;
const MAX_DIFF_LINES: usize = 400;
const MAX_STATS_CELLS: usize = 4_000_000;
const CONTEXT_LINES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: u32,
    pub new_start: u32,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DiffStats {
    pub added: u32,
    pub removed: u32,
}

/// Computes added/removed line counts between `previous` and `current`.
pub fn diff_stats(previous: &str, current: &str) -> DiffStats {
    if previous == current {
        return DiffStats::default();
    }
    let old_lines: Vec<&str> = split_lines(previous);
    let new_lines: Vec<&str> = split_lines(current);
    if old_lines.len().saturating_mul(new_lines.len()) > MAX_STATS_CELLS {
        return DiffStats {
            added: new_lines.len().saturating_sub(old_lines.len()) as u32,
            removed: old_lines.len().saturating_sub(new_lines.len()) as u32,
        };
    }
    let lcs = lcs_len(&old_lines, &new_lines);
    DiffStats {
        added: (new_lines.len() - lcs) as u32,
        removed: (old_lines.len() - lcs) as u32,
    }
}

/// Computes unified diff hunks with 3 lines of context, bounded for large files.
pub fn file_hunks(previous: Option<&str>, current: Option<&str>) -> Vec<DiffHunk> {
    let old_lines: Vec<&str> = previous.map(split_lines).unwrap_or_default();
    let new_lines: Vec<&str> = current.map(split_lines).unwrap_or_default();
    if old_lines.is_empty() && new_lines.is_empty() {
        return Vec::new();
    }
    if old_lines.len() > MAX_DIFF_LINES
        || new_lines.len() > MAX_DIFF_LINES
        || old_lines.len().saturating_mul(new_lines.len()) > MAX_DIFF_CELLS
    {
        let mut lines = Vec::new();
        for (i, text) in old_lines.iter().take(MAX_DIFF_LINES).enumerate() {
            lines.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some((i + 1) as u32),
                new_line: None,
                text: (*text).to_owned(),
            });
        }
        for (i, text) in new_lines.iter().take(MAX_DIFF_LINES).enumerate() {
            lines.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some((i + 1) as u32),
                text: (*text).to_owned(),
            });
        }
        return vec![DiffHunk {
            old_start: 1,
            new_start: 1,
            lines,
        }];
    }

    let raw = compute_diff(&old_lines, &new_lines);
    group_hunks(&raw)
}

fn split_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else {
        text.lines().collect()
    }
}

fn lcs_len(a: &[&str], b: &[&str]) -> usize {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut prev = vec![0usize; short.len() + 1];
    let mut curr = vec![0usize; short.len() + 1];
    for lb in long {
        for (j, sa) in short.iter().enumerate() {
            curr[j + 1] = if lb == sa {
                prev[j] + 1
            } else {
                prev[j + 1].max(curr[j])
            };
        }
        std::mem::swap(&mut prev, &mut curr);
        curr.fill(0);
    }
    prev[short.len()]
}

fn compute_diff(old_lines: &[&str], new_lines: &[&str]) -> Vec<DiffLine> {
    let n = old_lines.len();
    let m = new_lines.len();
    let cols = m + 1;
    let mut dp = vec![0u32; (n + 1) * cols];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i * cols + j] = if old_lines[i] == new_lines[j] {
                dp[(i + 1) * cols + (j + 1)] + 1
            } else {
                dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
            };
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if old_lines[i] == new_lines[j] {
            out.push(DiffLine {
                kind: DiffLineKind::Context,
                old_line: Some((i + 1) as u32),
                new_line: Some((j + 1) as u32),
                text: old_lines[i].to_owned(),
            });
            i += 1;
            j += 1;
        } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
            out.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some((i + 1) as u32),
                new_line: None,
                text: old_lines[i].to_owned(),
            });
            i += 1;
        } else {
            out.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some((j + 1) as u32),
                text: new_lines[j].to_owned(),
            });
            j += 1;
        }
    }
    while i < n {
        out.push(DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some((i + 1) as u32),
            new_line: None,
            text: old_lines[i].to_owned(),
        });
        i += 1;
    }
    while j < m {
        out.push(DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some((j + 1) as u32),
            text: new_lines[j].to_owned(),
        });
        j += 1;
    }
    out
}

fn group_hunks(lines: &[DiffLine]) -> Vec<DiffHunk> {
    let changed: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind != DiffLineKind::Context)
        .map(|(idx, _)| idx)
        .collect();
    if changed.is_empty() {
        return Vec::new();
    }

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for idx in changed {
        let start = idx.saturating_sub(CONTEXT_LINES);
        let end = (idx + CONTEXT_LINES + 1).min(lines.len());
        if let Some(last) = ranges.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        ranges.push((start, end));
    }

    ranges
        .into_iter()
        .map(|(start, end)| {
            let slice = lines[start..end].to_vec();
            let old_start = slice.iter().find_map(|l| l.old_line).unwrap_or(1);
            let new_start = slice.iter().find_map(|l| l.new_line).unwrap_or(1);
            DiffHunk {
                old_start,
                new_start,
                lines: slice,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_stats_and_hunks() {
        let old = "a\nb\nc\nd";
        let new = "a\nB\nc\nd\ne";
        let stats = diff_stats(old, new);
        assert_eq!(
            stats,
            DiffStats {
                added: 2,
                removed: 1
            }
        );
        let hunks = file_hunks(Some(old), Some(new));
        assert_eq!(hunks.len(), 1);
        assert!(hunks[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Added && l.text == "B"));
        assert!(hunks[0]
            .lines
            .iter()
            .any(|l| l.kind == DiffLineKind::Removed && l.text == "b"));
    }
}
