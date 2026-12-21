//! Where a wake puts a server: where it last was whenever it can, else on the own machine that suits it best,
//! else on the cheapest cloud machine. A server that leaves a machine takes its files along in a backup, and
//! never leaves changes behind that no backup holds.

use demand_protocol::container_memory_mb;
use voltrs::{Error, Result, StatusCode, log};

use super::live::Live;
use super::release::ReleaseSteps;
use super::wake::Placed;
use crate::clouds::Clouds;
use crate::clouds::application::{Placement, Quote, choose};
use crate::clouds::domain::Market;
use crate::lifecycle::domain::Stage;
use crate::machines::domain::{OwnMachine, best};
use crate::servers::application::Home;
use crate::servers::domain::Server;
use crate::storage::Storage;

pub const NO_CLOUD_RIGHT: &str =
    "None of the owner's machines has room now, and only the owner, or someone managing their clouds, can create one.";

/// The places a server may go to now.
struct Options {
    own: Vec<OwnMachine>,
    quotes: Vec<Quote>,
}

/// How the server's owner wants its cloud machine bought.
fn market(server: &Server) -> Market {
    if server.auto_spot { Market::Spot } else { Market::OnDemand }
}

impl Live {
    pub(super) async fn find_place(&self, server: &Server, enter: &(dyn Fn(Stage) + Send + Sync)) -> Result<Placed> {
        // A wake cut short by a restart, or a released server moved to a chosen machine: restore there.
        if let Some(machine_id) = server.machine_id.as_deref().filter(|_| server.restore_pending)
            && self.machines().exists(machine_id).await?
        {
            let created = self.servers().owns_machine(server, machine_id, self.machines()).await?;
            self.machines().rouse(machine_id).await?;
            return Ok(Placed { created, ..Placed::kept(machine_id, true) });
        }
        let home = self.servers().home(server, self.machines()).await?;
        if home.left().is_some() {
            self.pack(server, &home, enter).await?;
        }
        // From reading the free memory until the assignment is stored, so it counts for the next wake.
        let _placing = self.placing.lock().await;
        // Packing took a while; the machine may have room again.
        let home = self.servers().home(server, self.machines()).await?;
        if home == Home::Stays
            && let Some(machine_id) = &server.machine_id
        {
            return Ok(Placed::kept(machine_id, false));
        }
        // The home filled up, or a file changed, only after the check above: nothing may move without its backup.
        if home.left().is_some() && !self.is_saved(server).await? {
            return Err(Error::conflict(
                "The server's machine or files changed while it was starting. Start it again.",
            ));
        }
        let options = self.options(server).await?;
        let placed = match choose(&options.own, &options.quotes, server.memory_mb, market(server)) {
            Some(Placement::Own(machine)) => Placed {
                machine_id: machine.machine_id.clone(),
                created: false,
                reused: false,
                restore: true,
                from: None,
            },
            Some(Placement::Cloud(_)) if !self.may_create => return Err(Error::forbidden(NO_CLOUD_RIGHT)),
            Some(Placement::Cloud(quote)) => {
                log::info(&format!(
                    "server {}: creating a {} {} machine in {} ({})",
                    server.id,
                    market(server).as_str(),
                    quote.machine_type,
                    quote.account_name,
                    quote.region
                ));
                let (owner, spot) = (&self.owner.id, server.auto_spot);
                let machine_id = self.machines().provision(owner, &server.name, server.memory_mb, spot).await?;
                Placed { machine_id, created: true, reused: false, restore: true, from: None }
            }
            None => return Err(self.no_room(server, &home).await?),
        };
        let placed = Placed { from: home.left().map(|(id, _)| id.to_owned()), ..placed };
        if let Err(error) = self.servers().assign(&server.id, &placed.machine_id).await {
            // Unrecorded, a new machine would bill with nothing pointing at it.
            if placed.created
                && let Err(cleanup) = self.delete(&placed.machine_id).await
            {
                log::error(&format!("machine {} left running: {}", placed.machine_id, cleanup.message()));
            }
            return Err(error);
        }
        self.moved(&server.id, placed.from.as_deref()).await;
        Ok(placed)
    }

    /// Makes sure the latest backup holds everything before the server leaves `home`, or says why it cannot.
    async fn pack(&self, server: &Server, home: &Home, enter: &(dyn Fn(Stage) + Send + Sync)) -> Result<()> {
        let options = self.options(server).await?;
        if choose(&options.own, &options.quotes, server.memory_mb, market(server)).is_none() {
            return Err(self.no_room(server, home).await?);
        }
        let storage = self.app.state::<Storage>().service.clone();
        let has_target = match &storage {
            Some(storage) => storage.has_target(&server.id).await?,
            None => false,
        };
        let Some(storage) = storage.filter(|_| has_target) else {
            return Err(Error::bad_request(match home {
                Home::Offline { name, .. } => format!(
                    "{name} is offline and holds the only copy of this server. Connect it again; with a storage under \
                     Backups, the server could start elsewhere."
                ),
                _ => format!(
                    "{} is busy with other servers. Stop one of them, or choose a storage under Backups so this \
                     server can move to another machine.",
                    home.left().map_or("Its machine", |(_, name)| name)
                ),
            }));
        };
        if storage.is_saved(&server.id).await? {
            return Ok(());
        }
        match home {
            Home::Offline { name, .. } => Err(Error::conflict(format!(
                "{name} is offline and holds changes newer than the last backup. Connect it again to start this server."
            ))),
            Home::Full { machine_id, .. } => {
                enter(Stage::BackingUp);
                storage.backup_and_wait(&Self::backup_server(server), ReleaseSteps::hold(self, machine_id)).await?;
                enter(Stage::CreatingMachine);
                Ok(())
            }
            Home::None | Home::Stays => Ok(()),
        }
    }

    async fn is_saved(&self, server: &Server) -> Result<bool> {
        match &self.app.state::<Storage>().service {
            Some(storage) => storage.is_saved(&server.id).await,
            None => Ok(false),
        }
    }

    async fn options(&self, server: &Server) -> Result<Options> {
        let mut own = self.servers().own_candidates(server, self.machines()).await?;
        own.retain(|machine| server.machine_id.as_deref() != Some(machine.machine_id.as_str()));
        // Within budget: accounts whose entered credits are used up offer nothing, or refuse outright.
        let quotes = match &self.app.state::<Clouds>().service {
            // With room on an own machine no cloud is asked, so one that fails cannot stop the start.
            Some(clouds) if choose(&own, &[], server.memory_mb, market(server)).is_none() => {
                clouds.affordable(&self.owner.id).await?
            }
            _ => Vec::new(),
        };
        Ok(Options { own, quotes })
    }

    /// Why no place was found for a server that has to leave `home`, or has none.
    async fn no_room(&self, server: &Server, home: &Home) -> Result<Error> {
        let needed = container_memory_mb(server.memory_mb);
        let mut any_port = self.servers().own_capacity(&server.owner_id, None, self.machines()).await?;
        any_port.retain(|machine| server.machine_id.as_deref() != Some(machine.machine_id.as_str()));
        let message = match home {
            _ if best(&any_port, server.memory_mb).is_some() => format!(
                "Port {} is taken on every machine that has room for this server. Choose another port in its settings.",
                server.port
            ),
            Home::Full { name, .. } => format!(
                "{name} is busy with other servers, and no other machine or cloud has the {needed} MiB this server \
                 needs. Stop one of them or add a machine."
            ),
            Home::Offline { name, .. } => {
                format!("{name} is offline, and no other machine or cloud has the {needed} MiB this server needs.")
            }
            Home::None | Home::Stays => format!(
                "None of your machines that are online, nor your clouds, has the {needed} MiB this server needs."
            ),
        };
        Ok(Error::new(StatusCode::CONFLICT, message))
    }
}
