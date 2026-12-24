//! A server's files on its machine, and what they say about the game it runs.

use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::{
    ArchiveEntry, ArchivePaths, DeleteFile, Feature, FileEntry, FileKind, ListFiles, ReadFile, file_reply, file_request,
};
use voltrs::{Error, Result};

use crate::machines::application::MachineService;
use crate::packs::domain::{Engine, Loader};
use crate::plugins::domain::exact_game_version;

/// The most an agent reads at once.
pub const PART: u64 = 1 << 20;
/// The largest jar taken from a server.
const MAX_JAR: u64 = 256 << 20;
/// Packing a large folder of configs on a slow disk.
const PACKING: Duration = Duration::from_secs(20 * 60);
const OLD_AGENT: &str = "The agent on this server's machine is too old for this; update it.";

/// Where loaders keep the version a server runs, by loader; NeoForge for 1.20.1 still had Forge's name.
const LOADERS: [(Loader, &str); 4] = [
    (Loader::Neoforge, "libraries/net/neoforged/neoforge"),
    (Loader::Forge, "libraries/net/minecraftforge/forge"),
    (Loader::Quilt, "libraries/org/quiltmc/quilt-loader"),
    (Loader::Fabric, "libraries/net/fabricmc/fabric-loader"),
];
const INTERMEDIARY: &str = "libraries/net/fabricmc/intermediary";
const VERSIONS: &str = "versions";
/// What FTB's installer leaves behind; its start names the pack.
const FTB_MANIFEST: &str = ".manifest.json";

pub struct Disk {
    machines: Arc<MachineService>,
    machine_id: String,
    server_id: String,
}

impl Disk {
    /// `None` while the machine does not answer.
    pub fn new(machines: Arc<MachineService>, machine_id: Option<&str>, server_id: &str) -> Option<Self> {
        let machine_id = machine_id?.to_owned();
        machines.live().outbound(&machine_id)?;
        Some(Self { machines, machine_id, server_id: server_id.to_owned() })
    }

    async fn ask(&self, op: file_request::Op) -> Result<file_reply::Result> {
        self.machines.file(&self.machine_id, &self.server_id, op).await
    }

    /// A folder's entries, newest first; none when there is no such folder.
    pub async fn list(&self, path: &str) -> Vec<FileEntry> {
        match self.ask(file_request::Op::List(ListFiles { path: path.into() })).await {
            Ok(file_reply::Result::List(mut list)) => {
                list.entries.sort_by_key(|entry| std::cmp::Reverse(entry.modified));
                list.entries
            }
            _ => Vec::new(),
        }
    }

    async fn folders(&self, path: &str) -> impl Iterator<Item = String> + use<> {
        self.list(path).await.into_iter().filter(|entry| entry.kind() == FileKind::Folder).map(|entry| entry.name)
    }

    pub async fn part(&self, path: &str, offset: u64) -> Result<Vec<u8>> {
        if self.machines.lacks(&self.machine_id, Feature::JavaAgent) {
            return Err(Error::bad_request(OLD_AGENT));
        }
        match self.ask(file_request::Op::Read(ReadFile { path: path.into(), part: true, offset })).await? {
            file_reply::Result::Content(content) => Ok(content.data),
            _ => Err(Error::bad_request(OLD_AGENT)),
        }
    }

    /// A whole file, read in parts.
    pub async fn read(&self, path: &str) -> Result<Vec<u8>> {
        let mut content = Vec::new();
        loop {
            let part = self.part(path, content.len() as u64).await?;
            let last = (part.len() as u64) < PART;
            content.extend(part);
            if last {
                return Ok(content);
            }
            if content.len() as u64 > MAX_JAR {
                return Err(Error::bad_request(format!("{path} is too large.")));
            }
        }
    }

    /// Packs `entries` into a ZIP in the server's own folder.
    pub async fn pack(&self, to: &str, entries: Vec<ArchiveEntry>, max_bytes: u64) -> Result<()> {
        if self.machines.lacks(&self.machine_id, Feature::Archives) {
            return Err(Error::bad_request(OLD_AGENT));
        }
        let op = file_request::Op::Archive(ArchivePaths { to: to.into(), entries, max_bytes });
        self.machines.file_within(&self.machine_id, &self.server_id, op, PACKING).await.map(drop)
    }

    pub async fn delete(&self, path: &str) -> Result<()> {
        self.ask(file_request::Op::Delete(DeleteFile { path: path.into() })).await.map(drop)
    }

    /// The pack and version FTB's installer put here.
    pub async fn ftb(&self) -> Result<Option<(u64, u64)>> {
        if !self.list("").await.iter().any(|entry| entry.name == FTB_MANIFEST) {
            return Ok(None);
        }
        Ok(ftb_ids(&String::from_utf8_lossy(&self.part(FTB_MANIFEST, 0).await?)))
    }

    /// The game and loader the server's files belong to. `loader` is what its software is known to be:
    /// `Some(None)` for software without a mod loader.
    pub async fn engine(&self, loader: Option<Option<Loader>>, game_version: Option<String>) -> Option<Engine> {
        for (kind, path) in LOADERS {
            if loader.is_some_and(|known| known != Some(kind)) {
                continue;
            }
            let Some(version) = self.folders(path).await.next() else { continue };
            return match kind {
                Loader::Forge | Loader::Neoforge => self.forge(kind, path, version).await,
                Loader::Fabric | Loader::Quilt => {
                    let known = game_version.or(self.folders(INTERMEDIARY).await.find_map(|v| mapped(&v)));
                    known.map(|game_version| Engine { loader: Some(kind), loader_version: version, game_version })
                }
            };
        }
        if loader.is_some_and(|known| known.is_some()) {
            return None;
        }
        let known = game_version.or(self.folders(VERSIONS).await.find_map(|v| exact_game_version(&v)));
        known.map(|game_version| Engine { loader: None, loader_version: String::new(), game_version })
    }

    async fn forge(&self, kind: Loader, path: &str, folder: String) -> Option<Engine> {
        let args = self.part(&format!("{path}/{folder}/unix_args.txt"), 0).await.unwrap_or_default();
        forge_engine(kind, &folder, &String::from_utf8_lossy(&args))
    }
}

/// Forge's folder is named `<game>-<forge>`, with a suffix in old versions; NeoForge's only `<neoforge>`, and the
/// game's version is among the arguments its server starts with.
fn forge_engine(kind: Loader, folder: &str, args: &str) -> Option<Engine> {
    let mut words = args.split_whitespace();
    let named = words.find(|word| *word == "--fml.mcVersion").and_then(|_| words.next()).map(str::to_owned);
    let (game_version, loader_version) = match (kind, folder.split_once('-')) {
        (Loader::Forge, Some((game, version))) => (named.unwrap_or_else(|| game.to_owned()), version.to_owned()),
        _ => (named?, folder.to_owned()),
    };
    Some(Engine { loader: Some(kind), loader_version, game_version })
}

/// The game's version of a folder of Fabric's mappings; games that need none have a made-up `0.0.0`.
fn mapped(folder: &str) -> Option<String> {
    exact_game_version(folder).filter(|version| !version.starts_with("0."))
}

fn ftb_ids(manifest: &str) -> Option<(u64, u64)> {
    // The list of files follows; only what is before it is about the pack.
    let head = manifest.split("\"files\"").next()?;
    let number = |key: &str| {
        let after = head.split_once(&format!("\"{key}\""))?.1.trim_start_matches([':', ' ']);
        after.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    Some((number("id")?, number("versionId")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_servers_files_tell_its_loader_and_pack() {
        let args = "--launchTarget neoforgeserver\n--fml.neoForgeVersion 21.1.268\n--fml.mcVersion 1.21.1\n--fml.x 1";
        let neo = forge_engine(Loader::Neoforge, "21.1.268", args).unwrap();
        assert_eq!(neo.label(), "neoforge 21.1.268 1.21.1");
        let forge = forge_engine(Loader::Forge, "1.12.2-14.23.5.2860", "").unwrap();
        assert_eq!(forge.label(), "forge 14.23.5.2860 1.12.2");
        let manifest = r#"{"id":128,"name":"FTB OceanBlock 2","versionId":100681,"files":[{"name":"a","id":3}"#;
        assert_eq!(ftb_ids(manifest), Some((128, 100681)));
    }
}
