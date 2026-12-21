//! Loaders of the library pages: the list, the form for a new one, one library and its settings.

use voltrs::prelude::*;

use super::view::LibraryView;
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices, owner_for};
use crate::app::page_query;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::libraries::Libraries;
use crate::libraries::application::{MANAGE, MAX_RUNNING, SERVER_FIELD};
use crate::servers::Servers;
use crate::servers::presentation::pages::{MachineChoice, machine_choices};

#[model]
struct LibrariesPage {
    viewer: User,
    libraries: Vec<LibraryView>,
}

/// A server of the owner in the library form.
#[model]
struct ServerChoice {
    /// The form field name, `server.<id>`.
    field: String,
    name: String,
    /// The name of the machine it is on; `None` without one.
    machine: Option<String>,
    /// Placed in a cloud or on any own machine, so it cannot be tied to one.
    auto_placed: bool,
    /// Another library it is in; it has to leave that one first.
    library: Option<String>,
}

/// What the library form offers.
#[model]
struct LibraryOptions {
    max_running: u32,
    machines: Vec<MachineChoice>,
    servers: Vec<ServerChoice>,
}

#[model]
struct NewLibraryPage {
    viewer: User,
    owner: String,
    owners: Vec<OwnerChoice>,
    options: LibraryOptions,
}

#[model]
struct LibraryPage {
    viewer: User,
    library: LibraryView,
}

#[model]
struct LibrarySettingsPage {
    viewer: User,
    library: LibraryView,
    options: LibraryOptions,
}

#[loader("/libraries", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<LibrariesPage> {
    let actor = current_actor(&ctx)?;
    let mut names = OwnerNames::default();
    let mut libraries = Vec::new();
    for library in ctx.state::<Libraries>().service.list(&actor).await? {
        libraries.push(LibraryView::of(&ctx, &actor, &mut names, library).await?);
    }
    Ok(LibrariesPage { viewer: actor.user, libraries })
}

#[loader("/libraries/new", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewLibraryPage> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), MANAGE).await?;
    let options = options(&ctx, &owner.id, None).await?;
    let owners = owner_choices(&ctx, &actor, MANAGE).await?;
    Ok(NewLibraryPage { viewer: actor.user, owner: owner.id, owners, options })
}

#[loader("/libraries/[id]", guard = signed_in)]
async fn detail(ctx: Ctx) -> Result<LibraryPage> {
    let actor = current_actor(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let library = ctx.state::<Libraries>().service.get(&actor, &id).await?;
    let library = LibraryView::of(&ctx, &actor, &mut OwnerNames::default(), library).await?;
    Ok(LibraryPage { viewer: actor.user, library })
}

#[loader("/libraries/[id]/settings", guard = signed_in)]
async fn settings(ctx: Ctx) -> Result<LibrarySettingsPage> {
    let actor = current_actor(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let library = ctx.state::<Libraries>().service.manageable(&actor, &id).await?;
    let options = options(&ctx, &library.owner_id, Some(&library.id)).await?;
    let library = LibraryView::of(&ctx, &actor, &mut OwnerNames::default(), library).await?;
    Ok(LibrarySettingsPage { viewer: actor.user, library, options })
}

/// The owner's machines and servers, as the form of library `current` offers them.
async fn options(ctx: &Ctx, owner_id: &str, current: Option<&str>) -> Result<LibraryOptions> {
    let machines = machine_choices(ctx, owner_id).await?;
    let service = &ctx.state::<Libraries>().service;
    let mut taken = std::collections::HashMap::new();
    for library in service.owned_by(owner_id).await?.into_iter().filter(|library| current != Some(&library.id)) {
        for id in service.server_ids(&library.id).await? {
            taken.insert(id, library.name.clone());
        }
    }
    let machine_name = |id: &str| machines.iter().find(|machine| machine.id == id).map(|machine| machine.name.clone());
    let mut servers: Vec<ServerChoice> = Vec::new();
    for server in ctx.state::<Servers>().service.owned_by(owner_id).await? {
        servers.push(ServerChoice {
            field: format!("{SERVER_FIELD}{}", server.id),
            machine: server.machine_id.as_deref().and_then(machine_name),
            auto_placed: server.auto_placed,
            library: taken.remove(&server.id),
            name: server.name,
        });
    }
    servers.sort_by_key(|server| server.name.to_lowercase());
    Ok(LibraryOptions { max_running: MAX_RUNNING, machines, servers })
}
