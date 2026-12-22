//! Use cases of servers: create one from an egg, change its settings, list, read and delete, and start
//! and stop it on its machine.

mod address;
mod claim;
mod console;
mod files;
mod launch;
mod placement;
mod players;
mod ports;
mod properties;
mod settings;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use demand_eggs::Egg;
use demand_protocol::v1::{ControlMessage, RemoveServer, StartServer, StopServer, control_message};
use voltrs::{Error, Result};

pub use files::{MAX_TEXT, MAX_UPLOAD, clean_name, clean_path, join};
pub use players::{CountGap, ListEntry, PlayerChange, PlayerList, PlayerSource, count_gap, player_source};
pub use properties::{IconChange, PropertiesChanges, java_properties};
pub use settings::{
    AUTO_MACHINE, DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, GeneralDraft, MAX_IDLE_AFTER, MAX_MEMORY_MB,
    MIN_MEMORY_MB, ServerDraft, owner_editable, variable_field,
};

pub use claim::{WakeClaim, WakeClaims};
pub use launch::{check_eula, needs_eula};
pub use placement::Home;
use ports::PortConflict;
use settings::Settings;

use crate::access::domain::{Actor, Capability, Scope};
use crate::app::now;
use crate::auth::domain::User;
use crate::machines::application::{MachineService, OFFLINE};
use crate::machines::domain::{RunPhase, ServerRun};
use crate::servers::domain::{
    BridgeDirectory, Server, ServerFilter, ServerPage, ServerRepository, ServerState, SettingsPart, suggest_ports,
};

pub struct ServerService {
    servers: Arc<dyn ServerRepository>,
    /// Servers whose machine is being placed, created, restored or started; see `claim_wake`.
    wakes: WakeClaims,
    bridges: OnceLock<Arc<dyn BridgeDirectory>>,
}

impl ServerService {
    pub fn new(servers: Arc<dyn ServerRepository>) -> Self {
        Self { servers, wakes: WakeClaims::default(), bridges: OnceLock::new() }
    }

    pub async fn create(
        &self,
        owner: &User,
        egg: &Egg,
        draft: ServerDraft,
        machines: &MachineService,
    ) -> Result<Server> {
        // Ports the owner cannot set still have to be free.
        let port = draft.general.port.trim().parse().unwrap_or(DEFAULT_PORT);
        let suggested = suggest_ports(egg, port, &self.taken_ports(&owner.id, machines).await?);
        let Settings { general, variables } = draft.settle(egg, &suggested)?;
        let id = uuid::Uuid::now_v7().to_string();
        let created = now();
        let server = Server {
            id,
            owner_id: owner.id.clone(),
            name: general.name,
            egg_id: egg.id.to_string(),
            egg_name: egg.name.clone(),
            image: general.image,
            memory_mb: general.memory_mb,
            machine_id: general.machine_id,
            auto_placed: general.auto_placed,
            auto_spot: general.auto_spot,
            port: general.port,
            idle_after: general.idle_after,
            idle_policy: general.idle_policy,
            restore_pending: false,
            eula_accepted: general.eula_accepted,
            auto_restart: general.auto_restart,
            variables,
            state: ServerState::Archived,
            created_at: created,
            updated_at: created,
        };
        self.check_placement(&server, machines).await?;
        if let Some(conflict) = self.conflict(&server).await? {
            return Err(conflict.error(true));
        }
        self.servers.insert(&server).await?;
        Ok(server)
    }

    /// Applies new name, image and memory. `egg` is `None` when the egg left the catalogue; nothing can change then.
    pub async fn update_general(
        &self,
        server: Server,
        egg: Option<&Egg>,
        draft: GeneralDraft,
        machines: &MachineService,
    ) -> Result<Server> {
        let egg = present(egg)?;
        let mut general = draft.settle(egg)?;
        // An automatic server keeps the machine it is on, and so does one that becomes automatic on an own
        // machine; on a cloud machine the owner made, it starts without one, since an automatic server's cloud
        // machine is deleted with it. The stored record is read again so a machine placed meanwhile is not dropped.
        let stored = self.servers.get(&server.id).await?.ok_or_else(Error::not_found)?;
        // A released automatic server's data is only in its backup: moved to a chosen machine, its next start
        // restores there first. A wake in flight keeps its own mark.
        let released = stored.auto_placed && stored.machine_id.is_none();
        let restore_pending =
            stored.restore_pending || (released && !general.auto_placed && general.machine_id.is_some());
        if general.auto_placed {
            general.machine_id = match stored.machine_id {
                Some(id) if !stored.auto_placed && machines.is_cloud(&id).await? => None,
                kept => kept,
            };
        }
        let before = (server.ports(), server.machine_id.clone());
        let machine_id = general.machine_id;
        let server = Server {
            name: general.name,
            egg_name: egg.name.clone(),
            image: general.image,
            memory_mb: general.memory_mb,
            machine_id,
            auto_placed: general.auto_placed,
            auto_spot: general.auto_spot,
            port: general.port,
            idle_after: general.idle_after,
            idle_policy: general.idle_policy,
            eula_accepted: general.eula_accepted,
            auto_restart: general.auto_restart,
            restore_pending,
            updated_at: now(),
            ..server
        };
        self.check_placement(&server, machines).await?;
        // A server that keeps its place and ports takes nothing new, even where it already overlaps another.
        if (server.ports(), &server.machine_id) != (before.0, &before.1)
            && let Some(conflict) = self.conflict(&server).await?
        {
            return Err(conflict.error(false));
        }
        self.servers.update(&server, SettingsPart::General).await?;
        Ok(server)
    }

    /// Applies new values of the egg variables, given as `var.<ENV>` fields.
    pub async fn update_variables(
        &self,
        server: Server,
        egg: Option<&Egg>,
        fields: &BTreeMap<String, String>,
    ) -> Result<Server> {
        let egg = present(egg)?;
        let variables = settings::settle_variables(egg, fields, &server.variables)?;
        let previous = server.ports();
        let server = Server { egg_name: egg.name.clone(), variables, updated_at: now(), ..server };
        if server.ports() != previous
            && let Some(conflict) = self.conflict(&server).await?
        {
            return Err(conflict.error(true));
        }
        self.servers.update(&server, SettingsPart::Variables).await?;
        Ok(server)
    }

    /// The server if `actor` may use `capability` on it: a 404 when they may not see it, a 403 when they
    /// may see it but not do this.
    pub async fn authorize(&self, actor: &Actor, id: &str, capability: Capability) -> Result<Server> {
        let server = self.servers.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&server.owner_id, capability, Some(&server.id))?;
        Ok(server)
    }

    /// The server as stored, whoever owns it, for work Demand does on its own.
    pub async fn find(&self, id: &str) -> Result<Option<Server>> {
        self.servers.get(id).await
    }

    /// The actor's own servers and those other owners granted them, newest first.
    pub async fn list(&self, actor: &Actor, offset: u64, limit: u64) -> Result<ServerPage> {
        let mut filters = vec![ServerFilter { owner_id: actor.id().to_owned(), ids: None }];
        for grant in actor.reach(Capability::ServerView) {
            let ids = match &grant.rights.scope {
                Scope::All => None,
                Scope::Servers { ids } => Some(ids.clone()),
            };
            filters.push(ServerFilter { owner_id: grant.grantor_id.clone(), ids });
        }
        self.servers.list(&filters, offset, limit).await
    }

    /// Every server of `owner_id`, for choosing which ones a member reaches.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<Server>> {
        let filter = ServerFilter { owner_id: owner_id.to_owned(), ids: None };
        Ok(self.servers.list(&[filter], 0, MAX_OWNED).await?.servers)
    }

    /// Deletes the server, and its data on its machine if the machine is online; an offline machine
    /// keeps the files until it is removed. The cloud machine made for an automatic server goes with it;
    /// an own machine stays. The machine goes first: if that fails, the server stays to retry the delete.
    pub async fn delete(&self, server: &Server, machines: &MachineService) -> Result<()> {
        let Some(machine_id) = &server.machine_id else { return self.servers.delete(&server.id).await };
        if self.owns_machine(server, machine_id, machines).await? {
            match machines.release(machine_id).await {
                // Already deleted from Clouds.
                Err(error) if error.status() == voltrs::StatusCode::NOT_FOUND => {}
                other => other?,
            }
            return self.servers.delete(&server.id).await;
        }
        self.servers.delete(&server.id).await?;
        let remove = control_message::Body::RemoveServer(RemoveServer { id: server.id.clone() });
        let _ = machines.send(machine_id, ControlMessage { body: Some(remove) }).await;
        Ok(())
    }

    /// Installs the server on its machine the first time, then starts it. An automatic server without a
    /// machine is woken by `lifecycle` instead, which places it, creates its machine and restores its backup.
    pub async fn start(&self, server: &Server, egg: Option<&Egg>, machines: &MachineService) -> Result<()> {
        let egg = present(egg)?;
        launch::check_eula(server, egg)?;
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let start = StartServer { spec: Some(launch::spec(server, egg)) };
        machines.send(machine_id, ControlMessage { body: Some(control_message::Body::StartServer(start)) }).await
    }

    /// Whether a start of the server on the machine it has would reach an agent, now or once its machine woke.
    pub async fn can_start(&self, server: &Server, egg: Option<&Egg>, machines: &MachineService) -> Result<()> {
        launch::check_eula(server, present(egg)?)?;
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        if machines.live().outbound(machine_id).is_none() && !machines.can_wake(machine_id).await? {
            return Err(Error::bad_request(OFFLINE));
        }
        Ok(())
    }

    /// Asks the server to stop with the egg's stop command, or ends it at once with `kill`.
    pub async fn stop(&self, server: &Server, kill: bool, machines: &MachineService) -> Result<()> {
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let stop = StopServer { id: server.id.clone(), kill };
        machines.send(machine_id, ControlMessage { body: Some(control_message::Body::StopServer(stop)) }).await
    }

    /// Where the server is: `None` without a machine or while a machine Demand cannot start is offline.
    /// On a sleeping cloud machine the server is stopped, and Start wakes the machine.
    pub async fn run(&self, server: &Server, machines: &MachineService) -> Result<Option<ServerRun>> {
        if self.waking(&server.id) {
            // Until the agent reports it on its way up, the wake itself is what happens: placing, booting, restoring.
            let reported = server.machine_id.as_deref().and_then(|id| machines.live().server_run(id, &server.id));
            let active = reported.flatten().filter(|run| run.phase != RunPhase::Offline);
            return Ok(Some(active.unwrap_or(ServerRun { phase: RunPhase::Waking, detail: String::new() })));
        }
        let Some(machine_id) = server.machine_id.as_deref() else {
            // Start places an automatic server and creates its machine, so it shows as stopped.
            let placeable = server.auto_placed && machines.can_place(&server.owner_id).await?;
            return Ok(placeable.then(ServerRun::offline));
        };
        if let Some(run) = machines.live().server_run(machine_id, &server.id) {
            return Ok(Some(run.unwrap_or_else(ServerRun::offline)));
        }
        // With its own machine offline, an automatic server may still start on another one.
        let movable = server.auto_placed && machines.can_move(&server.owner_id, machine_id).await?;
        Ok((movable || machines.can_wake(machine_id).await?).then(ServerRun::offline))
    }

    /// The machine must be the owner's.
    async fn check_placement(&self, server: &Server, machines: &MachineService) -> Result<()> {
        let Some(machine_id) = &server.machine_id else { return Ok(()) };
        if !machines.get(machine_id).await?.is_some_and(|machine| machine.owner_id == server.owner_id) {
            return Err(Error::validation([("machine", "Choose one of your machines")]));
        }
        Ok(())
    }

    /// A port of `server` that is taken on the machine it is on.
    async fn conflict(&self, server: &Server) -> Result<Option<PortConflict>> {
        match &server.machine_id {
            Some(machine_id) => self.port_conflict(server, machine_id).await,
            None => Ok(None),
        }
    }
}

/// More servers than one account has in practice; the team page lists them all.
const MAX_OWNED: u64 = 10_000;

const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";

fn present(egg: Option<&Egg>) -> Result<&Egg> {
    egg.ok_or_else(|| {
        Error::bad_request("This server's egg is no longer in the catalogue; an admin has to import it again.")
    })
}
