//! Use cases of bridges: an owner sets or removes a server's bridge, control keeps every bridge and game
//! host told what to relay, and a bridge's knock starts a sleeping server.

mod call_back;
mod directory;
mod entrance;
mod extra;
mod furnish;
mod join_start;
mod knock;
mod observer;
mod push;
mod settings;
mod specs;
mod wake;
mod wake_list;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use voltrs::{AppHandle, Error, Result};

pub use entrance::Front;
pub use extra::ExtraDraft;
pub use join_start::JoinStart;
use knock::Knocks;
pub use settings::BridgeDraft;

use crate::bridges::domain::{Bridge, BridgeRepository, EntranceRepository, StartClock};
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::application::MachineService;
use crate::servers::Servers;
use crate::servers::application::ServerService;

pub struct BridgeService {
    bridges: Arc<dyn BridgeRepository>,
    entrances: Arc<dyn EntranceRepository>,
    /// The host agents reach the panel at.
    panel_host: String,
    /// The port bridges accept links from game machines on.
    tunnel_port: u16,
    knocks: Knocks,
    clock: StartClock,
    /// Servers a player's join started, until they stop or the owner takes over.
    joined: Mutex<HashSet<String>>,
    /// Servers that called their players to the bridge before they went down, and when, in Unix milliseconds.
    called_back: Mutex<HashMap<String, i64>>,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
    /// Sets are computed and sent one at a time, so an older set never overtakes a newer one.
    pushing: tokio::sync::Mutex<()>,
    me: Weak<BridgeService>,
}

impl BridgeService {
    pub fn new(
        bridges: Arc<dyn BridgeRepository>,
        entrances: Arc<dyn EntranceRepository>,
        panel_host: String,
        tunnel_port: u16,
    ) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            bridges,
            entrances,
            panel_host,
            tunnel_port,
            knocks: Knocks::default(),
            clock: StartClock::default(),
            joined: Mutex::default(),
            called_back: Mutex::default(),
            app: OnceLock::new(),
            pushing: tokio::sync::Mutex::new(()),
            me: me.clone(),
        })
    }

    /// Connects the service to the running app, once every module registered its state.
    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    pub fn tunnel_port(&self) -> u16 {
        self.tunnel_port
    }

    /// The server's bridge, if it has one.
    pub async fn get(&self, server_id: &str) -> Result<Option<Bridge>> {
        self.bridges.get(server_id).await
    }

    /// How many servers machine `id` is the bridge of.
    pub async fn count_on(&self, machine_id: &str) -> Result<usize> {
        Ok(self.bridges.on_machine(machine_id).await?.len())
    }

    /// Removes the bridge of a deleted server and closes its ports.
    pub async fn forget(&self, server_id: &str, host_id: Option<&str>) -> Result<()> {
        let bridges = self.bridges.of_server(server_id).await?;
        if bridges.is_empty() {
            return Ok(());
        }
        self.bridges.delete(server_id).await?;
        self.owner_decided(server_id);
        self.push_bridges_of(&bridges).await;
        if let Some(host_id) = host_id {
            self.push_tunnels(host_id).await;
        }
        Ok(())
    }

    /// Its world is further on the way to another machine; players who look at it read how far.
    pub async fn moving(&self, server_id: &str) -> Result<()> {
        self.push_ways(server_id).await
    }

    /// The server's machine or port changed, or a release of it ended: its bridge relays somewhere else now.
    pub async fn server_changed(&self, server_id: &str, previous_host: Option<&str>) -> Result<()> {
        let bridges = self.bridges.of_server(server_id).await?;
        if bridges.is_empty() {
            return Ok(());
        }
        self.push_bridges_of(&bridges).await;
        let current = self.servers()?.find(server_id).await?.and_then(|server| server.machine_id);
        for host in current.as_deref().into_iter().chain(previous_host.filter(|host| Some(*host) != current.as_deref()))
        {
            self.push_tunnels(host).await;
        }
        self.settle(server_id).await
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("bridges are not started yet"))
    }

    fn machines(&self) -> Result<Arc<MachineService>> {
        Ok(self.app()?.state::<Machines>().service.clone())
    }

    fn servers(&self) -> Result<&ServerService> {
        Ok(&self.app()?.state::<Servers>().service)
    }

    fn games(&self) -> Result<&Games> {
        Ok(self.app()?.state::<Games>())
    }
}
