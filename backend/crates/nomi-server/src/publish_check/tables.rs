use std::sync::LazyLock;

use nomi_i18n::Locale;
use regex::Regex;
use serde::Deserialize;

const ABOUT_PEOPLE: &[&str] = &[
    "order", "pesanan", "booking", "reservation", "reservasi", "appointment", "checkout", "cart", "keranjang", "customer", "pelanggan", "transaction", "transaksi", "payment", "pembayaran", "invoice", "tagihan", "sale", "penjualan", "debt",
    "hutang", "utang", "piutang", "patient", "pasien", "member", "anggota", "employee", "karyawan", "pegawai", "student", "siswa", "guest", "tamu", "message", "pesan", "address", "alamat", "user", "account", "akun", "registration",
    "pendaftaran", "attendance", "absensi", "salary", "gaji", "lead",
];
const CONTACT_COLUMNS: &[&str] = &[
    "email", "phone", "telepon", "telp", "hp", "whatsapp", "wa", "address", "alamat", "nik", "ktp", "npwp", "birth", "birthday", "birthdate", "lahir", "passport", "paspor", "salary", "gaji", "rekening", "password", "pin", "customer",
    "pelanggan",
];
const ABOUT_THE_SHOP: &[&str] = &["outlet", "cabang", "branch", "store", "toko", "shop", "location", "lokasi", "setting", "pengaturan", "company", "perusahaan", "warung", "business", "usaha"];

static MEANT_FOR_EVERYONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?im)--\s*nomi:\s*public(?:[ \t]+"?(\w+)"?|[ \t]*\r?\n\s*create\s+table\s+(?:if\s+not\s+exists\s+)?"?(\w+)"?)"#).expect("a marker"));

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub name: String,
    #[serde(default)]
    pub rls_enabled: bool,
    #[serde(default)]
    pub columns: Vec<Column>,
    #[serde(default)]
    pub policies: Vec<Policy>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Column {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Policy {
    pub command: String,
    pub using: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Reach {
    Chosen,
    AnyAccount,
    Everyone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    ReadAndChange,
    Read,
    Change,
    ReadWithAnAccount,
    ChangeWithAnAccount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenTable {
    pub name: String,
    pub open: Open,
}

impl OpenTable {
    pub fn for_person(&self, locale: Locale) -> String {
        let key = match self.open {
            Open::ReadAndChange => "publish_check.table_read_and_change",
            Open::Read => "publish_check.table_read",
            Open::Change => "publish_check.table_change",
            Open::ReadWithAnAccount => "publish_check.table_read_with_account",
            Open::ChangeWithAnAccount => "publish_check.table_change_with_account",
        };
        locale.tf(key, &[("table", &self.name.replace('_', " "))])
    }

    pub fn for_builder(&self) -> String {
        let who = match self.open {
            Open::ReadAndChange => "anyone on the internet can read and change it, because row level security is off",
            Open::Read => "anyone on the internet can read it",
            Open::Change => "anyone on the internet can change or delete its rows",
            Open::ReadWithAnAccount => "anyone who makes an account can read all of it",
            Open::ChangeWithAnAccount => "anyone who makes an account can change or delete its rows",
        };
        format!("table \"{}\": {who}", self.name)
    }
}

fn words(name: &str) -> impl Iterator<Item = String> + '_ {
    name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_lowercase)
}

fn names_one_of(name: &str, list: &[&str]) -> bool {
    words(name).any(|word| list.contains(&word.as_str()) || word.strip_suffix('s').is_some_and(|one| list.contains(&one)))
}

pub fn about_people(table: &Table) -> bool {
    names_one_of(&table.name, ABOUT_PEOPLE) || holds_contacts(table)
}

fn holds_contacts(table: &Table) -> bool {
    !names_one_of(&table.name, ABOUT_THE_SHOP) && table.columns.iter().any(|column| names_one_of(&column.name, CONTACT_COLUMNS))
}

pub fn meant_for_everyone<'a>(migrations: impl Iterator<Item = &'a str>) -> Vec<String> {
    migrations.flat_map(|sql| MEANT_FOR_EVERYONE.captures_iter(sql)).filter_map(|found| found.get(1).or(found.get(2))).map(|name| name.as_str().to_lowercase()).collect()
}

fn without_brackets(rule: &str) -> &str {
    let mut rule = rule.trim();
    while rule.starts_with('(') && closes_at(rule) == Some(rule.len() - 1) {
        rule = rule[1..rule.len() - 1].trim();
    }
    rule
}

fn closes_at(rule: &str) -> Option<usize> {
    let (mut depth, mut quoted) = (0, false);
    for (at, c) in rule.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}

fn parts<'a>(rule: &'a str, word: &str) -> Vec<&'a str> {
    let (mut depth, mut quoted, mut from, mut found) = (0, false, 0, Vec::new());
    for (at, c) in rule.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ' ' if !quoted && depth == 0 && at >= from && rule[at..].get(..word.len()).is_some_and(|next| next.eq_ignore_ascii_case(word)) => {
                found.push(&rule[from..at]);
                from = at + word.len();
            }
            _ => {}
        }
    }
    found.push(&rule[from..]);
    found
}

fn reach(rule: &str) -> Reach {
    let rule = without_brackets(rule);
    let either = parts(rule, " or ");
    if either.len() > 1 {
        return either.into_iter().map(reach).max().unwrap_or(Reach::Everyone);
    }
    let all = parts(rule, " and ");
    if all.len() > 1 {
        return all.into_iter().map(reach).min().unwrap_or(Reach::Everyone);
    }
    let bare: String = rule.to_lowercase().replace("::text", "").chars().filter(|c| !c.is_whitespace()).collect();
    match bare.as_str() {
        "nomi.uid()isnotnull" | "nomi.role()<>'anon'" => Reach::AnyAccount,
        role if role.starts_with("nomi.role()=") && role.contains("'anon'") => Reach::Everyone,
        role if role.starts_with("nomi.role()=") && role.contains("'authenticated'") => Reach::AnyAccount,
        plain if !plain.contains('(') => Reach::Everyone,
        _ => Reach::Chosen,
    }
}

fn reach_for(table: &Table, commands: &[&str]) -> Reach {
    let rules = table.policies.iter().filter(|policy| commands.contains(&policy.command.to_uppercase().as_str()));
    rules.map(|policy| policy.using.as_deref().map_or(Reach::Everyone, reach)).max().unwrap_or(Reach::Chosen)
}

fn how_open(table: &Table, for_everyone: &[String]) -> Option<Open> {
    if !table.rls_enabled {
        return Some(Open::ReadAndChange);
    }
    let named_after_people = names_one_of(&table.name, ABOUT_PEOPLE);
    let private_to_read = named_after_people || (holds_contacts(table) && !for_everyone.contains(&table.name.to_lowercase()));
    let (read, change) = (reach_for(table, &["SELECT", "ALL"]), reach_for(table, &["UPDATE", "DELETE", "ALL"]));
    match (private_to_read.then_some(read), change) {
        (Some(Reach::Everyone), Reach::Everyone) => Some(Open::ReadAndChange),
        (_, Reach::Everyone) => Some(Open::Change),
        (Some(Reach::Everyone), _) => Some(Open::Read),
        (Some(_), Reach::AnyAccount) => Some(Open::ChangeWithAnAccount),
        (Some(Reach::AnyAccount), _) => Some(Open::ReadWithAnAccount),
        _ => None,
    }
}

pub fn open_tables(tables: &[Table], for_everyone: &[String]) -> Vec<OpenTable> {
    tables.iter().filter_map(|table| Some(OpenTable { name: table.name.clone(), open: how_open(table, for_everyone)? })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(name: &str, columns: &[&str], policies: &[(&str, &str)]) -> Table {
        Table {
            name: name.into(),
            rls_enabled: true,
            columns: columns.iter().map(|name| Column { name: name.to_string() }).collect(),
            policies: policies.iter().map(|(command, using)| Policy { command: command.to_string(), using: Some(using.to_string()) }).collect(),
        }
    }

    fn open(table: Table) -> Option<Open> {
        how_open(&table, &[])
    }

    #[test]
    fn a_menu_everyone_may_read_is_fine_and_one_everyone_may_change_is_not() {
        assert_eq!(open(table("product", &["name", "price"], &[("SELECT", "true")])), None);
        assert_eq!(open(table("product", &["name", "price"], &[("ALL", "true")])), Some(Open::Change));
        assert_eq!(open(table("product", &["name"], &[("SELECT", "true"), ("UPDATE", "(status = 'draft'::text)")])), Some(Open::Change));
        assert_eq!(open(Table { rls_enabled: false, ..table("product", &["name"], &[]) }), Some(Open::ReadAndChange));
        assert_eq!(open(table("board_card", &["title"], &[("ALL", "(nomi.uid() IS NOT NULL)")])), None);
    }

    #[test]
    fn a_table_about_people_needs_a_rule_that_says_who() {
        assert_eq!(open(table("orders", &["total"], &[("SELECT", "true")])), Some(Open::Read));
        assert_eq!(open(table("order_items", &["total"], &[("SELECT", "(total > 0)")])), Some(Open::Read));
        assert_eq!(open(table("daftar_tamu", &["nama", "no_hp"], &[("SELECT", "(nomi.uid() IS NOT NULL)")])), Some(Open::ReadWithAnAccount));
        assert_eq!(open(table("pesanan", &["total"], &[("ALL", "(nomi.role() = 'authenticated'::text)")])), Some(Open::ChangeWithAnAccount));
        assert_eq!(open(table("pesanan", &["total"], &[("ALL", "true")])), Some(Open::ReadAndChange));
        for rule in ["(owner = nomi.uid())", "((owner = nomi.uid()) OR is_staff())", "(EXISTS ( SELECT 1 FROM staff WHERE (staff.email = 'a or b'::text)))", "((nomi.uid() IS NOT NULL) AND (owner = nomi.uid()))"] {
            assert_eq!(open(table("orders", &["total"], &[("ALL", rule)])), None, "{rule}");
        }
        assert_eq!(open(table("orders", &["total"], &[("ALL", "((owner = nomi.uid()) OR true)")])), Some(Open::ReadAndChange));
    }

    #[test]
    fn a_guest_may_leave_an_order_without_an_account() {
        let mut orders = table("orders", &["phone"], &[("SELECT", "(nomi.role() = 'service'::text)")]);
        orders.policies.push(Policy { command: "INSERT".into(), using: None });
        assert_eq!(open(orders), None);
    }

    #[test]
    fn the_shops_own_address_is_no_secret() {
        assert_eq!(open(table("cabang", &["alamat", "telepon"], &[("SELECT", "true")])), None);
        let speakers = table("speaker", &["name", "email"], &[("SELECT", "true")]);
        assert_eq!(how_open(&speakers, &[]), Some(Open::Read));
        let marked = meant_for_everyone(["-- nomi: public speaker\nselect 1;", "-- nomi: public\nCREATE TABLE IF NOT EXISTS \"country\" (code text);"].into_iter());
        assert_eq!(marked, ["speaker", "country"]);
        assert_eq!(how_open(&speakers, &marked), None);
        assert_eq!(how_open(&table("orders", &["total"], &[("SELECT", "true")]), &["orders".into()]), Some(Open::Read), "orders are never for everyone");
    }

    #[test]
    fn the_person_reads_it_in_their_own_words() {
        for (open, text) in [
            (Open::Read, "Tabel order items bisa dibaca semua orang"),
            (Open::Change, "Tabel order items bisa diubah semua orang"),
            (Open::ReadAndChange, "Tabel order items bisa dibaca dan diubah semua orang"),
            (Open::ReadWithAnAccount, "Tabel order items bisa dibaca siapa saja yang membuat akun"),
            (Open::ChangeWithAnAccount, "Tabel order items bisa diubah siapa saja yang membuat akun"),
        ] {
            assert_eq!(OpenTable { name: "order_items".into(), open }.for_person(Locale::Id), text);
        }
    }
}
