use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use nomi_agent_core::brand_kit;
use nomi_agent_core::build_flow::{app_exists, build_first_project, facts};
use nomi_agent_core::design_library::{choose, choose_looks, picture_name, DesignLibrary, DesignNote, Wanted, SCREENS, SUBJECTS};
use nomi_agent_core::what_was_asked::named_style;
use nomi_agent_core::mcp_ops::is_reference_site;
use nomi_agent_core::project_name::{IN_ENGLISH, MAIN_SCREEN, MOST_OTHER_SCREENS, OTHER_SCREENS, SUBJECT};
use nomi_agent_core::ToolMedia;
use nomi_craft_skills::named_style::Style;

use crate::pictures::can_be_made;
use nomi_agent_core::prompts::{DESIGNS_ARE_IN_HAND, DESIGN_NEEDS_OWN_PICTURES, DESIGN_PICTURES_FOLLOW, DESIGNS_FOR_THE_LAYOUT_ONLY, DESIGNS_TO_LEARN_FROM, DESIGN_THE_APP_KEEPS};

const TO_PICK_FROM: usize = 3;
const LAYOUT_LINES: [&str; 2] = ["Layout:", "Worth learning:"];
const ANY_SUBJECT: &str = "other";

struct Asked<'a> {
    main: &'a str,
    others: Vec<&'a str>,
    subject: &'static str,
    like: &'a str,
}

impl Asked<'_> {
    fn wanted<'a>(&'a self, screen: &'a str, seen: &'a [String], project_id: Uuid) -> Wanted<'a> {
        Wanted { screen, like: self.like, subject: self.subject, style: None, seen, project_id }
    }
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

#[derive(Clone, Copy, PartialEq)]
enum Teaches {
    Everything,
    TheLook,
    TheLayout,
}

pub struct Given {
    pub text: String,
    with_pictures: Vec<String>,
}

fn letter(place: usize) -> char {
    (b'A' + place as u8) as char
}

fn is_about_layout(line: &str) -> bool {
    LAYOUT_LINES.iter().any(|kept| line.starts_with(kept))
}

fn lines_where(note: &str, kept: impl Fn(&str) -> bool) -> String {
    note.lines().filter(|line| kept(line)).collect::<Vec<_>>().join("\n")
}

fn lesson(design: &DesignNote, teaches: Teaches) -> Lesson {
    let mut text = match teaches {
        Teaches::Everything => design.note.clone(),
        Teaches::TheLook => {
            let look = if design.look.is_empty() { String::new() } else { format!("Look: {}\n", design.look) };
            look + &lines_where(&design.note, |line| !line.starts_with(LAYOUT_LINES[0]))
        }
        Teaches::TheLayout => lines_where(&design.note, is_about_layout),
    };
    if teaches != Teaches::TheLayout && !design.palette.is_empty() {
        text.push_str(&format!("\nIts colours: {}", design.palette.join(", ")));
    }
    if !design.skip.is_empty() {
        text.push_str(&format!("\nLeave out: {}", design.skip));
    }
    Lesson { design_id: design.id.clone(), text }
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

pub async fn in_hand(conn: &mut PgConnection, session_id: Uuid, call: &Value) -> Result<Option<&'static str>, sqlx::Error> {
    if !call["server"].as_str().is_some_and(is_reference_site) {
        return Ok(None);
    }
    let builds_from_them: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project_designs d JOIN projects p ON p.id = d.project_id WHERE p.session_id = $1 AND p.status <> 'ready')")
            .bind(session_id)
            .fetch_one(conn)
            .await?;
    Ok(builds_from_them.then_some(DESIGNS_ARE_IN_HAND))
}

fn looks<'a>(designs: &'a [DesignNote], wanted: Wanted, style: Option<Style>) -> (String, Vec<&'a DesignNote>) {
    if let Some(style) = style.map(Style::key) {
        let in_that_style = choose_looks(designs, &Wanted { style: Some(style), ..wanted }, TO_PICK_FROM);
        if !in_that_style.is_empty() {
            return (format!("The look of the whole app, in the {style} style they asked for: pick one"), in_that_style);
        }
    }
    ("The look of the whole app: pick one".to_string(), choose_looks(designs, &wanted, TO_PICK_FROM))
}

pub async fn give(conn: &mut PgConnection, library: &dyn DesignLibrary, session_id: Uuid, user_id: Uuid, input: &Value) -> Result<Option<Given>, sqlx::Error> {
    let (Some(asked), Some(project_id)) = (asked(input), build_first_project(&mut *conn, session_id).await) else { return Ok(None) };
    if !may_be_given(&mut *conn, session_id, project_id).await? {
        return Ok(None);
    }
    let mut seen = designs_seen(&mut *conn, user_id).await?;
    let own_brand = has_own_brand(&mut *conn, project_id).await?;
    let designs = library.designs().await;

    let mut groups: Vec<(String, Teaches, Vec<&DesignNote>)> = Vec::new();
    let (looks_heading, looks) = if own_brand { Default::default() } else { looks(&designs, asked.wanted(asked.main, &seen, project_id), named_style(&mut *conn, session_id).await) };
    let (main_teaches, for_the_main_screen) = match (own_brand, looks.is_empty()) {
        (true, _) => (Teaches::TheLayout, TO_PICK_FROM),
        (false, true) => (Teaches::Everything, TO_PICK_FROM),
        (false, false) => (Teaches::TheLayout, 1),
    };
    seen.extend(looks.iter().map(|design| design.id.clone()));
    groups.push((looks_heading, Teaches::TheLook, looks));
    let others = asked.others.iter().map(|screen| (*screen, "Another screen, for its layout", Teaches::TheLayout, 1));
    for (screen, heading, teaches, count) in std::iter::once((asked.main, "The main screen", main_teaches, for_the_main_screen)).chain(others) {
        let chosen = choose(&designs, &asked.wanted(screen, &seen, project_id), count);
        seen.extend(chosen.iter().map(|design| design.id.clone()));
        groups.push((format!("{heading}: {}", does(screen)), teaches, chosen));
    }

    let with_pictures: Vec<String> = groups.iter().flat_map(|(_, _, chosen)| chosen.iter().map(|design| design.id.clone())).collect();
    let mut lessons: Vec<Lesson> = Vec::new();
    let mut parts = vec![DESIGNS_TO_LEARN_FROM.to_string()];
    if own_brand {
        parts.push(DESIGNS_FOR_THE_LAYOUT_ONLY.to_string());
    }
    for (heading, teaches, chosen) in groups.into_iter().filter(|(_, _, chosen)| !chosen.is_empty()) {
        parts.push(format!("## {heading}"));
        for design in chosen {
            let lesson = lesson(design, teaches);
            parts.push(format!("### {}\n{}", letter(lessons.len()), lesson.text));
            lessons.push(lesson);
        }
    }
    if lessons.is_empty() {
        return Ok(None);
    }
    if can_be_made(&mut *conn, session_id, user_id).await {
        parts.push(DESIGN_NEEDS_OWN_PICTURES.to_string());
    }
    remember(conn, project_id, &lessons).await?;
    Ok(Some(Given { text: parts.join("\n\n"), with_pictures }))
}

impl Given {
    pub async fn pictures(&self, library: &dyn DesignLibrary) -> Vec<(char, ToolMedia)> {
        let asked = self.with_pictures.iter().enumerate().map(|(place, id)| async move {
            let letter = letter(place);
            library.picture(id, picture_name(letter)).await.map(|picture| (letter, picture))
        });
        futures_util::future::join_all(asked).await.into_iter().flatten().collect()
    }
}

pub fn pictures_follow(letters: impl Iterator<Item = char>) -> String {
    DESIGN_PICTURES_FOLLOW.replace("{letters}", &letters.map(String::from).collect::<Vec<_>>().join(", "))
}

pub async fn base(conn: &mut PgConnection, project_id: Uuid) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT design_id, lesson FROM project_designs WHERE project_id = $1 AND is_base").bind(project_id).fetch_optional(conn).await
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
