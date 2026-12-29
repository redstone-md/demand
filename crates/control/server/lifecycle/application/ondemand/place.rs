//! Where a wake puts a server: where it last was whenever it can, else on the own machine that suits it best,
//! else on the cheapest cloud machine. A server that leaves a machine takes its files along in a backup, and
//! never leaves changes behind that no backup holds.

use std::sync::atomic::Ordering;

use demand_protocol::container_memory_mb;
use voltrs::{Error, Result, StatusCode, log};

use super::live::Live;
use super::release::ReleaseSteps;
use super::wake::Placed;
use crate::clouds::Clouds;
use crate::clouds::application::{OVERHEAD_MB, Placement, Quote, choose};
use crate::clouds::domain::Market;
use crate::lifecycle::Lifecycle;
use crate::lifecycle::domain::Stage;
use crate::machines::domain::{MachineOrder, OwnMachine, best};
use crate::moves::application::MoveService;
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

/// Why a server that runs only in the cloud cannot leave the own machine `name`.
fn files_stay(name: &str) -> String {
    format!("The files of this server are on {name}. Choose a storage under Backups, so it can take them to the cloud.")
}

impl Live {
    pub(super) async fn find_place(&self, server: &Server, enter: &(dyn Fn(Stage) + Send + Sync)) -> Result<Placed> {
        // A wake cut short by a restart, or a server whose owner chose another machine: its data goes there.
        if let Some(machine_id) = self.servers().bound(server, self.machines()).await? {
            let from = self.moves().home(&server.id).await?.origin;
            if let Some(from) = &from {
                self.moves().ready_to_leave(from).await?;
            }
            let created = self.servers().owns_machine(server, machine_id, self.machines()).await?;
            self.machines().rouse(machine_id).await?;
            return Ok(Placed { created, carry: from.is_some(), from, ..Placed::kept(machine_id, true) });
        }
        let server = &self.moves().turn_back(server).await?;
        let home = self.servers().home(server, self.machines()).await?;
        if matches!(home, Home::Offline { .. })
            && let Some(offer) = self.moves().offer(server).await?
            && let Some(copy) = &offer.copy
        {
            // A backup that holds everything loses nothing; the copy may be older.
            if !offer.freely && !self.is_saved(server).await? {
                return Err(MoveService::ask_first(&offer.gone));
            }
            if offer.freely {
                let server = self.moves().go_on(server, copy).await?;
                // As any server whose files are on that machine: it stays, or moves on if the machine is full.
                return Box::pin(self.find_place(&server, enter)).await;
            }
        }
        if let Home::Offline { machine_id, name } = &home
            && !self.moves().is_gone(machine_id)
            && !self.is_saved(server).await?
        {
            return Err(Error::conflict(format!(
                "{name} went offline a moment ago and may be back soon. Try again in a minute."
            )));
        }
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
        let options = self.options(server, &home).await?;
        let choice = choose(&options.own, &options.quotes, server.memory_mb, market(server));
        let carry = choice.as_ref().is_some_and(|choice| self.carries(&home, choice));
        // The home filled up, or a file changed, only after the check above: nothing may move without its data.
        if home.left().is_some() && !carry && !self.older.load(Ordering::Relaxed) && !self.is_saved(server).await? {
            return Err(Error::conflict(
                "The server's machine or files changed while it was starting. Start it again.",
            ));
        }
        let new = |machine_id: String, created: bool| Placed {
            machine_id,
            created,
            reused: false,
            restore: true,
            from: home.left().map(|(id, _)| id.to_owned()),
            carry,
        };
        let placed = match choice {
            Some(Placement::Own(machine)) => new(machine.machine_id.clone(), false),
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
                let order = MachineOrder {
                    name: server.name.clone(),
                    memory_mb: server.memory_mb,
                    disk_gb: self.servers().disk_gb(server).await?,
                    spot: server.auto_spot,
                };
                let machine_id = self.machines().provision(&self.owner.id, order).await?;
                new(machine_id, true)
            }
            None => return Err(self.no_room(server, &home).await?),
        };
        let assigned = async {
            // First where its data is: assigned without that, a restart now would lose sight of it.
            if let Some(from) = placed.from.as_deref().filter(|_| placed.carry) {
                self.moves().begin(&server.id, from).await?;
            }
            self.servers().assign(&server.id, &placed.machine_id).await
        };
        if let Err(error) = assigned.await {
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
        let options = self.options(server, home).await?;
        match choose(&options.own, &options.quotes, server.memory_mb, market(server)) {
            None => return Err(self.no_room(server, home).await?),
            Some(choice) if self.carries(home, &choice) => return Ok(()),
            Some(_) => {}
        }
        let storage = self.app.state::<Storage>().service.clone();
        let has_target = self.app.state::<Lifecycle>().ondemand.backup_outlives(server).await?;
        let Some(storage) = storage.filter(|_| has_target) else {
            return Err(Error::bad_request(match home {
                Home::Offline { name, .. } => format!(
                    "{name} is offline and holds the only copy of this server. Connect it again. With a second machine or \
                     a storage under Backups, Demand keeps a copy to start from."
                ),
                Home::Full { name, .. } if server.auto_cloud => files_stay(name),
                _ => format!(
                    "{} is busy with other servers. Stop one of them, or update the agents of your machines so this \
                     server can move to another one.",
                    home.left().map_or("Its machine", |(_, name)| name)
                ),
            }));
        };
        if storage.is_saved(&server.id).await? {
            return Ok(());
        }
        match home {
            Home::Offline { .. } if self.moves().may_restore_older(&server.id).await? => {
                self.older.store(true, Ordering::Relaxed);
                Ok(())
            }
            Home::Offline { name, .. } => Err(MoveService::ask_first(name)),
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
        if !self.app.state::<Lifecycle>().ondemand.backup_outlives(server).await? {
            return Ok(false);
        }
        match &self.app.state::<Storage>().service {
            Some(storage) => storage.is_saved(&server.id).await,
            None => Ok(false),
        }
    }

    /// Whether the server's data can go straight from `home` to the chosen machine.
    fn carries(&self, home: &Home, choice: &Placement<'_>) -> bool {
        let Home::Full { machine_id, .. } = home else { return false };
        match choice {
            Placement::Own(machine) => self.moves().can_carry(machine_id, Some(&machine.machine_id)),
            Placement::Cloud(_) => self.moves().can_carry(machine_id, None),
        }
    }

    async fn options(&self, server: &Server, home: &Home) -> Result<Options> {
        let mut own = self.servers().own_candidates(server, self.machines()).await?;
        own.retain(|machine| server.machine_id.as_deref() != Some(machine.machine_id.as_str()));
        // With one that takes the data straight away, those that need a backup first are not worth the wait.
        if let Home::Full { machine_id, .. } = home
            && own.iter().any(|machine| self.moves().can_carry(machine_id, Some(&machine.machine_id)))
        {
            own.retain(|machine| self.moves().can_carry(machine_id, Some(&machine.machine_id)));
        }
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

    /// Why none of the owner's machines that are online can run the server at all, when that is so.
    async fn unfit(&self, server: &Server) -> Result<Option<String>> {
        let offered = self.machines().offered(&server.owner_id).await?;
        let Some(first) = offered.first().map(|state| &state.machine) else { return Ok(None) };
        let name = &first.name;
        let mut fits = false;
        for state in &offered {
            fits = fits || self.servers().fits(server, &state.machine.facts).await?;
        }
        Ok(if offered.iter().all(|state| !state.machine.facts.hosts()) {
            Some(format!(
                "Servers cannot run on {name}: neither Podman nor Docker works there. Install one or check why it does not run, restart the agent, \
                 or add a machine."
            ))
        } else if !fits && !first.facts.arm() {
            Some(format!("This game runs only on ARM processors, and {name} has an x86 one. Add an ARM machine."))
        } else if !fits {
            Some(format!("This game does not run on the ARM processor of {name}. Add a machine with an x86 one."))
        } else {
            None
        })
    }

    /// Why no place was found for a server that has to leave `home`, or has none.
    async fn no_room(&self, server: &Server, home: &Home) -> Result<Error> {
        let needed = container_memory_mb(server.memory_mb);
        if server.auto_cloud {
            let needed = needed.saturating_add(OVERHEAD_MB);
            return Ok(Error::new(
                StatusCode::CONFLICT,
                format!(
                    "This server runs only in the cloud, and none of the owner's clouds with credits left has a machine \
                     with the {needed} MiB it needs. Connect a cloud, check its credits and plan, or lower the server's memory."
                ),
            ));
        }
        let mut any_port = self.servers().own_capacity(&server.owner_id, None, self.machines()).await?;
        if let Some(reason) = self.unfit(server).await? {
            return Ok(Error::new(StatusCode::CONFLICT, reason));
        }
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
