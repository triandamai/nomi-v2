#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Minimalist,
    Professional,
    Bold,
    Elegant,
    Editorial,
    Playful,
    Retro,
    Futuristic,
    Natural,
    Soft,
    Nusantara,
}

impl Style {
    pub const ALL: [Style; 11] = [
        Style::Minimalist,
        Style::Professional,
        Style::Bold,
        Style::Elegant,
        Style::Editorial,
        Style::Playful,
        Style::Retro,
        Style::Futuristic,
        Style::Natural,
        Style::Soft,
        Style::Nusantara,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Style::Minimalist => "minimalist",
            Style::Professional => "professional",
            Style::Bold => "bold",
            Style::Elegant => "elegant",
            Style::Editorial => "editorial",
            Style::Playful => "playful",
            Style::Retro => "retro",
            Style::Futuristic => "futuristic",
            Style::Natural => "natural",
            Style::Soft => "soft",
            Style::Nusantara => "nusantara",
        }
    }
}

struct Wish {
    style: Style,
    wanted: bool,
    by_name: bool,
}

const STYLE_STEM: &str = "minimalis";
const SHORT_FORM: &str = "minimal";
const PLAIN_WORDS: &[&str] = &["clean", "simpel", "simple", "sederhana", "bersih", "polos"];
const LOOK_WORDS: &[&str] = &["design", "designs", "desain", "style", "gaya", "look", "tampilan", "layout", "ui", "aesthetic", "estetika"];
const SAYS_A_LOOK: &[(Style, &[&str])] = &[
    (Style::Professional, &["profesional", "professional", "corporate", "korporat"]),
    (Style::Bold, &["mencolok", "ngejreng", "brutalist", "brutalis"]),
    (Style::Elegant, &["elegan", "elegant", "mewah", "berkelas", "luxury", "luxurious"]),
    (Style::Playful, &["playful", "ceria", "lucu", "imut", "cute"]),
    (Style::Retro, &["retro", "vintage", "jadul", "klasik", "classic", "tempodulu"]),
    (Style::Futuristic, &["futuristik", "futuristic", "cyberpunk", "scifi"]),
];
const OFTEN_SOMETHING_ELSE: &[(Style, &[&str])] = &[
    (Style::Professional, &["formal"]),
    (Style::Bold, &["bold", "berani"]),
    (Style::Elegant, &["premium"]),
    (Style::Editorial, &["editorial", "majalah", "magazine"]),
    (Style::Playful, &["kartun", "cartoon"]),
    (Style::Futuristic, &["canggih"]),
    (Style::Natural, &["natural", "alami", "organik", "organic", "rustic", "rustik", "earthtone"]),
    (Style::Soft, &["soft", "pastel", "kalem", "lembut", "feminin", "feminine"]),
    (Style::Nusantara, &["nusantara", "tradisional", "traditional", "etnik", "ethnic", "batik", "wayang", "adat"]),
];
const TWO_WORDS: &[(&str, &str)] = &[("tempo dulu", "tempodulu"), ("sci-fi", "scifi"), ("earth tone", "earthtone")];
const COLOURS: &[&str] = &["warna", "color", "colors", "colour", "colours"];
const SEEN_AS: &[&str] = &["kelihatan", "keliatan", "terlihat", "terkesan", "kesan", "nuansa", "bernuansa", "looks", "feel", "vibe"];
const WHAT_IS_BUILT: &[&str] = &["website", "web", "situs", "site", "page", "halaman", "dashboard"];
const MORE_OF_IT: &[&str] = &["lebih", "kurang", "more"];
const AFTER_A_BARE_WISH: &[&str] = &["aja", "saja", "ya", "dong", "please", "dan", "and"];
const BETWEEN_LOOK_AND_WORD: &[&str] = &["yang", "yg", "harus", "lebih", "super", "is", "should", "be", "dan", "and", "modern"];
const SOLD_AS_MINIMALIST: &[&str] = &[
    "rumah", "hunian", "perumahan", "properti", "furniture", "furnitur", "mebel", "perabot", "dapur", "interior", "lemari", "meja", "kursi", "sofa", "house", "houses",
    "home", "homes",
];
const BEFORE_A_WISH: &[&str] = &["yang", "yg", "a", "an", "the", "so", "be", "make", "it", "use", "pakai", "pake", "jadi", "dibuat", "bikin"];
const TURNS_DOWN: &[&str] = &["jangan", "bukan", "not", "don't", "dont", "no", "without", "tanpa", "terlalu", "too"];
const NOT: &[&str] = &["gak", "ga", "nggak", "ngga", "enggak", "tidak", "tak"];
const WANT: &[&str] = &["mau", "usah", "perlu", "pengen", "ingin", "suka"];

fn words(clause: &str) -> Vec<String> {
    clause
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| !word.is_empty())
        .map(|word| word.strip_suffix("nya").unwrap_or(word).to_string())
        .collect()
}

fn names_minimalist(words: &[String], at: usize) -> bool {
    let word = words[at].as_str();
    let before = at.checked_sub(1).map(|i| words[i].as_str());
    let after = words.get(at + 1).map(String::as_str);
    if word.starts_with(STYLE_STEM) {
        return ![before, after].into_iter().flatten().any(|near| SOLD_AS_MINIMALIST.contains(&near));
    }
    let look_follows = after.is_some_and(|near| LOOK_WORDS.contains(&near));
    if word == SHORT_FORM {
        return look_follows;
    }
    let passed = |near: &str| BETWEEN_LOOK_AND_WORD.contains(&near) || PLAIN_WORDS.contains(&near);
    let look_leads = words[..at].iter().map(String::as_str).rev().find(|near| !passed(near)).is_some_and(|near| LOOK_WORDS.contains(&near));
    PLAIN_WORDS.contains(&word) && (look_follows || look_leads)
}

fn in_list(list: &[(Style, &[&str])], word: &str) -> Option<Style> {
    list.iter().find(|(_, names)| names.contains(&word)).map(|(style, _)| *style)
}

fn named_by_its_look(words: &[String], at: usize) -> Option<Style> {
    let word = words[at].as_str();
    let (style, is_plain) = match in_list(SAYS_A_LOOK, word) {
        Some(style) => (style, true),
        None => (in_list(OFTEN_SOMETHING_ELSE, word)?, false),
    };
    let is_look = |near: &str| {
        LOOK_WORDS.contains(&near) || SEEN_AS.contains(&near) || (is_plain && WHAT_IS_BUILT.contains(&near)) || (style == Style::Soft && COLOURS.contains(&near))
    };
    if words.get(at + 1).is_some_and(|after| is_look(after)) || turned_down(&words[..at]) {
        return Some(style);
    }
    if is_plain && at.checked_sub(1).is_some_and(|i| MORE_OF_IT.contains(&words[i].as_str())) {
        return Some(style);
    }
    let passed = |near: &str| BETWEEN_LOOK_AND_WORD.contains(&near) || PLAIN_WORDS.contains(&near) || MORE_OF_IT.contains(&near);
    let is_named = match words[..at].iter().map(String::as_str).rev().find(|near| !passed(near)) {
        Some(near) => is_look(near),
        None => is_plain && words.get(at + 1).is_none_or(|after| AFTER_A_BARE_WISH.contains(&after.as_str())),
    };
    is_named.then_some(style)
}

fn named_at(words: &[String], at: usize) -> Option<Style> {
    named_by_its_look(words, at).or_else(|| names_minimalist(words, at).then_some(Style::Minimalist))
}

fn turned_down(before: &[String]) -> bool {
    let passed = |word: &str| BEFORE_A_WISH.contains(&word) || LOOK_WORDS.contains(&word);
    let Some(at) = before.iter().rposition(|word| !passed(word)) else { return false };
    let word = before[at].as_str();
    TURNS_DOWN.contains(&word) || (WANT.contains(&word) && at > 0 && NOT.contains(&before[at - 1].as_str()))
}

pub fn may_name_it() -> String {
    let names = [SAYS_A_LOOK, OFTEN_SOMETHING_ELSE].into_iter().flatten().flat_map(|(_, names)| names.iter().copied());
    let two_words = TWO_WORDS.iter().map(|(said, _)| *said);
    std::iter::once(SHORT_FORM).chain(PLAIN_WORDS.iter().copied()).chain(two_words).chain(names).collect::<Vec<_>>().join("|")
}

fn wishes(text: &str) -> Vec<Wish> {
    let text = TWO_WORDS.iter().fold(text.to_lowercase(), |text, (said, kept)| text.replace(said, kept));
    text.replace('\u{2019}', "'")
        .split([',', '.', ';', ':', '!', '?', '(', ')', '\n'])
        .flat_map(|clause| {
            let words = words(clause);
            (0..words.len())
                .filter_map(|at| {
                    named_at(&words, at).map(|style| Wish {
                        style,
                        wanted: !turned_down(&words[..at]),
                        by_name: !PLAIN_WORDS.contains(&words[at].as_str()),
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn latest_wish<'a>(newest_first: impl IntoIterator<Item = &'a str>) -> Option<Style> {
    let mut turned_down = Vec::new();
    for text in newest_first {
        let mut wishes = wishes(text);
        if wishes.iter().any(|wish| wish.by_name && wish.wanted) {
            wishes.retain(|wish| wish.by_name || !wish.wanted);
        }
        for wish in wishes.into_iter().rev() {
            if !wish.wanted {
                turned_down.push(wish.style);
            } else if !turned_down.contains(&wish.style) {
                return Some(wish.style);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(text: &str) -> Option<bool> {
        wishes(text).last().map(|wish| wish.wanted)
    }

    fn heard(text: &str) -> Option<Style> {
        latest_wish([text])
    }

    #[test]
    fn asking_for_the_look_in_everyday_words_is_heard() {
        for ask in [
            "Bikinin halaman sepatu kulit, gaya minimalis",
            "a minimalist landing page for my studio",
            "Minimalist and clean please",
            "desainnya yang clean",
            "tampilan clean dan modern",
            "I want a clean look for my shop",
            "clean design for a coffee brand",
            "tampilannya simpel aja",
            "desain bersih buat klinik gigi",
            "jangan rame, minimalis aja",
            "web jual rumah, desainnya minimalis",
            "kurang minimalis, masih penuh",
            "minimal design, lots of white",
            "desain modern dan clean",
        ] {
            assert_eq!(wish(ask), Some(true), "{ask}");
        }
    }

    #[test]
    fn every_word_that_can_name_the_style_is_searched_for() {
        let searched = may_name_it();
        for word in PLAIN_WORDS.iter().chain([&SHORT_FORM, &STYLE_STEM]).chain(TWO_WORDS.iter().map(|(said, _)| said)) {
            assert!(searched.split('|').any(|part| word.contains(part)), "{word} is missing from {searched}");
        }
    }

    #[test]
    fn words_that_mean_something_else_never_switch_it_on() {
        for ask in [
            "booking villa minimal 2 malam",
            "minimal order Rp 50.000",
            "desain minimal 3 halaman",
            "jasa cleaning service kantor di Bandung",
            "website untuk clean energy startup",
            "aplikasi kebersihan, laporan kamar bersih",
            "jual rumah minimalis di Bekasi",
            "toko furniture minimalis",
            "a shop for minimalist furniture",
            "aplikasi kasir simpel buat warung",
            "Bikinin Rapi, absensi dan gaji",
        ] {
            assert_eq!(wish(ask), None, "{ask}");
        }
    }

    #[test]
    fn turning_it_down_is_heard_too() {
        for ask in [
            "jangan minimalis",
            "jangan yang terlalu minimalis",
            "terlalu minimalis, kasih warna",
            "not a minimalist style",
            "don't make it minimalist",
            "gak mau minimalis",
            "ga usah minimalis",
            "minimalis? bukan minimalis, yang rame",
        ] {
            assert_eq!(wish(ask), Some(false), "{ask}");
        }
    }

    #[test]
    fn a_professional_look_is_heard_in_everyday_words() {
        for ask in [
            "Landing page buat Rapi. Gayanya profesional ya.",
            "tampilannya profesional",
            "desain yang modern dan profesional",
            "website profesional buat klinik gigi",
            "landing page yang profesional",
            "biar kelihatan profesional",
            "bikin lebih profesional dong",
            "tampilannya kurang profesional",
            "a professional website for my law firm",
            "make it look professional",
            "make it more professional",
            "clean and professional design",
            "tampilan profesional dan clean",
            "jangan minimalis, yang profesional aja",
        ] {
            assert_eq!(heard(ask), Some(Style::Professional), "{ask}");
        }
    }

    #[test]
    fn professional_people_and_services_are_not_a_look() {
        for ask in [
            "website buat fotografer profesional",
            "jasa profesional untuk UMKM",
            "aplikasi booking tenaga profesional",
            "an app for professional photographers",
            "professional services marketplace",
            "aplikasi buat profesional muda di Jakarta",
            "terlalu profesional, bikin santai",
            "jangan terlalu profesional",
            "not a professional look, more fun",
            "website resmi desa Sukamaju",
        ] {
            assert_eq!(heard(ask), None, "{ask}");
        }
    }

    #[test]
    fn minimalist_by_name_stays_minimalist_beside_professional() {
        for ask in ["gaya minimalis dan profesional", "tampilan profesional dan minimalis"] {
            assert_eq!(heard(ask), Some(Style::Minimalist), "{ask}");
        }
    }

    #[test]
    fn the_newest_wish_wins_and_other_messages_keep_it() {
        let shoes = "bikin toko sepatu, gaya minimalis";
        assert_eq!(latest_wish(["oke lanjut", "ganti warna tombolnya", shoes]), Some(Style::Minimalist));
        assert_eq!(latest_wish(["terlalu minimalis, kasih warna", shoes]), None);
        assert_eq!(latest_wish(["oke lanjut", "bikin toko sepatu"]), None);
        assert_eq!(latest_wish(["gayanya profesional aja", shoes]), Some(Style::Professional));
        assert_eq!(latest_wish(["terlalu minimalis", shoes, "gaya profesional"]), Some(Style::Professional));
    }

    #[test]
    fn every_style_is_heard_in_the_words_people_type() {
        for (ask, style) in [
            ("tampilannya bold dan berani", Style::Bold),
            ("a bold design for a boxing gym", Style::Bold),
            ("desainnya yang mencolok", Style::Bold),
            ("website villa di Ubud, gayanya elegan", Style::Elegant),
            ("bikin lebih mewah", Style::Elegant),
            ("desain elegan dan profesional", Style::Elegant),
            ("desain yang clean dan elegan", Style::Elegant),
            ("an elegant website for my jewellery", Style::Elegant),
            ("gaya majalah", Style::Editorial),
            ("layout editorial buat portofolio", Style::Editorial),
            ("magazine style, big photos", Style::Editorial),
            ("desainnya lucu dan ceria buat anak TK", Style::Playful),
            ("playful aja", Style::Playful),
            ("gaya kartun", Style::Playful),
            ("toko kaset, tampilan jadul", Style::Retro),
            ("gaya tempo dulu", Style::Retro),
            ("website retro buat barbershop", Style::Retro),
            ("make it look retro", Style::Retro),
            ("desain futuristik", Style::Futuristic),
            ("a sci-fi look", Style::Futuristic),
            ("kesan natural", Style::Natural),
            ("tampilannya alami, banyak kayu", Style::Natural),
            ("warna pastel", Style::Soft),
            ("tampilan yang soft dan kalem", Style::Soft),
            ("bernuansa batik", Style::Nusantara),
            ("desain tradisional Jawa", Style::Nusantara),
        ] {
            assert_eq!(heard(ask), Some(style), "{ask}");
        }
    }

    #[test]
    fn what_a_business_sells_is_not_its_style() {
        for ask in [
            "toko batik di Solo",
            "website batik tulis",
            "website majalah kampus",
            "jual kamera vintage",
            "skincare natural",
            "website sayur organik",
            "toko kue lembut",
            "jual pastel dan risol",
            "aplikasi soft launch",
            "software kasir",
            "judulnya lebih bold",
            "teks harga yang bold",
            "akun premium",
            "halaman premium khusus member",
            "sewa villa mewah",
            "toko baju anak lucu",
            "upacara adat Bali",
            "musik klasik",
            "komik dan kartun",
            "aplikasi canggih buat gudang",
            "baju formal",
        ] {
            assert_eq!(heard(ask), None, "{ask}");
        }
    }

    #[test]
    fn a_style_they_no_longer_want_is_let_go() {
        for (no, before) in [
            ("gak mau retro", "gaya retro"),
            ("terlalu ngejreng", "tampilan yang bold"),
            ("jangan pakai batik", "tampilan etnik"),
            ("terlalu ceria buat kantor", "desainnya ceria"),
        ] {
            assert!(latest_wish([before]).is_some(), "{before}");
            assert_eq!(latest_wish([no, before]), None, "{no}");
        }
    }

    #[test]
    fn every_style_but_minimalist_has_its_words_and_no_word_names_two() {
        let all: Vec<(Style, &str)> = [SAYS_A_LOOK, OFTEN_SOMETHING_ELSE].into_iter().flatten().flat_map(|(style, names)| names.iter().map(|name| (*style, *name))).collect();
        for style in Style::ALL.into_iter().filter(|style| *style != Style::Minimalist) {
            assert!(all.iter().any(|(named, _)| *named == style), "{style:?}");
        }
        for (_, name) in &all {
            assert_eq!(all.iter().filter(|(_, other)| other == name).count(), 1, "{name}");
        }
    }
}
