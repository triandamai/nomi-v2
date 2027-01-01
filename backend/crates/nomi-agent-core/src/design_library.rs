use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ToolMedia;

pub const SCREENS: [(&str, &str); 16] = [
    ("take-orders", "a cashier or waiter picks items and takes the payment"),
    ("see-numbers", "totals, charts and reports"),
    ("manage-list", "many records of one kind in rows: stock, customers, orders, members, attendance"),
    ("book", "pick a date, time, seat, room, table or appointment"),
    ("browse-and-buy", "look through products, homes, jobs or places, and pick or buy one"),
    ("pay", "a wallet, card, transfer, bill, invoice or donation"),
    ("plan-work", "tasks, projects and calendars"),
    ("read", "articles, news, notes and books"),
    ("learn", "lessons, courses and progress"),
    ("talk", "chat, mail, comments and assistants"),
    ("make", "an editor or tool where a person makes or changes something"),
    ("control", "switch or set a device, music, an alarm or settings"),
    ("play", "games and quizzes"),
    ("present", "a public page that presents a company, product, person, place or event"),
    ("join", "sign up, sign in, or fill in a form"),
    ("move", "maps, deliveries and trips"),
];

pub const SUBJECTS: [(&str, &str); 12] = [
    ("culture", "art, music, film, books, a museum, a mosque"),
    ("tech", "software and tools for makers"),
    ("service", "work done for people: laundry, repairs, a studio, a freelancer's portfolio, an office, staff"),
    ("event", "a wedding, concert, community day or conference"),
    ("shop", "things for sale, except food"),
    ("food", "coffee, a warung, a restaurant, catering, groceries"),
    ("trip", "travel, hotels, vehicles for rent"),
    ("learn", "school, courses, tutoring"),
    ("money", "savings, loans, invoices, donations"),
    ("home", "houses, rooms for rent, interiors"),
    ("health", "a clinic, sport, a gym, beauty, a salon"),
    ("other", "none of these"),
];

const PUBLIC_PAGES: [&str; 3] = ["present", "read", "browse-and-buy"];
const FULLY_READABLE: &str = "yes";
const WEBSITE: &str = "website";
const SCREEN_KINDS: [&str; 3] = ["app", "dashboard", WEBSITE];
const PRINTED_PAGE_KINDS: [&str; 3] = ["layout", "poster", "editorial"];
const ONE_PIECE: &str = "screen-parts";
const SHORTEST_STEM: usize = 4;
const WORDS_THAT_SAY_LITTLE: [&str; 9] = ["and", "app", "for", "page", "site", "system", "the", "web", "website"];

const NONE_OF_ITS_WORDS: f64 = 4.0;
const ANOTHER_SUBJECT: f64 = 3.0;
const ONLY_A_PIECE: f64 = 3.0;
const SECOND_USE: f64 = 2.0;
const WEBSITE_FOR_AN_APP: f64 = 4.0;
const NOT_A_SCREEN: f64 = 1.0;
const PARTLY_READABLE: f64 = 1.0;
const SAME_CHARACTER: f64 = 0.4;
const SAME_GROUND: f64 = 0.15;
const WEAK_LOOK: f64 = 2.0;
const LUCK: f64 = 0.9;
const TOO_FAR_OFF: f64 = 10.0;

const WEAKEST: u8 = 1;
const GOOD: u8 = 2;
const STRONGEST: u8 = 3;
const ONLY_GOOD: f64 = 8.0;
const LOOK_FROM_ANOTHER_TRADE: f64 = 3.0;
const LOOK_WITH_OTHER_WORDS: f64 = 0.5;
const LOOK_WITHOUT_A_SCREEN: f64 = 0.3;
const LUCK_WITH_LOOKS: f64 = 2.0;

const TO_LEARN_FROM: &str = "design to learn from";

pub fn picture_name(letter: char) -> String {
    format!("{TO_LEARN_FROM} {letter}")
}

pub fn is_to_learn_from(picture_name: &str) -> bool {
    picture_name.starts_with(TO_LEARN_FROM)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DesignNote {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub subject: String,
    pub character: String,
    #[serde(default)]
    pub styles: Vec<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    pub uses: Vec<String>,
    pub readable: String,
    pub note: String,
    #[serde(default)]
    pub skip: String,
    #[serde(default)]
    pub palette: Vec<String>,
    #[serde(default)]
    pub level: u8,
    #[serde(default)]
    pub look: String,
    #[serde(default)]
    pub folder: String,
}

impl DesignNote {
    fn is_dark(&self) -> bool {
        self.styles.iter().any(|style| style == "dark")
    }

    fn words(&self) -> HashSet<String> {
        words(&self.title).chain(self.topics.iter().flat_map(|topic| words(topic))).collect()
    }

    fn cost(&self, wanted: &Wanted, sought: &Sought) -> Option<f64> {
        let place = self.uses.iter().position(|screen| screen == wanted.screen)?;
        let match_share = sought.share_in(&self.words());
        let is_screen = SCREEN_KINDS.contains(&self.kind.as_str());
        let is_page_about_it = PRINTED_PAGE_KINDS.contains(&self.kind.as_str()) && match_share > 0.0;
        if !is_screen && !is_page_about_it {
            return None;
        }
        let costs = [
            (place > 0, SECOND_USE),
            (self.subject != wanted.subject, ANOTHER_SUBJECT),
            (self.kind == WEBSITE && !PUBLIC_PAGES.contains(&wanted.screen), WEBSITE_FOR_AN_APP),
            (self.readable != FULLY_READABLE, PARTLY_READABLE),
            (self.topics.iter().any(|topic| topic == ONE_PIECE), ONLY_A_PIECE),
            (!is_screen, NOT_A_SCREEN),
            (self.level == WEAKEST, WEAK_LOOK),
        ];
        let words = NONE_OF_ITS_WORDS * (1.0 - match_share);
        let distance = words + costs.iter().filter(|(applies, _)| *applies).map(|(_, cost)| cost).sum::<f64>();
        (distance < TOO_FAR_OFF).then(|| distance + LUCK * luck(wanted.project_id, &self.id))
    }

    fn cost_as_look(&self, wanted: &Wanted, sought: &Sought) -> Option<f64> {
        let is_screen = SCREEN_KINDS.contains(&self.kind.as_str());
        let is_strong = self.level == STRONGEST && !self.look.is_empty();
        let fits = match wanted.style {
            Some(style) => self.folder == style && (is_strong || (self.level == GOOD && is_screen)),
            None => is_strong,
        };
        if !fits {
            return None;
        }
        let costs = [(self.subject != wanted.subject, LOOK_FROM_ANOTHER_TRADE), (!is_screen, LOOK_WITHOUT_A_SCREEN), (!is_strong, ONLY_GOOD)];
        let far = costs.iter().filter(|(applies, _)| *applies).map(|(_, cost)| cost).sum::<f64>();
        Some(far + LOOK_WITH_OTHER_WORDS * (1.0 - sought.share_in(&self.words())) + LUCK_WITH_LOOKS * luck(wanted.project_id, &self.id))
    }

    fn likeness(&self, chosen: &[&DesignNote]) -> f64 {
        let has_same_character = chosen.iter().any(|other| other.character == self.character);
        let has_same_ground = chosen.iter().any(|other| other.is_dark() == self.is_dark());
        [(has_same_character, SAME_CHARACTER), (has_same_ground, SAME_GROUND)].iter().filter(|(applies, _)| *applies).map(|(_, cost)| cost).sum()
    }
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    let words = text.split(|letter: char| !letter.is_alphanumeric()).map(str::to_lowercase);
    words.filter(|word| word.chars().count() > 2 && !WORDS_THAT_SAY_LITTLE.contains(&word.as_str()))
}

fn is_same_word(one: &str, other: &str) -> bool {
    let (short, long) = if one.len() <= other.len() { (one, other) } else { (other, one) };
    long.strip_suffix('s').unwrap_or(long) == short || long == short || (short.chars().count() >= SHORTEST_STEM && long.starts_with(short))
}

fn has_word(words: &HashSet<String>, sought: &str) -> bool {
    words.iter().any(|word| is_same_word(word, sought))
}

struct Sought {
    weights: Vec<(String, f64)>,
}

impl Sought {
    fn new(like: &str, designs: &[DesignNote]) -> Self {
        let asked: HashSet<String> = words(like).collect();
        let total = designs.len() as f64;
        let in_designs: Vec<HashSet<String>> = designs.iter().map(DesignNote::words).collect();
        let held_by = |word: &String| in_designs.iter().filter(|words| has_word(words, word)).count() as f64;
        let weights = asked.into_iter().map(|word| (held_by(&word), word)).filter(|(held, _)| *held > 0.0);
        Self { weights: weights.map(|(held, word)| (word, (total / held).ln())).collect() }
    }

    fn share_in(&self, words: &HashSet<String>) -> f64 {
        let all: f64 = self.weights.iter().map(|(_, weight)| weight).sum();
        if all == 0.0 {
            return 0.0;
        }
        self.weights.iter().filter(|(word, _)| has_word(words, word)).map(|(_, weight)| weight).sum::<f64>() / all
    }
}

#[derive(Clone, Copy)]
pub struct Wanted<'a> {
    pub screen: &'a str,
    pub like: &'a str,
    pub subject: &'a str,
    pub style: Option<&'a str>,
    pub seen: &'a [String],
    pub project_id: Uuid,
}

fn luck(project_id: Uuid, design_id: &str) -> f64 {
    let mut hasher = DefaultHasher::new();
    (project_id, design_id).hash(&mut hasher);
    hasher.finish() as f64 / u64::MAX as f64
}

pub fn choose<'a>(designs: &'a [DesignNote], wanted: &Wanted, count: usize) -> Vec<&'a DesignNote> {
    let sought = Sought::new(wanted.like, designs);
    cheapest(designs, wanted, count, |design| design.cost(wanted, &sought))
}

pub fn choose_looks<'a>(designs: &'a [DesignNote], wanted: &Wanted, count: usize) -> Vec<&'a DesignNote> {
    let sought = Sought::new(wanted.like, designs);
    cheapest(designs, wanted, count, |design| design.cost_as_look(wanted, &sought))
}

fn cheapest<'a>(designs: &'a [DesignNote], wanted: &Wanted, count: usize, cost: impl Fn(&DesignNote) -> Option<f64>) -> Vec<&'a DesignNote> {
    let fits: Vec<(&DesignNote, f64)> = designs.iter().filter_map(|design| Some((design, cost(design)?))).collect();
    let (seen, fresh): (Vec<_>, Vec<_>) = fits.into_iter().partition(|(design, _)| wanted.seen.contains(&design.id));
    let mut chosen: Vec<&DesignNote> = Vec::new();
    for mut group in [fresh, seen] {
        while chosen.len() < count {
            let best = group.iter().enumerate().min_by(|(_, (a, left)), (_, (b, right))| (left + a.likeness(&chosen)).total_cmp(&(right + b.likeness(&chosen))));
            let Some(at) = best.map(|(at, _)| at) else { break };
            chosen.push(group.swap_remove(at).0);
        }
    }
    chosen
}

#[async_trait]
pub trait DesignLibrary: Send + Sync {
    async fn designs(&self) -> Arc<Vec<DesignNote>>;

    async fn picture(&self, _design_id: &str, _name: String) -> Option<ToolMedia> {
        None
    }
}

pub type SharedDesignLibrary = Arc<dyn DesignLibrary>;

pub struct NoDesignLibrary;

#[async_trait]
impl DesignLibrary for NoDesignLibrary {
    async fn designs(&self) -> Arc<Vec<DesignNote>> {
        Arc::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn design(id: &str, change: impl FnOnce(&mut DesignNote)) -> DesignNote {
        let mut design = DesignNote {
            id: id.into(),
            title: format!("Design {id}"),
            kind: "app".into(),
            subject: "food".into(),
            character: "calm".into(),
            uses: vec!["take-orders".into()],
            readable: "yes".into(),
            note: "Layout: The order is on the left.".into(),
            ..DesignNote::default()
        };
        change(&mut design);
        design
    }

    fn many(count: usize, prefix: &str, change: impl Fn(&mut DesignNote)) -> Vec<DesignNote> {
        (0..count).map(|at| design(&format!("{prefix}{at}"), &change)).collect()
    }

    fn ids(designs: &[DesignNote], project: u128, seen: &[String], count: usize) -> Vec<String> {
        let wanted = Wanted { screen: "take-orders", like: "", subject: "food", style: None, seen, project_id: Uuid::from_u128(project) };
        choose(designs, &wanted, count).into_iter().map(|design| design.id.clone()).collect()
    }

    #[test]
    fn people_do_the_same_thing_on_every_chosen_screen() {
        let designs = [design("report", |d| d.uses = vec!["see-numbers".into()]), design("till", |_| {})];
        assert_eq!(ids(&designs, 1, &[], 3), ["till"], "two designs that fit are not made up from one");
        assert!(ids(&designs[..1], 1, &[], 3).is_empty());
    }

    #[test]
    fn the_same_subject_comes_first_whoever_asks() {
        let mut designs = many(20, "shop", |d| d.subject = "shop".into());
        designs.extend(many(3, "food", |_| {}));
        for project in 0..40 {
            assert!(ids(&designs, project, &[], 1)[0].starts_with("food"), "project {project}");
        }
    }

    #[test]
    fn an_app_learns_from_an_app_and_a_public_page_from_a_website() {
        let website = design("site", |d| d.kind = WEBSITE.into());
        let designs = [website, design("app", |_| {})];
        assert!((0..40).all(|project| ids(&designs, project, &[], 1) == ["app"]));
        let pages: Vec<DesignNote> = designs.iter().cloned().map(|d| DesignNote { uses: vec!["present".into()], ..d }).collect();
        let first = |project| choose(&pages, &Wanted { screen: "present", like: "", subject: "food", style: None, seen: &[], project_id: Uuid::from_u128(project) }, 1)[0].id.clone();
        assert!((0..40).any(|project| first(project) == "site"));
    }

    #[test]
    fn a_screen_that_can_be_read_fully_wins_most_of_the_time() {
        let designs = [design("half", |d| d.readable = "partly".into()), design("full", |_| {})];
        let full = (0..200).filter(|project| ids(&designs, *project, &[], 1) == ["full"]).count();
        assert!(full > 150, "{full} of 200");
    }

    #[test]
    fn the_three_differ_from_each_other_most_of_the_time() {
        let mut designs = many(10, "calm", |_| {});
        designs.push(design("bold", |d| d.character = "bold".into()));
        designs.push(design("dark", |d| {
            d.character = "crafted".into();
            d.styles = vec!["dark".into()];
        }));
        let differ = (0..200).filter(|project| ids(&designs, *project, &[], 3).iter().any(|id| id == "bold" || id == "dark")).count();
        assert!(differ > 150, "{differ} of 200");
    }

    fn like(designs: &[DesignNote], words: &str, screen: &str) -> Vec<String> {
        let wanted = Wanted { screen, like: words, subject: "event", style: None, seen: &[], project_id: Uuid::from_u128(1) };
        choose(designs, &wanted, 1).into_iter().map(|design| design.id.clone()).collect()
    }

    #[test]
    fn a_design_about_the_same_thing_wins_and_common_words_count_less() {
        let mut designs = many(30, "shop", |d| d.title = "Online shop".into());
        designs.push(design("coffee", |d| d.topics = vec!["coffee".into(), "restaurant-and-food-stall".into()]));
        designs.push(design("shift", |d| d.title = "Attendance table".into()));
        assert_eq!(like(&designs, "coffee shop till", "take-orders"), ["coffee"]);
        assert_eq!(like(&designs, "staff attendances app", "take-orders"), ["shift"]);
        designs.push(design("team", |d| d.title = "Member admin".into()));
        assert_eq!(like(&designs, "gym membership", "take-orders"), ["team"]);
        designs.push(design("wheels", |d| d.topics = vec!["cars-and-transport".into()]));
        assert_eq!(like(&designs, "car rental", "take-orders"), ["wheels"]);
        assert!(like(&designs, "app", "take-orders")[0].len() > 2, "a word that says little picks nothing special");
    }

    #[test]
    fn a_printed_card_only_helps_when_it_is_about_the_same_thing() {
        let card = design("card", |d| {
            d.kind = "layout".into();
            d.subject = "event".into();
            d.uses = vec!["present".into()];
            d.topics = vec!["wedding".into()];
        });
        let page = design("page", |d| d.uses = vec!["present".into()]);
        let designs = [card, page];
        assert_eq!(like(&designs, "wedding invitation", "present"), ["card"]);
        assert_eq!(like(&designs, "company profile", "present"), ["page"]);
        assert!(like(&designs[..1], "company profile", "present").is_empty());
        let envelope = DesignNote { kind: "brand".into(), ..designs[0].clone() };
        assert!(like(&[envelope], "wedding invitation", "present").is_empty());
    }

    #[test]
    fn a_whole_screen_wins_from_one_piece_of_a_screen() {
        let designs = [design("piece", |d| d.topics = vec![ONE_PIECE.into()]), design("whole", |d| d.uses = vec!["see-numbers".into(), "take-orders".into()])];
        assert!((0..40).all(|project| ids(&designs, project, &[], 1) == ["whole"]));
    }

    #[test]
    fn a_design_that_is_too_far_off_is_left_out() {
        let startup = design("startup", |d| {
            d.kind = "website".into();
            d.subject = "tech".into();
            d.uses = vec!["present".into(), "join".into()];
        });
        assert!(like(&[startup.clone()], "community events", "join").is_empty());
        assert_eq!(like(&[startup], "community events", "present"), ["startup"]);
        let till = design("till", |_| ());
        assert_eq!(like(&[till], "laundry order desk", "take-orders"), ["till"]);
    }

    #[test]
    fn nobody_gets_a_design_twice_while_there_are_others() {
        let designs = many(5, "till", |_| {});
        let first = ids(&designs, 1, &[], 3);
        let second = ids(&designs, 1, &first, 3);
        assert!(second[..2].iter().all(|id| !first.contains(id)), "{first:?} then {second:?}");
        assert_eq!(second.len(), 3, "a used design is better than none");
    }

    #[test]
    fn the_same_request_gives_people_different_designs_and_one_app_always_the_same() {
        let designs = many(12, "till", |_| {});
        let sets: HashSet<Vec<String>> = (0..20).map(|project| ids(&designs, project, &[], 3)).collect();
        assert!(sets.len() > 10, "{} different sets for 20 people", sets.len());
        assert_eq!(ids(&designs, 7, &[], 3), ids(&designs, 7, &[], 3));
    }

    #[test]
    fn the_only_dark_design_is_not_in_every_set() {
        let mut designs = many(14, "light", |_| ());
        designs.push(design("dark", |d| d.styles = vec!["dark".into()]));
        let times = (0..200).filter(|project| ids(&designs, *project, &[], 3).contains(&"dark".to_string())).count();
        assert!((40..100).contains(&times), "in {times} of 200 sets");
    }

    fn strong(id: &str, change: impl FnOnce(&mut DesignNote)) -> DesignNote {
        design(id, |d| {
            d.kind = WEBSITE.into();
            d.uses = vec!["present".into()];
            d.level = STRONGEST;
            d.look = "Black on cream, huge numbers.".into();
            change(d);
        })
    }

    fn look_ids(designs: &[DesignNote], project: u128, seen: &[String]) -> Vec<String> {
        look_ids_in(None, designs, project, seen)
    }

    fn look_ids_in(style: Option<&str>, designs: &[DesignNote], project: u128, seen: &[String]) -> Vec<String> {
        let wanted = Wanted { screen: "take-orders", like: "coffee shop till", subject: "food", style, seen, project_id: Uuid::from_u128(project) };
        choose_looks(designs, &wanted, 3).into_iter().map(|design| design.id.clone()).collect()
    }

    #[test]
    fn a_look_comes_from_the_strongest_designs_whatever_screen_they_show() {
        let mut designs = many(20, "till", |d| d.level = 2);
        designs.push(design("unrated", |_| {}));
        designs.push(strong("no-reason", |d| d.look = String::new()));
        designs.extend((0..4).map(|at| strong(&format!("strong{at}"), |_| {})));
        for project in 0..40 {
            assert!(look_ids(&designs, project, &[]).iter().all(|id| id.starts_with("strong")), "project {project}");
        }
        assert!(look_ids(&designs[..21], 1, &[]).is_empty(), "a design nobody called strong is not a look");
    }

    #[test]
    fn a_look_from_the_same_trade_comes_first_and_people_get_different_ones() {
        let mut designs: Vec<DesignNote> = (0..30).map(|at| strong(&format!("tech{at}"), |d| d.subject = "tech".into())).collect();
        designs.extend((0..9).map(|at| strong(&format!("food{at}"), |_| {})));
        let sets: Vec<Vec<String>> = (0..30).map(|project| look_ids(&designs, project, &[])).collect();
        assert!(sets.iter().flatten().all(|id| id.starts_with("food")), "{sets:?}");
        assert!(sets.iter().collect::<HashSet<_>>().len() > 15);
        let second = look_ids(&designs, 1, &sets[1]);
        assert!(second.iter().all(|id| !sets[1].contains(id)), "{second:?}");
    }

    #[test]
    fn a_named_style_only_gets_looks_of_that_style() {
        let mut designs: Vec<DesignNote> = (0..9).map(|at| strong(&format!("bold{at}"), |d| d.folder = "bold".into())).collect();
        designs.extend((0..3).map(|at| {
            strong(&format!("retro{at}"), |d| {
                d.folder = "retro".into();
                d.subject = "tech".into();
            })
        }));
        for project in 0..40 {
            assert!(look_ids_in(Some("retro"), &designs, project, &[]).iter().all(|id| id.starts_with("retro")), "project {project}");
        }
        let layouts = Wanted { screen: "present", like: "", subject: "food", style: Some("retro"), seen: &[], project_id: Uuid::from_u128(1) };
        assert!(choose(&designs, &layouts, 1)[0].id.starts_with("bold"), "a layout comes from the same kind of screen, whatever its style");
    }

    #[test]
    fn a_style_with_few_strong_designs_is_filled_with_good_screens_of_that_style() {
        let soft = |d: &mut DesignNote| d.folder = "soft".into();
        let mut designs = vec![strong("strong", soft), design("weak", |d| (d.level, d.folder) = (1, "soft".into())), design("unrated", soft)];
        designs.push(design("poster", |d| (d.level, d.folder, d.kind) = (2, "soft".into(), "poster".into())));
        designs.extend(many(4, "good", |d| (d.level, d.folder) = (2, "soft".into())));
        for project in 0..40 {
            let looks = look_ids_in(Some("soft"), &designs, project, &[]);
            assert!(looks[0] == "strong" && looks[1].starts_with("good") && looks[2].starts_with("good"), "{looks:?}");
        }
    }

    #[test]
    fn a_library_without_that_style_gives_no_look_of_it() {
        let designs: Vec<DesignNote> = (0..4).map(|at| strong(&format!("strong{at}"), |_| {})).collect();
        assert!(look_ids_in(Some("elegant"), &designs, 1, &[]).is_empty());
    }

    #[test]
    fn nomi_and_the_library_use_the_same_style_names() {
        let folders = ["minimalist", "professional", "bold", "elegant", "editorial", "playful", "retro", "futuristic", "natural", "soft", "nusantara"];
        assert_eq!(nomi_craft_skills::named_style::Style::ALL.map(|style| style.key()), folders);
    }

    #[test]
    fn a_weak_screen_is_only_used_when_there_is_no_better_one() {
        let designs = [design("weak", |d| d.level = 1), design("fine", |d| d.level = 2)];
        assert!((0..40).all(|project| ids(&designs, project, &[], 1) == ["fine"]));
        assert_eq!(ids(&designs[..1], 1, &[], 1), ["weak"]);
    }

    #[test]
    fn nomi_and_the_library_use_the_same_words() {
        let categories = include_str!("../../../../refs/src/lib/categories.ts");
        let keys = |group: &str| -> Vec<&str> {
            let list = categories.split(&format!("export const {group} = [")).nth(1).unwrap().split("] as const").next().unwrap();
            list.lines().filter_map(|line| line.trim().strip_prefix("category('")?.split('\'').next()).collect()
        };
        assert_eq!(keys("USES"), SCREENS.map(|(key, _)| key));
        assert_eq!(keys("SUBJECTS"), SUBJECTS.map(|(key, _)| key));
    }
}
