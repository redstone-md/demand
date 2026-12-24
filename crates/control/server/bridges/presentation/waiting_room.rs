//! The Waiting room section of a server's settings.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::bridges::domain::{Island, WaitingRoom};
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct WaitingRoomPanel {
    pub room: WaitingRoom,
    pub islands: Vec<Island>,
    /// Players stand on the island; those with mods only read the words.
    pub on_island: bool,
    /// The bridge machine's agent shows its own island and words until it is updated.
    pub outdated: bool,
}

impl WaitingRoomPanel {
    /// `None` when nobody waits for the server.
    pub async fn of(ctx: &Ctx, server: &Server) -> Result<Option<Self>> {
        let furnished = ctx.state::<Bridges>().service.waiting_room(server).await?;
        Ok(furnished.map(|furnished| Self {
            room: furnished.room,
            islands: Island::ALL.to_vec(),
            on_island: furnished.island,
            outdated: furnished.outdated,
        }))
    }
}

#[model]
pub struct SaveWaitingRoom {
    pub id: String,
    /// Empty keeps the island, for servers whose players do not see it.
    #[serde(default)]
    pub island: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub hint: String,
}

#[action(guard = signed_in)]
async fn save_waiting_room(ctx: Ctx, input: SaveWaitingRoom) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = &ctx.state::<Bridges>().service;
    let island = match (input.island.as_str(), service.waiting_room(&server).await?) {
        ("", Some(now)) => now.room.island.as_str().to_owned(),
        _ => input.island,
    };
    service.furnish(&server, &WaitingRoom::check(&island, &input.title, &input.hint)?).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    ctx.revalidate_path(&format!("/servers/{}/settings", server.id));
    Ok(Notice { message: "Waiting room saved.".into() })
}
