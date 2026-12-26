use crate::Locale;

const INDONESIAN: &[&str] = &[
    "ada", "agar", "aja", "aku", "apa", "atau", "bagaimana", "banget", "bikin", "bikinin", "bisa", "boleh", "buat", "buatkan", "bukan", "coba", "dan", "dari", "dengan", "di", "dibikin", "dibuat", "dong", "dulu", "ganti",
    "gimana", "hapus", "harus", "ingin", "ini", "itu", "jadi", "jangan", "jika", "juga", "kalau", "kamu", "karena", "ke", "kenapa", "ketika", "lagi", "lebih", "mau", "minta", "nanti", "nggak", "pada", "pakai", "saja",
    "sama", "sampai", "saya", "sebagai", "semua", "seperti", "sudah", "supaya", "tambah", "tambahkan", "tapi", "terlalu", "tidak", "tolong", "ubah", "untuk", "ya", "yang", "yg",
];
const ENGLISH: &[&str] = &[
    "a", "about", "add", "all", "an", "and", "are", "as", "at", "be", "but", "by", "can", "change", "could", "do", "does", "for", "from", "have", "how", "i", "if", "in", "instead", "into", "is", "it", "its", "like", "make",
    "more", "my", "need", "not", "of", "on", "or", "please", "remove", "should", "so", "some", "that", "the", "them", "then", "there", "these", "they", "this", "to", "want", "was", "we", "what", "when", "where", "which",
    "why", "will", "with", "would", "you", "your",
];
const CLEARLY: usize = 2;

impl Locale {
    pub fn written_in(text: &str) -> Option<Locale> {
        let words: Vec<String> = text.split_whitespace().filter(|word| !word.contains("://")).flat_map(|word| word.split(|c: char| !c.is_alphabetic())).map(str::to_lowercase).collect();
        let known = |list: &[&str]| words.iter().filter(|word| list.contains(&word.as_str())).count();
        let (indonesian, english) = (known(INDONESIAN), known(ENGLISH));
        match () {
            _ if indonesian >= english + CLEARLY => Some(Locale::Id),
            _ if english >= indonesian + CLEARLY => Some(Locale::En),
            _ => None,
        }
    }
}
