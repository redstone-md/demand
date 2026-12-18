//! How server pages and actions reach a server: through the actor's capabilities, with an audit line in
//! the console when someone acts on another owner's server.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::auth::presentation::guards::current_actor;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::domain::Server;

/// The server `id` if the viewer may use `capability` on it.
pub async fn server_for(ctx: &Ctx, id: &str, capability: Capability) -> Result<Server> {
    ctx.state::<Servers>().service.authorize(&current_actor(ctx)?, id, capability).await
}

/// Writes who did what into the server's console when the actor is not its owner.
pub fn audit(ctx: &Ctx, server: &Server, event: ConsoleEvent, detail: &str) {
    let Ok(actor) = current_actor(ctx) else { return };
    if actor.id() == server.owner_id {
        return;
    }
    let machines = &ctx.state::<Machines>().service;
    ctx.state::<Servers>().service.note_detail(server, machines, event, detail, &actor.user.name);
}
