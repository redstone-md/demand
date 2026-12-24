//! Everything a player's game needs for one server: the loader and the files, each with its SHA-256.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::packs::domain::{Loader, Runtime, java_for};

/// The game and its loader; a server without mods has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    pub loader: Option<Loader>,
    #[serde(default)]
    pub loader_version: String,
    pub game_version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    /// Changes with the files and the loader.
    pub build: Uuid,
    /// What it was made from; another one means it has to be made again.
    pub fingerprint: String,
    pub engine: Engine,
    pub files: Vec<ContentFile>,
    pub missing: Vec<Missing>,
    /// Unix seconds.
    pub built_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentFile {
    /// Below the game's folder, with `/`.
    pub path: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// Taken from the server's own mods rather than from its pack.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extra: bool,
    pub source: Source,
}

/// Where the launcher gets a file from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "lowercase")]
pub enum Source {
    /// This instance keeps it, by its digest.
    Kept,
    /// The site that published it.
    Web { url: String },
    /// CurseForge, whose records may not be kept: the address is asked for each time.
    Curseforge { project: u32, file: u32 },
}

/// A mod the player has to do without, since only CurseForge's own app may download it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    pub name: String,
    pub url: Option<String>,
}

impl Engine {
    pub fn java(&self) -> u32 {
        java_for(&self.game_version)
    }

    /// Such as `NeoForge 21.1.95 1.21.1`.
    pub fn label(&self) -> String {
        match self.loader {
            Some(loader) => format!("{} {} {}", loader.as_str(), self.loader_version, self.game_version),
            None => self.game_version.clone(),
        }
    }
}

impl From<Runtime> for Engine {
    fn from(runtime: Runtime) -> Self {
        Self {
            loader: Some(runtime.loader),
            loader_version: runtime.loader_version,
            game_version: runtime.game_version,
        }
    }
}

impl Content {
    /// Sorts the files and drops those a player's machine must not get.
    pub fn new(fingerprint: String, engine: Engine, mut files: Vec<ContentFile>, missing: Vec<Missing>) -> Self {
        files.retain(|file| accepts(&file.path));
        // Windows takes names that differ only in their capitals for the same file; the first one stays.
        files.sort_by_cached_key(|file| file.path.to_lowercase());
        files.dedup_by_key(|file| file.path.to_lowercase());
        let mut hash = Sha256::new();
        hash.update(engine.label());
        for file in &files {
            hash.update(format!("\n{} {} {}", file.sha256, file.optional, file.path));
        }
        let digest: [u8; 32] = hash.finalize().into();
        let mut id = [0; 16];
        id.copy_from_slice(&digest[..16]);
        let build = uuid::Builder::from_custom_bytes(id).into_uuid();
        Self { build, fingerprint, engine, files, missing, built_at: crate::app::now() }
    }

    pub fn file(&self, sha256: &str) -> Option<&ContentFile> {
        self.files.iter().find(|file| file.sha256 == sha256)
    }

    pub fn mods(&self) -> usize {
        self.files.iter().filter(|file| file.path.starts_with("mods/")).count()
    }
}

/// Whether a path of a pack may be written on a player's computer: plain, inside the game's folder on every
/// system, and not one the launcher keeps for itself.
pub fn accepts(path: &str) -> bool {
    let plain = !path.is_empty()
        && path.len() <= 400
        && !path.contains(['\\', ':', '\0', '\n', '\r'])
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
    let top = path.split('/').next().unwrap_or_default();
    plain && !top.eq_ignore_ascii_case(".relic") && !top.eq_ignore_ascii_case(".demand")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, sha256: &str) -> ContentFile {
        let source = Source::Kept;
        ContentFile { path: path.into(), sha256: sha256.into(), size: 1, optional: false, extra: false, source }
    }

    #[test]
    fn a_build_changes_with_its_files_and_holds_no_path_that_leaves_the_game() {
        let engine = Engine { loader: None, loader_version: String::new(), game_version: "1.21.1".into() };
        let content = |files| Content::new("f".into(), engine.clone(), files, Vec::new());
        let one = content(vec![file("mods/b.jar", "2"), file("mods/a.jar", "1"), file("../evil", "3")]);
        let same = content(vec![file("mods/a.jar", "1"), file("mods/b.jar", "2"), file("mods/B.jar", "4")]);
        assert_eq!((one.build, one.files.len()), (same.build, 2));
        assert_ne!(one.build, content(vec![file("mods/a.jar", "1")]).build);
        for path in ["", "/etc/passwd", "a//b", "C:/x", "a\\b", ".relic/state.json", "mods/../../x"] {
            assert!(!accepts(path), "{path}");
        }
    }
}
