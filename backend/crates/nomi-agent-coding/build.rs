use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
    slug: String,
    name: String,
    #[serde(default)]
    description: String,
}

const SKIP_DIRS: &[&str] = &["node_modules", ".svelte-kit", "build", "dist", ".git", "target"];
const SKIP_FILES: &[&str] = &["scaffold.json", "package-lock.json", ".DS_Store", ".env"];

fn find_scaffolds_dir(manifest_dir: &Path) -> PathBuf {
    let candidates = [
        manifest_dir.join("../../../scaffolds"),
        manifest_dir.join("../../scaffolds"),
    ];
    for candidate in &candidates {
        if candidate.is_dir() {
            return candidate.canonicalize().unwrap_or_else(|_| candidate.clone());
        }
    }
    panic!("Could not locate scaffolds/ directory (checked {:?})", candidates);
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<_> = fs::read_dir(dir)
        .expect("read scaffold dir")
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            collect_files(root, &path, out);
        } else if path.is_file() {
            if SKIP_FILES.contains(&name.as_str()) {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .expect("relative path")
                .to_string_lossy()
                .replace('\\', "/");
            println!("cargo:rerun-if-changed={}", path.display());
            out.push((rel, path));
        }
    }
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let scaffolds_dir = find_scaffolds_dir(&manifest_dir);
    println!("cargo:rerun-if-changed={}", scaffolds_dir.display());

    let mut dirs: Vec<PathBuf> = fs::read_dir(&scaffolds_dir)
        .expect("read scaffolds root")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && p.join("scaffold.json").is_file())
        .collect();
    dirs.sort();

    let mut generated = String::new();
    generated.push_str("pub struct EmbeddedScaffoldFile { pub path: &'static str, pub content: &'static str }\n");
    generated.push_str("pub struct EmbeddedScaffold { pub slug: &'static str, pub name: &'static str, pub description: &'static str, pub files: &'static [EmbeddedScaffoldFile] }\n");
    generated.push_str("pub const EMBEDDED_SCAFFOLDS: &[EmbeddedScaffold] = &[\n");

    for dir in dirs {
        let manifest_path = dir.join("scaffold.json");
        println!("cargo:rerun-if-changed={}", manifest_path.display());
        let raw = fs::read_to_string(&manifest_path).expect("read scaffold.json");
        let manifest: Manifest = serde_json::from_str(&raw)
            .unwrap_or_else(|e| panic!("invalid {}: {e}", manifest_path.display()));

        let mut files = Vec::new();
        collect_files(&dir, &dir, &mut files);

        generated.push_str("    EmbeddedScaffold {\n");
        generated.push_str(&format!("        slug: {:?},\n", manifest.slug));
        generated.push_str(&format!("        name: {:?},\n", manifest.name));
        generated.push_str(&format!("        description: {:?},\n", manifest.description));
        generated.push_str("        files: &[\n");
        for (rel, full) in files {
            let content = fs::read_to_string(&full)
                .unwrap_or_else(|e| panic!("scaffold file {} must be UTF-8 text: {e}", full.display()));
            generated.push_str(&format!(
                "            EmbeddedScaffoldFile {{ path: {:?}, content: {:?} }},\n",
                rel, content
            ));
        }
        generated.push_str("        ],\n");
        generated.push_str("    },\n");
    }

    generated.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("embedded_scaffolds.rs"), generated).expect("write embedded_scaffolds.rs");
}
