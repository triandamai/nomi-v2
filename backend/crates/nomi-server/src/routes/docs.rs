use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::routes::deploy::{internal, ApiError};
use crate::routes::support::or_query;

const MOST: i64 = 300;
const EXCERPT_CHARS: usize = 160;

#[derive(Deserialize)]
pub struct Asked {
    lang: Option<String>,
    q: Option<String>,
}

fn language(asked: &Asked) -> &'static str {
    if asked.lang.as_deref() == Some("id") {
        "id"
    } else {
        "en"
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    slug: String,
    title: String,
    section: String,
    language: String,
    body: String,
    updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct Listed {
    slug: String,
    title: String,
    section: String,
    language: String,
    excerpt: String,
}

#[derive(Serialize)]
pub struct Page {
    slug: String,
    title: String,
    section: String,
    language: String,
    body: String,
    updated_at: DateTime<Utc>,
}

fn excerpt(body: &str) -> String {
    let line = body.lines().map(str::trim).find(|line| line.starts_with(char::is_alphanumeric)).unwrap_or_default();
    let plain: String = line.chars().filter(|c| !matches!(c, '*' | '`' | '_')).collect();
    if plain.chars().count() <= EXCERPT_CHARS {
        return plain;
    }
    format!("{}…", plain.chars().take(EXCERPT_CHARS).collect::<String>().trim_end())
}

pub async fn list(State(state): State<AppState>, Query(asked): Query<Asked>) -> Result<Json<Vec<Listed>>, ApiError> {
    let searched = asked.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let words = searched.and_then(or_query);
    if searched.is_some() && words.is_none() {
        return Ok(Json(vec![]));
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT slug, title, section, language, body, updated_at FROM ( \
             SELECT DISTINCT ON (slug) *, CASE WHEN $2::text IS NULL THEN 0 ELSE ts_rank(search, to_tsquery('simple', $2)) END AS rank \
             FROM kb_articles WHERE published AND in_docs ORDER BY slug, (language = $1) DESC \
         ) a WHERE $2::text IS NULL OR a.search @@ to_tsquery('simple', $2) \
         ORDER BY a.rank DESC, a.section, a.title LIMIT $3",
    )
    .bind(language(&asked))
    .bind(words)
    .bind(MOST)
    .fetch_all(&state.pool)
    .await
    .map_err(internal("failed to load the documentation"))?;
    Ok(Json(
        rows.into_iter()
            .map(|row| Listed { excerpt: excerpt(&row.body), slug: row.slug, title: row.title, section: row.section, language: row.language })
            .collect(),
    ))
}

pub async fn read(State(state): State<AppState>, Path(slug): Path<String>, Query(asked): Query<Asked>) -> Result<Json<Page>, ApiError> {
    let row: Option<Row> = sqlx::query_as(
        "SELECT slug, title, section, language, body, updated_at FROM kb_articles \
         WHERE published AND in_docs AND slug = $1 ORDER BY (language = $2) DESC LIMIT 1",
    )
    .bind(slug)
    .bind(language(&asked))
    .fetch_optional(&state.pool)
    .await
    .map_err(internal("failed to load the article"))?;
    let row = row.ok_or((StatusCode::NOT_FOUND, "article not found".to_string()))?;
    Ok(Json(Page { slug: row.slug, title: row.title, section: row.section, language: row.language, body: row.body, updated_at: row.updated_at }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_excerpt_is_the_first_sentence_line_without_its_marks() {
        assert_eq!(excerpt("# Title\n\n- list\n\nPress **Publish** in `Deploy`."), "Press Publish in Deploy.");
        assert_eq!(excerpt("# Only a title"), "");
        assert_eq!(excerpt(&"a".repeat(200)).chars().count(), EXCERPT_CHARS + 1);
    }
}
