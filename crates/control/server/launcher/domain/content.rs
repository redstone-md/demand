//! Everything a player's game needs for one server: the loader and the files, each with its SHA-256.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::About;
use crate::packs::domain::Engine;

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
    /// Of mods only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<Box<About>>,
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

impl Content {
    /// Sorts the files and drops those a player's machine must not get.
    pub fn new(fingerprint: String, engine: Engine, mut files: Vec<ContentFile>, missing: Vec<Missing>) -> Self {
        files.retain(|file| accepts(&file.path));
        // Windows takes names that differ only in their capitals for the same file; the first one stays.
        files.sort_by_cached_key(|file| file.path.to_lowercase());
        files.dedup_by_key(|file| file.path.to_lowercase());
        let build = signed(&engine, &files);
        Self { build, fingerprint, engine, files, missing, built_at: crate::app::now() }
    }

    /// Leaves to the player what the owner chose, by the mods' keys, and else what the pack does. A mod the server
    /// cannot do without is never the owner's to choose.
    pub fn choose(&mut self, choices: &HashMap<String, bool>) {
        for file in &mut self.files {
            if let Some(about) = &file.about {
                let choice = choices.get(&about.key).filter(|_| !about.fixed());
                file.optional = choice.copied().unwrap_or(about.optional);
            }
        }
        self.build = signed(&self.engine, &self.files);
    }

    /// Gives the mods their icons, by the address each was loaded from.
    pub fn illustrate(&mut self, icons: &HashMap<String, String>) {
        for about in self.files.iter_mut().filter_map(|file| file.about.as_mut()) {
            about.icon = about.picture.as_ref().and_then(|picture| icons.get(picture)).cloned();
        }
        self.build = signed(&self.engine, &self.files);
    }

    pub fn file(&self, sha256: &str) -> Option<&ContentFile> {
        self.files.iter().find(|file| file.sha256 == sha256)
    }

    /// Whether it is the icon of one of the mods.
    pub fn has_icon(&self, sha256: &str) -> bool {
        self.icons().any(|(_, icon)| icon == sha256)
    }

    /// The icons kept here, by the address each was loaded from.
    pub fn icons(&self) -> impl Iterator<Item = (&str, &str)> {
        let abouts = self.files.iter().filter_map(|file| file.about.as_deref());
        abouts.filter_map(|about| Some((about.picture.as_deref()?, about.icon.as_deref()?)))
    }

    pub fn mods(&self) -> usize {
        self.files.iter().filter(|file| file.path.starts_with("mods/")).count()
    }
}

/// An id that changes with the loader, the files and what players read about those they choose from.
fn signed(engine: &Engine, files: &[ContentFile]) -> Uuid {
    let mut hash = Sha256::new();
    hash.update(engine.label());
    for file in files {
        hash.update(format!("\n{} {} {}", file.sha256, file.optional, file.path));
        if let Some(about) = file.about.as_ref().filter(|_| file.optional) {
            hash.update(format!("\n{:?}", (&about.key, &about.name, &about.description, &about.icon, &about.needs)));
        }
    }
    let digest: [u8; 32] = hash.finalize().into();
    let mut id = [0; 16];
    id.copy_from_slice(&digest[..16]);
    uuid::Builder::from_custom_bytes(id).into_uuid()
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
        ContentFile {
            path: path.into(),
            sha256: sha256.into(),
            size: 1,
            optional: false,
            extra: false,
            source,
            about: None,
        }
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

    #[test]
    fn the_owner_leaves_mods_to_players_but_not_those_the_server_needs() {
        let engine = Engine { loader: None, loader_version: String::new(), game_version: "1.21.1".into() };
        let about = |key: &str, both, optional| {
            let about = About { key: key.into(), both, optional, ..About::default() };
            ContentFile { about: Some(Box::new(about)), ..file(&format!("mods/{key}.jar"), key) }
        };
        let files = vec![about("create", true, false), about("map", false, false), about("shaders", false, true)];
        let mut content = Content::new("f".into(), engine, files, Vec::new());
        let before = content.build;
        content.choose(&["create", "map"].map(|key| (key.to_owned(), true)).into());
        let optional = |content: &Content| content.files.iter().map(|file| file.optional).collect::<Vec<_>>();
        assert_eq!(optional(&content), [false, true, true]);
        assert_ne!(content.build, before);
        content.choose(&[("shaders".to_owned(), false)].into());
        assert_eq!(optional(&content), [false; 3]);
    }
}
