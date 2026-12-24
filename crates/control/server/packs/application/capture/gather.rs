//! Which files of a server make up its pack, and where on the web they are.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use demand_protocol::v1::{ArchiveEntry, FileKind};
use serde::Deserialize;
use serde::de::IgnoredAny;
use voltrs::{Error, Result, log};

use super::Gathered;
use crate::machines::application::MachineService;
use crate::packs::application::{Disk, PackService};
use crate::packs::domain::{
    IndexFile, Loader, Needs, Origin, PACK_PATHS, PACK_SHELVES, PackSource, RemoteFile, ServerPack, download_allowed,
};
use crate::plugins::application::{DISABLED, Installed};
use crate::plugins::domain::Software;
use crate::servers::domain::Server;

/// What the agent wrote down about the pack it installed.
const MARKER: &str = ".demand/pack.json";
const NO_CATALOGUE: &str = "Modrinth does not answer right now; try again in a minute.";
/// The pack still works, but players have to find these mods themselves.
const NO_CLIENT: &str = "Mods only players need could not be looked up, so the pack does not have them.";

/// A file of the pack the server was made from, as its players get it.
struct Original {
    path: String,
    sha1: String,
    /// Where it is, when anyone may be told.
    file: Option<RemoteFile>,
    size: u64,
    optional: bool,
}

/// The pack the server was made from.
#[derive(Default)]
struct Base {
    files: Vec<Original>,
    /// Names of jars its players go without.
    server_only: HashSet<String>,
    /// Paths it put on the server.
    installed: HashSet<String>,
}

impl PackService {
    pub(super) async fn gather(
        &self,
        server: &Server,
        disk: &Disk,
        machines: &Arc<MachineService>,
        pack: Option<&ServerPack>,
    ) -> Result<Gathered> {
        let mut found = Gathered::default();
        let base = match pack {
            Some(pack) => match self.base(pack, disk).await {
                Ok(base) => base,
                Err(error) => {
                    log::warn(&format!("server {}: its pack was not looked up: {}", server.id, error.message()));
                    found.note = NO_CLIENT.into();
                    Base::default()
                }
            },
            None => Base::default(),
        };
        let target = self.plugins.target(server, machines).await?;
        let jars = self.plugins.installed(&target, machines).await?;
        if jars.catalog_error.is_some() {
            return Err(Error::bad_request(NO_CATALOGUE));
        }
        let there: HashSet<String> =
            jars.items.iter().map(|jar| format!("mods/{}", jar.file_name.replace(DISABLED, ".jar"))).collect();
        for jar in jars.items.iter().filter(|jar| jar.enabled) {
            mod_file(jar, &base, &mut found);
        }
        let folders = disk.list("mods").await.into_iter().filter(|entry| entry.kind() == FileKind::Folder);
        // Loaders keep what they made of the mods in hidden ones.
        for inner in folders.filter(|folder| !folder.name.starts_with('.')) {
            found.pack(&format!("mods/{}", inner.name), "overrides");
        }
        self.settings(disk, &base, &mut found).await;
        self.client_only(base, &there, &mut found).await;
        Ok(found)
    }

    /// Configs, scripts, resource packs and shaders.
    async fn settings(&self, disk: &Disk, base: &Base, found: &mut Gathered) {
        let root: HashSet<String> = disk.list("").await.into_iter().map(|entry| entry.name).collect();
        for path in PACK_PATHS.into_iter().filter(|path| root.contains(*path)) {
            found.pack(path, "overrides");
        }
        for shelf in PACK_SHELVES.into_iter().filter(|path| root.contains(*path)) {
            for entry in disk.list(shelf).await {
                let path = format!("{shelf}/{}", entry.name);
                let original = base.files.iter().find(|file| file.path == path && file.size == entry.size);
                // Listed with the files only players need.
                if original.is_none_or(|original| original.file.is_none()) {
                    found.pack(&path, "overrides");
                }
            }
        }
    }

    /// Lists what the pack has for players and never put on the server. `there` are the mods on the server.
    async fn client_only(&self, base: Base, there: &HashSet<String>, found: &mut Gathered) {
        let wanted: Vec<Original> = base
            .files
            .into_iter()
            .filter(|file| !there.contains(&file.path))
            // The rest of what the pack put here is packed, unless the owner deleted it.
            .filter(|file| !base.installed.contains(&file.path) || file.file.is_some() && on_shelf(&file.path))
            .collect();
        let unknown: Vec<String> =
            wanted.iter().filter(|file| file.file.is_none()).map(|file| file.sha1.clone()).collect();
        let twins = if unknown.is_empty() { HashMap::new() } else { self.twins(&unknown).await.found };
        let mut lost = false;
        for original in wanted {
            let mod_ = original.path.starts_with("mods/");
            let file = original.file.as_ref().or_else(|| twins.get(&original.sha1));
            let listed = file.and_then(|file| IndexFile::new(original.path, file, Needs::client(original.optional)));
            match listed {
                Some(listed) => found.listed.push(listed),
                None => lost |= mod_,
            }
        }
        if lost {
            found.note = NO_CLIENT.into();
        }
    }

    async fn base(&self, pack: &ServerPack, disk: &Disk) -> Result<Base> {
        #[derive(Deserialize)]
        struct Marker {
            #[serde(default)]
            files: HashMap<String, IgnoredAny>,
        }
        let (files, server_only) = match pack.source {
            PackSource::Technic => return Ok(Base::default()),
            PackSource::Ftb => {
                let ids = (pack.project.parse(), pack.version.parse());
                let (Ok(project), Ok(version)) = ids else { return Err(Error::not_found()) };
                let ftb = self.ftb_files(project, version).await?;
                let server_only = ftb.server_only();
                let for_players = ftb.files.into_iter().filter(|file| !file.server_only);
                let files = for_players.map(|file| Original {
                    path: file.path,
                    sha1: file.sha1,
                    file: None,
                    size: file.size,
                    optional: file.optional,
                });
                (files.collect(), server_only)
            }
            _ => {
                let client = self.client_pack(pack).await?;
                let files = client.files.into_iter().filter_map(|file| {
                    let sha1 = file.file.sha1.clone()?;
                    let (size, optional) = (file.file.size, file.optional);
                    // CurseForge's addresses may not be kept.
                    let open = file.origin == Origin::Address && file.file.sha512.is_some();
                    Some(Original { path: file.path, sha1, file: open.then_some(file.file), size, optional })
                });
                (files.collect(), client.server_only)
            }
        };
        let marker: Marker = serde_json::from_slice(&disk.read(MARKER).await?)
            .map_err(|_| Error::internal("the agent's note about the pack cannot be read"))?;
        Ok(Base { files, server_only, installed: marker.files.into_keys().collect() })
    }
}

impl Gathered {
    /// Puts a file or folder into the archive's `folder`.
    fn pack(&mut self, path: &str, folder: &str) {
        self.entries.push(ArchiveEntry { from: path.to_owned(), name: format!("{folder}/{path}") });
    }
}

/// Whether the path is a resource pack or a shader.
fn on_shelf(path: &str) -> bool {
    path.split_once('/').is_some_and(|(folder, _)| PACK_SHELVES.contains(&folder))
}

/// Lists a jar that is on the web, else packs it.
fn mod_file(jar: &Installed, base: &Base, found: &mut Gathered) {
    let path = format!("mods/{}", jar.file_name);
    let server_only = base.server_only.contains(&jar.file_name)
        || jar.project.as_ref().is_some_and(|project| project.client_side == "unsupported");
    let published = jar.version.iter().flat_map(|version| &version.files).find(|file| file.hashes.sha1 == jar.sha1);
    let published = published.filter(|file| download_allowed(&file.url)).map(|file| RemoteFile {
        url: file.url.clone(),
        sha512: file.hashes.sha512.clone(),
        sha1: file.hashes.sha1.clone(),
        size: file.size,
    });
    let original = || base.files.iter().find(|file| Some(&file.sha1) == jar.sha1.as_ref())?.file.clone();
    let needs = if server_only { Needs::SERVER } else { Needs::BOTH };
    let listed = published.or_else(original).and_then(|file| IndexFile::new(path.clone(), &file, needs));
    match listed {
        Some(listed) => found.listed.push(listed),
        None => found.pack(&path, if server_only { "server-overrides" } else { "overrides" }),
    }
}

pub fn loader_of(software: Software) -> Option<Loader> {
    match software {
        Software::Fabric => Some(Loader::Fabric),
        Software::Quilt => Some(Loader::Quilt),
        Software::Forge => Some(Loader::Forge),
        Software::NeoForge => Some(Loader::Neoforge),
        _ => None,
    }
}
