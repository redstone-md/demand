//! Actions on the saves of a server. They need the server's files capability, and its power capability to restart
//! it for a switch. Agents reach them as MCP tools like every action.

use std::collections::BTreeMap;
use std::sync::Arc;

use demand_protocol::v1::FileKind;
use voltrs::prelude::*;

use super::views::SaveList;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::saves::Saves;
use crate::saves::application::{Disk, NewSave, SaveJob, SaveService, Switcher, unstarted};
use crate::servers::application::clean_path;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct SavesOf {
    /// The server's id.
    pub id: String,
}

#[model]
pub struct SaveRef {
    pub id: String,
    /// A save's id, or `current` for the one in play.
    pub save: String,
}

#[model]
pub struct CreateSave {
    pub id: String,
    pub name: String,
    /// For games whose worlds take one; empty for a random world.
    #[serde(default)]
    pub seed: String,
    /// Values of the variables the list names, such as the map.
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
}

#[model]
pub struct RenameSave {
    pub id: String,
    pub save: String,
    pub name: String,
}

#[model]
pub struct SwitchSave {
    pub id: String,
    pub save: String,
    /// Allows a running server to be stopped, switched and started again.
    #[serde(default)]
    pub restart: bool,
}

#[model]
pub struct ChooseSaveFolders {
    pub id: String,
    pub folders: Vec<String>,
}

#[model]
pub struct SaveFolder {
    pub id: String,
    #[serde(default)]
    pub path: String,
}

#[model]
pub struct SaveFolders {
    pub path: String,
    pub folders: Vec<String>,
}

#[model]
pub struct SaveJobView {
    /// The change that runs now or ended last.
    pub job: Option<SaveJob>,
}

#[model]
pub struct CreatedSave {
    pub save: String,
}

pub(super) fn service(ctx: &Ctx) -> Arc<SaveService> {
    ctx.state::<Saves>().service.clone()
}

pub(super) async fn files_of(ctx: &Ctx, id: &str) -> Result<Server> {
    server_for(ctx, id, Capability::ServerFiles).await
}

/// Who switches; restarting a server needs its power capability.
pub(super) async fn switcher(ctx: &Ctx, id: &str, restart: bool) -> Result<Switcher> {
    if restart {
        server_for(ctx, id, Capability::ServerPower).await?;
    }
    Ok(Switcher { actor: current_actor(ctx)?, restart })
}

#[action(guard = signed_in)]
async fn list_saves(ctx: Ctx, input: SavesOf) -> Result<SaveList> {
    let server = files_of(&ctx, &input.id).await?;
    match service(&ctx).list(&server).await {
        Ok((shelf, cards)) => Ok(SaveList::new(&shelf, cards, service(&ctx).job(&server.id))),
        Err(error) if unstarted(&error) => Ok(SaveList::unstarted()),
        Err(error) => Err(error),
    }
}

#[action(guard = signed_in)]
async fn save_job(ctx: Ctx, input: SavesOf) -> Result<SaveJobView> {
    let server = files_of(&ctx, &input.id).await?;
    Ok(SaveJobView { job: service(&ctx).job(&server.id) })
}

#[action(guard = signed_in)]
async fn create_save(ctx: Ctx, input: CreateSave) -> Result<CreatedSave> {
    let server = files_of(&ctx, &input.id).await?;
    let new = NewSave { name: input.name, seed: input.seed, variables: input.variables };
    let name = new.name.clone();
    let save = service(&ctx).change(&server, async |shelf, saves| shelf.create(saves, new).await).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &name);
    Ok(CreatedSave { save })
}

#[action(guard = signed_in)]
async fn rename_save(ctx: Ctx, input: RenameSave) -> Result<Notice> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).change(&server, async |shelf, saves| shelf.rename(saves, &input.save, &input.name).await).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &input.name);
    Ok(Notice { message: "Renamed.".into() })
}

#[action(guard = signed_in)]
async fn delete_save(ctx: Ctx, input: SaveRef) -> Result<Notice> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).change(&server, async |shelf, saves| shelf.delete(saves, &input.save).await).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &input.save);
    Ok(Notice { message: "Deleted.".into() })
}

/// Starts a copy as a background job; `save_job` follows it.
#[action(guard = signed_in)]
async fn duplicate_save(ctx: Ctx, input: SaveRef) -> Result<SaveJob> {
    let server = files_of(&ctx, &input.id).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &input.save);
    service(&ctx).start_copy(server, input.save).await
}

/// Puts a stored save in play as a background job; `save_job` follows it. A running server needs `restart`.
#[action(guard = signed_in)]
async fn switch_save(ctx: Ctx, input: SwitchSave) -> Result<SaveJob> {
    let server = files_of(&ctx, &input.id).await?;
    let by = switcher(&ctx, &input.id, input.restart).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &input.save);
    service(&ctx).start_switch(server, input.save, by).await
}

/// Chooses which folders hold the save of a game Demand does not know.
#[action(guard = signed_in)]
async fn choose_save_folders(ctx: Ctx, input: ChooseSaveFolders) -> Result<Notice> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).change(&server, async |shelf, saves| shelf.choose(saves, &input.folders).await).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &input.folders.join(", "));
    Ok(Notice { message: "Saved.".into() })
}

/// The folders inside one folder of the server, for the choice above.
#[action(guard = signed_in)]
async fn list_save_folders(ctx: Ctx, input: SaveFolder) -> Result<SaveFolders> {
    let server = files_of(&ctx, &input.id).await?;
    let path = clean_path(&input.path)?;
    let entries = Disk::of(&server, &ctx.state::<Machines>().service)?.list(&path).await?;
    let mut folders: Vec<String> = entries
        .into_iter()
        .filter(|entry| entry.kind() == FileKind::Folder && !(path.is_empty() && entry.name == ".demand"))
        .map(|entry| entry.name)
        .collect();
    folders.sort_by_key(|name| name.to_lowercase());
    Ok(SaveFolders { path, folders })
}
