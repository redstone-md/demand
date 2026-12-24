//! What the launcher reads: version 1 of the API of Relic hosts. Names and shapes are the launcher's.

use std::collections::HashMap;

use serde::Serialize;
use uuid::Uuid;

use super::{Content, ContentFile};
use crate::packs::domain::Engine;

pub const API_VERSION: u32 = 1;

/// Files that are the player's from the first launch on.
const PROTECTED: [&str; 8] = [
    "options.txt",
    "optionsof.txt",
    "optionsshaders.txt",
    "servers.dat",
    "screenshots/*",
    "saves/*",
    "logs/*",
    "crash-reports/*",
];

#[derive(Serialize)]
pub struct Handshake {
    pub api_version: u32,
    pub server_name: String,
    /// `strict_invite`: an account needs a code.
    pub registration: &'static str,
    pub yggdrasil_url: String,
    pub theme: serde_json::Value,
    pub links: Vec<serde_json::Value>,
    pub instances: Vec<InstanceInfo>,
}

#[derive(Serialize)]
pub struct InstanceInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_url: Option<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub minecraft_version: String,
    pub loader: WireLoader,
    pub address: String,
    pub status: InstanceStatus,
    pub players_online: u32,
    pub players_max: u32,
    pub build_id: Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstanceStatus {
    Stopped,
    Installing,
    Starting,
    /// The launcher joins by itself only then.
    Running,
    Stopping,
    Crashed,
}

#[derive(Serialize)]
pub struct WireLoader {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub version: String,
}

#[derive(Serialize)]
pub struct Manifest {
    pub build_id: Uuid,
    pub instance_id: String,
    pub minecraft_version: String,
    pub loader: WireLoader,
    pub java_runtime: JavaRuntime,
    /// `optional` removes mods the player added, `permissive` leaves them.
    pub policy: &'static str,
    pub files: Vec<ManifestFile>,
    pub protected_paths: [&'static str; 8],
}

#[derive(Serialize)]
pub struct JavaRuntime {
    pub major_version: u32,
    pub vendor: &'static str,
}

#[derive(Serialize)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// `enforce` keeps the server's version, `sync_once` leaves the player's changes.
    pub action: &'static str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
}

impl From<&Engine> for WireLoader {
    fn from(engine: &Engine) -> Self {
        // The launcher adds the game's version to Forge's itself.
        let prefix = format!("{}-", engine.game_version);
        let version = engine.loader_version.strip_prefix(&prefix).unwrap_or(&engine.loader_version).to_owned();
        Self { kind: engine.loader.map_or("vanilla", |loader| loader.as_str()), version }
    }
}

impl From<ContentFile> for ManifestFile {
    fn from(file: ContentFile) -> Self {
        let (kind, action) = match file.path.split('/').next().unwrap_or_default() {
            "mods" => ("mod", "enforce"),
            "config" | "defaultconfigs" => ("config", "sync_once"),
            "resourcepacks" => ("resource_pack", "enforce"),
            "shaderpacks" => ("shader_pack", "enforce"),
            top if PROTECTED.contains(&top) => ("other", "sync_once"),
            _ => ("other", "enforce"),
        };
        Self { path: file.path, sha256: file.sha256, size: file.size, kind, action, optional: file.optional }
    }
}

/// Puts files of the same contents as far from each other as the list allows. Relic loads the list in order, a few
/// files at a time, each into a part named after its digest: two equal ones at once break each other, and the
/// whole installation with them. Packs have hundreds of such files, mostly configuration.
fn apart(files: Vec<ContentFile>) -> Vec<ContentFile> {
    let mut copies = HashMap::<String, usize>::new();
    for file in &files {
        *copies.entry(file.sha256.clone()).or_default() += 1;
    }
    let single = copies.values().filter(|count| **count == 1).count();
    let mut singles = 0;
    let mut seen = HashMap::<String, usize>::new();
    let mut placed: Vec<(f64, ContentFile)> = Vec::with_capacity(files.len());
    for file in files {
        let of = copies[&file.sha256];
        let (before, of) =
            if of == 1 { (&mut singles, single) } else { (seen.entry(file.sha256.clone()).or_default(), of) };
        let place = (*before as f64 + 0.5) / of as f64;
        *before += 1;
        placed.push((place, file));
    }
    placed.sort_by(|one, other| one.0.total_cmp(&other.0));
    placed.into_iter().map(|(_, file)| file).collect()
}

impl Manifest {
    pub fn new(instance_id: String, content: Content, own_mods: bool) -> Self {
        Self {
            build_id: content.build,
            instance_id,
            minecraft_version: content.engine.game_version.clone(),
            loader: WireLoader::from(&content.engine),
            java_runtime: JavaRuntime { major_version: content.engine.java(), vendor: "temurin" },
            policy: if own_mods { "permissive" } else { "optional" },
            files: apart(content.files).into_iter().map(ManifestFile::from).collect(),
            protected_paths: PROTECTED,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::domain::Source;

    #[test]
    fn equal_files_are_never_loaded_at_once() {
        let file = |at: usize| ContentFile {
            path: format!("config/{at}.toml"),
            // A folder of fifty equal files, two pairs, and others.
            sha256: if at < 50 {
                "same".into()
            } else if at < 54 {
                format!("pair{}", at / 2)
            } else {
                at.to_string()
            },
            size: 1,
            optional: false,
            extra: false,
            source: Source::Kept,
        };
        let order = apart((0..1000).map(file).collect());
        assert_eq!(order.len(), 1000);
        for (at, file) in order.iter().enumerate() {
            assert!(order[at + 1..].iter().take(12).all(|next| next.sha256 != file.sha256), "{}", file.path);
        }
    }
}
