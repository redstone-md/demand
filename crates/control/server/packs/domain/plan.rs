//! What installing one version of a pack comes down to: its loader, its files and what the archive holds.

use std::collections::BTreeMap;

use demand_protocol::v1::{Pack, PackFile, RemoteFile as WireFile};
use url::Url;
use voltrs::prelude::*;

use super::memory::{memory_for, suggested_memory};
use super::{Runtime, TECHNIC_ARCHIVE, TECHNIC_EGG};

/// Hosts a Modrinth pack may load files from, by the rules of its format, CurseForge's file server and FTB's.
/// The agent has the same list and also checks redirects.
const HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "gitlab.com",
    "edge.forgecdn.net",
    "mediafilez.forgecdn.net",
    "files.feed-the-beast.com",
    "cdn.feed-the-beast.com",
];

pub fn download_allowed(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some_and(|host| HOSTS.contains(&host)))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFile {
    pub url: String,
    pub sha512: Option<String>,
    pub sha1: Option<String>,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanFile {
    /// Below the server's data directory, with `/`.
    pub path: String,
    pub file: RemoteFile,
    /// The player may do without it. Never set for a server.
    pub optional: bool,
}

/// A mod only CurseForge's own app may download, or one that is gone.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocked {
    pub name: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub runtime: Runtime,
    pub archive: Option<RemoteFile>,
    /// Folders of the archive that go into the server, later ones over earlier ones.
    pub overrides: Vec<String>,
    pub files: Vec<PlanFile>,
    /// Mods in `files` and in the archive.
    pub mods: usize,
    /// Files left out because they run only in the player's game.
    pub left_out: Vec<String>,
    /// The author published these files for servers, so none of them needs a look at its metadata.
    pub server_pack: bool,
    /// The author marked files as the player's alone, so what the pack asks for on a server belongs there.
    pub sided: bool,
    pub blocked: Vec<Blocked>,
    /// The archive a built-in egg's installer loads and unpacks; the rest of the plan is empty then.
    pub installer: Option<String>,
}

impl Plan {
    /// A plan with nothing but its loader.
    pub fn of(runtime: Runtime) -> Self {
        Self {
            runtime,
            archive: None,
            overrides: Vec::new(),
            files: Vec::new(),
            mods: 0,
            left_out: Vec::new(),
            server_pack: false,
            sided: false,
            blocked: Vec::new(),
            installer: None,
        }
    }

    pub fn memory_mb(&self) -> u32 {
        if self.installer.is_some() { memory_for(&self.runtime.game_version) } else { suggested_memory(self.mods) }
    }

    /// The built-in egg a server of this pack runs, and the variables that install it.
    pub fn software(&self) -> (&'static str, BTreeMap<String, String>) {
        match &self.installer {
            Some(archive) => (
                TECHNIC_EGG,
                BTreeMap::from([
                    (TECHNIC_ARCHIVE.to_owned(), archive.clone()),
                    ("MC_VERSION".to_owned(), self.runtime.game_version.clone()),
                ]),
            ),
            None => (self.runtime.loader.egg(), self.runtime.variables()),
        }
    }

    /// Bytes to download.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|file| file.file.size).sum::<u64>() + self.archive.as_ref().map_or(0, |file| file.size)
    }

    /// The pack as the agent gets it.
    pub fn wire(self, id: String, title: String) -> Pack {
        Pack {
            id,
            title,
            archive: self.archive.map(wire),
            overrides: self.overrides,
            files: self
                .files
                .into_iter()
                .map(|file| PackFile { path: file.path, file: Some(wire(file.file)) })
                .collect(),
            loader: self.runtime.label(),
            drop_client_mods: !self.server_pack && !self.sided,
            left_out: self.left_out,
            unresolved: false,
            from_installer: self.installer.is_some(),
        }
    }
}

fn wire(file: RemoteFile) -> WireFile {
    WireFile {
        url: file.url,
        sha512: file.sha512.unwrap_or_default(),
        sha1: file.sha1.unwrap_or_default(),
        size: file.size,
    }
}
