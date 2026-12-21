//! A player knocked on a bridge while its server slept: start the server through the usual start path, or,
//! when it has no machine and the bridge allows it, wake it through the on-demand cycle, which places it,
//! creates its machine and restores its backup.

use demand_protocol::v1::BridgeState;
use voltrs::{Result, log};

use super::BridgeService;
use crate::app::now_ms;
use crate::bridges::domain::{Knock, bridge_state, knock};
use crate::libraries::Libraries;
use crate::libraries::application::{Launch, Started, Starter};
use crate::lifecycle::Lifecycle;
use crate::storage::Storage;

/// Who the console names for a start a bridge asked for.
const ACTOR: &str = "Bridge";

impl BridgeService {
    /// Starts `server_id` if `machine_id` is its bridge, the server sleeps, and it was not started by a
    /// bridge in the last minute. Anything else is dropped: the bridge only reports a knock.
    pub(super) async fn wake(&self, machine_id: &str, server_id: &str) -> Result<()> {
        let bridge = self.bridges.get(server_id).await?;
        let Some(bridge) = bridge.filter(|bridge| bridge.machine_id == machine_id) else {
            log::warn(&format!(
                "machine {machine_id} asked to start server {server_id}, which it is not the bridge of"
            ));
            return Ok(());
        };
        let servers = self.servers()?;
        let machines = self.machines()?;
        let Some(server) = servers.find(server_id).await? else { return Ok(()) };
        let run = servers.run(&server, &machines).await?;
        if bridge_state(run.as_ref()) != BridgeState::Sleeping {
            // The bridge's view is stale; correct it instead of starting twice.
            self.push_bridges(machine_id).await;
            return Ok(());
        }
        let storage = &self.app()?.state::<Storage>().service;
        if storage.as_ref().is_some_and(|storage| storage.busy(server_id)) {
            log::info(&format!("server {server_id} not woken: a backup or restore is running"));
            return Ok(());
        }
        if self.app()?.state::<Lifecycle>().ondemand.not_releasing(server_id).is_err() {
            log::info(&format!("server {server_id} not woken: it is being released"));
            return Ok(());
        }
        let action = knock(servers.needs_placement(&server, &machines).await?, bridge.create_machine);
        if action == Knock::Refuse {
            log::info(&format!("server {server_id} not woken: it has no machine and its bridge may not create one"));
            return Ok(());
        }
        // Counted only now, right before the start: a knock refused above must not hold the next one back.
        if !self.limiter.allow(server_id, now_ms()) {
            return Ok(());
        }
        // The owner set the bridge up, so a knock makes room in the server's library as they would.
        let by = Starter { name: ACTOR.into(), actor: None, restart: None };
        match self.app()?.state::<Libraries>().service.start(&server, by).await? {
            Started::Now(Launch::Started) => log::info(&format!("server {server_id} woken by a player on its bridge")),
            Started::Now(Launch::Waking) => {
                log::info(&format!("server {server_id}: a player on its bridge started its machine's creation"));
            }
            Started::AfterStopping(others) => log::info(&format!(
                "server {server_id} woken by a player on its bridge, once {} stopped",
                others.join(", ")
            )),
        }
        self.push_bridges(machine_id).await;
        Ok(())
    }
}
