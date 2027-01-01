//! Sora's self-improving Design RAG memory: stores verified craft fixes, winning direction picks,
//! and approved Studio feedback resolutions in `design_memory_lessons` (`pgvector` + `nomi-embedding`),
//! then recalls a compact `<= 300`-token context block before Sora designs.
//!
//! Anti-poisoning invariants:
//! - Only verified wins write here (0-diagnostic self-fixes, user direction picks, approved feedback).
//! - User and workspace taste lessons are strictly tenant-isolated (`user_id = $1`).

use nomi_embedding::EmbeddingProvider;
use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::craft_rules::CraftRule;
use crate::memory::{to_vector_literal, DUPLICATE_DISTANCE, STORED_DIMENSIONS};
use crate::memory_settings::tokens;

pub const MAX_SUMMARY_CHARS: usize = 280;
pub const MAX_PROMPT_TOKENS: i32 = 300;
pub const MIN_WEIGHT: f64 = 0.1;
pub const MAX_WEIGHT: f64 = 5.0;
pub const REINFORCE_FACTOR: f64 = 1.15;
pub const DECAY_FACTOR: f64 = 0.70;
pub const ARCHIVE_WEIGHT_THRESHOLD: f64 = 0.25;
pub const MIN_SIMILARITY: f64 = 0.35;
pub const RELATIVE_SIMILARITY: f64 = 0.80;
pub const TOP_TASTE_LIMIT: i64 = 3;
pub const TOP_CRAFT_LIMIT: i64 = 3;
const BACKFILL_BATCH: i64 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    User,
    GlobalCraft,
}

impl Scope {
    fn as_str(self) -> &'static str {
        match self {
            Scope::User => "user",
            Scope::GlobalCraft => "global_craft",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modality {
    Design,
    Deck,
    Video,
    Asset,
}

impl Modality {
    pub fn as_str(self) -> &'static str {
        match self {
            Modality::Design => "design",
            Modality::Deck => "deck",
            Modality::Video => "video",
            Modality::Asset => "asset",
        }
    }

    pub fn from_artifact_kind(kind: crate::design_artifact::Kind) -> Self {
        match kind {
            crate::design_artifact::Kind::Design => Modality::Design,
            crate::design_artifact::Kind::Deck => Modality::Deck,
            crate::design_artifact::Kind::Video => Modality::Video,
            crate::design_artifact::Kind::Asset => Modality::Asset,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonKind {
    SelfFix,
    DirectionWin,
    FeedbackResolved,
    VisualQaFix,
}

impl LessonKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LessonKind::SelfFix => "self_fix",
            LessonKind::DirectionWin => "direction_win",
            LessonKind::FeedbackResolved => "feedback_resolved",
            LessonKind::VisualQaFix => "visual_qa_fix",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PersonalLesson {
    pub user_id: Uuid,
    pub vertical: String,
    pub modality: Modality,
    pub lesson_kind: LessonKind,
    pub summary: String,
    pub evidence: Value,
}

struct StoredLesson {
    scope: Scope,
    user_id: Option<Uuid>,
    vertical: &'static str,
    modality: Modality,
    lesson_kind: LessonKind,
    summary: String,
    evidence: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RetrievedDesignLesson {
    pub id: Uuid,
    pub scope: String,
    pub vertical: String,
    pub lesson_kind: String,
    pub summary: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RetrievedDesignMemory {
    pub taste_lessons: Vec<RetrievedDesignLesson>,
    pub craft_lessons: Vec<RetrievedDesignLesson>,
}

impl RetrievedDesignMemory {
    pub fn is_empty(&self) -> bool {
        self.taste_lessons.is_empty() && self.craft_lessons.is_empty()
    }

    pub fn ids(&self) -> Vec<Uuid> {
        self.taste_lessons
            .iter()
            .chain(self.craft_lessons.iter())
            .map(|l| l.id)
            .collect()
    }
}

const SUBJECTS: &[(&str, &[&str])] = &[
    (
        "fnb",
        &["pos", "kasir", "cafe", "kafe", "coffee", "coffeeshop", "kopi", "kedai", "warung", "restaurant", "restoran", "resto", "bakery", "roti", "kitchen", "barista", "f&b", "fnb"],
    ),
    (
        "clinic",
        &["clinic", "klinik", "doctor", "dokter", "patient", "pasien", "dental", "medical", "health", "healthcare", "kesehatan", "hospital", "pharmacy", "apotek"],
    ),
    (
        "fintech",
        &[
            "fintech", "bank", "banking", "wallet", "dompet", "payment", "pembayaran", "invoice", "ledger", "crypto", "trading", "finance", "keuangan", "accounting", "tax", "payroll",
        ],
    ),
    ("hospitality", &["hotel", "villa", "travel", "booking", "flight", "resort", "tourism", "itinerary", "penginapan"]),
    (
        "ecommerce",
        &["shop", "store", "toko", "checkout", "cart", "ecommerce", "e-commerce", "catalog", "katalog", "marketplace", "fashion", "sneaker"],
    ),
    (
        "devtools",
        &["api", "sdk", "cli", "developer", "devtools", "terminal", "deploy", "deployment", "cloud", "database", "github", "infra", "infrastructure", "observability"],
    ),
    ("education", &["course", "kursus", "school", "sekolah", "student", "siswa", "lms", "learning", "academy", "tutor"]),
    ("saas", &["saas", "crm", "erp", "dashboard", "analytics", "workspace", "kanban", "project management", "b2b", "workflow"]),
];
const FOOD_WHEN_NOTHING_ELSE_IS_NAMED: &str = "menu";
const WORD_ENDINGS: &[&str] = &["", "s", "nya", "ku", "mu"];

fn names(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(at, _)| {
        let ending: String = text[at + term.len()..].chars().take_while(|c| c.is_alphanumeric()).collect();
        !text[..at].ends_with(char::is_alphanumeric) && WORD_ENDINGS.contains(&ending.as_str())
    })
}

pub fn infer_vertical(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    let mut best = ("general", 0);
    for (subject, terms) in SUBJECTS {
        let named = terms.iter().filter(|term| names(&lower, term)).count();
        if named > best.1 {
            best = (subject, named);
        }
    }
    match best {
        (_, 0) if names(&lower, FOOD_WHEN_NOTHING_ELSE_IS_NAMED) => "fnb",
        (subject, _) => subject,
    }
}

/// Normalizes vertical aliases to one of the canonical vertical slugs, defaulting unknown values to `general`.
pub fn normalize_vertical(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "general" | "general-ui" | "mobile-app" | "web" | "all" => "general",
        "fnb" | "coffee" | "cafe" | "restaurant" => "fnb",
        "fintech" | "banking" | "payments" => "fintech",
        "saas" => "saas",
        "devtools" | "dev" | "ide" => "devtools",
        "clinic" | "health" | "medical" => "clinic",
        "ecommerce" | "shop" | "retail" => "ecommerce",
        "hospitality" => "hospitality",
        "education" => "education",
        _ => "general",
    }
}

/// Trims whitespace, collapses newlines, and clamps a lesson summary to `MAX_SUMMARY_CHARS`.
pub fn clean_summary(raw: &str) -> Option<String> {
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(MAX_SUMMARY_CHARS).collect())
}

/// Saves something this person approved or chose, for their own designs only. `None` when they
/// turned learning off or the lesson says nothing.
pub async fn record_lesson(
    conn: &mut PgConnection,
    lesson: PersonalLesson,
    embedder: Option<&dyn EmbeddingProvider>,
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some(summary) = clean_summary(&lesson.summary) else {
        return Ok(None);
    };
    if !learns_from(conn, lesson.user_id).await {
        return Ok(None);
    }
    let lesson = StoredLesson {
        scope: Scope::User,
        user_id: Some(lesson.user_id),
        vertical: normalize_vertical(&lesson.vertical),
        modality: lesson.modality,
        lesson_kind: lesson.lesson_kind,
        summary,
        evidence: lesson.evidence,
    };
    store_lesson(conn, lesson, embedder).await.map(Some)
}

pub async fn record_shared_fix(
    conn: &mut PgConnection,
    learned_from: Uuid,
    vertical: &str,
    modality: Modality,
    lesson_kind: LessonKind,
    fixed_checks: &[String],
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some(rule) = fixed_checks.iter().find_map(|check| CraftRule::for_check(check)) else {
        return Ok(None);
    };
    if !learns_from(conn, learned_from).await {
        return Ok(None);
    }
    let lesson = StoredLesson {
        scope: Scope::GlobalCraft,
        user_id: None,
        vertical: normalize_vertical(vertical),
        modality,
        lesson_kind,
        summary: rule.lesson.to_string(),
        evidence: json!({ "rule": rule.slug }),
    };
    store_lesson(conn, lesson, None).await.map(Some)
}

async fn learns_from(conn: &mut PgConnection, user_id: Uuid) -> bool {
    crate::memory_settings::load(&mut *conn, user_id).await.learn_from_chats
}

async fn same_lesson(conn: &mut PgConnection, lesson: &StoredLesson) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM design_memory_lessons \
         WHERE scope = $1 \
           AND user_id IS NOT DISTINCT FROM $2 \
           AND vertical = $3 \
           AND lesson_kind = $4 \
           AND lower(summary) = lower($5) \
           AND modality = $6 \
           AND archived_at IS NULL \
         LIMIT 1",
    )
    .bind(lesson.scope.as_str())
    .bind(lesson.user_id)
    .bind(lesson.vertical)
    .bind(lesson.lesson_kind.as_str())
    .bind(&lesson.summary)
    .bind(lesson.modality.as_str())
    .fetch_optional(&mut *conn)
    .await
}

async fn store_lesson(
    conn: &mut PgConnection,
    lesson: StoredLesson,
    embedder: Option<&dyn EmbeddingProvider>,
) -> Result<Uuid, sqlx::Error> {
    if let Some(id) = same_lesson(conn, &lesson).await? {
        reinforce_lessons(conn, &[id]).await?;
        return Ok(id);
    }

    let mut vec_literal: Option<String> = None;
    let mut provider_name = String::new();
    let mut model_id = String::new();
    if let Some(emb) = embedder {
        let embed_text = format!("{} {} {}", lesson.vertical, lesson.modality.as_str(), lesson.summary);
        if let Ok(vec) = emb.embed(&embed_text).await {
            if vec.len() == STORED_DIMENSIONS {
                let literal = to_vector_literal(&vec);
                let dup: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM design_memory_lessons \
                     WHERE scope = $1 \
                       AND user_id IS NOT DISTINCT FROM $2 \
                       AND lesson_kind = $3 \
                       AND embedding_provider = $4 \
                       AND embedding_model = $5 \
                       AND embedding IS NOT NULL \
                       AND archived_at IS NULL \
                       AND (embedding <=> $6::vector) <= $7 \
                       AND evidence->>'direction_name' IS NOT DISTINCT FROM $8 \
                     ORDER BY embedding <=> $6::vector ASC \
                     LIMIT 1",
                )
                .bind(lesson.scope.as_str())
                .bind(lesson.user_id)
                .bind(lesson.lesson_kind.as_str())
                .bind(emb.provider_name())
                .bind(emb.model_id())
                .bind(&literal)
                .bind(DUPLICATE_DISTANCE)
                .bind(lesson.evidence.get("direction_name").and_then(serde_json::Value::as_str))
                .fetch_optional(&mut *conn)
                .await?;

                if let Some(id) = dup {
                    reinforce_lessons(conn, &[id]).await?;
                    return Ok(id);
                }
                vec_literal = Some(literal);
                provider_name = emb.provider_name().to_string();
                model_id = emb.model_id().to_string();
            }
        }
    }

    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO design_memory_lessons \
            (scope, user_id, vertical, modality, lesson_kind, summary, evidence, embedding, embedding_provider, embedding_model) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8::vector, $9, $10) \
         ON CONFLICT DO NOTHING \
         RETURNING id",
    )
    .bind(lesson.scope.as_str())
    .bind(lesson.user_id)
    .bind(lesson.vertical)
    .bind(lesson.modality.as_str())
    .bind(lesson.lesson_kind.as_str())
    .bind(&lesson.summary)
    .bind(&lesson.evidence)
    .bind(vec_literal.as_deref())
    .bind(&provider_name)
    .bind(&model_id)
    .fetch_optional(&mut *conn)
    .await?;

    match inserted {
        Some(id) => Ok(id),
        None => same_lesson(conn, &lesson).await?.ok_or(sqlx::Error::RowNotFound),
    }
}

pub async fn backfill_missing_embeddings(
    conn: &mut PgConnection,
    embedder: &dyn EmbeddingProvider,
) -> usize {
    let pending: Vec<(Uuid, String, String, String)> = match sqlx::query_as(
        "SELECT id, vertical, modality, summary FROM design_memory_lessons \
         WHERE embedding IS NULL AND archived_at IS NULL \
         ORDER BY created_at DESC \
         LIMIT $1",
    )
    .bind(BACKFILL_BATCH)
    .fetch_all(&mut *conn)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return 0,
    };

    let mut updated = 0;
    for (id, vertical, modality, summary) in pending {
        let text = format!("{vertical} {modality} {summary}");
        let Ok(vec) = embedder.embed(&text).await else {
            continue;
        };
        if vec.len() != STORED_DIMENSIONS {
            continue;
        }
        let literal = to_vector_literal(&vec);
        if sqlx::query(
            "UPDATE design_memory_lessons \
             SET embedding = $2::vector, embedding_provider = $3, embedding_model = $4 \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&literal)
        .bind(embedder.provider_name())
        .bind(embedder.model_id())
        .execute(&mut *conn)
        .await
        .is_ok()
        {
            updated += 1;
        }
    }
    updated
}

/// Backfills missing embeddings across up to `max_batches` calls, stopping early when a batch updates zero rows.
pub async fn backfill_all_missing_embeddings(
    conn: &mut PgConnection,
    embedder: &dyn EmbeddingProvider,
    max_batches: usize,
) -> usize {
    let mut total = 0usize;
    for _ in 0..max_batches {
        let updated = backfill_missing_embeddings(conn, embedder).await;
        if updated == 0 {
            break;
        }
        total += updated;
    }
    total
}

/// Strengthens lessons that contributed to an approved design (`weight *= 1.15`, capped at `5.0`).
pub async fn reinforce_lessons(conn: &mut PgConnection, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE design_memory_lessons \
         SET weight = LEAST(weight * $2, $3), last_used_at = now() \
         WHERE id = ANY($1) AND archived_at IS NULL",
    )
    .bind(ids)
    .bind(REINFORCE_FACTOR)
    .bind(MAX_WEIGHT)
    .execute(conn)
    .await?;
    Ok(())
}

/// Decays contradicted or ineffective lessons (`weight *= 0.70`) and auto-archives those below `0.25`.
pub async fn decay_lessons(conn: &mut PgConnection, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE design_memory_lessons \
         SET weight = GREATEST(weight * $2, $3), \
             archived_at = CASE WHEN GREATEST(weight * $2, $3) < $4 THEN now() ELSE archived_at END \
         WHERE id = ANY($1) AND archived_at IS NULL",
    )
    .bind(ids)
    .bind(DECAY_FACTOR)
    .bind(MIN_WEIGHT)
    .bind(ARCHIVE_WEIGHT_THRESHOLD)
    .execute(conn)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct DesignPick {
    pub version: i32,
    pub design_title: String,
    pub kind: crate::design_artifact::Kind,
    pub direction_id: String,
    pub direction_name: String,
    pub fonts: Vec<String>,
    pub ground_hex: String,
    pub passed_over: Vec<String>,
}

const DARK_GROUND: f64 = 0.35;

fn is_dark(hex: &str) -> Option<bool> {
    let digits = hex.trim().strip_prefix('#').filter(|digits| digits.len() >= 6 && digits.is_ascii())?;
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok().map(|value| f64::from(value) / 255.0);
    Some(0.2126 * channel(0)? + 0.7152 * channel(2)? + 0.0722 * channel(4)? < DARK_GROUND)
}

async fn weaken_contradicted_taste(conn: &mut PgConnection, user_id: Uuid, vertical: &str, pick: &DesignPick) -> Result<(), sqlx::Error> {
    let earlier: Vec<(Uuid, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, evidence->>'direction_name', evidence->>'ground_hex' FROM design_memory_lessons \
         WHERE scope = 'user' AND user_id = $1 AND vertical = $2 AND modality = $3 AND lesson_kind = 'direction_win' AND archived_at IS NULL",
    )
    .bind(user_id)
    .bind(vertical)
    .bind(Modality::from_artifact_kind(pick.kind).as_str())
    .fetch_all(&mut *conn)
    .await?;
    let ground = is_dark(&pick.ground_hex);
    let contradicted: Vec<Uuid> = earlier
        .into_iter()
        .filter(|(_, name, earlier_ground)| {
            let now_passed_over = name.as_ref().is_some_and(|name| pick.passed_over.contains(name));
            let earlier_ground = earlier_ground.as_deref().and_then(is_dark);
            now_passed_over || ground.zip(earlier_ground).is_some_and(|(now, before)| now != before)
        })
        .map(|(id, ..)| id)
        .collect();
    decay_lessons(conn, &contradicted).await
}

pub async fn learn_from_pick(
    conn: &mut PgConnection,
    user_id: Uuid,
    pick: &DesignPick,
    embedder: Option<&dyn EmbeddingProvider>,
) -> Result<Option<Uuid>, sqlx::Error> {
    if !learns_from(conn, user_id).await {
        return Ok(None);
    }
    let vertical = infer_vertical(&pick.design_title);
    weaken_contradicted_taste(conn, user_id, vertical, pick).await?;
    let fonts = if pick.fonts.is_empty() { String::new() } else { format!(" ({})", pick.fonts.join(" + ")) };
    let over = if pick.passed_over.is_empty() { String::new() } else { format!(" over {}", pick.passed_over.join(" / ")) };
    let lesson = PersonalLesson {
        user_id,
        vertical: vertical.to_string(),
        modality: Modality::from_artifact_kind(pick.kind),
        lesson_kind: LessonKind::DirectionWin,
        summary: format!("Preferred {}{fonts}{over} for {vertical} UI (ground {})", pick.direction_name, pick.ground_hex),
        evidence: json!({
            "version": pick.version,
            "chosen_direction": pick.direction_id,
            "direction_name": pick.direction_name,
            "rejected_directions": pick.passed_over,
            "fonts": pick.fonts,
            "ground_hex": pick.ground_hex,
        }),
    };
    record_lesson(conn, lesson, embedder).await
}

const COMMENTS_LEARNED_PER_APPROVAL: usize = 3;

pub async fn learn_from_resolved_comments(
    conn: &mut PgConnection,
    session_id: Uuid,
    user_id: Uuid,
    approved_version: i32,
    design_title: &str,
    kind: crate::design_artifact::Kind,
    embedder: Option<&dyn EmbeddingProvider>,
) -> Result<(), sqlx::Error> {
    let learned_up_to = crate::design_approval::history(conn, session_id)
        .await?
        .into_iter()
        .map(|approval| approval.version)
        .filter(|version| *version < approved_version)
        .max()
        .unwrap_or(0);
    let fixed_since = crate::design_feedback::list(conn, session_id).await?.into_iter().rev().filter(|comment| {
        comment.status == crate::design_feedback::Status::Resolved
            && comment.resolved_in_version.is_some_and(|version| version > learned_up_to && version <= approved_version)
    });
    let vertical = infer_vertical(design_title);
    for comment in fixed_since.take(COMMENTS_LEARNED_PER_APPROVAL) {
        let resolution = comment.resolution.as_deref().unwrap_or("applied in the approved version");
        let lesson = PersonalLesson {
            user_id,
            vertical: vertical.to_string(),
            modality: Modality::from_artifact_kind(kind),
            lesson_kind: LessonKind::FeedbackResolved,
            summary: format!("Approved fix for \"{}\": {resolution}", comment.body),
            evidence: json!({ "version": approved_version, "feedback_number": comment.number, "comment": comment.body }),
        };
        record_lesson(conn, lesson, embedder).await?;
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, sqlx::FromRow)]
pub struct TasteLesson {
    pub id: Uuid,
    pub summary: String,
    pub subject: String,
    pub kind: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub direction: Option<String>,
    #[sqlx(json)]
    pub fonts: Vec<String>,
    pub ground: Option<String>,
    pub comment: Option<String>,
}

pub async fn taste_of(conn: &mut PgConnection, user_id: Uuid) -> Result<Vec<TasteLesson>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, summary, vertical AS subject, lesson_kind AS kind, created_at, evidence->>'direction_name' AS direction, \
         COALESCE(evidence->'fonts', '[]') AS fonts, evidence->>'ground_hex' AS ground, evidence->>'comment' AS comment \
         FROM design_memory_lessons \
         WHERE user_id = $1 AND archived_at IS NULL ORDER BY created_at DESC, id",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn forget_taste(conn: &mut PgConnection, user_id: Uuid, lesson_id: Uuid) -> Result<bool, sqlx::Error> {
    let gone = sqlx::query("DELETE FROM design_memory_lessons WHERE id = $1 AND user_id = $2").bind(lesson_id).bind(user_id).execute(conn).await?;
    Ok(gone.rows_affected() > 0)
}

async fn query_taste_vector(
    conn: &mut PgConnection,
    user_id: Uuid,
    provider: &str,
    model: &str,
    literal: &str,
    limit: i64,
) -> Vec<RetrievedDesignLesson> {
    let rows: Vec<(Uuid, String, String, String, String, f64, f64)> = sqlx::query_as(
        "SELECT id, scope, vertical, lesson_kind, summary, weight, similarity FROM ( \
             SELECT id, scope, vertical, lesson_kind, summary, weight, \
                    (1 - (embedding <=> $4::vector)) AS similarity \
             FROM design_memory_lessons \
             WHERE scope IN ('user', 'workspace') \
               AND user_id = $1 \
               AND lesson_kind IN ('direction_win', 'feedback_resolved') \
               AND embedding_provider = $2 \
               AND embedding_model = $3 \
               AND embedding IS NOT NULL \
               AND archived_at IS NULL \
         ) m WHERE similarity >= $6 \
         ORDER BY similarity * sqrt(weight) DESC \
         LIMIT $5",
    )
    .bind(user_id)
    .bind(provider)
    .bind(model)
    .bind(literal)
    .bind(limit)
    .bind(MIN_SIMILARITY)
    .fetch_all(conn)
    .await
    .unwrap_or_default();

    filter_relative(rows)
}

async fn query_craft_vector(
    conn: &mut PgConnection,
    user_id: Option<Uuid>,
    provider: &str,
    model: &str,
    literal: &str,
    limit: i64,
) -> Vec<RetrievedDesignLesson> {
    let rows: Vec<(Uuid, String, String, String, String, f64, f64)> = sqlx::query_as(
        "SELECT id, scope, vertical, lesson_kind, summary, weight, similarity FROM ( \
             SELECT id, scope, vertical, lesson_kind, summary, weight, \
                    (1 - (embedding <=> $4::vector)) AS similarity \
             FROM design_memory_lessons \
             WHERE ((scope = 'global_craft' AND user_id IS NULL AND evidence->>'rule' = ANY($7)) OR (scope IN ('user', 'workspace') AND user_id = $1)) \
               AND lesson_kind IN ('self_fix', 'visual_qa_fix') \
               AND embedding_provider = $2 \
               AND embedding_model = $3 \
               AND embedding IS NOT NULL \
               AND archived_at IS NULL \
         ) m WHERE similarity >= $6 \
         ORDER BY similarity * sqrt(weight) DESC \
         LIMIT $5",
    )
    .bind(user_id)
    .bind(provider)
    .bind(model)
    .bind(literal)
    .bind(limit)
    .bind(MIN_SIMILARITY)
    .bind(CraftRule::slugs())
    .fetch_all(conn)
    .await
    .unwrap_or_default();

    filter_relative(rows)
}

fn filter_relative(rows: Vec<(Uuid, String, String, String, String, f64, f64)>) -> Vec<RetrievedDesignLesson> {
    let best = rows.iter().map(|r| r.6).fold(0.0, f64::max);
    rows.into_iter()
        .filter(|r| r.6 >= best * RELATIVE_SIMILARITY)
        .map(|(id, scope, vertical, lesson_kind, summary, weight, _)| RetrievedDesignLesson {
            id,
            scope,
            vertical,
            lesson_kind,
            summary,
            weight,
        })
        .collect()
}

async fn query_taste_fallback(
    conn: &mut PgConnection,
    user_id: Uuid,
    vertical: &str,
    limit: i64,
) -> Vec<RetrievedDesignLesson> {
    let rows: Vec<(Uuid, String, String, String, String, f64)> = sqlx::query_as(
        "SELECT id, scope, vertical, lesson_kind, summary, weight \
         FROM design_memory_lessons \
         WHERE scope IN ('user', 'workspace') \
           AND user_id = $1 \
           AND lesson_kind IN ('direction_win', 'feedback_resolved') \
           AND archived_at IS NULL \
         ORDER BY (CASE WHEN vertical = $2 THEN 2.0 WHEN vertical = 'general' THEN 1.2 ELSE 0.8 END) * sqrt(weight) DESC, \
                  created_at DESC \
         LIMIT $3",
    )
    .bind(user_id)
    .bind(vertical)
    .bind(limit)
    .fetch_all(conn)
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|(id, scope, vertical, lesson_kind, summary, weight)| RetrievedDesignLesson {
            id,
            scope,
            vertical,
            lesson_kind,
            summary,
            weight,
        })
        .collect()
}

async fn query_craft_fallback(
    conn: &mut PgConnection,
    user_id: Option<Uuid>,
    vertical: &str,
    limit: i64,
) -> Vec<RetrievedDesignLesson> {
    let rows: Vec<(Uuid, String, String, String, String, f64)> = sqlx::query_as(
        "SELECT id, scope, vertical, lesson_kind, summary, weight \
         FROM design_memory_lessons \
         WHERE ((scope = 'global_craft' AND user_id IS NULL AND evidence->>'rule' = ANY($4)) OR (scope IN ('user', 'workspace') AND user_id = $1)) \
           AND lesson_kind IN ('self_fix', 'visual_qa_fix') \
           AND archived_at IS NULL \
         ORDER BY (CASE WHEN vertical = $2 THEN 2.0 WHEN vertical = 'general' THEN 1.2 ELSE 0.8 END) * sqrt(weight) DESC, \
                  created_at DESC \
         LIMIT $3",
    )
    .bind(user_id)
    .bind(vertical)
    .bind(limit)
    .bind(CraftRule::slugs())
    .fetch_all(conn)
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|(id, scope, vertical, lesson_kind, summary, weight)| RetrievedDesignLesson {
            id,
            scope,
            vertical,
            lesson_kind,
            summary,
            weight,
        })
        .collect()
}

/// Retrieves Top 3 user/workspace taste lessons + Top 3 craft self-fix lessons for Sora.
/// Uses `pgvector` semantic similarity when available and falls back cleanly to SQL vertical + weight ranking.
pub async fn retrieve_for_turn(
    conn: &mut PgConnection,
    embedder: Option<&dyn EmbeddingProvider>,
    user_id: Uuid,
    query_text: &str,
    modality: Modality,
) -> RetrievedDesignMemory {
    let vertical = infer_vertical(query_text);
    let personal = learns_from(conn, user_id).await.then_some(user_id);
    let mut taste_lessons = Vec::new();
    let mut craft_lessons = Vec::new();

    if let Some(emb) = embedder {
        let _ = backfill_missing_embeddings(conn, emb).await;
        let query = format!("{vertical} {} {}", modality.as_str(), query_text.trim());
        if let Ok(vec) = emb.embed_for_query(&query).await {
            if vec.len() == STORED_DIMENSIONS {
                let literal = to_vector_literal(&vec);
                if let Some(user_id) = personal {
                    taste_lessons = query_taste_vector(conn, user_id, emb.provider_name(), emb.model_id(), &literal, TOP_TASTE_LIMIT).await;
                }
                craft_lessons = query_craft_vector(conn, personal, emb.provider_name(), emb.model_id(), &literal, TOP_CRAFT_LIMIT).await;
            }
        }
    }

    if let (true, Some(user_id)) = (taste_lessons.is_empty(), personal) {
        taste_lessons = query_taste_fallback(conn, user_id, vertical, TOP_TASTE_LIMIT).await;
    }
    if craft_lessons.is_empty() {
        craft_lessons = query_craft_fallback(conn, personal, vertical, TOP_CRAFT_LIMIT).await;
    }

    RetrievedDesignMemory { taste_lessons, craft_lessons }
}

/// Formats recalled lessons into a prompt block strictly bounded by `MAX_PROMPT_TOKENS` (`<= 300`).
pub fn format_for_prompt(memory: &RetrievedDesignMemory) -> Option<String> {
    if memory.is_empty() {
        return None;
    }
    let header = "## Learned Design Memory (apply where relevant on the first pass)\n";
    let mut out = String::from(header);
    let mut used = tokens(header);
    let mut added = 0usize;

    for (label, list) in [
        ("taste", &memory.taste_lessons),
        ("craft", &memory.craft_lessons),
    ] {
        for lesson in list {
            let line = format!("- [{label}/{}] {}\n", lesson.vertical, lesson.summary);
            let cost = tokens(&line);
            if used + cost > MAX_PROMPT_TOKENS {
                break;
            }
            out.push_str(&line);
            used += cost;
            added += 1;
        }
    }

    (added > 0).then_some(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_vertical_recognizes_indonesian_and_english_domains() {
        assert_eq!(infer_vertical("Bikin aplikasi kasir kopi kekinian"), "fnb");
        assert_eq!(infer_vertical("Klinik gigi booking pasien"), "clinic");
        assert_eq!(infer_vertical("Personal finance wallet & invoice dashboard"), "fintech");
        assert_eq!(infer_vertical("Developer API observability CLI"), "devtools");
        assert_eq!(infer_vertical("Portfolio showcase"), "general");
    }

    #[test]
    fn a_subject_is_a_whole_word_and_not_letters_inside_another() {
        assert_eq!(infer_vertical("Tampilan yang rapi dan bersih"), "general");
        assert_eq!(infer_vertical("Tombol click di posisi atas"), "general");
        assert_eq!(infer_vertical("Dashboard rapi untuk tim"), "saas");
        assert_eq!(infer_vertical("Kliniknya buka setiap hari"), "clinic");
        assert_eq!(infer_vertical("Two cafes in Bandung"), "fnb");
    }

    #[test]
    fn the_subject_named_most_wins_and_a_menu_alone_is_food() {
        assert_eq!(infer_vertical("Menu utama aplikasi sekolah untuk siswa"), "education");
        assert_eq!(infer_vertical("Menu digital"), "fnb");
        assert_eq!(infer_vertical("Booking dokter dan pasien klinik"), "clinic");
    }

    #[test]
    fn format_for_prompt_respects_300_token_cap() {
        let make = |i: usize| RetrievedDesignLesson {
            id: Uuid::new_v4(),
            scope: "user".into(),
            vertical: "fintech".into(),
            lesson_kind: "direction_win".into(),
            summary: format!("Lesson {i}: {}", "word ".repeat(35)),
            weight: 1.5,
        };
        let mem = RetrievedDesignMemory {
            taste_lessons: vec![make(1), make(2), make(3)],
            craft_lessons: vec![make(4), make(5), make(6)],
        };
        let block = format_for_prompt(&mem).unwrap();
        assert!(block.starts_with("## Learned Design Memory"));
        assert!(tokens(&block) <= MAX_PROMPT_TOKENS, "prompt block exceeded 300 tokens: {}", tokens(&block));
    }

    #[test]
    fn normalize_vertical_maps_canonical_aliases_and_fallback() {
        for canonical in [
            "general",
            "fnb",
            "fintech",
            "saas",
            "devtools",
            "clinic",
            "ecommerce",
            "hospitality",
            "education",
        ] {
            assert_eq!(normalize_vertical(canonical), canonical);
            assert_eq!(normalize_vertical(&format!("  {}  ", canonical.to_uppercase())), canonical);
        }

        for (alias, expected) in [
            ("general-ui", "general"),
            ("mobile-app", "general"),
            ("web", "general"),
            ("all", "general"),
            ("coffee", "fnb"),
            ("cafe", "fnb"),
            ("restaurant", "fnb"),
            ("banking", "fintech"),
            ("payments", "fintech"),
            ("dev", "devtools"),
            ("ide", "devtools"),
            ("health", "clinic"),
            ("medical", "clinic"),
            ("shop", "ecommerce"),
            ("retail", "ecommerce"),
            ("  Mobile-App ", "general"),
            ("", "general"),
            ("unknown-domain", "general"),
        ] {
            assert_eq!(normalize_vertical(alias), expected, "alias: {alias}");
        }
    }

    fn split_sql_tuple(tuple: &str) -> Vec<String> {
        let mut fields = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        let mut chars = tuple.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '\'' if in_quotes && chars.peek() == Some(&'\'') => {
                    current.push('\'');
                    chars.next();
                }
                '\'' => in_quotes = !in_quotes,
                ',' if !in_quotes => {
                    fields.push(current.trim().to_string());
                    current.clear();
                }
                _ => current.push(ch),
            }
        }
        if !current.trim().is_empty() {
            fields.push(current.trim().to_string());
        }
        fields
    }

    #[test]
    fn seed_global_craft_migration_satisfies_schema_and_safety_constraints() {
        let sql = concat!(
            include_str!("../../../migrations/0195_seed_global_craft_lessons.sql"),
            include_str!("../../../migrations/0209_shared_lessons_from_rules_only.sql"),
        );
        assert!(sql.contains("CREATE UNIQUE INDEX IF NOT EXISTS design_memory_lessons_global_craft_dedup_idx"));
        assert!(sql.contains("ON design_memory_lessons (vertical, modality, lesson_kind, lower(summary))"));
        assert!(sql.contains("WHERE scope = 'global_craft' AND user_id IS NULL AND archived_at IS NULL"));

        let canonical_verticals = [
            "general",
            "fnb",
            "fintech",
            "saas",
            "devtools",
            "clinic",
            "ecommerce",
            "hospitality",
            "education",
        ];
        let allowed_kinds = ["self_fix", "visual_qa_fix"];
        let allowed_modalities = ["design", "deck", "video", "asset"];
        let forbidden = [
            "kopi teduh",
            "nusa sehat",
            "warung",
            "http://",
            "https://",
            "www.",
            "@",
            "rp ",
            "nomi",
            "sora",
            "claude",
            "openai",
            "anthropic",
            "gemini",
        ];

        let mut seen = std::collections::HashSet::new();
        let mut count = 0usize;
        for chunk in sql.split("INSERT INTO design_memory_lessons").skip(1) {
            assert!(chunk.contains("ON CONFLICT DO NOTHING;"), "missing ON CONFLICT DO NOTHING: {chunk}");
            let start = chunk.find("VALUES (").expect("missing VALUES (") + "VALUES (".len();
            let end = chunk[start..].find(")\nON CONFLICT").or_else(|| chunk[start..].find(") ON CONFLICT")).expect("missing closing paren before ON CONFLICT");
            let fields = split_sql_tuple(&chunk[start..start + end]);
            assert_eq!(fields.len(), 7, "expected 7 fields, got: {fields:?}");

            assert_eq!(fields[0], "global_craft");
            assert_eq!(fields[1], "NULL");
            assert!(canonical_verticals.contains(&fields[2].as_str()), "non-canonical vertical: {}", fields[2]);
            assert!(allowed_modalities.contains(&fields[3].as_str()), "invalid modality: {}", fields[3]);
            assert!(allowed_kinds.contains(&fields[4].as_str()), "invalid lesson_kind: {}", fields[4]);

            let summary = &fields[5];
            let len = summary.chars().count();
            assert!(len > 0 && len <= 260, "summary length {len} out of bounds: {summary}");
            assert!(len <= MAX_SUMMARY_CHARS);

            let lower = summary.to_ascii_lowercase();
            for token in forbidden {
                assert!(!lower.contains(token), "forbidden token '{token}' in summary: {summary}");
            }
            assert!(seen.insert(lower), "duplicate summary in migration: {summary}");
            count += 1;
        }

        assert_eq!(count, 13, "expected exactly 13 seeded global_craft lessons");
        assert!(sql.contains("fit_content heights on metric cards"));
        assert!(sql.contains("Wrap dark reusable component previews"));
        assert!(sql.contains("mobile 390px primary titles at least 28px"));
    }
}
