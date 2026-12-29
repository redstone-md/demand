//! The server an operation acts on: its machine, its content folder and what it can load.

use demand_protocol::v1::{FileKind, ListFiles, ReadFile, file_reply, file_request};
use voltrs::{Error, Result};

use super::PluginService;
use crate::machines::application::MachineService;
use crate::plugins::domain::{Platform, Software, exact_game_version, version_from_history};
use crate::servers::domain::Server;

/// Egg variables that hold the Minecraft version, across the common eggs.
const VERSION_VARIABLES: &[&str] =
    &["MINECRAFT_VERSION", "MC_VERSION", "VANILLA_VERSION", "MINECRAFT_VER", "GAME_VERSION"];
/// Paper and its forks record the version they run here, which tells "latest" apart.
const VERSION_HISTORY: &str = "version_history.json";
const VERSIONS: &str = "versions";
const UNSUPPORTED: &str = "This server's software does not load plugins or mods.";
const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";
const NOT_THERE: &str = "This server has no machine right now. Start it, then manage its plugins while it runs.";

/// A server with extensions, placed on a machine.
#[derive(Clone, Debug)]
pub struct Target {
    pub machine_id: String,
    pub server_id: String,
    pub platform: Platform,
}

impl Target {
    /// The content folder below the data directory.
    pub fn folder(&self) -> &'static str {
        self.platform.software.folder()
    }

    /// A file of the content folder.
    pub fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.folder())
    }

    pub async fn ask(&self, machines: &MachineService, op: file_request::Op) -> Result<file_reply::Result> {
        machines.file(&self.machine_id, &self.server_id, op).await
    }
}

/// The Minecraft version the server is set to, when that is not "latest".
pub fn configured_version(server: &Server) -> Option<String> {
    server
        .variables
        .iter()
        .filter(|variable| VERSION_VARIABLES.contains(&variable.env.as_str()))
        .find_map(|variable| exact_game_version(&variable.value))
}

impl PluginService {
    /// What the server runs; `None` for software without plugins or mods. The game version comes from the
    /// egg variables, else from the server's own files, and stays unknown when neither names one.
    pub async fn platform(&self, server: &Server, machines: &MachineService) -> Option<Platform> {
        let software = Software::of(server)?;
        let game_version = match configured_version(server) {
            Some(version) => Some(version),
            None => self.recorded_version(server, software, machines).await,
        };
        Some(Platform { software, game_version })
    }

    /// The server as a target of plugin operations.
    pub async fn target(&self, server: &Server, machines: &MachineService) -> Result<Target> {
        let platform = self.platform(server, machines).await.ok_or_else(|| Error::bad_request(UNSUPPORTED))?;
        let machine_id = server.machine_id.clone().ok_or_else(|| {
            // Such a server has files only while it runs.
            Error::bad_request(if server.auto_placed { NOT_THERE } else { NO_MACHINE })
        })?;
        Ok(Target { machine_id, server_id: server.id.clone(), platform })
    }

    async fn recorded_version(&self, server: &Server, software: Software, machines: &MachineService) -> Option<String> {
        if !matches!(software, Software::Paper | Software::Purpur | Software::Folia) {
            return None;
        }
        let machine_id = server.machine_id.as_deref()?;
        if let Some(known) = self.game_versions.get(&server.id) {
            return known;
        }
        // An offline machine says nothing about the version; ask again next time.
        machines.live().outbound(machine_id)?;
        let op = file_request::Op::Read(ReadFile { path: VERSION_HISTORY.into(), ..ReadFile::default() });
        let mut version = match machines.file(machine_id, &server.id, op).await {
            Ok(file_reply::Result::Content(content)) => {
                String::from_utf8(content.data).ok().and_then(|text| version_from_history(&text))
            }
            _ => None,
        };
        if version.is_none() {
            version = unpacked_version(machines, machine_id, &server.id).await;
        }
        self.game_versions.insert(server.id.clone(), version.clone());
        version
    }
}

/// Newer Paper builds unpack the game into `versions/<version>/`; the latest such folder names the version.
async fn unpacked_version(machines: &MachineService, machine_id: &str, server_id: &str) -> Option<String> {
    let op = file_request::Op::List(ListFiles { path: VERSIONS.into() });
    let Ok(file_reply::Result::List(list)) = machines.file(machine_id, server_id, op).await else { return None };
    list.entries
        .into_iter()
        .filter(|entry| entry.kind() == FileKind::Folder)
        .filter_map(|entry| exact_game_version(&entry.name).map(|version| (entry.modified, version)))
        .max()
        .map(|(_, version)| version)
}
