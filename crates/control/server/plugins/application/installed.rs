//! The plugins and mods in a server's content folder with their available updates: jars are identified on Modrinth
//! by their SHA-1, Rust plugins on uMod by their class name.

use std::collections::HashMap;
use std::sync::Arc;

use demand_protocol::v1::{FileEntry, FileKind, HashFiles, ListFiles, file_reply, file_request};
use voltrs::{Error, Result, log};

use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::{Platform, PluginSource, Project, Version, is_update};
use crate::servers::application::join;

/// What a disabled file's name ends with, after its usual ending.
pub const OFF: &str = ".disabled";
pub const DISABLED: &str = ".jar.disabled";

/// One jar of the content folder.
pub struct Installed {
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
    /// Unix seconds.
    pub modified: u64,
    pub sha1: Option<String>,
    /// The Modrinth version the file is; `None` for jars added by hand.
    pub version: Option<Version>,
    pub project: Option<Project>,
    /// A newer version for this server, if there is one.
    pub update: Option<Version>,
    /// What a Rust plugin's source tells.
    pub source: Option<Arc<PluginSource>>,
}

pub struct InstalledList {
    pub items: Vec<Installed>,
    /// Why the catalog could not describe the files; they are listed anyway.
    pub catalog_error: Option<String>,
}

impl InstalledList {
    /// The installed jar of a project, if any.
    pub fn of_project(&self, project_id: &str) -> Option<&Installed> {
        self.items.iter().find(|item| item.version.as_ref().is_some_and(|version| version.project_id == project_id))
    }

    /// Whether a jar of the project is switched on and made for this server.
    pub fn runs(&self, project_id: &str, platform: &Platform) -> bool {
        self.items.iter().filter(|item| item.enabled).filter_map(|item| item.version.as_ref()).any(|version| {
            version.project_id == project_id
                && platform.accepts(&version.loaders)
                && platform.fits(&version.game_versions)
        })
    }
}

impl PluginService {
    /// The jars of the content folder, by name; enabled and disabled alike.
    pub async fn installed(&self, target: &Target, machines: &MachineService) -> Result<InstalledList> {
        let jars = self.jars(target, machines).await?;
        let digests = self.digests_of(target, machines, &jars).await?;
        let mut items: Vec<Installed> = jars
            .into_iter()
            .map(|entry| Installed {
                enabled: !entry.name.ends_with(OFF),
                sha1: digests.get(&entry.name).cloned(),
                file_name: entry.name,
                size: entry.size,
                modified: entry.modified,
                version: None,
                project: None,
                update: None,
                source: None,
            })
            .collect();
        let described = match target.platform.software.is_rust() {
            true => self.describe_rust(target, machines, &mut items).await,
            false => self.describe(target, &mut items).await,
        };
        let catalog_error = described.err().map(|error| error.message().to_owned());
        items.sort_by_key(|item| item.file_name.to_lowercase());
        Ok(InstalledList { items, catalog_error })
    }

    /// Lists the content folder; a folder that does not exist yet is empty.
    pub async fn jars(&self, target: &Target, machines: &MachineService) -> Result<Vec<FileEntry>> {
        let mut parent = String::new();
        for name in target.folder().split('/') {
            let op = file_request::Op::List(ListFiles { path: parent.clone() });
            let file_reply::Result::List(list) = target.ask(machines, op).await? else { return Err(unexpected()) };
            if !list.entries.iter().any(|entry| entry.name == name && entry.kind() == FileKind::Folder) {
                return Ok(Vec::new());
            }
            parent = join(&parent, name);
        }
        let op = file_request::Op::List(ListFiles { path: target.folder().into() });
        let file_reply::Result::List(list) = target.ask(machines, op).await? else { return Err(unexpected()) };
        let software = target.platform.software;
        Ok(list
            .entries
            .into_iter()
            .filter(|entry| entry.kind() == FileKind::File && software.is_file(&entry.name))
            .collect())
    }

    /// SHA-1 by file name; only files changed since the last look are hashed by the agent.
    async fn digests_of(
        &self,
        target: &Target,
        machines: &MachineService,
        jars: &[FileEntry],
    ) -> Result<HashMap<String, String>> {
        let key = |entry: &FileEntry| format!("{}/{}/{}/{}", target.server_id, entry.name, entry.size, entry.modified);
        let mut digests = HashMap::new();
        let mut missing = Vec::new();
        for entry in jars {
            match self.digests.get(&key(entry)) {
                Some(sha1) => {
                    digests.insert(entry.name.clone(), sha1);
                }
                None => missing.push(entry.name.clone()),
            }
        }
        if missing.is_empty() {
            return Ok(digests);
        }
        let op = file_request::Op::Hash(HashFiles { folder: target.folder().into(), names: missing });
        let file_reply::Result::Hashes(hashed) = target.ask(machines, op).await? else { return Err(unexpected()) };
        for file in hashed.files {
            let entry =
                FileEntry { name: file.name.clone(), size: file.size, modified: file.modified, ..Default::default() };
            self.digests.insert(key(&entry), file.sha1.clone());
            digests.insert(file.name, file.sha1);
        }
        Ok(digests)
    }

    /// Fills in each jar's version, project and update from Modrinth.
    async fn describe(&self, target: &Target, items: &mut [Installed]) -> Result<()> {
        let hashes: Vec<String> = items.iter().filter_map(|item| item.sha1.clone()).collect();
        if hashes.is_empty() {
            return Ok(());
        }
        let versions = self.catalog.by_hashes(&hashes).await?;
        let mut ids: Vec<String> = versions.values().map(|version| version.project_id.clone()).collect();
        ids.sort();
        ids.dedup();
        let projects: HashMap<String, Project> =
            self.catalog.projects(&ids).await?.into_iter().map(|project| (project.id.clone(), project)).collect();
        let known: Vec<String> = versions.keys().cloned().collect();
        let game_versions: Vec<String> = target.platform.game_version.iter().cloned().collect();
        // A failed update check shows no update badge rather than failing the list.
        let latest = match self.catalog.latest(&known, target.platform.software.loaders(), &game_versions).await {
            Ok(latest) => latest,
            Err(error) => {
                log::warn(&format!("update check for server {} failed: {}", target.server_id, error.message()));
                HashMap::new()
            }
        };
        for item in items.iter_mut() {
            let Some(sha1) = &item.sha1 else { continue };
            let Some(version) = versions.get(sha1) else { continue };
            item.project = projects.get(&version.project_id).cloned();
            item.update = latest.get(sha1).filter(|newest| is_update(version, newest)).cloned();
            item.version = Some(version.clone());
        }
        Ok(())
    }
}

pub fn unexpected() -> Error {
    Error::bad_request("The agent answered something else; update it.")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::plugins::domain::Software;

    #[test]
    fn only_a_library_that_is_on_and_fits_the_server_is_kept() {
        let library = |enabled: bool, game: &str| {
            let version = json!({
                "id": "v", "project_id": "yacl", "name": "", "version_number": "3.7.1", "game_versions": [game],
                "version_type": "release", "loaders": ["fabric"], "date_published": "2025-06", "downloads": 0,
                "dependencies": [], "files": [],
            });
            let version = Some(serde_json::from_value(version).unwrap());
            let (file_name, sha1) = ("yacl.jar".into(), None);
            let item = Installed {
                file_name,
                enabled,
                size: 0,
                modified: 0,
                sha1,
                version,
                project: None,
                update: None,
                source: None,
            };
            InstalledList { items: vec![item], catalog_error: None }
        };
        let server = Platform { software: Software::Fabric, game_version: Some("1.21.6".into()) };
        assert!(library(true, "1.21.6").runs("yacl", &server));
        assert!(!library(false, "1.21.6").runs("yacl", &server));
        assert!(!library(true, "1.20.1").runs("yacl", &server));
        assert!(!library(true, "1.21.6").runs("fabric-api", &server));
        let mut both = library(false, "1.21.6");
        both.items.extend(library(true, "1.21.6").items);
        assert!(both.runs("yacl", &server), "an old copy that is off hides the one in use");
    }
}
