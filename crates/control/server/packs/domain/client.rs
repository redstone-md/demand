//! What a player's game needs to join a server that runs a pack.

use std::collections::HashSet;

use super::{Blocked, RemoteFile, Runtime};

#[derive(Clone, Debug)]
pub struct ClientPack {
    /// Which version of which pack this is, for comparing.
    pub id: String,
    pub runtime: Runtime,
    /// The pack's own archive, when it holds files for the player.
    pub archive: Option<RemoteFile>,
    /// Folders of the archive that go into the game's folder, later ones over earlier ones.
    pub overrides: Vec<String>,
    pub files: Vec<ClientFile>,
    pub missing: Vec<MissingFile>,
    /// Names of jars only the server gets.
    pub server_only: HashSet<String>,
}

#[derive(Clone, Debug)]
pub struct ClientFile {
    /// Below the game's folder, with `/`.
    pub path: String,
    pub file: RemoteFile,
    pub origin: Origin,
    /// The player may switch it off.
    pub optional: bool,
}

/// How to ask for the address of a file again later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The address stays valid and anyone may load from it.
    Address,
    /// A CurseForge file, whose record may be kept only as these ids.
    Curseforge { project: u32, file: u32 },
}

/// A file only CurseForge's own app may download. The server's own copy, when it has one, can stand in.
#[derive(Clone, Debug)]
pub struct MissingFile {
    pub sha1: Option<String>,
    pub about: Blocked,
}
