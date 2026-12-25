//! The mods of a server in the launcher, and which of them its players may do without.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use super::answer::service;
use super::panel::{LauncherOf, view};
use super::views::LauncherView;
use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::servers::domain::Server;
use crate::servers::presentation::access::server_for;

#[model]
pub struct LauncherModView {
    /// The same in all versions of the mod.
    pub key: String,
    pub name: String,
    pub description: String,
    pub icon_url: Option<String>,
    /// Modrinth knows it; of others nobody can tell whether the server needs players to have them.
    pub known: bool,
    /// Players switch it on themselves; else everyone gets it.
    pub optional: bool,
    /// The server needs players to have it, so it cannot be optional.
    pub needed: bool,
}

#[model]
pub struct LauncherMods {
    pub mods: Vec<LauncherModView>,
}

#[model]
pub struct ModChoice {
    /// The mod's key, from `launcher_mods`.
    pub key: String,
    pub optional: bool,
}

#[model]
pub struct ModChoices {
    /// The server's id.
    pub id: String,
    /// Mods to change; the others stay as they are.
    pub mods: Vec<ModChoice>,
}

/// Every mod players of a server in the launcher get, those the server needs last.
#[action(guard = signed_in)]
async fn launcher_mods(ctx: Ctx, input: LauncherOf) -> Result<LauncherMods> {
    let server = listed(&ctx, &input.id).await?;
    let content = service(&ctx).content(&server.id).await;
    let mut mods = BTreeMap::new();
    for file in content.iter().flat_map(|content| &content.files) {
        let Some(about) = &file.about else { continue };
        let row = LauncherModView {
            key: about.key.clone(),
            name: about.name.clone(),
            description: about.description.clone(),
            icon_url: about.picture.clone(),
            known: about.known(),
            optional: file.optional,
            needed: about.fixed(),
        };
        // First those that can be chosen without a doubt.
        let doubt = (row.needed, !row.known);
        mods.entry((doubt, about.name.to_lowercase(), about.key.clone())).or_insert(row);
    }
    Ok(LauncherMods { mods: mods.into_values().collect() })
}

/// Chooses which mods players switch on themselves in the launcher.
#[action(guard = signed_in)]
async fn set_launcher_mods(ctx: Ctx, input: ModChoices) -> Result<LauncherView> {
    let server = listed(&ctx, &input.id).await?;
    let choices: BTreeMap<String, bool> = input.mods.into_iter().map(|choice| (choice.key, choice.optional)).collect();
    service(&ctx).pick_mods(&server.id, &choices.into_iter().collect::<Vec<_>>()).await?;
    view(&ctx, &server).await
}

/// A server the viewer may set up and the launcher shows.
async fn listed(ctx: &Ctx, id: &str) -> Result<Server> {
    let server = server_for(ctx, id, Capability::ServerSettings).await?;
    let listed = service(ctx).server(&server.id).await?;
    listed.filter(|listed| listed.enabled).map(|_| server).ok_or_else(Error::not_found)
}
