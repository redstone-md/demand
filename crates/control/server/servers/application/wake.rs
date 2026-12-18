//! Starts Demand makes on its own, such as a bridge waking a server when a player knocks.

use demand_eggs::Egg;
use demand_protocol::v1::{ControlMessage, StartServer, control_message};
use voltrs::{Error, Result};

use super::{NO_MACHINE, ServerService, launch, present};
use crate::machines::application::MachineService;
use crate::servers::domain::Server;

impl ServerService {
    /// Starts the server on its machine, waking a sleeping cloud machine first, through the same start
    /// command as the Start button. Unlike it, never creates a machine: that spends the owner's money and
    /// needs them to ask.
    pub async fn wake(&self, server: &Server, egg: Option<&Egg>, machines: &MachineService) -> Result<()> {
        let egg = present(egg)?;
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let start = StartServer { spec: Some(launch::spec(server, egg)) };
        machines.send(machine_id, ControlMessage { body: Some(control_message::Body::StartServer(start)) }).await
    }
}
