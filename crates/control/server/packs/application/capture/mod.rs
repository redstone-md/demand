//! A server saved as a pack of its owner: mods that are on the web are listed, everything else that belongs to
//! the pack goes into the file. The world, the players and `server.properties` stay out.

mod gather;
mod jobs;

use std::path::PathBuf;
use std::sync::Arc;

use demand_protocol::v1::ArchiveEntry;
use voltrs::{Error, Result, log};

use super::disk::PART;
use super::{Disk, PackService, refused};
use crate::machines::application::MachineService;
use crate::packs::domain::{IndexFile, PackSource, Runtime, ServerPack, write_index};
use crate::packs::infrastructure::finish_pack;
use crate::plugins::application::configured_version;
use crate::plugins::domain::{ContentKind, Software};
use crate::servers::domain::Server;

pub use jobs::{CaptureJob, CaptureState, Captures};

/// Where the machine puts the files together; hidden from the file manager.
const EXPORT: &str = ".demand/pack-export.zip";
/// The most the files may take unpacked.
const MAX_BYTES: u64 = 2 << 30;
const NO_MODS: &str = "Only servers with mods can be saved as a pack.";
const OFFLINE: &str = "The server's machine is offline; its files are on it.";
const PENDING: &str = "The server's new modpack is not installed yet. Start the server once first.";
const NO_LOADER: &str = "Demand cannot tell which mod loader this server runs. Start it once first.";

/// What to save, under which name and for whom.
pub struct Capture {
    pub server: Server,
    pub user_id: String,
    pub name: String,
    pub version: String,
}

/// What goes into the pack.
#[derive(Default)]
struct Gathered {
    /// Files of the server that are packed.
    entries: Vec<ArchiveEntry>,
    /// Files on the web that are listed.
    listed: Vec<IndexFile>,
    /// What the pack lacks, for its owner; empty when it has everything.
    note: String,
}

impl PackService {
    /// Starts the save as a background job; `capture_job` follows it.
    pub async fn capture(self: &Arc<Self>, capture: Capture, machines: Arc<MachineService>) -> Result<()> {
        if Software::detect(&capture.server.egg_name).is_none_or(|software| software.kind() != ContentKind::Mods) {
            return Err(Error::bad_request(NO_MODS));
        }
        self.room_for(&capture.user_id, 0).await?;
        self.captures.open(&capture.server.id)?;
        let service = self.clone();
        tokio::spawn(async move {
            let id = capture.server.id.clone();
            let outcome = service.captured(capture, &machines).await;
            if let Err(error) = &outcome {
                log::warn(&format!("server {id}: it was not saved as a pack: {}", error.message()));
            }
            service.captures.finish(&id, outcome);
        });
        Ok(())
    }

    pub fn capture_job(&self, server_id: &str) -> Option<CaptureJob> {
        self.captures.of(server_id)
    }

    /// The new pack's id and what it lacks.
    async fn captured(&self, capture: Capture, machines: &Arc<MachineService>) -> Result<(String, String)> {
        let Capture { server, user_id, name, version } = capture;
        let disk = Disk::new(machines.clone(), server.machine_id.as_deref(), &server.id);
        let disk = disk.ok_or_else(|| Error::bad_request(OFFLINE))?;
        let base = self.packs.get(&server.id).await?;
        if base.as_ref().is_some_and(|pack| pack.installed_on.is_none() && !self.starts(&server.id, &pack.version)) {
            return Err(refused(PENDING));
        }
        let runtime = runtime(&server, &disk, base.as_ref()).await?;
        let gathered = self.gather(&server, &disk, machines, base.as_ref()).await?;

        let upload = uuid::Uuid::now_v7().simple().to_string();
        let part = self.uploads.part(&server.id, &upload)?;
        if !gathered.entries.is_empty() {
            self.captures.stage(&server.id, CaptureState::Packing);
            let packed = disk.pack(EXPORT, gathered.entries, MAX_BYTES).await;
            self.captures.stage(&server.id, CaptureState::Copying);
            let copied = match packed {
                Ok(()) => self.fetch(&disk, &server.id, &upload).await,
                Err(error) => Err(error),
            };
            let _ = disk.delete(EXPORT).await;
            if let Err(error) = copied {
                self.uploads.discard(&server.id, &upload).await?;
                return Err(error);
            }
        }
        let index = write_index(&name, &version, &runtime, gathered.listed);
        // The client's own settings of a pack in Modrinth's format, when this instance has its file.
        let settings: Option<PathBuf> =
            base.filter(|pack| pack.source == PackSource::File).and_then(|pack| self.uploads.path(&pack.version));
        finish_pack(part.clone(), settings, index).await.map_err(refused)?;
        let id = self.admit(&user_id, part, Some(server.name)).await?;
        Ok((id, gathered.note))
    }

    async fn fetch(&self, disk: &Disk, server_id: &str, upload: &str) -> Result<()> {
        let mut offset = 0;
        loop {
            let content = disk.part(EXPORT, offset).await?;
            self.uploads.append(server_id, upload, offset, &content).await?;
            offset += content.len() as u64;
            if (content.len() as u64) < PART {
                return Ok(());
            }
        }
    }
}

/// The loader Demand installed, else the one the server's files are of.
async fn runtime(server: &Server, disk: &Disk, base: Option<&ServerPack>) -> Result<Runtime> {
    if let Some(pack) = base.filter(|pack| pack.loader().is_some()) {
        return Ok(pack.runtime.clone());
    }
    let loader = Software::detect(&server.egg_name).and_then(gather::loader_of);
    let engine = disk.engine(Some(loader), configured_version(server)).await;
    let engine = engine.ok_or_else(|| refused(NO_LOADER))?;
    let loader = engine.loader.ok_or_else(|| refused(NO_LOADER))?;
    Ok(Runtime { loader, loader_version: engine.loader_version, game_version: engine.game_version })
}
