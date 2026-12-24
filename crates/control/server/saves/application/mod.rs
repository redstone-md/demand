//! Use cases of the saves tab: the list, small changes, and the background jobs that switch, copy and import.

mod change;
mod disk;
mod exchange;
mod import;
mod jobs;
mod level;
mod maps;
mod overview;
mod renew;
mod shelf;
mod switch;

use std::future::Future;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use voltrs::{AppHandle, Error, Result, log};

pub use change::NewSave;
pub use disk::{ArchiveSource, Disk, unstarted};
pub use import::{Import, Label};
pub use jobs::{SaveJob, SaveJobKind};
pub use maps::{downloadable, map};
pub use overview::SaveCard;
pub use shelf::{Saves, Shelf};
pub use switch::Switcher;

use crate::bridges::Bridges;
use crate::games::Games;
use crate::machines::Machines;
use crate::saves::domain::layout::UPLOADS;
use crate::servers::Servers;
use crate::servers::application::{WakeClaim, WakeClaims};
use crate::servers::domain::Server;
use jobs::{Jobs, SaveStage};
use switch::{Rest, rest, storage_busy};

const BUSY: &str = "Another change of this server's saves is running; wait for it to end.";
/// An upload nobody finished is deleted when another one starts this much later.
const STALE_UPLOAD: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Default)]
pub struct SaveService {
    /// One change of a server's saves at a time.
    changing: WakeClaims,
    /// Servers that must not start: their live files are being moved or copied.
    still: WakeClaims,
    jobs: Jobs,
    app: OnceLock<AppHandle>,
}

impl SaveService {
    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("saves are not attached to the app yet"))
    }

    /// Refuses a start while the server's save is being exchanged or copied.
    pub fn not_moving(&self, server_id: &str) -> Result<()> {
        if self.still.held(server_id) {
            return Err(Error::conflict("The save of this server is being changed; start it when that ends."));
        }
        Ok(())
    }

    pub fn job(&self, server_id: &str) -> Option<SaveJob> {
        self.jobs.of(server_id)
    }

    /// The server's saves with its settings as they are now.
    pub async fn shelf(&self, app: &AppHandle, server_id: &str) -> Result<(Shelf, Saves)> {
        let servers = &app.state::<Servers>().service;
        let server = servers.find(server_id).await?.ok_or_else(Error::not_found)?;
        let egg = app.state::<Games>().catalog.egg(&server.egg_id).await?;
        let shelf = Shelf::open(server, egg, servers, &app.state::<Machines>().service).await?;
        let saves = shelf.saves().await?;
        Ok((shelf, saves))
    }

    /// The saves for the list. An exchange cut short is finished on the way, once nothing else touches the files.
    pub async fn list(&self, server: &Server) -> Result<(Shelf, Vec<SaveCard>)> {
        let app = self.app()?;
        let (shelf, mut saves) = self.shelf(app, &server.id).await?;
        if let Some(_claim) = self.changing.take(&server.id)
            && !storage_busy(app, &server.id)
            && matches!(rest(app, server).await, Ok(Rest::Stopped))
        {
            let _still = self.still.take(&server.id);
            shelf.repair(&mut saves).await?;
        }
        let cards = if shelf.layout.parts.is_empty() { Vec::new() } else { shelf.overview(saves).await? };
        Ok((shelf, cards))
    }

    /// Runs a small change alone.
    pub async fn change<T>(
        &self,
        server: &Server,
        work: impl AsyncFnOnce(&Shelf, &mut Saves) -> Result<T>,
    ) -> Result<T> {
        let _claim = self.claim(server)?;
        let (shelf, mut saves) = self.shelf(self.app()?, &server.id).await?;
        work(&shelf, &mut saves).await
    }

    fn claim(&self, server: &Server) -> Result<WakeClaim> {
        self.changing.take(&server.id).ok_or_else(|| Error::conflict(BUSY))
    }

    /// The claim that keeps the server stopped; refused while its files are in use.
    async fn keep_still(&self, server: &Server) -> Result<WakeClaim> {
        let app = self.app()?;
        let still = self.still.take(&server.id).ok_or_else(|| Error::conflict(BUSY))?;
        if storage_busy(app, &server.id) {
            return Err(Error::conflict("A backup or restore of this server is running; try again when it ends."));
        }
        if !matches!(rest(app, server).await?, Rest::Stopped) {
            return Err(Error::conflict("Stop the server first: its save is in use."));
        }
        Ok(still)
    }

    /// Switches to a stored save in the background.
    pub async fn start_switch(self: Arc<Self>, server: Server, id: String, by: Switcher) -> Result<SaveJob> {
        let claim = self.claim(&server)?;
        let app = self.app()?.clone();
        let (_, saves) = self.shelf(&app, &server.id).await?;
        let (_, manifest) = saves.stored(&id)?;
        let running = matches!(rest(&app, &server).await?, Rest::Running);
        if running && !by.restart {
            return Err(Error::conflict("The server is running; it has to restart to change its save."));
        }
        let still = self.still.take(&server.id).ok_or_else(|| Error::conflict(BUSY))?;
        let stage = if running { SaveStage::Stopping } else { SaveStage::Moving };
        let job = self.jobs.open(&server.id, SaveJobKind::Switch, &manifest.name, stage);
        let me = self.clone();
        self.run(server.id.clone(), claim, async move { me.switch(&app, &server, &id, &by, still).await });
        Ok(job)
    }

    /// Copies a save in the background; the one in play only while the server is stopped.
    pub async fn start_copy(self: Arc<Self>, server: Server, save: String) -> Result<SaveJob> {
        let claim = self.claim(&server)?;
        let app = self.app()?.clone();
        let (_, saves) = self.shelf(&app, &server.id).await?;
        let id = saves.id(&save)?;
        let live = id == saves.active;
        let still = if live { Some(self.keep_still(&server).await?) } else { None };
        let name = id.and_then(|id| saves.all.get(&id)).map(|manifest| manifest.name.clone()).unwrap_or_default();
        let job = self.jobs.open(&server.id, SaveJobKind::Duplicate, &name, SaveStage::Copying);
        let me = self.clone();
        self.run(server.id.clone(), claim, async move {
            let _still = still;
            let (shelf, mut saves) = me.shelf(&app, &server.id).await?;
            shelf.duplicate(&mut saves, &save).await.map(|_| String::new())
        });
        Ok(job)
    }

    /// Imports an archive in the background, and with `then` switches to it at once.
    pub async fn start_import(
        self: Arc<Self>,
        server: Server,
        import: Import,
        then: Option<Switcher>,
    ) -> Result<SaveJob> {
        let claim = self.claim(&server)?;
        let app = self.app()?.clone();
        let origin = import.label.origin.as_ref();
        let kind = if origin.is_some() { SaveJobKind::Map } else { SaveJobKind::Import };
        let stage = match import.source {
            ArchiveSource::Upload(_) => SaveStage::Unpacking,
            ArchiveSource::Remote(_) => SaveStage::Downloading,
        };
        let name = if import.label.name.trim().is_empty() { &import.label.file } else { &import.label.name };
        let mut job = self.jobs.open(&server.id, kind, name, stage);
        job.project = origin.map(|origin| origin.project.clone());
        self.jobs.change(&server.id, |open| open.project.clone_from(&job.project));
        let me = self.clone();
        self.run(server.id.clone(), claim, async move {
            let machines = &app.state::<Machines>().service;
            let _awake = server.machine_id.as_deref().map(|machine| machines.hold(machine));
            let (shelf, mut saves) = me.shelf(&app, &server.id).await?;
            let ids = shelf.import(&mut saves, import).await?;
            let (Some(id), Some(by)) = (ids.first(), then) else { return Ok(String::new()) };
            let still = me.still.take(&server.id).ok_or_else(|| Error::conflict(BUSY))?;
            me.switch(&app, &server, id, &by, still).await
        });
        Ok(job)
    }

    /// Runs `work` in the background and ends the server's job with its outcome.
    fn run(
        self: Arc<Self>,
        server_id: String,
        claim: WakeClaim,
        work: impl Future<Output = Result<String>> + Send + 'static,
    ) {
        tokio::spawn(async move {
            let outcome = work.await;
            if let Err(error) = &outcome {
                log::warn(&format!("a change of the saves of server {server_id} failed: {}", error.message()));
            }
            drop(claim);
            self.jobs.finish(&server_id, outcome);
            // A player may have knocked while the save was held.
            let Ok(app) = self.app() else { return };
            if let Err(error) = app.state::<Bridges>().service.server_changed(&server_id, None).await {
                log::error(&format!("server {server_id}: its bridge missed a change of saves: {}", error.message()));
            }
        });
    }

    /// Adds one part of an upload to its file on the machine.
    pub async fn upload(&self, server: &Server, upload: &str, offset: u64, content: Vec<u8>) -> Result<()> {
        let app = self.app()?;
        let disk = Disk::of(server, &app.state::<Machines>().service)?;
        if offset == 0 {
            let now = u64::try_from(crate::app::now()).unwrap_or_default();
            for old in disk.list(UPLOADS).await? {
                if old.modified + STALE_UPLOAD.as_secs() < now {
                    disk.delete(&format!("{UPLOADS}/{}", old.name)).await?;
                }
            }
        }
        disk.append(&upload_path(upload)?, offset, content).await
    }

    /// Drops an upload the owner gave up.
    pub async fn discard(&self, server: &Server, upload: &str) -> Result<()> {
        let app = self.app()?;
        Disk::of(server, &app.state::<Machines>().service)?.delete(&upload_path(upload)?).await
    }
}

/// Where the parts of the upload `id` are put together; ids are made by the browser.
pub fn upload_path(id: &str) -> Result<String> {
    if !crate::saves::domain::layout::is_id(id) {
        return Err(Error::bad_request("The upload lost its place; start it again."));
    }
    Ok(format!("{UPLOADS}/{id}.zip"))
}
