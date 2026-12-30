//! Project-scoped & cross-agent crew context (Personalize instructions, RAG-ranked Memory docs,
//! enabled App Skills, and active Roadmap summary) injected into every agent turn working on a
//! user's app.

use std::collections::HashSet;

use sqlx::PgConnection;
use uuid::Uuid;

const MAX_INSTRUCTION_CHARS: usize = 3_000;
const MAX_MEMORY_CHARS: usize = 4_000;
const MAX_SKILL_CHARS: usize = 2_400;
const MAX_TOTAL_SKILLS_CHARS: usize = 6_000;
const MAX_ROADMAP_CHARS: usize = 1_600;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryDocInput {
    pub scope: String,
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectSkillInput {
    pub name: String,
    pub slug: String,
    pub description: String,
    pub target_agent: String,
    pub instructions: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoadmapSummaryItem {
    pub title: String,
    pub status: String,
    pub completed: usize,
    pub total: usize,
    pub next_milestone: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrewContextBundle {
    pub personal_instructions: String,
    pub organization_instructions: String,
    pub app_instructions: String,
    pub memory_docs: Vec<MemoryDocInput>,
    pub skills: Vec<ProjectSkillInput>,
    pub roadmap: Vec<RoadmapSummaryItem>,
    pub media_files: Vec<crate::project_media::ProjectMediaEntry>,
}

/// Returns true when a project skill's `target_agent` applies to the current running agent.
/// Supports both canonical backend `agent_type` values (`coding`, `design`, `analyst`, `creative`,
/// `chitchat`) and user-facing crew aliases (`koda`, `sora`, `dana`, `kala`, `nomi`).
pub fn skill_matches_agent(target_agent: &str, agent_type: &str) -> bool {
    let target = target_agent.trim().to_ascii_lowercase();
    if target.is_empty() || target == "all" {
        return true;
    }
    let current = agent_type.trim().to_ascii_lowercase();
    if target == current {
        return true;
    }
    canonical_agent_key(&target) == canonical_agent_key(&current)
}

fn canonical_agent_key(raw: &str) -> &str {
    match raw {
        "koda" | "coding" | "coder" | "builder" => "coding",
        "sora" | "design" | "designer" => "design",
        "dana" | "analyst" | "data" | "analytics" => "analyst",
        "kala" | "creative" | "media" => "creative",
        "nomi" | "chitchat" | "general" => "chitchat",
        other => other,
    }
}

fn tokenize(text: &str) -> HashSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 3)
        .map(|w| w.to_ascii_lowercase())
        .collect()
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Ranks memory document sections against `query_text` (RAG lexical retrieval) while always
/// prioritizing core `MEMORY.md` entries, bounded cleanly by `max_chars`.
pub fn select_memory_excerpts(docs: &[MemoryDocInput], query_text: &str, max_chars: usize) -> String {
    let query_tokens = tokenize(query_text);

    #[derive(Clone)]
    struct Chunk {
        label: String,
        body: String,
        score: usize,
        order: usize,
    }

    let mut chunks: Vec<Chunk> = Vec::new();
    for (doc_idx, doc) in docs.iter().enumerate() {
        let trimmed = doc.content.trim();
        if trimmed.is_empty() {
            continue;
        }
        let is_primary = doc.filename.eq_ignore_ascii_case("MEMORY.md");
        let is_app_scope = doc.scope.eq_ignore_ascii_case("app");
        let scope_label = if is_app_scope { "App" } else { "Organization" };
        let label = format!("{scope_label} / {}", doc.filename);

        let paragraphs: Vec<&str> = trimmed
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();

        for (para_idx, para) in paragraphs.into_iter().enumerate() {
            let mut score = 0usize;
            if is_primary {
                score += 4;
            }
            if is_app_scope {
                score += 2;
            }
            if para_idx == 0 {
                score += 1;
            }
            if !query_tokens.is_empty() {
                let chunk_tokens = tokenize(para);
                let overlap = query_tokens.intersection(&chunk_tokens).count();
                score += overlap * 5;
            }
            chunks.push(Chunk {
                label: label.clone(),
                body: para.to_string(),
                score,
                order: doc_idx * 1_000 + para_idx,
            });
        }
    }

    if chunks.is_empty() {
        return String::new();
    }

    chunks.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.order.cmp(&b.order)));

    let mut out = String::new();
    let mut used = 0usize;
    for chunk in chunks {
        let entry = format!("[{}]\n{}\n", chunk.label, chunk.body);
        let len = entry.chars().count();
        if used > 0 && used + len > max_chars {
            continue;
        }
        if used == 0 && len > max_chars {
            out.push_str(&truncate_chars(&entry, max_chars));
            break;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&entry);
        used += len;
        if used >= max_chars {
            break;
        }
    }
    out.trim().to_string()
}

/// Formats Personalize instructions, RAG-selected Memory excerpts, matching App Skills, and active
/// Roadmap items into one concise system prompt block.
pub fn format_prompt_block(bundle: &CrewContextBundle, agent_type: &str, query_text: &str) -> Option<String> {
    let mut sections: Vec<String> = Vec::new();

    let mut instructions = Vec::new();
    if !bundle.personal_instructions.trim().is_empty() {
        instructions.push(format!(
            "### Personal instructions\n{}",
            truncate_chars(&bundle.personal_instructions, MAX_INSTRUCTION_CHARS)
        ));
    }
    if !bundle.organization_instructions.trim().is_empty() {
        instructions.push(format!(
            "### Organization instructions\n{}",
            truncate_chars(&bundle.organization_instructions, MAX_INSTRUCTION_CHARS)
        ));
    }
    if !bundle.app_instructions.trim().is_empty() {
        instructions.push(format!(
            "### App instructions\n{}",
            truncate_chars(&bundle.app_instructions, MAX_INSTRUCTION_CHARS)
        ));
    }
    if !instructions.is_empty() {
        sections.push(format!(
            "## Crew personalization\nFollow these user-defined instructions across your work on this app:\n\n{}",
            instructions.join("\n\n")
        ));
    }

    let memory_block = select_memory_excerpts(&bundle.memory_docs, query_text, MAX_MEMORY_CHARS);
    if !memory_block.is_empty() {
        sections.push(format!(
            "## Shared app & organization memory\nUse these retrieved memory notes as durable context for this app:\n\n{memory_block}"
        ));
    }

    let matching_skills: Vec<&ProjectSkillInput> = bundle
        .skills
        .iter()
        .filter(|s| skill_matches_agent(&s.target_agent, agent_type))
        .filter(|s| !s.instructions.trim().is_empty() || !s.description.trim().is_empty())
        .collect();

    if !matching_skills.is_empty() {
        let mut skill_lines = String::new();
        let mut used = 0usize;
        for skill in matching_skills {
            let header = if skill.description.trim().is_empty() {
                format!("### Skill: {}", skill.name.trim())
            } else {
                format!("### Skill: {} ({})", skill.name.trim(), skill.description.trim())
            };
            let body = truncate_chars(&skill.instructions, MAX_SKILL_CHARS);
            let block = format!("{header}\n{body}\n");
            let len = block.chars().count();
            if used > 0 && used + len > MAX_TOTAL_SKILLS_CHARS {
                break;
            }
            if !skill_lines.is_empty() {
                skill_lines.push('\n');
            }
            skill_lines.push_str(&block);
            used += len;
        }
        if !skill_lines.trim().is_empty() {
            sections.push(format!(
                "## Attached app skills\nApply these active app skills when working on this project:\n\n{}",
                skill_lines.trim()
            ));
        }
    }

    if !bundle.roadmap.is_empty() {
        let mut lines = Vec::new();
        for item in bundle.roadmap.iter().take(6) {
            let next_part = match item.next_milestone.as_deref() {
                Some(ms) if !ms.trim().is_empty() => format!("; next milestone: {}", ms.trim()),
                _ => String::new(),
            };
            lines.push(format!(
                "- {} [{}] ({}/{} milestones completed{})",
                item.title.trim(),
                item.status.trim(),
                item.completed,
                item.total,
                next_part
            ));
        }
        let roadmap_text = truncate_chars(&lines.join("\n"), MAX_ROADMAP_CHARS);
        sections.push(format!(
            "## Active app roadmap\nKeep work aligned with these current initiatives:\n{roadmap_text}"
        ));
    }

    if let Some(media_section) = crate::project_media::format_prompt_section(&bundle.media_files, query_text, 40) {
        sections.push(media_section);
    }

    if sections.is_empty() {
        None
    } else {
        Some(sections.join("\n\n"))
    }
}

/// Loads personalization instructions, shared app/org memory docs, enabled app skills, and active
/// roadmap summary for an agent turn. Fails open (`None`) if any table is unavailable.
pub async fn prompt_for_turn(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Option<Uuid>,
    agent_type: &str,
    query_text: &str,
) -> Option<String> {
    let org_id: Option<Uuid> = if let Some(pid) = project_id {
        sqlx::query_scalar("SELECT org_id FROM projects WHERE id = $1")
            .bind(pid)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten()
    } else {
        sqlx::query_scalar(
            "SELECT org_id FROM org_members WHERE user_id = $1 AND status = 'active' \
             ORDER BY created_at ASC LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await
        .ok()
        .flatten()
    };

    let mut bundle = CrewContextBundle::default();

    if let Ok(Some(text)) = sqlx::query_scalar::<_, String>(
        "SELECT content FROM crew_personalize_instructions WHERE scope = 'personal' AND scope_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await
    {
        bundle.personal_instructions = text;
    }

    if let Some(oid) = org_id {
        if let Ok(Some(text)) = sqlx::query_scalar::<_, String>(
            "SELECT content FROM crew_personalize_instructions WHERE scope = 'organization' AND scope_id = $1",
        )
        .bind(oid)
        .fetch_optional(&mut *conn)
        .await
        {
            bundle.organization_instructions = text;
        }
    }

    if let Some(pid) = project_id {
        if let Ok(Some(text)) = sqlx::query_scalar::<_, String>(
            "SELECT content FROM crew_personalize_instructions WHERE scope = 'app' AND scope_id = $1",
        )
        .bind(pid)
        .fetch_optional(&mut *conn)
        .await
        {
            bundle.app_instructions = text;
        }
    }

    if let Some(pid) = project_id {
        if let Ok(rows) = sqlx::query_as::<_, (String, String)>(
            "SELECT filename, content FROM crew_memory_documents \
             WHERE scope = 'app' AND scope_id = $1 ORDER BY filename ASC",
        )
        .bind(pid)
        .fetch_all(&mut *conn)
        .await
        {
            for (filename, content) in rows {
                bundle.memory_docs.push(MemoryDocInput {
                    scope: "app".to_string(),
                    filename,
                    content,
                });
            }
        }
    }

    if let Some(oid) = org_id {
        if let Ok(rows) = sqlx::query_as::<_, (String, String)>(
            "SELECT filename, content FROM crew_memory_documents \
             WHERE scope = 'organization' AND scope_id = $1 ORDER BY filename ASC",
        )
        .bind(oid)
        .fetch_all(&mut *conn)
        .await
        {
            for (filename, content) in rows {
                bundle.memory_docs.push(MemoryDocInput {
                    scope: "organization".to_string(),
                    filename,
                    content,
                });
            }
        }
    }

    if let Some(pid) = project_id {
        if let Ok(rows) = sqlx::query_as::<_, (String, String, String, String, String)>(
            "SELECT name, slug, description, target_agent, instructions \
             FROM project_skills \
             WHERE project_id = $1 AND enabled = true \
             ORDER BY created_at ASC",
        )
        .bind(pid)
        .fetch_all(&mut *conn)
        .await
        {
            for (name, slug, description, target_agent, instructions) in rows {
                bundle.skills.push(ProjectSkillInput {
                    name,
                    slug,
                    description,
                    target_agent,
                    instructions,
                });
            }
        }

        if let Ok(inits) = sqlx::query_as::<_, (Uuid, String, String)>(
            "SELECT id, title, status FROM project_roadmap_initiatives \
             WHERE project_id = $1 AND status <> 'archived' \
             ORDER BY position ASC, created_at ASC LIMIT 8",
        )
        .bind(pid)
        .fetch_all(&mut *conn)
        .await
        {
            for (init_id, title, status) in inits {
                if let Ok(milestones) = sqlx::query_as::<_, (String, String)>(
                    "SELECT title, status FROM project_roadmap_milestones \
                     WHERE initiative_id = $1 ORDER BY position ASC, created_at ASC",
                )
                .bind(init_id)
                .fetch_all(&mut *conn)
                .await
                {
                    let total = milestones.len();
                    let completed = milestones.iter().filter(|(_, s)| s == "completed").count();
                    let next_milestone = milestones
                        .iter()
                        .find(|(_, s)| s != "completed")
                        .map(|(t, _)| t.clone());
                    bundle.roadmap.push(RoadmapSummaryItem {
                        title,
                        status,
                        completed,
                        total,
                        next_milestone,
                    });
                }
            }
        }
        bundle.media_files = crate::project_media::load_for_project(&mut *conn, pid, None, None, 100).await;
    }

    format_prompt_block(&bundle, agent_type, query_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_matches_all_and_crew_aliases() {
        assert!(skill_matches_agent("all", "coding"));
        assert!(skill_matches_agent("all", "design"));
        assert!(skill_matches_agent("koda", "coding"));
        assert!(skill_matches_agent("coding", "koda"));
        assert!(skill_matches_agent("sora", "design"));
        assert!(skill_matches_agent("dana", "analyst"));
        assert!(skill_matches_agent("kala", "creative"));
        assert!(!skill_matches_agent("sora", "coding"));
        assert!(!skill_matches_agent("dana", "design"));
    }

    #[test]
    fn rag_memory_selection_prioritizes_matching_excerpts_and_respects_budget() {
        let docs = vec![
            MemoryDocInput {
                scope: "app".into(),
                filename: "MEMORY.md".into(),
                content: "Always keep copy concise and friendly.\n\nUse IDR formatting for menu prices.".into(),
            },
            MemoryDocInput {
                scope: "app".into(),
                filename: "PAYMENTS.md".into(),
                content: "QRIS checkout settles daily via bank transfer.\n\nReceipt emails must include tax breakdown.".into(),
            },
            MemoryDocInput {
                scope: "organization".into(),
                filename: "MEMORY.md".into(),
                content: "Kopi Kita Studio serves local cafes in Jakarta.".into(),
            },
        ];

        let selected = select_memory_excerpts(&docs, "Fix the QRIS checkout receipt tax breakdown", 400);
        assert!(selected.contains("QRIS checkout") || selected.contains("Receipt emails"));
        assert!(selected.chars().count() <= 450);
    }

    #[test]
    fn format_prompt_block_combines_all_scopes_and_filters_skills_by_agent() {
        let bundle = CrewContextBundle {
            personal_instructions: "Prefer Bahasa Indonesia for customer UI.".into(),
            organization_instructions: "Use Kopi Kita brand voice.".into(),
            app_instructions: "Keep checkout under two taps.".into(),
            memory_docs: vec![MemoryDocInput {
                scope: "app".into(),
                filename: "MEMORY.md".into(),
                content: "Primary currency is IDR.".into(),
            }],
            skills: vec![
                ProjectSkillInput {
                    name: "QRIS Checkout".into(),
                    slug: "qris-checkout".into(),
                    description: "Validate QRIS payloads".into(),
                    target_agent: "koda".into(),
                    instructions: "Always verify subtotal before generating QR.".into(),
                },
                ProjectSkillInput {
                    name: "Poster Layout".into(),
                    slug: "poster-layout".into(),
                    description: "Menu poster grid".into(),
                    target_agent: "sora".into(),
                    instructions: "Use 4px spacing grid.".into(),
                },
                ProjectSkillInput {
                    name: "Brand Tone".into(),
                    slug: "brand-tone".into(),
                    description: "Shared tone".into(),
                    target_agent: "all".into(),
                    instructions: "Keep messages warm and plain.".into(),
                },
            ],
            roadmap: vec![RoadmapSummaryItem {
                title: "Cashier V1".into(),
                status: "in_progress".into(),
                completed: 2,
                total: 3,
                next_milestone: Some("Sales reports".into()),
            }],
            media_files: Vec::new(),
        };

        let koda_block = format_prompt_block(&bundle, "coding", "update checkout").expect("block");
        assert!(koda_block.contains("Personal instructions"));
        assert!(koda_block.contains("Organization instructions"));
        assert!(koda_block.contains("App instructions"));
        assert!(koda_block.contains("Primary currency is IDR"));
        assert!(koda_block.contains("QRIS Checkout"));
        assert!(koda_block.contains("Brand Tone"));
        assert!(!koda_block.contains("Poster Layout"));
        assert!(koda_block.contains("Cashier V1"));
        assert!(koda_block.contains("Sales reports"));

        let sora_block = format_prompt_block(&bundle, "design", "menu layout").expect("block");
        assert!(sora_block.contains("Poster Layout"));
        assert!(sora_block.contains("Brand Tone"));
        assert!(!sora_block.contains("QRIS Checkout"));
    }

    #[test]
    fn format_prompt_block_includes_uploaded_media_files() {
        let bundle = CrewContextBundle {
            media_files: vec![crate::project_media::ProjectMediaEntry {
                id: Uuid::new_v4(),
                folder: String::new(),
                name: "xxx.mp4".into(),
                category: "media".into(),
                content_type: "video/mp4".into(),
                size_bytes: 1_048_576,
                public_url: "https://app.nomi.build/hooks/sites/p/media/m/xxx.mp4".into(),
            }],
            ..Default::default()
        };

        let block = format_prompt_block(&bundle, "coding", "add file xxx.mp4 into banner").expect("block");
        assert!(block.contains("Uploaded Files & Media"), "{block}");
        assert!(block.contains("xxx.mp4"), "{block}");
        assert!(block.contains("https://app.nomi.build/hooks/sites/p/media/m/xxx.mp4"), "{block}");
    }

    #[test]
    fn format_prompt_block_returns_none_when_empty() {
        let bundle = CrewContextBundle::default();
        assert!(format_prompt_block(&bundle, "coding", "hello").is_none());
    }
}
