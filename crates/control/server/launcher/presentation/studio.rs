//! The launcher's own page in the panel: its look, links and news, for all servers in it.

use bytes::Bytes;
use tokio::sync::Mutex;
use voltrs::log;
use voltrs::prelude::*;

use super::answer::service;
use super::panel::{manages, people};
use super::pictures::{self, PLACE, backdrop, keep};
use super::views::{AddressProblem, PeopleView, address};
use crate::app::Notice;
use crate::art::domain::ArtSlot;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, full_access, signed_in};
use crate::launcher::domain::{Backdrop, LauncherLink, Look, LookPicture, Palette, Post, SkinPart};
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
    pub backdrop: Backdrop,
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
pub struct SetLookPicture {
    pub picture: LookPicture,
    /// A PNG, JPEG or WebP; at most 1 MB for the logo and 4 MB for the background. Without it the picture goes.
    pub file: Option<File>,
}

#[model]
pub struct SetPostPicture {
    /// The post's id.
    pub id: i64,
    /// A PNG, JPEG or WebP of at most 4 MB. Without it the picture goes.
    pub file: Option<File>,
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
            let backdrop = backdrop(ctx, &server, listed.scene).await?;
            servers.push(ListedServer { id: server.id, name: server.name, backdrop });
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
    service(&ctx).set_look(name, palette, links).await
}

/// A picture and the address that names it change together, one change at a time.
static CHANGING: Mutex<()> = Mutex::const_new(());

/// Changes the launcher's logo or its wallpaper.
#[action(guard = signed_in)]
async fn set_launcher_picture(ctx: Ctx, input: SetLookPicture) -> Result<Look> {
    manages(&ctx).await?;
    let slot = match input.picture {
        LookPicture::Logo => ArtSlot::Icon,
        LookPicture::Background => ArtSlot::Banner,
    };
    let _one = CHANGING.lock().await;
    let url = keep(&ctx, PLACE, slot, uploaded(input.file)).await?;
    service(&ctx).set_look_picture(input.picture, url).await
}

/// Gives a post in the launcher a picture, or takes it off.
#[action(guard = signed_in)]
async fn set_launcher_post_picture(ctx: Ctx, input: SetPostPicture) -> Result<Vec<Post>> {
    manages(&ctx).await?;
    let service = service(&ctx);
    let _one = CHANGING.lock().await;
    if !service.news().await?.iter().any(|post| post.id == input.id) {
        return Err(Error::not_found());
    }
    let url = keep(&ctx, &pictures::post(input.id), ArtSlot::Banner, uploaded(input.file)).await?;
    service.set_post_picture(input.id, url).await
}

/// Drops the picture of a post that is gone. The post stays gone when this fails, so it is no error for the owner.
async fn drop_picture(ctx: &Ctx, id: i64) {
    if let Err(error) = keep(ctx, &pictures::post(id), ArtSlot::Banner, None).await {
        log::warn(&format!("the picture of launcher post {id} could not be deleted: {}", error.message()));
    }
}

/// An untouched file input is sent as an empty file.
fn uploaded(file: Option<File>) -> Option<Bytes> {
    file.filter(|file| !file.is_empty()).map(|file| file.bytes)
}

/// Publishes a post in the launcher, or changes one.
#[action(guard = signed_in)]
async fn publish_launcher_post(ctx: Ctx, input: PublishPost) -> Result<Vec<Post>> {
    manages(&ctx).await?;
    let service = service(&ctx);
    let before = service.news().await?;
    let news = service.publish(input.id, input.title, input.body).await?;
    // The oldest post makes room for a new one.
    for gone in before.iter().filter(|old| news.iter().all(|post| post.id != old.id)) {
        drop_picture(&ctx, gone.id).await;
    }
    Ok(news)
}

#[action(guard = signed_in)]
async fn delete_launcher_post(ctx: Ctx, input: PostRef) -> Result<Vec<Post>> {
    manages(&ctx).await?;
    let left = service(&ctx).unpublish(input.id).await?;
    drop_picture(&ctx, input.id).await;
    Ok(left)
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
