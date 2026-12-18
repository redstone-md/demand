//! What pages show of a server. Variable values stay on the server: the forms take them from `EggForm`,
//! which leaves out the variables the egg hides from owners.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::now_ms;
use crate::lifecycle::application::IdleService;
use crate::lifecycle::domain::current_count;
use crate::machines::application::MachineService;
use crate::machines::domain::ServerRun;
use crate::plugins::domain::{ContentKind, Software};
use crate::servers::domain::{Server, ServerState};

#[model]
pub struct ServerView {
    pub id: String,
    pub name: String,
    pub egg_id: String,
    pub egg_name: String,
    pub image: String,
    pub memory_mb: u32,
    pub machine_id: Option<String>,
    /// Placed in the owner's cheapest cloud; the machine is created at the first start.
    pub auto_placed: bool,
    pub port: u16,
    /// Minutes without players before the server stops by itself; 0 never.
    pub idle_after: u32,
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
    /// Adds whose the server is and what the viewer may do on it.
    pub fn for_viewer(self, owner: Option<String>, capabilities: Vec<Capability>) -> Self {
        Self { owner, capabilities, ..self }
    }

    pub fn new(server: Server, run: Option<ServerRun>, players: Option<PlayersView>) -> Self {
        let content = Software::detect(&server.egg_name).map(Software::kind);
        Self {
            id: server.id,
            name: server.name,
            egg_id: server.egg_id,
            egg_name: server.egg_name,
            image: server.image,
            memory_mb: server.memory_mb,
            machine_id: server.machine_id,
            auto_placed: server.auto_placed,
            port: server.port,
            idle_after: server.idle_after,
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
