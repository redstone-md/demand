//! Use cases of servers: create one from an egg, change its settings, list, read and delete, and start
//! and stop it on its machine.

mod address;
mod claim;
mod console;
mod files;
mod launch;
mod properties;
mod settings;
mod wake;

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use demand_eggs::Egg;
use demand_protocol::v1::{ControlMessage, RemoveServer, StartServer, StopServer, control_message};
use voltrs::{Error, Result, log};

pub use files::{MAX_TEXT, MAX_UPLOAD, clean_name, clean_path, join};
pub use properties::{PropertiesChanges, java_properties};
pub use settings::{
    DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, GeneralDraft, MAX_IDLE_AFTER, MAX_MEMORY_MB, MIN_MEMORY_MB,
    MIN_PORT, ServerDraft, owner_editable, variable_field,
};

use claim::Claim;
use settings::{General, Settings};

use crate::app::now;
use crate::auth::domain::{Role, User};
use crate::machines::application::MachineService;
use crate::machines::domain::ServerRun;
use crate::servers::domain::{BridgeDirectory, Server, ServerPage, ServerRepository, ServerState, SettingsPart};

pub struct ServerService {
    servers: Arc<dyn ServerRepository>,
    /// Servers whose machine is being created.
    placing: Mutex<HashSet<String>>,
    bridges: OnceLock<Arc<dyn BridgeDirectory>>,
}

impl ServerService {
    pub fn new(servers: Arc<dyn ServerRepository>) -> Self {
        Self { servers, placing: Mutex::default(), bridges: OnceLock::new() }
    }

    pub async fn create(
        &self,
        owner: &User,
        egg: &Egg,
        draft: ServerDraft,
        machines: &MachineService,
    ) -> Result<Server> {
        let Settings { general, variables } = draft.settle(egg)?;
        let id = uuid::Uuid::now_v7().to_string();
        self.check_placement(&owner.id, &id, &general, machines).await?;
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
            port: general.port,
            idle_after: general.idle_after,
            variables,
            state: ServerState::Archived,
            created_at: created,
            updated_at: created,
        };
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
        // An automatic server keeps the machine made for it; switching to it starts without one. The
        // stored record is read again so a machine placed meanwhile is not dropped.
        let stored = self.servers.get(&server.id).await?.ok_or_else(Error::not_found)?;
        if general.auto_placed {
            general.machine_id = stored.machine_id.filter(|_| stored.auto_placed);
        }
        self.check_placement(&server.owner_id, &server.id, &general, machines).await?;
        let machine_id = general.machine_id;
        let server = Server {
            name: general.name,
            egg_name: egg.name.clone(),
            image: general.image,
            memory_mb: general.memory_mb,
            machine_id,
            auto_placed: general.auto_placed,
            port: general.port,
            idle_after: general.idle_after,
            updated_at: now(),
            ..server
        };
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
        let server = Server { egg_name: egg.name.clone(), variables, updated_at: now(), ..server };
        self.servers.update(&server, SettingsPart::Variables).await?;
        Ok(server)
    }

    /// The server if `viewer` owns it or is an admin; others get the same 404 as for a missing server.
    pub async fn visible(&self, viewer: &User, id: &str) -> Result<Server> {
        match self.servers.get(id).await? {
            Some(server) if server.owner_id == viewer.id || viewer.role == Role::Admin => Ok(server),
            _ => Err(Error::not_found()),
        }
    }

    /// The server as stored, whoever owns it, for work Demand does on its own.
    pub async fn find(&self, id: &str) -> Result<Option<Server>> {
        self.servers.get(id).await
    }

    pub async fn list(&self, owner: &User, offset: u64, limit: u64) -> Result<ServerPage> {
        self.servers.list(&owner.id, offset, limit).await
    }

    /// Deletes the server, and its data on its machine if the machine is online; an offline machine
    /// keeps the files until it is removed. The machine made for an automatic server goes with it.
    /// The machine goes first: if that fails, the server stays and the delete can be retried.
    pub async fn delete(&self, viewer: &User, server: &Server, machines: &MachineService) -> Result<()> {
        let Some(machine_id) = &server.machine_id else { return self.servers.delete(&server.id).await };
        if server.auto_placed && self.servers.count_on(machine_id).await? <= 1 {
            match machines.release(viewer, machine_id).await {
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
    /// machine gets one created first; the start waits in the queue until its agent enrols.
    pub async fn start(
        &self,
        viewer: &User,
        server: &Server,
        egg: Option<&Egg>,
        machines: &MachineService,
    ) -> Result<()> {
        let egg = present(egg)?;
        let machine_id = match &server.machine_id {
            Some(machine_id) => machine_id.clone(),
            None if server.auto_placed => self.place(viewer, server, machines).await?,
            None => return Err(Error::bad_request(NO_MACHINE)),
        };
        let start = StartServer { spec: Some(launch::spec(server, egg)) };
        machines.send(&machine_id, ControlMessage { body: Some(control_message::Body::StartServer(start)) }).await
    }

    /// Creates the machine of an automatic server, in its owner's clouds, and records it on the server.
    /// One placement runs per server at a time, so two starts cannot create two paid machines.
    async fn place(&self, viewer: &User, server: &Server, machines: &MachineService) -> Result<String> {
        if viewer.id != server.owner_id {
            return Err(Error::forbidden("Only the owner can create the machine of an automatic server."));
        }
        let Some(_claim) = Claim::take(&self.placing, &server.id) else {
            return Err(Error::conflict("The machine of this server is being created."));
        };
        let current = self.servers.get(&server.id).await?.ok_or_else(Error::not_found)?;
        if let Some(machine_id) = current.machine_id {
            return Ok(machine_id);
        }
        let machine_id = machines.provision(viewer, &server.name, server.memory_mb).await?;
        let placed = Server { machine_id: Some(machine_id.clone()), updated_at: now(), ..current };
        if let Err(error) = self.servers.update(&placed, SettingsPart::General).await {
            // Unrecorded, the machine would bill with nothing pointing at it.
            if let Err(cleanup) = machines.release(viewer, &machine_id).await {
                log::error(&format!(
                    "machine {machine_id} of server {} left running: {}",
                    server.id,
                    cleanup.message()
                ));
            }
            return Err(error);
        }
        Ok(machine_id)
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
        let Some(machine_id) = server.machine_id.as_deref() else {
            // Start creates the machine of an automatic server, so it shows as stopped.
            let placeable = server.auto_placed && machines.can_provision(&server.owner_id).await?;
            return Ok(placeable.then(ServerRun::offline));
        };
        if let Some(run) = machines.live().server_run(machine_id, &server.id) {
            return Ok(Some(run.unwrap_or_else(ServerRun::offline)));
        }
        Ok(machines.can_wake(machine_id).await?.then(ServerRun::offline))
    }

    /// The machine must be the owner's, and the port free on it.
    async fn check_placement(
        &self,
        owner_id: &str,
        id: &str,
        general: &General,
        machines: &MachineService,
    ) -> Result<()> {
        if general.auto_placed && general.machine_id.is_none() && !machines.can_provision(owner_id).await? {
            return Err(Error::validation([("machine", "Connect a cloud account first")]));
        }
        let Some(machine_id) = &general.machine_id else { return Ok(()) };
        if !machines.get(machine_id).await?.is_some_and(|machine| machine.owner_id == owner_id) {
            return Err(Error::validation([("machine", "Choose one of your machines")]));
        }
        match self.servers.port_user(machine_id, general.port).await? {
            Some(user) if user != id => {
                return Err(Error::validation([("port", "Another server on this machine uses this port")]));
            }
            _ => {}
        }
        if self.bridge_port_user(machine_id, general.port).await?.is_some() {
            return Err(Error::validation([("port", "A bridge on this machine uses this port")]));
        }
        Ok(())
    }
}

const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";

fn present(egg: Option<&Egg>) -> Result<&Egg> {
    egg.ok_or_else(|| {
        Error::bad_request("This server's egg is no longer in the catalogue; an admin has to import it again.")
    })
}
