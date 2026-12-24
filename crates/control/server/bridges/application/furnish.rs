//! The waiting room of a server's bridge: which island, and the owner's words there.

use demand_protocol::v1::{BridgeGame, BridgeWaiting, Feature};
use voltrs::{Error, Result};

use super::BridgeService;
use super::specs::waiting;
use crate::bridges::domain::WaitingRoom;
use crate::servers::domain::Server;

/// The room, and what of it players of the server get to see.
pub struct Furnished {
    pub room: WaitingRoom,
    /// They stand on the island; players with mods only read the words.
    pub island: bool,
    /// The bridge's agent is too old for a choice.
    pub outdated: bool,
}

impl BridgeService {
    /// The server's waiting room; `None` when nobody waits: without a bridge, or for another game.
    pub async fn waiting_room(&self, server: &Server) -> Result<Option<Furnished>> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(None) };
        if self.game(server).await? != BridgeGame::MinecraftJava {
            return Ok(None);
        }
        Ok(Some(Furnished {
            room: bridge.waiting_room,
            island: waiting(&server.egg_name) == BridgeWaiting::Room,
            outdated: self.machines()?.lacks(&bridge.machine_id, Feature::KeepsPlayers),
        }))
    }

    /// Players see it from their next join on.
    pub async fn furnish(&self, server: &Server, room: &WaitingRoom) -> Result<()> {
        if self.waiting_room(server).await?.is_none() {
            return Err(Error::bad_request("Nobody waits for this server: it has no bridge."));
        }
        self.bridges.furnish(&server.id, room).await?;
        self.server_changed(&server.id, None).await
    }
}
