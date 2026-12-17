//! Parses every egg under `DEMAND_EGG_CORPUS` (clones of the pelican-eggs repositories).
//! Ignored by default: run `DEMAND_EGG_CORPUS=/path cargo test -p demand-eggs -- --ignored`.

use std::path::Path;

use demand_eggs::Egg;

fn eggs(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && !name.starts_with('.') {
            eggs(&path, found);
        } else if name.starts_with("egg-") && [".json", ".yaml", ".yml"].iter().any(|ext| name.ends_with(ext)) {
            found.push(path);
        }
    }
}

#[test]
#[ignore = "needs DEMAND_EGG_CORPUS"]
fn every_egg_in_the_corpus_parses() {
    let root = std::env::var("DEMAND_EGG_CORPUS").expect("set DEMAND_EGG_CORPUS");
    let mut files = Vec::new();
    eggs(Path::new(&root), &mut files);
    assert!(!files.is_empty(), "no eggs under {root}");
    let failures: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).ok()?;
            Egg::parse(&text).err().map(|error| format!("{}: {error}", path.display()))
        })
        .collect();
    assert!(failures.is_empty(), "{} of {} eggs failed:\n{}", failures.len(), files.len(), failures.join("\n"));
}
