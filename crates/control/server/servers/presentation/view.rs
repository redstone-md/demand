//! What pages show of a server. Variable values stay on the server: the forms take them from `EggForm`,
//! which leaves out the variables the egg hides from owners.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::now_ms;
use crate::art::domain::{ArtView, Subject};
use crate::games::domain::Edition;
use crate::lifecycle::application::IdleService;
use crate::lifecycle::domain::{Activity, current_count};
use crate::machines::application::MachineService;
use crate::machines::domain::ServerRun;
use crate::plugins::domain::{ContentKind, Software};
use crate::servers::domain::{IdlePolicy, OwnPort, Server, ServerState};

#[model]
pub struct ServerView {
    pub id: String,
    pub name: String,
    pub egg_id: String,
    pub egg_name: String,
    /// The game and its server program, such as "Minecraft · Paper".
    pub game: String,
    pub art: ArtView,
    pub image: String,
    pub memory_mb: u32,
    pub machine_id: Option<String>,
    /// Placed in the owner's cheapest cloud; the machine is created at the first start.
    pub auto_placed: bool,
    /// That machine is bought as spot.
    pub auto_spot: bool,
    /// It runs only on machines Demand creates in a cloud.
    pub auto_cloud: bool,
    pub port: u16,
    /// What the game uses beside `port`; a firewall in front of the machine has to let them in too.
    pub extra_ports: Vec<u16>,
    /// Those of them the owner opened.
    pub own_ports: Vec<OwnPort>,
    /// What players type to join: the server's name, else its bridge or machine with the port. `None` while
    /// that is unknown, and in lists, which do not look it up.
    pub address: Option<String>,
    /// Minutes without players before the server stops by itself; 0 never.
    pub idle_after: u32,
    /// The owner's choice for an idle stop; `None` takes the default.
    pub idle_policy: Option<IdlePolicy>,
    pub eula_accepted: bool,
    pub auto_restart: bool,
    /// Who plays, while the server is online and its agent counts players; `None` when the count is unknown.
    pub players: Option<PlayersView>,
    /// Where the server is on its machine; `None` without a machine or while the machine is offline.
    pub run: Option<ServerRun>,
    pub state: ServerState,
    /// Whether the server loads plugins or mods; `None` for software without extensions.
    pub content: Option<ContentKind>,
    /// The owner's name when the server is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
    /// What the viewer may do on this server, so pages show only what works.
    pub capabilities: Vec<Capability>,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

/// What happens to the server's machine when nobody plays, and the latest wake or release.
#[model]
pub struct OnDemandPanel {
    /// The policy that applies now, defaults and the backup target taken into account.
    pub policy: IdlePolicy,
    /// Release needs one: the machine would go with the only copy otherwise.
    pub has_backup_target: bool,
    /// What the server runs on now, since release frees an own machine and deletes only a cloud one.
    pub machine: MachineKind,
    pub activity: Option<Activity>,
    /// The world is on its way to another machine.
    pub moving: Option<MovingWorld>,
    /// When the cloud took the server's spot machine back, Unix seconds; `None` since its next start.
    pub reclaimed_at: Option<i64>,
}

/// A move under way.
#[model]
pub struct MovingWorld {
    /// The machine the server goes to.
    pub machine: String,
    /// `None` while the machines compare what they hold.
    pub percent: Option<u32>,
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MachineKind {
    /// A cloud machine Demand created and may delete.
    Cloud,
    /// One of the owner's own machines; never deleted.
    Own,
    /// No machine: released, or never started.
    None,
}

impl MachineKind {
    pub async fn of(server: &Server, machines: &MachineService) -> Result<Self> {
        Ok(match server.machine_id.as_deref() {
            Some(id) if machines.exists(id).await? => {
                if machines.is_cloud(id).await? {
                    Self::Cloud
                } else {
                    Self::Own
                }
            }
            _ => Self::None,
        })
    }
}

/// The agent's last player count of an online server, with when it stops if it stays empty.
#[model]
pub struct PlayersView {
    pub online: u32,
    pub max: Option<u32>,
    /// Names the game listed; can be fewer than `online`.
    pub names: Vec<String>,
    /// Unix milliseconds when the server stops if nobody joins; `None` while someone plays or it never sleeps.
    pub sleeps_at: Option<i64>,
}

impl PlayersView {
    /// The current count of `server`; `None` without a connected machine or a recent count.
    pub fn of(server: &Server, machines: &MachineService, idle: &IdleService) -> Option<Self> {
        let players = machines.live().players_of(server.machine_id.as_deref()?, &server.id)?;
        let online = current_count(Some(&players), now_ms())?;
        // The idle clock clears on its next tick; a player already here means no countdown now.
        let sleeps_at = if online == 0 { idle.sleeps_at(server) } else { None };
        Some(Self { online, max: players.max, names: players.names, sleeps_at })
    }
}

impl ServerView {
    /// What the server's pictures are looked up by.
    pub fn art_subject(server: &Server) -> Subject<'_> {
        Subject { server_id: Some(&server.id), egg_id: &server.egg_id, egg_name: &server.egg_name }
    }

    /// Adds whose the server is and what the viewer may do on it.
    pub fn for_viewer(self, owner: Option<String>, capabilities: Vec<Capability>) -> Self {
        Self { owner, capabilities, ..self }
    }

    /// Adds what players type to join.
    pub fn at(self, address: Option<String>) -> Self {
        Self { address, ..self }
    }

    pub fn new(server: Server, run: Option<ServerRun>, players: Option<PlayersView>, art: ArtView) -> Self {
        let content = Software::of(&server).map(Software::kind);
        let extra_ports = server.extra_ports().into_iter().collect();
        Self {
            id: server.id,
            name: server.name,
            egg_id: server.egg_id,
            game: Edition::title(&server.egg_name),
            egg_name: server.egg_name,
            art,
            image: server.image,
            memory_mb: server.memory_mb,
            machine_id: server.machine_id,
            auto_placed: server.auto_placed,
            auto_spot: server.auto_spot,
            auto_cloud: server.auto_cloud,
            port: server.port,
            extra_ports,
            own_ports: server.own_ports,
            address: None,
            idle_after: server.idle_after,
            idle_policy: server.idle_policy,
            eula_accepted: server.eula_accepted,
            auto_restart: server.auto_restart,
            players,
            run,
            state: server.state,
            content,
            owner: None,
            capabilities: Vec::new(),
            created_at: server.created_at,
            updated_at: server.updated_at,
        }
    }
}
