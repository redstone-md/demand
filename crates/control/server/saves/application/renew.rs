//! A server that begins anew with other contents: its world makes way for one the game will generate, and folders
//! of what it ran before are set aside.

use std::collections::BTreeMap;

use voltrs::{Error, Result};

use super::disk::Disk;
use super::shelf::{Saves, Shelf};
use super::{NewSave, SaveService, unstarted};
use crate::machines::Machines;
use crate::saves::domain::layout::Move;
use crate::saves::domain::short_name;
use crate::servers::Servers;
use crate::servers::application::ServerService;
use crate::servers::domain::Server;
use crate::storage::Storage;

const STORED: &str = "The files of this server are in its backup, not on a machine. Start and stop it once first.";

impl SaveService {
    /// Puts an empty save called `world` in play, if named, and makes `aside`, all of it or none. The server must
    /// be stopped; one that never started has nothing to change.
    pub async fn start_over(&self, server: &Server, world: Option<&str>, mut aside: Vec<Move>) -> Result<()> {
        let app = self.app()?;
        let machines = &app.state::<Machines>().service;
        if server.machine_id.is_none() || server.restore_pending {
            let stored = match &app.state::<Storage>().service {
                Some(storage) => storage.is_saved(&server.id).await?,
                None => false,
            };
            return if stored { Err(Error::conflict(STORED)) } else { Ok(()) };
        }
        let _claim = self.claim(server)?;
        let _awake = server.machine_id.as_deref().map(|machine| machines.hold(machine));
        let _still = self.keep_still(server).await?;
        let opened = match self.shelf(app, &server.id).await {
            Err(error) if unstarted(&error) => return Ok(()),
            opened => opened?,
        };
        let (shelf, mut saves) = opened;
        if let Some(name) = world {
            shelf.repair(&mut saves).await?;
            shelf.renew(&app.state::<Servers>().service, &mut saves, name).await?;
        }
        // A world may be called `config`.
        let worlds = shelf.layout.paths();
        aside.retain(|(from, _)| !worlds.contains(from));
        if aside.is_empty() { Ok(()) } else { Disk::of(server, machines)?.exchange(aside).await }
    }
}

impl Shelf {
    /// Switches to a new save the game will fill. Without a world yet there is nothing to switch from.
    async fn renew(&self, servers: &ServerService, saves: &mut Saves, name: &str) -> Result<()> {
        if self.disk.measure(self.layout.paths()).await?.is_empty() {
            return Ok(());
        }
        let new = NewSave { name: short_name(name, "Save"), seed: String::new(), variables: BTreeMap::new() };
        let id = self.create(saves, new).await?;
        // Read again, so the new save is among them.
        *saves = self.saves().await?;
        let exchanged = self.exchange(servers, saves, &id).await;
        if exchanged.is_err() && saves.active.as_deref() != Some(&id) {
            let _ = self.delete(saves, &id).await;
        }
        exchanged
    }
}
