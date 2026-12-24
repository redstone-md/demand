//! CurseForge's pack format: `manifest.json` names the mods by id, and one folder holds everything else. An
//! author may add a second archive for servers, which holds the files themselves.

use serde::Deserialize;

use super::{Loader, Runtime};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    minecraft: Minecraft,
    #[serde(default)]
    pub files: Vec<ManifestFile>,
    /// The folder with the pack's own files.
    #[serde(default = "default_overrides")]
    overrides: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Minecraft {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<ModLoader>,
}

#[derive(Debug, Deserialize)]
struct ModLoader {
    /// Such as `neoforge-21.1.95`.
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ManifestFile {
    #[serde(rename = "projectID")]
    pub project: u32,
    #[serde(rename = "fileID")]
    pub file: u32,
    /// The player may switch an optional mod off, so servers do without it.
    #[serde(default = "yes")]
    pub required: bool,
}

fn yes() -> bool {
    true
}

fn default_overrides() -> String {
    "overrides".into()
}

impl Manifest {
    pub fn parse(json: &str) -> Result<Self, String> {
        // Some launchers write a byte order mark.
        let manifest: Self = serde_json::from_str(json.trim_start_matches('\u{feff}'))
            .map_err(|_| "The pack's manifest cannot be read.".to_owned())?;
        if manifest.files.len() > 5000 {
            return Err("The pack lists too many files.".into());
        }
        Ok(manifest)
    }

    /// The folder with the pack's own files, without slashes around it.
    pub fn folder(&self) -> String {
        self.overrides.trim_matches('/').to_owned()
    }

    pub fn runtime(&self) -> Result<Runtime, String> {
        let loaders = &self.minecraft.mod_loaders;
        let chosen = loaders.iter().find(|loader| loader.primary).or_else(|| loaders.first());
        let (name, version) = chosen
            .and_then(|loader| loader.id.split_once('-'))
            .ok_or_else(|| "The pack has no mod loader Demand can install.".to_owned())?;
        let loader = Loader::parse(name).ok_or_else(|| format!("Demand cannot install the mod loader {name}."))?;
        // Fabric's id may end with the game's version.
        let game_version = self.minecraft.version.clone();
        let suffix = format!("-{game_version}");
        let loader_version = match loader {
            Loader::Fabric | Loader::Quilt => version.strip_suffix(&suffix).unwrap_or(version),
            Loader::Forge | Loader::Neoforge => version,
        };
        Ok(Runtime { loader, loader_version: loader_version.to_owned(), game_version })
    }
}

/// The folder of a server archive that holds `mods`: the root, or one folder around everything. `None` when
/// there are no mods in it, such as an archive that only holds a script which downloads them.
pub fn server_root(entries: &[String]) -> Option<String> {
    let roots = entries.iter().filter(|entry| is_jar(entry)).filter_map(|entry| {
        let at = if entry.starts_with("mods/") { 0 } else { entry.find("/mods/")? + 1 };
        Some(entry[..at].trim_end_matches('/'))
    });
    roots.min_by_key(|root| (root.matches('/').count(), root.len())).map(str::to_owned)
}

/// Mods directly in `mods` of `folder` in an archive.
pub fn mods_in(entries: &[String], folder: &str) -> usize {
    let prefix = if folder.is_empty() { "mods/".to_owned() } else { format!("{folder}/mods/") };
    entries.iter().filter(|entry| entry.starts_with(&prefix) && is_jar(entry)).count()
}

fn is_jar(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".jar")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_names_its_loader_whatever_way_it_is_written() {
        let runtime = |id: &str, game: &str| {
            let json =
                format!(r#"{{"minecraft":{{"version":"{game}","modLoaders":[{{"id":"{id}","primary":true}}]}}}}"#);
            Manifest::parse(&json).unwrap().runtime().map(|runtime| runtime.label())
        };
        assert_eq!(runtime("neoforge-21.1.95", "1.21.1").unwrap(), "neoforge 21.1.95 1.21.1");
        assert_eq!(runtime("fabric-0.16.9-1.20.1", "1.20.1").unwrap(), "fabric 0.16.9 1.20.1");
        assert!(runtime("liteloader-1", "1.12.2").unwrap_err().contains("liteloader"));
    }

    #[test]
    fn the_mods_of_a_server_archive_are_found_at_its_root_or_one_folder_down() {
        let entries = |list: &[&str]| list.iter().map(|entry| (*entry).to_owned()).collect::<Vec<_>>();
        assert_eq!(server_root(&entries(&["mods/a.jar", "x/mods/b.jar"])), Some(String::new()));
        assert_eq!(server_root(&entries(&["Pack 1.2/mods/a.jar", "Pack 1.2/config/a"])), Some("Pack 1.2".into()));
        assert_eq!(server_root(&entries(&["start.sh", "mods/readme.txt"])), None);
    }
}
