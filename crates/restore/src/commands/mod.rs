//! The tool's commands over one recovery session: a kit, its storage with credentials, and the console.

mod list;
mod restore;
mod verify;

use anyhow::Result;
use demand_backup_core::Store;

use crate::access::Storage;
use crate::cli::Source;
use crate::console::{Bars, Prompter};
use crate::kit::{Kit, KitServer};

pub use list::list;
pub use restore::restore;

/// A loaded kit with its storage reachable.
pub struct Recovery {
    kit: Kit,
    storage: Storage,
    prompter: Prompter,
}

impl Recovery {
    /// Loads the kit and asks for the storage's credentials.
    pub fn connect(source: &Source, prompter: Prompter) -> Result<Self> {
        let path = match &source.kit {
            Some(path) => path.clone(),
            None => prompter.text("Recovery kit file", None, "--kit")?.into(),
        };
        let kit = Kit::load(&path)?;
        eprintln!("Kit for {} storage \"{}\", {} server(s).", kit.target.kind, kit.target.name, kit.servers.len());
        let storage = Storage::connect(&kit.target, &source.credentials, &prompter)?;
        Ok(Self { kit, storage, prompter })
    }

    /// The server named by `wanted`; otherwise the only one, or the one the person picks.
    pub fn server(&self, wanted: Option<&str>) -> Result<&KitServer> {
        if let Some(wanted) = wanted {
            return self.kit.find(wanted);
        }
        if let [only] = self.kit.servers.as_slice() {
            return Ok(only);
        }
        let labels: Vec<String> = self.kit.servers.iter().map(KitServer::label).collect();
        Ok(&self.kit.servers[self.prompter.select("Server", &labels, 0, "--server")?])
    }

    /// The server's repository, not opened yet.
    pub fn store(&self, server: &KitServer) -> Result<Store> {
        Store::new(&self.storage.location(&self.kit.target, server), &server.password, None, Bars)
    }
}
