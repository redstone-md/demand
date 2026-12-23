//! Keeping Minecraft players while their server is down for a moment: right before a planned stop the server
//! itself sends them back to the bridge, where they wait until it runs again. After a crash the bridge does
//! that alone, for the players whose connection it can read.

use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeWaiting, Feature};
use voltrs::{Result, log};

use super::BridgeService;
use super::specs::waiting;
use crate::app::now_ms;
use crate::lifecycle::Lifecycle;
use crate::servers::domain::Server;

/// Who the console names for the command.
const ACTOR: &str = "Demand";
/// For the bridge to learn that the players come back to it, before they do.
const TOLD: Duration = Duration::from_millis(500);
/// For the players to leave before the server throws them out.
const LEAVE: Duration = Duration::from_millis(1500);
/// A stop with a backup before the next start takes about this long at most; the bridge then sees a server
/// that sleeps like any other.
const KEPT_MS: i64 = 5 * 60_000;
/// A server that still runs this long after the call did not stop after all, and takes players again.
const STOPS: Duration = Duration::from_secs(60);

impl BridgeService {
    /// Sends the players of a running server back to its bridge. `server` names the machine it runs on now.
    /// Nothing to do without a bridge or players; a failure only means that they lose their connection.
    pub async fn call_back(&self, server: &Server) {
        if let Err(error) = self.try_call_back(server).await {
            log::warn(&format!("server {}: its players were not kept: {}", server.id, error.message()));
        }
    }

    async fn try_call_back(&self, server: &Server) -> Result<()> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(()) };
        let (servers, machines) = (self.servers()?, self.machines()?);
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(()) };
        let empty = machines.live().players_of(machine_id, &server.id).is_some_and(|players| players.online == 0);
        if empty
            || waiting(&server.egg_name) == BridgeWaiting::Unspecified
            || self.game(server).await? != BridgeGame::MinecraftJava
            || machines.lacks(&bridge.machine_id, Feature::KeepsPlayers)
        {
            return Ok(());
        }
        let Some(host) = self.bridge_host(&bridge).await? else { return Ok(()) };
        self.lock_called_back().insert(server.id.clone(), now_ms());
        self.push_bridges(&bridge.machine_id).await;
        let machine_id = bridge.machine_id.clone();
        self.spawn(format!("server {} after its call", server.id), |me| async move {
            tokio::time::sleep(STOPS).await;
            me.push_bridges(&machine_id).await;
            Ok(())
        });
        tokio::time::sleep(TOLD).await;
        // The game's own command, from 1.20.5; an older one says that it does not know it.
        servers.command(server, &format!("transfer {host} {} @a", bridge.port), ACTOR, &machines).await?;
        tokio::time::sleep(LEAVE).await;
        Ok(())
    }

    /// Whether the server is down only until Demand starts it again.
    pub(super) fn comes_back(&self, server_id: &str) -> Result<bool> {
        Ok(self.called_within(server_id, KEPT_MS) || self.app()?.state::<Lifecycle>().restarts.pending(server_id))
    }

    /// Whether a server that runs has just sent its players away.
    pub(super) fn about_to_stop(&self, server_id: &str) -> bool {
        self.called_within(server_id, STOPS.as_millis() as i64)
    }

    fn called_within(&self, server_id: &str, ms: i64) -> bool {
        self.lock_called_back().get(server_id).is_some_and(|at| now_ms() - at < ms)
    }

    pub(super) fn lock_called_back(&self) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, i64>> {
        self.called_back.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
