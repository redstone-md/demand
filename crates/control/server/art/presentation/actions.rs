//! Changing the pictures of a server (whoever may change its settings) and of an egg (admins, as its editor).

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::art::Art;
use crate::art::application::Pick;
use crate::art::domain::{ArtScope, ArtSlot};
use crate::auth::presentation::guards::{admin, signed_in};
use crate::games::Games;
use crate::machines::domain::ConsoleEvent;
use crate::servers::presentation::access::{audit, server_for};

/// A new picture for one slot: exactly one of a preset, a file or a reset.
#[model]
pub struct SetArt {
    /// The server's or the egg's id.
    pub id: String,
    pub slot: ArtSlot,
    /// The id of a design the UI draws.
    pub preset: Option<String>,
    /// A PNG, JPEG or WebP; at most 4 MB for a banner and 1 MB for an icon.
    pub file: Option<File>,
    /// Back to the default picture.
    pub reset: Option<bool>,
}

impl Pick {
    /// The one thing a form chose.
    pub(crate) fn one_of(preset: Option<String>, file: Option<File>, reset: Option<bool>) -> Result<Self> {
        let preset = preset.filter(|preset| !preset.is_empty());
        // An untouched file input is sent as an unnamed, empty file.
        let file = file.filter(|file| !file.is_empty() || !file.filename.is_empty());
        match (preset, file, reset.unwrap_or_default()) {
            (Some(preset), None, false) => Ok(Self::Preset(preset)),
            (None, Some(file), false) => Ok(Self::Upload(file.bytes)),
            (None, None, true) => Ok(Self::Default),
            _ => Err(Error::bad_request("Choose a design or a picture, or go back to the default.")),
        }
    }
}

#[action(guard = signed_in)]
async fn set_server_art(ctx: Ctx, input: SetArt) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let slot = input.slot;
    ctx.state::<Art>()
        .service
        .choose(ArtScope::Server, &server.id, slot, Pick::one_of(input.preset, input.file, input.reset)?)
        .await?;
    audit(&ctx, &server, ConsoleEvent::Settings, slot.as_str());
    ctx.revalidate_path("/dashboard");
    ctx.revalidate_prefix("/servers");
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in, guard = admin)]
async fn set_egg_art(ctx: Ctx, input: SetArt) -> Result<Notice> {
    let egg = ctx.state::<Games>().catalog.editable(&input.id).await?;
    let slot = input.slot;
    ctx.state::<Art>()
        .service
        .choose(ArtScope::Egg, &egg.id, slot, Pick::one_of(input.preset, input.file, input.reset)?)
        .await?;
    ctx.revalidate_path("/dashboard");
    for pages in ["/games", "/servers"] {
        ctx.revalidate_prefix(pages);
    }
    Ok(Notice { message: "Saved.".into() })
}
