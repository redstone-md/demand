//! Starting and stopping a server on its machine, and where it is.

use demand_eggs::Egg;
use demand_protocol::GATEWAY_FILE;
use demand_protocol::v1::{ControlMessage, Feature, Pack, StartServer, StopServer, control_message};
use std::sync::Arc;
use voltrs::{Error, Result};

use super::players::binds_tickets;
use super::{NO_MACHINE, ServerService, launch, present};
use crate::machines::application::{MachineService, OFFLINE};
use crate::machines::domain::{RunPhase, ServerRun};
use crate::servers::domain::{LaunchDirectory, PackDirectory, Server};

const NO_LAUNCHER: &str =
    "The agent on this server's machine is too old for the players' launcher; update it or turn the launcher off.";
const NO_PACKS: &str = "The agent on this server's machine is too old to install modpacks; update it.";

impl ServerService {
    /// Lets the packs module say what a server made from a modpack installs; set once.
    pub fn set_packs(&self, packs: Arc<dyn PackDirectory>) {
        let _ = self.packs.set(packs);
    }

    /// Lets the launcher module say what a server its players join starts with; set once.
    pub fn set_launcher(&self, launcher: Arc<dyn LaunchDirectory>) {
        let _ = self.launcher.set(launcher);
    }

    /// Installs the server on its machine the first time, then starts it. An automatic server without a
    /// machine is woken by `lifecycle` instead, which places it, creates its machine and restores its backup.
    pub async fn start(&self, server: &Server, egg: Option<&Egg>, machines: &MachineService) -> Result<()> {
        let egg = present(egg)?;
        launch::check_eula(server, egg)?;
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let mut spec = launch::spec(server, egg);
        if let Some(image) = &egg.arm_image
            && machines.get(machine_id).await?.is_some_and(|machine| machine.facts.arm())
        {
            spec.image.clone_from(image);
        }
        if let Some(packs) = self.packs.get() {
            spec.pack = packs.pack_for(server, machine_id).await?;
        }
        if spec.pack.is_some() && machines.lacks(machine_id, Feature::Packs) {
            return Err(Error::bad_request(NO_PACKS));
        }
        let uploaded = |pack: &Pack| pack.archive.as_ref().is_some_and(|file| file.url.starts_with(GATEWAY_FILE));
        if spec.pack.as_ref().is_some_and(uploaded) && machines.lacks(machine_id, Feature::GatewayFiles) {
            return Err(Error::bad_request(NO_PACKS));
        }
        let newer = |pack: &Pack| pack.from_installer || pack.id.starts_with("ftb:") && !pack.unresolved;
        if spec.pack.as_ref().is_some_and(newer) && machines.lacks(machine_id, Feature::PackSources) {
            return Err(Error::bad_request(NO_PACKS));
        }
        if let Some(launcher) = self.launcher.get() {
            let extras = launcher.extras_for(server).await?;
            if extras.java_agent.is_some() && machines.lacks(machine_id, Feature::JavaAgent) {
                return Err(Error::bad_request(NO_LAUNCHER));
            }
            spec.java_agent = extras.java_agent;
            spec.files.extend(extras.files);
        }
        spec.epoch = self.epoch(&server.id).await?;
        spec.fronted_ports = self.fronted_ports(server).await?;
        spec.steam_through_bridge = binds_tickets(egg) && self.leaves_through_bridge(server).await?;
        let start = StartServer { spec: Some(spec) };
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
}
