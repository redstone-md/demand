//! The "Who starts it" section of a server's settings.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::bridges::domain::{PlayerIds, Wakers};
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct WakeListPanel {
    pub wakers: Wakers,
    /// Whom the owner wrote down.
    pub listed: Vec<String>,
    /// How many players the game's whitelist had when it was last read.
    pub whitelisted: usize,
    pub ids: PlayerIds,
    /// Everybody starts the server until the agent of the bridge's machine is updated.
    pub outdated: bool,
}

impl WakeListPanel {
    /// `None` when no join starts the server, or its game does not say who joins.
    pub async fn of(ctx: &Ctx, server: &Server) -> Result<Option<Self>> {
        let choice = ctx.state::<Bridges>().service.wake_choice(server).await?;
        Ok(choice.map(|choice| Self {
            wakers: choice.list.wakers,
            whitelisted: choice.list.whitelist.len(),
            listed: choice.list.listed,
            ids: choice.ids,
            outdated: choice.outdated,
        }))
    }
}

#[model]
pub struct SaveWakeList {
    pub id: String,
    /// `anyone`, `listed`, or `whitelist` for Minecraft Java.
    pub wakers: String,
    /// Minecraft names or SteamID64, one per line; for `listed` only, the saved ones stay otherwise.
    #[serde(default)]
    pub players: String,
}

/// Chooses whose join starts a sleeping server: anybody's, or only that of listed players.
#[action(guard = signed_in)]
async fn save_wake_list(ctx: Ctx, input: SaveWakeList) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Bridges>().service.choose_wakers(&server, &input.wakers, &input.players).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    ctx.revalidate_path(&format!("/servers/{}/settings", server.id));
    Ok(Notice { message: "Saved.".into() })
}
