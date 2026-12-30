//! "Create a machine when a player connects": whether a join may spend the owner's cloud credits. It applies to every
//! bridge, one set up by hand and an address at the entrance alike.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct SetJoinCloud {
    pub id: String,
    /// "on" or empty.
    #[serde(default)]
    pub on: String,
}

/// Lets a player's join create a cloud machine for a server that has none, or stops that.
#[action(guard = signed_in)]
async fn set_join_cloud(ctx: Ctx, input: SetJoinCloud) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let on = input.on == "on";
    let service = &ctx.state::<Bridges>().service;
    let was_on = service.get(&server.id).await?.is_some_and(|bridge| bridge.create_machine);
    if on && !was_on {
        may_spend(&ctx, &server)?;
    }
    service.set_join_cloud(&server, on).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    ctx.revalidate_path(&format!("/servers/{}/settings", server.id));
    let message = if on { "A join can create a machine now." } else { "A join no longer creates a machine." };
    Ok(Notice { message: message.into() })
}

/// A knock then creates a machine billed to the owner's clouds: the same rule as Start on such a server.
pub(super) fn may_spend(ctx: &Ctx, server: &Server) -> Result<()> {
    if current_actor(ctx)?.can(&server.owner_id, Capability::CloudsManage, None) {
        return Ok(());
    }
    Err(Error::forbidden(
        "Only the owner, or someone managing their clouds, can let a knock create this server's machine.",
    ))
}
