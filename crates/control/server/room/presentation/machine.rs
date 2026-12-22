//! Who holds how much of a machine's memory now, as the bar on the machine and server pages shows it.

use std::collections::HashSet;

use voltrs::prelude::*;

use super::hint::{count, starter};
use crate::access::domain::Actor;
use crate::machines::Machines;
use crate::machines::domain::{DEFAULT_OVERHEAD_MB, MachineRuntime};
use crate::room::Room;
use crate::room::domain::{Holding, Member};
use crate::servers::Servers;

/// What a server on the machine does with its memory.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RoomState {
    /// Waking, installing or starting.
    Starting,
    Stopping,
    /// Someone plays, or nobody counts its players: it keeps its memory.
    Kept,
    /// Nobody plays: it goes to sleep when another server needs its memory.
    Empty,
}

#[model]
pub struct RoomServer {
    pub id: String,
    pub name: String,
    /// The limit of its container.
    pub memory_mb: u32,
    pub state: RoomState,
    pub players: Option<u32>,
}

/// A connected machine's memory and who holds it.
#[model]
pub struct MachineRoom {
    pub machine_id: String,
    pub name: String,
    pub total_mb: u32,
    /// Left to the system.
    pub system_mb: u32,
    /// What a start finds; 0 when the servers that run take more than there is.
    pub free_mb: u32,
    /// Servers holding memory, the largest first.
    pub servers: Vec<RoomServer>,
    /// What servers hold that are not shared with the viewer.
    pub hidden_mb: u32,
    /// How many servers of the machine sleep, those not shared with the viewer included.
    pub asleep: u32,
}

impl MachineRoom {
    /// The room of the machine; `None` while it is offline, cannot run containers or has not reported its memory.
    pub async fn of(ctx: &Ctx, actor: &Actor, machine_id: &str) -> Result<Option<Self>> {
        let machines = &ctx.state::<Machines>().service;
        let Some(machine) = machines.get(machine_id).await? else { return Ok(None) };
        let total_mb = machine.facts.memory_mb();
        let hosts = machine.facts.runtime != MachineRuntime::Unknown;
        if !hosts || total_mb == 0 || machines.live().status(machine_id).is_none() {
            return Ok(None);
        }
        let mut running = ctx.state::<Room>().service.running_on(machine_id, starter(actor)).await?;
        running.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb).then_with(|| a.id.cmp(&b.id)));
        let sum = |mb: &mut dyn Iterator<Item = u32>| mb.fold(0u32, u32::saturating_add);
        let held = sum(&mut running.iter().map(|member| member.memory_mb));
        let hidden_mb = sum(&mut running.iter().filter(|member| !member.may_see).map(|member| member.memory_mb));
        let up: HashSet<&str> = running.iter().map(|member| member.id.as_str()).collect();
        let placed = ctx.state::<Servers>().service.placed_on(machine_id).await?;
        let asleep = count(placed.iter().filter(|server| !up.contains(server.id.as_str())).count());
        let system_mb = DEFAULT_OVERHEAD_MB.min(total_mb);
        Ok(Some(Self {
            machine_id: machine.id,
            name: machine.name,
            total_mb,
            system_mb,
            free_mb: (total_mb - system_mb).saturating_sub(held),
            servers: running.into_iter().filter(|member| member.may_see).map(RoomServer::from).collect(),
            hidden_mb,
            asleep,
        }))
    }
}

impl From<Member> for RoomServer {
    fn from(member: Member) -> Self {
        let (state, players) = match member.holding {
            Holding::Off | Holding::Busy => (RoomState::Starting, None),
            Holding::Stopping => (RoomState::Stopping, None),
            Holding::Online(Some(0)) => (RoomState::Empty, Some(0)),
            Holding::Online(players) => (RoomState::Kept, players),
        };
        Self { id: member.id, name: member.name, memory_mb: member.memory_mb, state, players }
    }
}
