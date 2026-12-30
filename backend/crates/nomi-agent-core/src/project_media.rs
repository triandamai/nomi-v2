use std::collections::HashSet;

use sqlx::PgConnection;
use uuid::Uuid;

const DEFAULT_MAX_PROMPT_ITEMS: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMediaEntry {
    pub id: Uuid,
    pub folder: String,
    pub name: String,
    pub category: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub public_url: String,
}

impl ProjectMediaEntry {
    pub fn display_path(&self) -> String {
        if self.folder.trim().is_empty() {
            self.name.clone()
        } else {
            format!("{}/{}", self.folder.trim().trim_matches('/'), self.name)
        }
    }
}

pub fn format_size(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 B".to_string();
    }
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

fn env_trimmed(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn origin_of(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return None;
    }
    Some(parsed.origin().ascii_serialization())
}

pub fn public_app_url() -> Option<String> {
    env_trimmed("APP_URL")
        .map(|url| url.trim_end_matches('/').to_string())
        .filter(|url| origin_of(url).is_some())
        .or_else(|| env_trimmed("GOOGLE_REDIRECT_URI").as_deref().and_then(origin_of))
}

pub fn resolve_public_url(raw: &str, app_url: Option<&str>) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    let Some(base) = app_url.map(|u| u.trim().trim_end_matches('/')).filter(|u| !u.is_empty()) else {
        return trimmed.to_string();
    };
    if trimmed.starts_with('/') {
        format!("{base}{trimmed}")
    } else {
        format!("{base}/{trimmed}")
    }
}

pub fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub async fn load_for_project(
    conn: &mut PgConnection,
    project_id: Uuid,
    folder: Option<&str>,
    query: Option<&str>,
    limit: i64,
) -> Vec<ProjectMediaEntry> {
    let fetch_limit = if folder.is_some() || query.is_some() {
        limit.max(200).min(500)
    } else {
        limit.clamp(1, 500)
    };
    let rows: Vec<(Uuid, String, String, String, String, i64, Option<String>)> = match sqlx::query_as(
        "SELECT id, folder, name, category, content_type, size_bytes, public_url \
         FROM project_media_files \
         WHERE project_id = $1 AND NOT is_folder \
         ORDER BY created_at DESC \
         LIMIT $2",
    )
    .bind(project_id)
    .bind(fetch_limit)
    .fetch_all(&mut *conn)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return Vec::new(),
    };

    let app_url = public_app_url();
    let folder_filter = folder.map(|f| f.trim().trim_matches('/').to_ascii_lowercase()).filter(|f| !f.is_empty());
    let query_filter = query.map(|q| q.trim().to_ascii_lowercase()).filter(|q| !q.is_empty());

    let mut out = Vec::new();
    for (id, row_folder, name, category, content_type, size_bytes, raw_url) in rows {
        if let Some(ref f) = folder_filter {
            let clean = row_folder.trim().trim_matches('/').to_ascii_lowercase();
            if clean != *f && !clean.starts_with(&format!("{f}/")) {
                continue;
            }
        }
        let path_for_match = if row_folder.trim().is_empty() {
            name.clone()
        } else {
            format!("{}/{}", row_folder.trim().trim_matches('/'), name)
        };
        if let Some(ref q) = query_filter {
            if !path_for_match.to_ascii_lowercase().contains(q) && !content_type.to_ascii_lowercase().contains(q) {
                continue;
            }
        }
        let fallback_url = format!("/hooks/sites/{project_id}/media/{id}/{}", percent_encode_segment(&name));
        let chosen = raw_url.as_deref().filter(|u| !u.trim().is_empty()).unwrap_or(&fallback_url);
        let public_url = resolve_public_url(chosen, app_url.as_deref());
        out.push(ProjectMediaEntry {
            id,
            folder: row_folder,
            name,
            category,
            content_type,
            size_bytes,
            public_url,
        });
        if out.len() >= limit.max(1) as usize {
            break;
        }
    }
    out
}

fn match_score(entry: &ProjectMediaEntry, lower_query: &str, tokens: &HashSet<String>) -> usize {
    if lower_query.is_empty() {
        return 0;
    }
    let name_lower = entry.name.to_ascii_lowercase();
    let path_lower = entry.display_path().to_ascii_lowercase();
    let mut score = 0usize;
    if lower_query.contains(&name_lower) {
        score += 20;
    }
    if lower_query.contains(&path_lower) {
        score += 30;
    }
    let stem = name_lower.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name_lower);
    if stem.len() >= 3 && lower_query.contains(stem) {
        score += 10;
    }
    for tok in path_lower.split(|c: char| !c.is_alphanumeric()) {
        if tok.len() >= 3 && tokens.contains(tok) {
            score += 4;
        }
    }
    score
}

pub fn format_prompt_section(
    entries: &[ProjectMediaEntry],
    query_text: &str,
    max_items: usize,
) -> Option<String> {
    if entries.is_empty() {
        return None;
    }
    let cap = if max_items == 0 { DEFAULT_MAX_PROMPT_ITEMS } else { max_items };
    let lower_query = query_text.to_ascii_lowercase();
    let tokens: HashSet<String> = lower_query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 3)
        .map(str::to_string)
        .collect();

    let mut ranked: Vec<(usize, usize, &ProjectMediaEntry)> = entries
        .iter()
        .enumerate()
        .map(|(idx, entry)| (match_score(entry, &lower_query, &tokens), idx, entry))
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut out = String::from(
        "## Uploaded Files & Media (Files & Media tab)\n\
         Use these exact public URLs directly when the user asks to add, display, or embed an uploaded file \
         (for videos use `<video src=\"URL\" autoplay muted loop playsinline>` or with `controls`; for images use `<img src=\"URL\" alt=\"...\">`). \
         Call `list_project_media` to search all uploaded files or filter by folder/name.\n",
    );
    for (_, _, entry) in ranked.iter().take(cap) {
        out.push_str(&format!(
            "- `{}` ({}, {}, {}) — {}\n",
            entry.display_path(),
            entry.category,
            entry.content_type,
            format_size(entry.size_bytes),
            entry.public_url
        ));
    }
    if entries.len() > cap {
        out.push_str(&format!(
            "…and {} more (call `list_project_media` to list or filter them)\n",
            entries.len() - cap
        ));
    }
    Some(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, folder: &str, category: &str, content_type: &str, size_bytes: i64, url: &str) -> ProjectMediaEntry {
        ProjectMediaEntry {
            id: Uuid::new_v4(),
            folder: folder.to_string(),
            name: name.to_string(),
            category: category.to_string(),
            content_type: content_type.to_string(),
            size_bytes,
            public_url: url.to_string(),
        }
    }

    #[test]
    fn resolves_relative_and_absolute_public_urls() {
        assert_eq!(
            resolve_public_url("/hooks/sites/p/media/m/hero.mp4", Some("https://app.nomi.build/")),
            "https://app.nomi.build/hooks/sites/p/media/m/hero.mp4"
        );
        assert_eq!(
            resolve_public_url("https://cdn.example.com/hero.mp4", Some("https://app.nomi.build")),
            "https://cdn.example.com/hero.mp4"
        );
        assert_eq!(
            resolve_public_url("/hooks/sites/p/media/m/hero.mp4", None),
            "/hooks/sites/p/media/m/hero.mp4"
        );
    }

    #[test]
    fn formats_prompt_section_and_prioritizes_query_matches() {
        assert!(format_prompt_section(&[], "add file xxx.mp4", 5).is_none());

        let mut entries = Vec::new();
        for i in 0..5 {
            entries.push(entry(
                &format!("photo-{i}.png"),
                "",
                "image",
                "image/png",
                2048,
                &format!("https://app.nomi.build/hooks/sites/p/media/m{i}/photo-{i}.png"),
            ));
        }
        entries.push(entry(
            "xxx.mp4",
            "banners",
            "media",
            "video/mp4",
            3_145_728,
            "https://app.nomi.build/hooks/sites/p/media/m-vid/xxx.mp4",
        ));

        let section = format_prompt_section(&entries, "add file xxx.mp4 into banner", 3).expect("section");
        assert!(section.contains("Uploaded Files & Media"), "{section}");
        assert!(section.contains("banners/xxx.mp4"), "{section}");
        assert!(section.contains("video/mp4"), "{section}");
        assert!(section.contains("https://app.nomi.build/hooks/sites/p/media/m-vid/xxx.mp4"), "{section}");
        assert!(section.contains("<video"), "{section}");
        assert!(section.contains("<img"), "{section}");
        assert!(section.contains("list_project_media"), "{section}");
    }
}
