//! What the pages and actions of the moves module show and do.

use voltrs::prelude::*;

use crate::machines::Machines;
use crate::moves::Moves;
use crate::servers::domain::Server;
use crate::servers::presentation::view::MovingWorld;

/// The move of the server's world under way, if there is one.
pub async fn moving(ctx: &Ctx, server: &Server) -> Result<Option<MovingWorld>> {
    let Some(progress) = ctx.state::<Moves>().service.progress(&server.id) else { return Ok(None) };
    let machine = match server.machine_id.as_deref() {
        Some(id) => ctx.state::<Machines>().service.get(id).await?,
        None => None,
    };
    Ok(machine.map(|machine| MovingWorld { machine: machine.name, percent: progress.percent() }))
}
