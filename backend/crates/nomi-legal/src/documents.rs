//! The legal documents as Admin › Legal edits them. A document (`slug`, e.g. `privasi`) has
//! versions; each version has its text in Indonesian (binding, required) and English (a
//! translation, optional). A draft can be edited and deleted. Publishing freezes it: a published
//! version is what people were shown and agreed to, so it never changes and is never deleted (a
//! withdrawn document keeps its versions). A version published as `material` asks everyone to
//! accept the document again; the first version published always counts as material.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::Document;

/// The language of a text: Indonesian is binding, English a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Id,
    En,
}

impl Lang {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "id" => Some(Self::Id),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }
}

/// A version's text in one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub title: String,
    #[serde(default)]
    pub summary: String,
    pub body_md: String,
}

/// A document as created or changed: its address, its place in lists, and the consent key it's
/// accepted under (`terms`, `privacy`), if people accept it.
#[derive(Debug, Clone, Deserialize)]
pub struct DocumentInput {
    pub slug: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub consent_key: Option<String>,
}

/// A version as written in Admin: its number, when it takes effect, whether it asks everyone to
/// accept again, and its texts.
#[derive(Debug, Clone, Deserialize)]
pub struct VersionInput {
    pub version: String,
    #[serde(default)]
    pub effective_at: Option<NaiveDate>,
    #[serde(default)]
    pub material: bool,
    pub id: Text,
    #[serde(default)]
    pub en: Option<Text>,
}

/// One version as Admin sees it.
#[derive(Debug, Clone, Serialize)]
pub struct VersionView {
    pub version: String,
    /// `draft` or `published`.
    pub status: String,
    pub effective_at: Option<NaiveDate>,
    pub material: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    /// By language: `id`, and `en` when there is one.
    pub texts: BTreeMap<String, Text>,
}

/// A document with every version, newest first.
#[derive(Debug, Clone, Serialize)]
pub struct AdminDocument {
    pub slug: String,
    pub sort: i32,
    pub consent_key: Option<String>,
    /// Withdrawn: no longer public, its published versions kept.
    pub deleted: bool,
    pub versions: Vec<VersionView>,
}

/// A row of Admin › Legal's list.
#[derive(Debug, Clone, Serialize)]
pub struct AdminListItem {
    pub slug: String,
    pub sort: i32,
    pub consent_key: Option<String>,
    pub deleted: bool,
    /// The Indonesian title of the newest version.
    pub title: Option<String>,
    /// The version the public reads, if any is published.
    pub current_version: Option<String>,
    /// The newest draft, if there is one.
    pub draft_version: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// A published document in the public list.
#[derive(Debug, Clone, Serialize)]
pub struct PublicListItem {
    pub slug: String,
    pub version: String,
    pub effective_at: Option<NaiveDate>,
    pub published_at: Option<DateTime<Utc>>,
    pub consent_key: Option<String>,
    pub titles: BTreeMap<String, String>,
    pub summaries: BTreeMap<String, String>,
}

/// One published version in a document's history.
#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub version: String,
    pub effective_at: Option<NaiveDate>,
    pub published_at: Option<DateTime<Utc>>,
    pub material: bool,
}

/// A published version as the public reads it.
#[derive(Debug, Clone, Serialize)]
pub struct PublicDocument {
    pub slug: String,
    /// The language actually served: Indonesian when there's no English text.
    pub lang: String,
    pub version: String,
    pub title: String,
    pub summary: String,
    pub body_md: String,
    pub effective_at: Option<NaiveDate>,
    pub published_at: Option<DateTime<Utc>>,
    pub consent_key: Option<String>,
    /// Every published version, newest first.
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug)]
pub enum EditError {
    NotFound,
    /// Already exists, or not allowed in its state (a published version).
    Conflict(&'static str),
    Invalid(&'static str),
    Db(sqlx::Error),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "not found"),
            Self::Conflict(why) | Self::Invalid(why) => write!(f, "{why}"),
            Self::Db(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for EditError {}

impl From<sqlx::Error> for EditError {
    fn from(e: sqlx::Error) -> Self {
        match &e {
            sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => Self::Conflict("that already exists"),
            _ => Self::Db(e),
        }
    }
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.len() <= 64 && !slug.starts_with('-') && !slug.ends_with('-') && !slug.contains("--") && slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_version(version: &str) -> bool {
    !version.is_empty() && version.len() <= 16 && version.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn check_document(input: &DocumentInput) -> Result<(), EditError> {
    if !valid_slug(&input.slug) {
        return Err(EditError::Invalid("the address is lowercase letters, numbers and dashes"));
    }
    if input.consent_key.as_deref().is_some_and(|k| !valid_slug(k)) {
        return Err(EditError::Invalid("the consent key is lowercase letters, numbers and dashes"));
    }
    Ok(())
}

fn check_text(text: &Text) -> Result<(), EditError> {
    if text.title.trim().is_empty() || text.body_md.trim().is_empty() {
        return Err(EditError::Invalid("each text needs a title and a body"));
    }
    Ok(())
}

async fn document_exists(pool: &PgPool, slug: &str) -> Result<bool, EditError> {
    Ok(sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM legal_documents WHERE slug = $1)").bind(slug).fetch_one(pool).await?)
}

/// Adds a document (no versions yet).
pub async fn create_document(pool: &PgPool, input: &DocumentInput) -> Result<(), EditError> {
    check_document(input)?;
    sqlx::query("INSERT INTO legal_documents (slug, sort, consent_key) VALUES ($1, $2, $3)")
        .bind(&input.slug)
        .bind(input.sort)
        .bind(&input.consent_key)
        .execute(pool)
        .await
        .map_err(|e| match EditError::from(e) {
            EditError::Conflict(_) => EditError::Conflict("a document with that address or consent key already exists"),
            other => other,
        })?;
    Ok(())
}

/// Changes a document's place and consent key (its address stays).
pub async fn update_document(pool: &PgPool, slug: &str, input: &DocumentInput) -> Result<(), EditError> {
    check_document(&DocumentInput { slug: slug.to_string(), ..input.clone() })?;
    let changed = sqlx::query("UPDATE legal_documents SET sort = $2, consent_key = $3 WHERE slug = $1")
        .bind(slug)
        .bind(input.sort)
        .bind(&input.consent_key)
        .execute(pool)
        .await?
        .rows_affected();
    if changed == 0 {
        return Err(EditError::NotFound);
    }
    Ok(())
}

/// Removes a document never published; withdraws one that was (no longer public, versions kept).
pub async fn delete_document(pool: &PgPool, slug: &str) -> Result<(), EditError> {
    if !document_exists(pool, slug).await? {
        return Err(EditError::NotFound);
    }
    let published: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM legal_document_versions WHERE slug = $1 AND status = 'published')").bind(slug).fetch_one(pool).await?;
    if published {
        sqlx::query("UPDATE legal_documents SET deleted_at = COALESCE(deleted_at, now()) WHERE slug = $1").bind(slug).execute(pool).await?;
    } else {
        sqlx::query("DELETE FROM legal_documents WHERE slug = $1").bind(slug).execute(pool).await?;
    }
    Ok(())
}

type VersionRow = (String, String, String, String, String, Option<NaiveDate>, bool, String, Option<DateTime<Utc>>, DateTime<Utc>);

/// Every version of `slug`, newest first, with their texts by language.
async fn versions_of(pool: &PgPool, slug: &str) -> Result<Vec<VersionView>, EditError> {
    let rows: Vec<VersionRow> = sqlx::query_as(
        "SELECT version, lang, title, summary, body_md, effective_at, material, status, published_at, updated_at \
         FROM legal_document_versions WHERE slug = $1 ORDER BY created_at DESC, version DESC, lang",
    )
    .bind(slug)
    .fetch_all(pool)
    .await?;
    let mut versions: Vec<VersionView> = Vec::new();
    for (version, lang, title, summary, body_md, effective_at, material, status, published_at, updated_at) in rows {
        let text = Text { title, summary, body_md };
        if let Some(existing) = versions.iter_mut().find(|v| v.version == version) {
            existing.texts.insert(lang, text);
            existing.updated_at = existing.updated_at.max(updated_at);
            continue;
        }
        versions.push(VersionView { version, status, effective_at, material, published_at, updated_at, texts: BTreeMap::from([(lang, text)]) });
    }
    Ok(versions)
}

/// One document with all its versions, for Admin.
pub async fn get_admin(pool: &PgPool, slug: &str) -> Result<AdminDocument, EditError> {
    let row: Option<(i32, Option<String>, Option<DateTime<Utc>>)> =
        sqlx::query_as("SELECT sort, consent_key, deleted_at FROM legal_documents WHERE slug = $1").bind(slug).fetch_optional(pool).await?;
    let (sort, consent_key, deleted_at) = row.ok_or(EditError::NotFound)?;
    Ok(AdminDocument { slug: slug.to_string(), sort, consent_key, deleted: deleted_at.is_some(), versions: versions_of(pool, slug).await? })
}

/// Every document, in order, for Admin's list.
pub async fn list_admin(pool: &PgPool) -> Result<Vec<AdminListItem>, EditError> {
    let rows: Vec<(String, i32, Option<String>, Option<DateTime<Utc>>, Option<String>, Option<String>, Option<String>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT d.slug, d.sort, d.consent_key, d.deleted_at, \
           (SELECT v.title FROM legal_document_versions v WHERE v.slug = d.slug AND v.lang = 'id' ORDER BY v.created_at DESC LIMIT 1), \
           (SELECT v.version FROM legal_document_versions v WHERE v.slug = d.slug AND v.lang = 'id' AND v.status = 'published' ORDER BY v.published_at DESC LIMIT 1), \
           (SELECT v.version FROM legal_document_versions v WHERE v.slug = d.slug AND v.lang = 'id' AND v.status = 'draft' ORDER BY v.created_at DESC LIMIT 1), \
           (SELECT max(v.updated_at) FROM legal_document_versions v WHERE v.slug = d.slug) \
         FROM legal_documents d ORDER BY d.sort, d.slug",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(slug, sort, consent_key, deleted_at, title, current_version, draft_version, updated_at)| AdminListItem {
            slug,
            sort,
            consent_key,
            deleted: deleted_at.is_some(),
            title,
            current_version,
            draft_version,
            updated_at,
        })
        .collect())
}

async fn write_text(conn: &mut PgConnection, slug: &str, input: &VersionInput, version: &str, lang: Lang, text: &Text, by: Uuid) -> Result<(), EditError> {
    sqlx::query(
        "INSERT INTO legal_document_versions (slug, version, lang, title, summary, body_md, effective_at, material, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         ON CONFLICT (slug, version, lang) DO UPDATE SET title = $4, summary = $5, body_md = $6, effective_at = $7, material = $8, updated_by = $9, updated_at = now()",
    )
    .bind(slug)
    .bind(version)
    .bind(lang.as_str())
    .bind(text.title.trim())
    .bind(text.summary.trim())
    .bind(&text.body_md)
    .bind(input.effective_at)
    .bind(input.material)
    .bind(by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The status of `slug` at `version` (None when it has no such version).
async fn version_status(pool: &PgPool, slug: &str, version: &str) -> Result<Option<String>, EditError> {
    Ok(sqlx::query_scalar("SELECT status FROM legal_document_versions WHERE slug = $1 AND version = $2 AND lang = 'id'").bind(slug).bind(version).fetch_optional(pool).await?)
}

/// Starts a new draft version.
pub async fn create_version(pool: &PgPool, slug: &str, input: &VersionInput, by: Uuid) -> Result<(), EditError> {
    if !document_exists(pool, slug).await? {
        return Err(EditError::NotFound);
    }
    if !valid_version(&input.version) {
        return Err(EditError::Invalid("a version is numbers and dots, like 1.0 or 2.1"));
    }
    check_text(&input.id)?;
    if let Some(en) = &input.en {
        check_text(en)?;
    }
    if version_status(pool, slug, &input.version).await?.is_some() {
        return Err(EditError::Conflict("that version already exists"));
    }
    let mut tx = pool.begin().await?;
    write_text(&mut tx, slug, input, &input.version, Lang::Id, &input.id, by).await?;
    if let Some(en) = &input.en {
        write_text(&mut tx, slug, input, &input.version, Lang::En, en, by).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Changes a draft (its number stays `version`). No English text removes the translation.
pub async fn update_version(pool: &PgPool, slug: &str, version: &str, input: &VersionInput, by: Uuid) -> Result<(), EditError> {
    match version_status(pool, slug, version).await?.as_deref() {
        None => return Err(EditError::NotFound),
        Some("published") => return Err(EditError::Conflict("a published version can't change: start a new version")),
        Some(_) => {}
    }
    check_text(&input.id)?;
    if let Some(en) = &input.en {
        check_text(en)?;
    }
    let mut tx = pool.begin().await?;
    write_text(&mut tx, slug, input, version, Lang::Id, &input.id, by).await?;
    match &input.en {
        Some(en) => write_text(&mut tx, slug, input, version, Lang::En, en, by).await?,
        None => {
            sqlx::query("DELETE FROM legal_document_versions WHERE slug = $1 AND version = $2 AND lang = 'en'").bind(slug).bind(version).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Publishes a draft in every language it has. The first version a document publishes is what
/// people accept, so it counts as material whatever it says.
pub async fn publish_version(pool: &PgPool, slug: &str, version: &str, by: Uuid) -> Result<(), EditError> {
    match version_status(pool, slug, version).await?.as_deref() {
        None => return Err(EditError::NotFound),
        Some("published") => return Err(EditError::Conflict("that version is already published")),
        Some(_) => {}
    }
    let mut tx = pool.begin().await?;
    let first: bool = sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM legal_document_versions WHERE slug = $1 AND status = 'published')").bind(slug).fetch_one(&mut *tx).await?;
    sqlx::query(
        "UPDATE legal_document_versions SET status = 'published', published_at = now(), published_by = $3, material = material OR $4 \
         WHERE slug = $1 AND version = $2",
    )
    .bind(slug)
    .bind(version)
    .bind(by)
    .bind(first)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Deletes a draft. A published version stays.
pub async fn delete_version(pool: &PgPool, slug: &str, version: &str) -> Result<(), EditError> {
    match version_status(pool, slug, version).await?.as_deref() {
        None => Err(EditError::NotFound),
        Some("published") => Err(EditError::Conflict("a published version can't be deleted")),
        Some(_) => {
            sqlx::query("DELETE FROM legal_document_versions WHERE slug = $1 AND version = $2").bind(slug).bind(version).execute(pool).await?;
            Ok(())
        }
    }
}

/// Every published document (not withdrawn) at its newest published version.
pub async fn list_public(pool: &PgPool) -> Result<Vec<PublicListItem>, EditError> {
    let rows: Vec<(String, Option<String>, String, String, String, String, Option<NaiveDate>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "WITH latest AS ( \
           SELECT DISTINCT ON (v.slug) v.slug, v.version FROM legal_document_versions v \
           JOIN legal_documents d ON d.slug = v.slug AND d.deleted_at IS NULL \
           WHERE v.status = 'published' AND v.lang = 'id' ORDER BY v.slug, v.published_at DESC) \
         SELECT v.slug, d.consent_key, v.version, v.lang, v.title, v.summary, v.effective_at, v.published_at \
         FROM latest l JOIN legal_document_versions v ON v.slug = l.slug AND v.version = l.version \
         JOIN legal_documents d ON d.slug = v.slug ORDER BY d.sort, d.slug, v.lang DESC",
    )
    .fetch_all(pool)
    .await?;
    let mut items: Vec<PublicListItem> = Vec::new();
    for (slug, consent_key, version, lang, title, summary, effective_at, published_at) in rows {
        let item = match items.iter_mut().find(|i| i.slug == slug) {
            Some(item) => item,
            None => {
                items.push(PublicListItem { slug, version, effective_at, published_at, consent_key, titles: BTreeMap::new(), summaries: BTreeMap::new() });
                items.last_mut().expect("just pushed")
            }
        };
        if lang == "id" {
            item.effective_at = effective_at;
            item.published_at = published_at;
        }
        item.titles.insert(lang.clone(), title);
        item.summaries.insert(lang, summary);
    }
    Ok(items)
}

/// A published version of `slug` in `lang` (Indonesian when there's no English): `version`, or
/// the newest one.
pub async fn get_public(pool: &PgPool, slug: &str, lang: Lang, version: Option<&str>) -> Result<PublicDocument, EditError> {
    let consent_key: Option<Option<String>> = sqlx::query_scalar("SELECT consent_key FROM legal_documents WHERE slug = $1 AND deleted_at IS NULL").bind(slug).fetch_optional(pool).await?;
    let consent_key = consent_key.ok_or(EditError::NotFound)?;
    let history: Vec<(String, Option<NaiveDate>, Option<DateTime<Utc>>, bool)> = sqlx::query_as(
        "SELECT version, effective_at, published_at, material FROM legal_document_versions \
         WHERE slug = $1 AND status = 'published' AND lang = 'id' ORDER BY published_at DESC",
    )
    .bind(slug)
    .fetch_all(pool)
    .await?;
    let chosen = match version {
        Some(v) => history.iter().find(|h| h.0 == v),
        None => history.first(),
    }
    .ok_or(EditError::NotFound)?
    .0
    .clone();
    let row: Option<(String, String, String, String, Option<NaiveDate>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT lang, title, summary, body_md, effective_at, published_at FROM legal_document_versions \
         WHERE slug = $1 AND version = $2 AND lang IN ($3, 'id') ORDER BY (lang = $3) DESC LIMIT 1",
    )
    .bind(slug)
    .bind(&chosen)
    .bind(lang.as_str())
    .fetch_optional(pool)
    .await?;
    let (served, title, summary, body_md, effective_at, published_at) = row.ok_or(EditError::NotFound)?;
    Ok(PublicDocument {
        slug: slug.to_string(),
        lang: served,
        version: chosen,
        title,
        summary,
        body_md,
        effective_at,
        published_at,
        consent_key,
        history: history.into_iter().map(|(version, effective_at, published_at, material)| HistoryEntry { version, effective_at, published_at, material }).collect(),
    })
}

/// The documents people accept, each at its newest material published version, in list order.
pub async fn consent_documents(conn: &mut PgConnection) -> Result<Vec<Document>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT consent_key, version FROM ( \
           SELECT DISTINCT ON (d.slug) d.slug, d.sort, d.consent_key, v.version FROM legal_documents d \
           JOIN legal_document_versions v ON v.slug = d.slug AND v.status = 'published' AND v.material AND v.lang = 'id' \
           WHERE d.consent_key IS NOT NULL AND d.deleted_at IS NULL ORDER BY d.slug, v.published_at DESC) current \
         ORDER BY sort, slug",
    )
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|(document, version)| Document { document, version }).collect())
}

/// The first drafts, written before Admin › Legal existed: (slug, consent key, Indonesian, English).
const SEED: &[(&str, Option<&str>, &str, &str)] = &[
    ("privasi", Some("privacy"), include_str!("../seed/privasi/id.md"), include_str!("../seed/privasi/en.md")),
    ("ketentuan", Some("terms"), include_str!("../seed/ketentuan/id.md"), include_str!("../seed/ketentuan/en.md")),
    ("penggunaan", None, include_str!("../seed/penggunaan/id.md"), include_str!("../seed/penggunaan/en.md")),
    ("pembayaran", None, include_str!("../seed/pembayaran/id.md"), include_str!("../seed/pembayaran/en.md")),
    ("cookie", None, include_str!("../seed/cookie/id.md"), include_str!("../seed/cookie/en.md")),
    ("ai", None, include_str!("../seed/ai/id.md"), include_str!("../seed/ai/en.md")),
    ("sub-pemroses", None, include_str!("../seed/sub-pemroses/id.md"), include_str!("../seed/sub-pemroses/en.md")),
    ("laporan", None, include_str!("../seed/laporan/id.md"), include_str!("../seed/laporan/en.md")),
    ("penyelenggara", None, include_str!("../seed/penyelenggara/id.md"), include_str!("../seed/penyelenggara/en.md")),
];

/// A seed file's front matter (`key: "value"` lines between `---`) and body.
fn front_matter(file: &str) -> (BTreeMap<String, String>, String) {
    let mut fields = BTreeMap::new();
    let Some(rest) = file.strip_prefix("---\n") else { return (fields, file.to_string()) };
    let Some((head, body)) = rest.split_once("\n---\n") else { return (fields, file.to_string()) };
    for line in head.lines() {
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim().to_string(), value.trim().trim_matches('"').to_string());
        }
    }
    (fields, body.trim_start().to_string())
}

fn seed_text(file: &str) -> (Text, String, Option<NaiveDate>) {
    let (fields, body_md) = front_matter(file);
    let field = |key: &str| fields.get(key).cloned().unwrap_or_default();
    let effective = NaiveDate::parse_from_str(&field("effective"), "%Y-%m-%d").ok();
    let version = Some(field("version")).filter(|v| valid_version(v)).unwrap_or_else(|| "1.0".to_string());
    (Text { title: field("title"), summary: field("summary"), body_md }, version, effective)
}

/// Writes the first drafts once, as drafts, when there are no documents yet: nothing is public
/// until someone publishes it in Admin › Legal.
pub async fn seed(pool: &PgPool) -> Result<(), EditError> {
    let any: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM legal_documents)").fetch_one(pool).await?;
    if any {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for (sort, (slug, consent_key, id, en)) in SEED.iter().enumerate() {
        sqlx::query("INSERT INTO legal_documents (slug, sort, consent_key) VALUES ($1, $2, $3)").bind(slug).bind(sort as i32 + 1).bind(consent_key).execute(&mut *tx).await?;
        let (id_text, version, effective_at) = seed_text(id);
        let (en_text, _, _) = seed_text(en);
        let input = VersionInput { version: version.clone(), effective_at, material: true, id: id_text.clone(), en: Some(en_text.clone()) };
        write_text(&mut tx, slug, &input, &version, Lang::Id, &id_text, Uuid::nil()).await?;
        write_text(&mut tx, slug, &input, &version, Lang::En, &en_text, Uuid::nil()).await?;
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_versions_have_a_plain_shape() {
        assert!(valid_slug("sub-pemroses") && valid_slug("ai"));
        for bad in ["", "Sub", "a b", "-a", "a-", "a--b", "a_b"] {
            assert!(!valid_slug(bad), "{bad}");
        }
        assert!(valid_version("1.0") && valid_version("2") && valid_version("10.2.3"));
        for bad in ["", "v1", "1.", ".1", "1..0", "1.0-rc"] {
            assert!(!valid_version(bad), "{bad}");
        }
    }

    #[test]
    fn a_seed_file_splits_into_its_fields_and_body() {
        let (text, version, effective) = seed_text("---\ntitle: \"Kebijakan Privasi\"\nsummary: \"Ringkas: data.\"\nversion: \"1.0\"\neffective: \"2027-01-01\"\n---\n\n## 1. Siapa kami\n");
        assert_eq!((text.title.as_str(), text.summary.as_str(), version.as_str()), ("Kebijakan Privasi", "Ringkas: data.", "1.0"));
        assert_eq!(effective, NaiveDate::from_ymd_opt(2027, 1, 1));
        assert_eq!(text.body_md, "## 1. Siapa kami\n");
        let (plain, version, effective) = seed_text("no front matter");
        assert_eq!((plain.body_md.as_str(), version.as_str(), effective), ("no front matter", "1.0", None));
        assert_eq!(seed_text("---\ntitle: x\n").0.body_md, "---\ntitle: x\n", "an unclosed front matter is body");
    }

    #[test]
    fn languages_are_indonesian_and_english() {
        assert_eq!(Lang::parse("id"), Some(Lang::Id));
        assert_eq!(Lang::parse("en").map(Lang::as_str), Some("en"));
        assert_eq!(Lang::parse("fr"), None);
        assert_eq!(EditError::Invalid("why").to_string(), "why");
        assert_eq!(EditError::NotFound.to_string(), "not found");
    }
}
