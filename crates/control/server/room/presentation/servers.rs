//! Room beside a list of servers: what starting each would do, and the machines they can run on.

use std::collections::BTreeSet;

use voltrs::prelude::*;

use super::hint::StartHint;
use super::machine::MachineRoom;
use crate::access::domain::Actor;
use crate::machines::Machines;
use crate::machines::domain::ServerRun;
use crate::servers::Servers;
use crate::servers::presentation::view::ServerView;

/// The start hints of `servers` in their order, and the connected machines by name: the viewer's, any of which
/// may take an automatic server, and those the servers are on.
pub async fn room_of(ctx: &Ctx, actor: &Actor, servers: &[ServerView]) -> Result<(Vec<StartHint>, Vec<MachineRoom>)> {
    let mut hints = Vec::with_capacity(servers.len());
    for view in servers {
        // One deleted since the list was read needs no hint.
        let Some(server) = ctx.state::<Servers>().service.find(&view.id).await? else { continue };
        hints.push(StartHint::of(ctx, actor, &server, view.run.as_ref().is_some_and(ServerRun::is_up)).await?);
    }
    let mut machines: BTreeSet<String> = servers.iter().filter_map(|server| server.machine_id.clone()).collect();
    machines.extend(ctx.state::<Machines>().service.list(actor).await?.into_iter().map(|state| state.machine.id));
    let mut rooms = Vec::new();
    for id in machines {
        rooms.extend(MachineRoom::of(ctx, actor, &id).await?);
    }
    rooms.sort_by_key(|room| room.name.to_lowercase());
    Ok((hints, rooms))
}
