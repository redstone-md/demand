//! The machines a server's bridge can stand on.

use voltrs::prelude::*;

use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::OwnerNames;
use crate::bridges::domain::Bridge;
use crate::machines::Machines;
use crate::servers::domain::Server;

#[model]
pub struct BridgeMachine {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// Whose it is; `None` for the viewer's own.
    pub owner: Option<String>,
}

impl BridgeMachine {
    /// The machines of the server's owner, those the viewer manages, and the one in use, for whoever may
    /// change the server's settings.
    pub async fn choices(ctx: &Ctx, actor: &Actor, server: &Server, bridge: Option<&Bridge>) -> Result<Vec<Self>> {
        if !actor.can(&server.owner_id, Capability::ServerSettings, Some(&server.id)) {
            return Ok(Vec::new());
        }
        let machines = &ctx.state::<Machines>().service;
        let mut found = machines.owned_by(&server.owner_id).await?;
        for state in machines.list(actor).await? {
            if found.iter().all(|known| known.machine.id != state.machine.id) {
                found.push(state);
            }
        }
        let used = bridge.map(|bridge| bridge.machine_id.as_str());
        if let Some(id) = used.filter(|id| found.iter().all(|known| known.machine.id != *id))
            && let Some(machine) = machines.get(id).await?
        {
            found.push(machines.state(machine));
        }
        let (mut names, mut choices) = (OwnerNames::default(), Vec::with_capacity(found.len()));
        for state in found {
            let owner = names.of(ctx, actor, &state.machine.owner_id).await?;
            let online = state.live.is_some();
            choices.push(Self { id: state.machine.id, name: state.machine.name, online, owner });
        }
        Ok(choices)
    }
}
