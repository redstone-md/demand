//! The launcher's own page in the panel: its look, links and news, for all servers in it.

use voltrs::prelude::*;

use super::answer::service;
use super::panel::{manages, people};
use super::views::{AddressProblem, PeopleView, address};
use crate::app::Notice;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, full_access, signed_in};
use crate::launcher::domain::{LauncherLink, Look, Palette, Post, SkinPart};
use crate::servers::Servers;

/// The launcher as players see it at this address.
#[model]
pub struct StudioPage {
    pub viewer: User,
    /// What players enter in the launcher.
    pub address: String,
    pub problem: Option<AddressProblem>,
    pub look: Look,
    /// Newest first.
    pub news: Vec<Post>,
    pub people: PeopleView,
    /// Names of the servers in it.
    pub servers: Vec<ListedServer>,
}

#[model]
pub struct ListedServer {
    pub id: String,
    pub name: String,
}

#[model]
pub struct SetLook {
    /// The launcher's title, 1 to 40 characters.
    pub name: String,
    pub palette: Palette,
    /// Buttons on its first page, at most 8.
    pub links: Vec<LauncherLink>,
}

#[model]
pub struct PublishPost {
    /// The post to change; empty for a new one.
    pub id: Option<i64>,
    pub title: String,
    /// Markdown, at most 5000 characters.
    pub body: String,
}

#[model]
pub struct PostRef {
    pub id: i64,
}

#[model]
pub struct DressPlayer {
    /// The launcher player's id.
    pub id: String,
    pub part: SkinPart,
    /// A PNG: 64 by 64 or 64 by 32 pixels for a skin, 64 by 32 or 22 by 17 for a cape. Without it `part` is taken off.
    pub file: Option<File>,
    /// A skin with thin arms.
    #[serde(default)]
    pub slim: bool,
}

#[loader("/servers/launcher", guard = signed_in, guard = full_access)]
async fn studio(ctx: Ctx) -> Result<StudioPage> {
    view(&ctx).await
}

/// The servers in the launcher, by name.
pub(super) async fn listed(ctx: &Ctx) -> Result<Vec<ListedServer>> {
    let mut servers = Vec::new();
    for listed in service(ctx).listed().await? {
        if let Some(server) = ctx.state::<Servers>().service.find(&listed.server_id).await? {
            servers.push(ListedServer { id: server.id, name: server.name });
        }
    }
    servers.sort_by_key(|server| server.name.to_lowercase());
    Ok(servers)
}

async fn view(ctx: &Ctx) -> Result<StudioPage> {
    manages(ctx).await?;
    let service = service(ctx);
    let (address, problem) = address(service.address());
    let servers = listed(ctx).await?;
    let (look, news, people) = (service.look().await?, service.news().await?, people(ctx).await?);
    Ok(StudioPage { viewer: current_user(ctx)?, address, problem, look, news, people, servers })
}

/// The players' launcher: its look, links, news, players and invites.
#[action(guard = signed_in)]
async fn launcher_studio(ctx: Ctx) -> Result<StudioPage> {
    view(&ctx).await
}

/// Changes the launcher's name, colours and links.
#[action(guard = signed_in)]
async fn set_launcher_look(ctx: Ctx, input: SetLook) -> Result<Look> {
    manages(&ctx).await?;
    let SetLook { name, palette, links } = input;
    service(&ctx).set_look(Look { name, palette, links }).await
}

/// Publishes a post in the launcher, or changes one.
#[action(guard = signed_in)]
async fn publish_launcher_post(ctx: Ctx, input: PublishPost) -> Result<Vec<Post>> {
    manages(&ctx).await?;
    service(&ctx).publish(input.id, input.title, input.body).await
}

#[action(guard = signed_in)]
async fn delete_launcher_post(ctx: Ctx, input: PostRef) -> Result<Vec<Post>> {
    manages(&ctx).await?;
    service(&ctx).unpublish(input.id).await
}

/// Puts a skin or a cape on a launcher player, or takes it off.
#[action(guard = signed_in)]
async fn dress_launcher_player(ctx: Ctx, input: DressPlayer) -> Result<Notice> {
    manages(&ctx).await?;
    let player = match input.file.filter(|file| !file.is_empty()) {
        Some(file) => service(&ctx).dress(&input.id, input.part, &file.bytes, input.slim).await?,
        None => service(&ctx).undress(&input.id, input.part).await?,
    };
    Ok(Notice { message: player.name })
}
