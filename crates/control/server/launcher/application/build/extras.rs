//! The mods on the server's own disk: those its owner added go to the players, those switched off do not.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::sync::Arc;

use demand_protocol::v1::FileEntry;
use serde::Deserialize;
use voltrs::Result;
use zip::ZipArchive;

use super::super::LauncherService;
use super::base::{Base, Wanted, kept, stored};
use crate::launcher::domain::{ContentFile, Missing, Source};
use crate::machines::Machines;
use crate::packs::application::Disk;
use crate::packs::domain::{Loader, RemoteFile};
use crate::plugins::Plugins;
use crate::plugins::application::{DISABLED, Installed, Target};
use crate::plugins::domain::{Platform, Software};

const MODS: &str = "mods";
/// The part of a Fabric or Quilt mod's description that says where it runs.
const FABRIC: &str = "fabric.mod.json";
const MAX_DESCRIPTION: u64 = 1 << 20;

/// A file with its SHA-1, when that is known.
type Traced = (ContentFile, Option<String>);

/// The server's folder of mods, as far as its machine answers.
pub struct Mods {
    pub disk: Disk,
    pub target: Target,
    pub jars: Vec<FileEntry>,
}

impl Mods {
    /// Changes with every jar added, removed, replaced or switched off.
    pub fn fingerprint(&self) -> String {
        let mut jars: Vec<String> =
            self.jars.iter().map(|jar| format!("{}/{}/{}", jar.name, jar.size, jar.modified)).collect();
        jars.sort();
        crate::auth::application::secrets::digest(&jars.join("\n"))
    }
}

pub(super) fn target(server_id: &str, machine_id: &str, loader: Loader, game_version: &str) -> Target {
    let software = match loader {
        Loader::Fabric => Software::Fabric,
        Loader::Quilt => Software::Quilt,
        Loader::Forge => Software::Forge,
        Loader::Neoforge => Software::NeoForge,
    };
    let platform = Platform { software, game_version: Some(game_version.to_owned()) };
    Target { machine_id: machine_id.to_owned(), server_id: server_id.to_owned(), platform }
}

impl LauncherService {
    /// Fits the pack's files to what the server really runs. The files, and the mods the player goes without.
    pub(super) async fn with_mods(
        &self,
        server_id: &str,
        mut base: Base,
        mods: &Mods,
    ) -> Result<(Vec<Traced>, Vec<Missing>)> {
        let app = self.app()?;
        let plugins = &app.state::<Plugins>().service;
        let installed = plugins.installed(&mods.target, &app.state::<Machines>().service).await?.items;
        let (on, off): (Vec<Installed>, Vec<Installed>) = installed.into_iter().partition(|jar| jar.enabled);

        let off_names: HashSet<String> = off.iter().map(|jar| jar.file_name.replace(DISABLED, ".jar")).collect();
        let off: HashSet<String> = off.into_iter().filter_map(|jar| jar.sha1).collect();
        base.files.retain(|path, (_, sha1)| {
            let name = path.strip_prefix("mods/").unwrap_or_default();
            !off_names.contains(name) && !sha1.as_ref().is_some_and(|sha1| off.contains(sha1))
        });

        let had: HashSet<String> = base.files.values().filter_map(|(_, sha1)| sha1.clone()).collect();
        let added: Vec<Installed> = on
            .into_iter()
            .filter(|jar| jar.sha1.as_ref().is_some_and(|sha1| !had.contains(sha1)))
            .filter(|jar| !base.server_only.contains(&jar.file_name))
            .collect();
        self.replace(&mut base, &added).await?;

        let mut wanted = Vec::new();
        for jar in added {
            let path = format!("{MODS}/{}", jar.file_name);
            // The server's own copy stands in for a mod the pack's site does not hand out.
            base.missing.retain(|missing| missing.sha1 != jar.sha1 || missing.sha1.is_none());
            if jar.project.as_ref().is_some_and(|project| project.client_side == "unsupported") {
                continue;
            }
            let sha1 = jar.sha1.clone();
            let published = jar.version.into_iter().flat_map(|version| version.files).find(|f| f.hashes.sha1 == sha1);
            if let Some(file) = published {
                let source = Source::Web { url: file.url.clone() };
                let file =
                    RemoteFile { url: file.url, sha512: file.hashes.sha512, sha1: file.hashes.sha1, size: file.size };
                wanted.push(Wanted { path, file, source, optional: false, extra: true });
                continue;
            }
            let content = mods.disk.read(&path).await?;
            if !server_only(&content) {
                let (digested, sha1) = kept(&self.store, &content)?;
                base.files.insert(path.clone(), (stored(path, digested, true), Some(sha1)));
            }
        }
        for (file, sha1) in self.learn(server_id, wanted).await? {
            base.files.insert(file.path.clone(), (file, sha1));
        }
        let files = base.files.into_values().collect();
        Ok((files, base.missing.into_iter().map(Missing::from).collect()))
    }

    /// Drops the pack's version of every mod the server has another version of.
    async fn replace(&self, base: &mut Base, added: &[Installed]) -> Result<()> {
        let projects: HashSet<&str> =
            added.iter().filter_map(|jar| jar.version.as_ref().map(|version| version.project_id.as_str())).collect();
        let names: HashSet<&str> = added.iter().map(|jar| jar.file_name.as_str()).collect();
        base.files.retain(|path, _| !path.strip_prefix("mods/").is_some_and(|name| names.contains(name)));
        if projects.is_empty() {
            return Ok(());
        }
        let jars = base.files.iter().filter(|(path, _)| path.starts_with("mods/"));
        let by_sha1: HashMap<String, String> =
            jars.filter_map(|(path, (_, sha1))| Some((sha1.clone()?, path.clone()))).collect();
        let digests: Vec<String> = by_sha1.keys().cloned().collect();
        let known = self.app()?.state::<Plugins>().service.catalog().by_hashes(&digests).await?;
        for (sha1, version) in known {
            if projects.contains(version.project_id.as_str())
                && let Some(path) = by_sha1.get(&sha1)
            {
                base.files.remove(path);
            }
        }
        Ok(())
    }

    /// Files without a look at the server: the mods added to it stay as they were at `before`.
    pub(super) fn without_mods(
        &self,
        base: Base,
        before: Option<Arc<crate::launcher::domain::Content>>,
    ) -> Vec<Traced> {
        let mut files: Vec<Traced> = base.files.into_values().collect();
        let extra = before.iter().flat_map(|content| content.files.iter().filter(|file| file.extra));
        files.extend(extra.map(|file| (file.clone(), None)));
        files
    }
}

/// Whether a jar says that it runs on servers only.
fn server_only(jar: &[u8]) -> bool {
    #[derive(Deserialize)]
    struct Description {
        #[serde(default)]
        environment: Option<String>,
    }
    let read = || {
        let mut archive = ZipArchive::new(Cursor::new(jar)).ok()?;
        let mut text = Vec::new();
        archive.by_name(FABRIC).ok()?.take(MAX_DESCRIPTION).read_to_end(&mut text).ok()?;
        serde_json::from_slice::<Description>(&text).ok()?.environment
    };
    read().is_some_and(|environment| environment == "server")
}
