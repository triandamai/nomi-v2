use nomi_skills::{validate, ParsedSkill};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Words {
    pub en: &'static str,
    pub id: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct LibrarySkill {
    pub slug: &'static str,
    pub icon: &'static str,
    pub title: Words,
    pub summary: Words,
    #[serde(skip)]
    pub text: &'static str,
}

impl LibrarySkill {
    pub fn parsed(&self) -> ParsedSkill {
        validate(self.text, vec![]).expect("every library skill is checked by a test")
    }
}

macro_rules! skill {
    ($slug:literal, $icon:literal, $title_en:literal, $title_id:literal, $summary_en:literal, $summary_id:literal $(,)?) => {
        LibrarySkill {
            slug: $slug,
            icon: $icon,
            title: Words { en: $title_en, id: $title_id },
            summary: Words { en: $summary_en, id: $summary_id },
            text: include_str!(concat!("../library/", $slug, "/SKILL.md")),
        }
    };
}

pub const LIBRARY: &[LibrarySkill] = &[
    skill!(
        "invoices",
        "invoice",
        "Invoices",
        "Invoice",
        "Write invoices, chase late payments and see who still owes you.",
        "Bikin invoice, ingatkan yang telat bayar, dan cek siapa yang belum lunas.",
    ),
    skill!(
        "quotations",
        "file",
        "Quotes and proposals",
        "Penawaran harga",
        "Turn what a client asked for into a clear offer with a price.",
        "Ubah permintaan klien jadi penawaran yang jelas, lengkap dengan harga.",
    ),
    skill!(
        "customer-replies",
        "chat",
        "Customer replies",
        "Balas pelanggan",
        "Answer questions, complaints and reviews in your own tone.",
        "Jawab pertanyaan, komplain, dan ulasan dengan gaya bicaramu.",
    ),
    skill!(
        "product-descriptions",
        "tag",
        "Product descriptions",
        "Deskripsi produk",
        "Write names and descriptions that help people decide to buy.",
        "Tulis nama dan deskripsi produk yang bikin orang yakin beli.",
    ),
    skill!(
        "social-captions",
        "pen",
        "Social captions",
        "Caption medsos",
        "Write captions, or plan a whole week of posts.",
        "Tulis caption, atau susun konten untuk seminggu.",
    ),
    skill!(
        "meeting-notes",
        "notes",
        "Meeting notes",
        "Catatan rapat",
        "Turn a meeting into decisions and next steps.",
        "Rangkum rapat jadi keputusan dan langkah berikutnya.",
    ),
    skill!(
        "money-report",
        "chart",
        "Money report",
        "Laporan uang",
        "See what came in, what went out and what changed.",
        "Lihat uang masuk, uang keluar, dan apa yang berubah.",
    ),
    skill!(
        "spreadsheets",
        "table",
        "Spreadsheets",
        "Spreadsheet",
        "Build stock lists, price calculators and trackers that add up.",
        "Bikin daftar stok, hitungan harga, dan catatan yang rumusnya benar.",
    ),
    skill!(
        "contract-check",
        "shield",
        "Contract check",
        "Cek kontrak",
        "Find risky clauses and what to ask before you sign.",
        "Temukan pasal yang berisiko dan apa yang perlu ditanyakan sebelum tanda tangan.",
    ),
    skill!(
        "research",
        "search",
        "Research",
        "Riset",
        "Look things up, compare sources and show where the answer came from.",
        "Cari info, bandingkan sumbernya, dan tunjukkan asal jawabannya.",
    ),
    skill!(
        "seo-check",
        "globe",
        "Search check",
        "Cek pencarian Google",
        "Find out why a page isn’t showing up on Google, and fix it.",
        "Cari tahu kenapa halamanmu tidak muncul di Google, lalu perbaiki.",
    ),
    skill!(
        "weekly-plan",
        "calendar",
        "Weekly plan",
        "Rencana mingguan",
        "Sort your tasks and fit them into the week.",
        "Urutkan tugasmu dan bagi ke hari-hari dalam seminggu.",
    ),
];

pub fn find(slug: &str) -> Option<&'static LibrarySkill> {
    LIBRARY.iter().find(|skill| skill.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_library_skill_is_valid_and_named_after_its_folder() {
        for skill in LIBRARY {
            assert_eq!(validate(skill.text, vec![]).unwrap_or_else(|e| panic!("{}: {}", skill.slug, e.detail())).meta.name, skill.slug);
        }
    }

    #[test]
    fn every_library_folder_is_listed() {
        let mut folders: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/library"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        let mut listed: Vec<String> = LIBRARY.iter().map(|skill| skill.slug.to_string()).collect();
        folders.sort();
        listed.sort();
        assert_eq!(folders, listed);
    }
}
