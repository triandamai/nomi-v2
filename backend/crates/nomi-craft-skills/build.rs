use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn dirs(path: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(path)
        .map(|entries| entries.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
    found.sort();
    found
}

fn markdown_files(path: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(path)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "md"))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

fn main() {
    let skills_dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("skills");
    println!("cargo:rerun-if-changed={}", skills_dir.display());
    let mut out = String::from("pub static SKILLS: &[Skill] = &[\n");
    for skill in dirs(&skills_dir) {
        println!("cargo:rerun-if-changed={}", skill.display());
        let skill_md = skill.join("SKILL.md");
        if !skill_md.is_file() {
            continue;
        }
        println!("cargo:rerun-if-changed={}", skill_md.display());
        let mut references = String::new();
        let refs_dir = skill.join("references");
        if refs_dir.is_dir() {
            println!("cargo:rerun-if-changed={}", refs_dir.display());
        }
        for reference in markdown_files(&refs_dir) {
            println!("cargo:rerun-if-changed={}", reference.display());
            write!(
                references,
                "Reference {{ name: {:?}, text: include_str!({:?}) }}, ",
                stem(&reference),
                reference.display().to_string()
            )
            .unwrap();
        }
        writeln!(
            out,
            "    Skill {{ name: {:?}, text: include_str!({:?}), references: &[{references}] }},",
            skill.file_name().unwrap().to_string_lossy(),
            skill_md.display().to_string()
        )
        .unwrap();
    }
    out.push_str("];\n");
    fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("skills.rs"), out).unwrap();
}
