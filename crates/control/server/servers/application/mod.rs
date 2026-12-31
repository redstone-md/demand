//! Use cases of servers: create one from an egg, change its settings, list, read and delete, and start
//! and stop it on its machine.

mod address;
mod claim;
mod console;
mod files;
mod launch;
mod own_ports;
mod placement;
mod players;
mod ports;
mod power;
mod properties;
mod settings;
mod software;
mod uploads;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use demand_eggs::Egg;
use demand_protocol::v1::{ControlMessage, RemoveServer, control_message};
use voltrs::{Error, Result};

pub use files::{MAX_TEXT, clean_name, clean_path, join};
use players::fill_password;
pub use players::{CountGap, ListEntry, PlayerChange, PlayerList, PlayerSource, count_gap, player_source, probe};
pub use properties::{IconChange, PropertiesChanges, java_properties};
pub use settings::{
    AUTO_MACHINE, CLOUD_MACHINE, DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, GeneralDraft, MAX_IDLE_AFTER,
    MAX_MEMORY_MB, MIN_MEMORY_MB, ServerDraft, owner_editable, variable_field,
};
pub use uploads::{MAX_PART, MAX_UPLOAD, upload_path};

pub use claim::{WakeClaim, WakeClaims};
pub use launch::{check_eula, needs_eula};
pub use placement::Home;
use players::PlayerQueues;
pub use ports::NewPorts;
use ports::{PortConflict, keep_private};
use settings::Settings;
pub use software::software_fields;

use crate::access::domain::{Actor, Capability, Scope};
use crate::app::now;
use crate::auth::domain::User;
use crate::machines::application::MachineService;
use crate::servers::domain::{
    BridgeDirectory, GameDirectory, HomeBook, LaunchDirectory, PackDirectory, Server, ServerFilter, ServerPage,
    ServerRepository, ServerState, SettingsPart, suggest_ports,
};

const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";

pub struct ServerService {
    servers: Arc<dyn ServerRepository>,
    /// Servers whose machine is being placed, created, restored or started; see `claim_wake`.
    wakes: WakeClaims,
    bridges: OnceLock<Arc<dyn BridgeDirectory>>,
    player_queues: PlayerQueues,
    packs: OnceLock<Arc<dyn PackDirectory>>,
    homes: OnceLock<Arc<dyn HomeBook>>,
    launcher: OnceLock<Arc<dyn LaunchDirectory>>,
    games: OnceLock<Arc<dyn GameDirectory>>,
}

impl ServerService {
    pub fn new(servers: Arc<dyn ServerRepository>) -> Self {
        Self {
            servers,
            wakes: WakeClaims::default(),
            bridges: OnceLock::new(),
            packs: OnceLock::new(),
            homes: OnceLock::new(),
            launcher: OnceLock::new(),
            games: OnceLock::new(),
            player_queues: PlayerQueues::default(),
        }
    }

    pub async fn create(
        &self,
        owner: &User,
        egg: &Egg,
        draft: ServerDraft,
        machines: &MachineService,
    ) -> Result<Server> {
        // Ports the owner cannot set still have to be free.
        let cloud = draft.general.machine.trim() == CLOUD_MACHINE;
        let taken = self.taken_ports(&owner.id, machines, cloud).await?;
        let port = draft.general.port.trim().parse().unwrap_or(DEFAULT_PORT);
        let suggested = suggest_ports(egg, port, &taken);
        let Settings { general, mut variables } = draft.settle(egg, &suggested)?;
        fill_password(egg, &mut variables);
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
            auto_cloud: general.auto_cloud,
            port: general.port,
            idle_after: general.idle_after,
            idle_policy: general.idle_policy,
            restore_pending: false,
            eula_accepted: general.eula_accepted,
            auto_restart: general.auto_restart,
            own_ports: Vec::new(),
            variables,
            state: ServerState::Archived,
            created_at: created,
            updated_at: created,
        };
        self.check_placement(&server, machines).await?;
        keep_private(&server, true)?;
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
        let previous_port = server.port;
        let machine_id = general.machine_id;
        let server = Server {
            name: general.name,
            egg_name: egg.name.clone(),
            image: general.image,
            memory_mb: general.memory_mb,
            machine_id,
            auto_placed: general.auto_placed,
            auto_spot: general.auto_spot,
            auto_cloud: general.auto_cloud,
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
        if server.port != previous_port {
            keep_private(&server, false)?;
        }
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
        keep_private(&server, true)?;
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
        let mut filters = vec![ServerFilter { owner_id: Some(actor.id().to_owned()), ids: None }];
        for grant in actor.reach(Capability::ServerView) {
            let ids = match &grant.rights.scope {
                Scope::All => None,
                Scope::Servers { ids } => Some(ids.clone()),
            };
            filters.push(ServerFilter { owner_id: Some(grant.grantor_id.clone()), ids });
        }
        self.servers.list(&filters, offset, limit).await
    }

    /// Every server the actor may open, newest first: for an admin all of the instance.
    pub async fn reached(&self, actor: &Actor) -> Result<Vec<Server>> {
        if !actor.is_admin() {
            return Ok(self.list(actor, 0, MAX_LISTED).await?.servers);
        }
        let everyone = ServerFilter { owner_id: None, ids: None };
        Ok(self.servers.list(&[everyone], 0, MAX_LISTED).await?.servers)
    }

    /// Every server of `owner_id`, for choosing which ones a member reaches.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<Server>> {
        let filter = ServerFilter { owner_id: Some(owner_id.to_owned()), ids: None };
        Ok(self.servers.list(&[filter], 0, MAX_LISTED).await?.servers)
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

    /// A port of `server` that is taken on the machine it is on.
    async fn conflict(&self, server: &Server) -> Result<Option<PortConflict>> {
        match &server.machine_id {
            Some(machine_id) => self.port_conflict(server, machine_id).await,
            None => Ok(None),
        }
    }
}

/// More servers than one instance has in practice; lists read them all.
const MAX_LISTED: u64 = 10_000;

fn present(egg: Option<&Egg>) -> Result<&Egg> {
    egg.ok_or_else(|| {
        Error::bad_request("This server's egg is no longer in the catalogue; an admin has to import it again.")
    })
}

#[cfg(test)]
mod tests;
