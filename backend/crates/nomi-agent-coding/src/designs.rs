use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::brand_kit;
use nomi_agent_core::build_flow::{app_exists, build_first_project, facts};
use nomi_agent_core::design_library::{choose, DesignLibrary, DesignNote, TasteCard, Wanted, SCREENS, SUBJECTS};
use nomi_agent_core::project_name::{IN_ENGLISH, MAIN_SCREEN, MOST_OTHER_SCREENS, OTHER_SCREENS, SUBJECT};
use nomi_agent_core::prompts::{DESIGNS_FOR_THE_LAYOUT_ONLY, DESIGNS_TO_LEARN_FROM, DESIGN_THE_APP_KEEPS};

const FOR_THE_MAIN_SCREEN: usize = 3;
const LAYOUT_LINES: [&str; 2] = ["Layout:", "Worth learning:"];
const ANY_SUBJECT: &str = "other";

struct Asked<'a> {
    main: &'a str,
    others: Vec<&'a str>,
    subject: &'static str,
    like: &'a str,
}

fn known_screen(name: &str) -> Option<&'static str> {
    SCREENS.iter().map(|(screen, _)| *screen).find(|screen| *screen == name.trim())
}

fn asked(input: &Value) -> Option<Asked<'_>> {
    let main = known_screen(input.get(MAIN_SCREEN)?.as_str()?)?;
    let mut others: Vec<&str> = Vec::new();
    for screen in input.get(OTHER_SCREENS).and_then(Value::as_array).into_iter().flatten().filter_map(|screen| known_screen(screen.as_str()?)) {
        if screen != main && !others.contains(&screen) && others.len() < MOST_OTHER_SCREENS {
            others.push(screen);
        }
    }
    let said = input.get(SUBJECT).and_then(Value::as_str).unwrap_or_default().trim();
    let subject = SUBJECTS.iter().map(|(subject, _)| *subject).find(|subject| *subject == said).unwrap_or(ANY_SUBJECT);
    let like = input.get(IN_ENGLISH).and_then(Value::as_str).unwrap_or_default();
    Some(Asked { main, others, subject, like })
}

struct Lesson {
    design_id: String,
    text: String,
}

fn letter(place: usize) -> char {
    (b'A' + place as u8) as char
}

fn only_layout(note: &str) -> String {
    note.lines().filter(|line| LAYOUT_LINES.iter().any(|kept| line.starts_with(kept))).collect::<Vec<_>>().join("\n")
}

fn lesson(design: &DesignNote, whole: bool) -> Lesson {
    let mut text = if whole { design.note.clone() } else { only_layout(&design.note) };
    if whole && !design.palette.is_empty() {
        text.push_str(&format!("\nIts colours: {}", design.palette.join(", ")));
    }
    if !design.skip.is_empty() {
        text.push_str(&format!("\nLeave out: {}", design.skip));
    }
    Lesson { design_id: design.id.clone(), text }
}

fn from_card(card: TasteCard) -> Lesson {
    Lesson { design_id: card.name, text: card.text }
}

fn does(screen: &str) -> &'static str {
    SCREENS.iter().find(|(key, _)| *key == screen).map_or("", |(_, about)| about)
}

async fn designs_seen(conn: &mut PgConnection, user_id: Uuid) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT DISTINCT d.design_id FROM project_designs d JOIN projects p ON p.id = d.project_id WHERE p.user_id = $1").bind(user_id).fetch_all(conn).await
}

async fn has_own_brand(conn: &mut PgConnection, project_id: Uuid) -> Result<bool, sqlx::Error> {
    let org_id: Option<Uuid> = sqlx::query_scalar("SELECT org_id FROM projects WHERE id = $1").bind(project_id).fetch_one(&mut *conn).await?;
    Ok(match org_id {
        Some(org_id) => brand_kit::default_for_org(conn, org_id).await?.is_some(),
        None => false,
    })
}

async fn may_be_given(conn: &mut PgConnection, session_id: Uuid, project_id: Uuid) -> Result<bool, sqlx::Error> {
    let already_given: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project_designs WHERE project_id = $1)").bind(project_id).fetch_one(&mut *conn).await?;
    Ok(!already_given && !app_exists(&mut *conn, project_id).await? && facts(conn, session_id).await?.approved_version.is_none())
}

pub async fn give(conn: &mut PgConnection, library: &dyn DesignLibrary, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<Option<String>, sqlx::Error> {
    let (Some(asked), Some(project_id)) = (asked(input), build_first_project(&mut *conn, session_id).await) else { return Ok(None) };
    if !may_be_given(&mut *conn, session_id, project_id).await? {
        return Ok(None);
    }
    let mut seen = designs_seen(&mut *conn, user_id).await?;
    let own_brand = has_own_brand(&mut *conn, project_id).await?;
    let designs = library.designs().await;

    let mut lessons: Vec<Lesson> = Vec::new();
    let mut parts = vec![DESIGNS_TO_LEARN_FROM.to_string()];
    if own_brand {
        parts.push(DESIGNS_FOR_THE_LAYOUT_ONLY.to_string());
    }
    let screens = std::iter::once((asked.main, FOR_THE_MAIN_SCREEN)).chain(asked.others.iter().map(|screen| (*screen, 1)));
    for (at, (screen, count)) in screens.enumerate() {
        let is_main = at == 0;
        let chosen = choose(&designs, &Wanted { screen, like: asked.like, subject: asked.subject, seen: &seen, project_id }, count);
        if chosen.is_empty() {
            continue;
        }
        parts.push(format!("## {}: {}", if is_main { "The main screen" } else { "Another screen, for its layout" }, does(screen)));
        for design in chosen {
            let lesson = lesson(design, is_main && !own_brand);
            parts.push(format!("### {}\n{}", letter(lessons.len()), lesson.text));
            seen.push(design.id.clone());
            lessons.push(lesson);
        }
    }
    if lessons.is_empty() {
        let Some(card) = library.closest_card(asked.like, &seen).map(from_card) else { return Ok(None) };
        parts.push(format!("### {}\n{}", letter(0), card.text));
        lessons.push(card);
    }
    let fonts = library.fonts();
    if !own_brand && !fonts.is_empty() {
        parts.push(format!("Choose the fonts from this list, by what suits the app: {}.", fonts.join(", ")));
    }
    remember(conn, project_id, &lessons).await?;
    Ok(Some(parts.join("\n\n")))
}

async fn remember(conn: &mut PgConnection, project_id: Uuid, lessons: &[Lesson]) -> Result<(), sqlx::Error> {
    let places: Vec<i32> = (0..lessons.len() as i32).collect();
    let (ids, texts): (Vec<String>, Vec<String>) = lessons.iter().map(|lesson| (lesson.design_id.clone(), lesson.text.clone())).unzip();
    sqlx::query(
        "INSERT INTO project_designs (project_id, place, design_id, lesson) SELECT $1, * FROM unnest($2::int[], $3::text[], $4::text[]) ON CONFLICT DO NOTHING",
    )
    .bind(project_id)
    .bind(places)
    .bind(ids)
    .bind(texts)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn built_from(conn: &mut PgConnection, project_id: Uuid, said: &str) -> Result<(), sqlx::Error> {
    let Some(place) = said.trim().chars().next().map(|first| first.to_ascii_uppercase()).filter(char::is_ascii_uppercase).map(|first| (first as u8 - b'A') as i32) else {
        return Ok(());
    };
    sqlx::query(
        "UPDATE project_designs SET is_base = (place = $2) WHERE project_id = $1 \
         AND EXISTS (SELECT 1 FROM project_designs WHERE project_id = $1 AND place = $2) \
         AND NOT EXISTS (SELECT 1 FROM project_designs WHERE project_id = $1 AND is_base)",
    )
    .bind(project_id)
    .bind(place)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn kept(conn: &mut PgConnection, session_id: Uuid) -> Result<Option<String>, sqlx::Error> {
    let Some(project_id) = build_first_project(&mut *conn, session_id).await else { return Ok(None) };
    let lessons: Vec<(String, bool)> =
        sqlx::query_as("SELECT lesson, is_base FROM project_designs WHERE project_id = $1 ORDER BY place").bind(project_id).fetch_all(conn).await?;
    if let Some((base, _)) = lessons.iter().find(|(_, is_base)| *is_base) {
        return Ok(Some(format!("{DESIGN_THE_APP_KEEPS}\n\n{base}")));
    }
    let given: Vec<String> = lessons.iter().enumerate().map(|(place, (lesson, _))| format!("### {}\n{lesson}", letter(place))).collect();
    Ok((!given.is_empty()).then(|| format!("{DESIGNS_TO_LEARN_FROM}\n\n{}", given.join("\n\n"))))
}
