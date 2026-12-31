//! Pictures in the launcher: what stands behind a server, and what the owner gives the place and its news.

use bytes::Bytes;
use voltrs::prelude::*;

use super::answer::service;
use crate::art::Art;
use crate::art::application::Pick;
use crate::art::domain::{ArtScope, ArtSlot, ArtSource};
use crate::launcher::domain::{Backdrop, Scene};
use crate::servers::domain::Server;
use crate::servers::presentation::view::ServerView;

/// What the art module keeps the place's logo and wallpaper under.
pub(super) const PLACE: &str = "place";

/// What the art module keeps a post's picture under.
pub(super) fn post(id: i64) -> String {
    format!("post/{id}")
}

/// What the launcher shows for a server: the landscape its owner chose, else its banner in the panel.
pub(super) async fn backdrop(ctx: &Ctx, server: &Server, chosen: Option<Scene>) -> Result<Backdrop> {
    if let Some(scene) = chosen {
        return Ok(Backdrop { banner_url: None, scene });
    }
    let art = ctx.state::<Art>().service.view(ServerView::art_subject(server)).await?;
    let scene = Scene::fitting(art.banner_preset.as_deref(), &server.id);
    Ok(Backdrop { banner_url: art.banner(), scene })
}

/// The whole address of a picture the panel serves itself.
pub(super) fn absolute(ctx: &Ctx, url: String) -> String {
    if url.starts_with('/') { format!("{}{url}", service(ctx).address()) } else { url }
}

/// Keeps an uploaded picture in place of the one before, or drops that; returns the path it is served at.
pub(super) async fn keep(ctx: &Ctx, subject: &str, slot: ArtSlot, picture: Option<Bytes>) -> Result<Option<String>> {
    let pick = picture.map_or(Pick::Default, Pick::Upload);
    let kept = ctx.state::<Art>().service.choose(ArtScope::Launcher, subject, slot, pick).await?;
    Ok(kept.and_then(|source| match source {
        ArtSource::Image(id) => Some(format!("/art/custom/{id}")),
        ArtSource::Preset(_) => None,
    }))
}
