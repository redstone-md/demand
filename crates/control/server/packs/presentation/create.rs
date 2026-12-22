//! A new server from a pack: the pack says what it runs, so only its name, memory and place are asked.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::access::presentation::owners::owner_for;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::games::Games;
use crate::machines::Machines;
use crate::packs::Packs;
use crate::packs::domain::PackSource;
use crate::servers::Servers;
use crate::servers::application::{AUTO_MACHINE, DEFAULT_PORT, software_fields};
use crate::servers::domain::free_port;
use crate::servers::presentation::actions::{CreateServer, create};

/// `project` and `version` are the source's ids, as `search_packs` and `pack_versions` give them.
#[model]
pub struct CreatePackServer {
    pub source: PackSource,
    pub project: String,
    pub version: String,
    /// The account the server goes to; empty for the viewer's own.
    #[serde(default)]
    pub owner: String,
    /// Empty for the pack's title.
    #[serde(default)]
    pub name: String,
    /// MiB; empty for what the pack's size suggests.
    #[serde(default)]
    pub memory: String,
    /// A machine id; empty or `auto` for automatic placement.
    #[serde(default)]
    pub machine: String,
    /// `spot` buys an automatic server's machine as spot; empty or `ondemand` does not.
    #[serde(default)]
    pub market: String,
    /// `on` when the owner accepts the Minecraft EULA.
    pub eula: Option<String>,
    /// `on` to start the server when a player joins.
    pub wake_on_join: Option<String>,
}

const MAX_NAME: usize = 48;

#[action(guard = signed_in)]
async fn create_pack_server(ctx: Ctx, input: CreatePackServer) -> Result<()> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, Some(&input.owner), Capability::ServerCreateDelete).await?;
    let packs = ctx.state::<Packs>().service();
    let prepared = packs.prepare(input.source, &input.project, &input.version).await?;
    let runtime = &prepared.pack.runtime;
    let egg = ctx.state::<Games>().catalog.egg(runtime.loader.egg()).await?.ok_or_else(Error::not_found)?;
    let taken = ctx.state::<Servers>().service.taken_ports(&owner.id, &ctx.state::<Machines>().service).await?;
    let or = |value: String, default: String| if value.trim().is_empty() { default } else { value };
    let form = CreateServer {
        owner: owner.id,
        egg: egg.id.to_string(),
        name: or(input.name, prepared.pack.title.chars().take(MAX_NAME).collect()),
        image: runtime.image(&egg).unwrap_or_default(),
        memory: or(input.memory, prepared.memory_mb.to_string()),
        machine: or(input.machine, AUTO_MACHINE.into()),
        market: input.market,
        port: free_port(&egg.name, DEFAULT_PORT, &taken).unwrap_or(DEFAULT_PORT).to_string(),
        idle_after: String::new(),
        eula: input.eula.unwrap_or_default(),
        wake_on_join: input.wake_on_join.unwrap_or_default(),
        auto_restart: String::new(),
        next: String::new(),
        fields: software_fields(&egg, &[&runtime.variables(), &BTreeMap::new()]),
    };
    let server = create(&ctx, form).await?;
    packs.assign(prepared.pack, &server.id).await?;
    Err(redirect(format!("/servers/{}", server.id)))
}
