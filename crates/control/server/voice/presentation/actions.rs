//! Actions on a TeamSpeak 3 server. Seeing it needs the server's view capability, channels and people its
//! console, the server itself and rights on it its settings. Agents reach them as MCP tools like every action.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::art::Art;
use crate::art::application::Pick;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};
use crate::voice::Voice;
use crate::voice::application::{ChannelDraft, Line, PersonChange, SettingsDraft, Step, is_voice};
use crate::voice::domain::{Language, VoiceRoom};

#[model]
pub struct VoiceOf {
    /// The server's id.
    pub id: String,
}

#[model]
pub struct SaveVoiceChannel {
    pub id: String,
    /// The channel to change; `None` adds one.
    pub channel: Option<u32>,
    /// The channel to add it inside of, 0 for the top; ignored for a change.
    #[serde(default)]
    pub parent: u32,
    pub name: String,
    #[serde(default)]
    pub topic: String,
    /// How many people fit in; `None` without a limit.
    pub limit: Option<u32>,
    /// `None` keeps what the channel has; an empty one takes it away.
    pub password: Option<String>,
    /// Sound for music rather than speech.
    #[serde(default)]
    pub music: bool,
    /// Adds a heading nobody can enter instead, or a line without a name.
    #[serde(default)]
    pub divider: bool,
}

#[model]
pub struct VoiceChannelRef {
    pub id: String,
    pub channel: u32,
}

#[model]
pub struct MoveVoiceChannel {
    pub id: String,
    pub channel: u32,
    pub step: Step,
}

/// A picture for a channel: exactly one of a design, a file or a reset.
#[model]
pub struct SetVoicePicture {
    pub id: String,
    pub channel: u32,
    /// One of the designs the page lists.
    pub preset: Option<String>,
    /// A PNG, JPEG or WebP of at most 4 MB; 1060 by 88 pixels fits.
    pub file: Option<File>,
    pub reset: Option<bool>,
}

#[model]
pub struct SetVoiceIcon {
    pub id: String,
    pub channel: u32,
    /// One of the icons the page lists; `None` takes the icon away.
    pub icon: Option<String>,
}

#[model]
pub struct AddVoiceLayout {
    pub id: String,
    /// What the channels are called in.
    pub language: Language,
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VoicePersonAction {
    Move,
    Message,
    Kick,
    Ban,
    /// Puts them into the group.
    Join,
    /// Takes them out of the group.
    Leave,
}

#[model]
pub struct ManageVoicePerson {
    pub id: String,
    /// The person's `id`, `who` and `name` as `read_voice` gave them.
    pub person: u32,
    pub who: u32,
    pub name: String,
    pub action: VoicePersonAction,
    /// Where to move them.
    pub channel: Option<u32>,
    /// The group to join or leave.
    pub group: Option<u32>,
    /// The message, or the reason of a kick or ban.
    #[serde(default)]
    pub text: String,
    /// How long a ban lasts; 0 for good.
    #[serde(default)]
    pub minutes: u32,
}

#[model]
pub struct VoiceBanRef {
    pub id: String,
    pub ban: u32,
}

#[model]
pub struct SaveVoiceSettings {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub welcome: String,
    /// `None` keeps the one there is; an empty one lets everyone in.
    pub password: Option<String>,
    /// The address of the picture above the server's details in TeamSpeak; empty for none.
    #[serde(default)]
    pub banner: String,
}

#[model]
pub struct CreateVoiceKey {
    pub id: String,
    pub group: u32,
}

#[model]
pub struct VoiceKey {
    pub key: String,
}

/// The channels of a running TeamSpeak 3 server, who is in them, its groups and settings. Bans are left out for
/// those who cannot lift them.
#[action(guard = signed_in)]
async fn read_voice(ctx: Ctx, input: VoiceOf) -> Result<VoiceRoom> {
    let server = server_for(&ctx, &input.id, Capability::ServerView).await?;
    let mut room = line(&ctx, &server).await?.room().await?;
    if !current_actor(&ctx)?.can(&server.owner_id, Capability::ServerConsole, Some(&server.id)) {
        room.bans.clear();
    }
    Ok(room)
}

/// Adds a channel or a divider to a TeamSpeak 3 server, or changes one.
#[action(guard = signed_in)]
async fn save_voice_channel(ctx: Ctx, input: SaveVoiceChannel) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    let name = input.name.clone();
    let draft = ChannelDraft {
        name: input.name,
        topic: input.topic,
        limit: input.limit,
        password: input.password,
        music: input.music,
        divider: input.divider,
    };
    let line = line(&ctx, &server).await?;
    match input.channel {
        Some(channel) => line.edit_channel(channel, draft).await?,
        None => line.add_channel(input.parent, draft).await?,
    }
    Ok(saved(&ctx, &server, &name))
}

/// Moves a channel one place up or down among those beside it.
#[action(guard = signed_in)]
async fn move_voice_channel(ctx: Ctx, input: MoveVoiceChannel) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    line(&ctx, &server).await?.move_channel(input.channel, input.step).await?;
    Ok(saved(&ctx, &server, "channels"))
}

/// Deletes a channel with those inside it; the people in them go to the channel people arrive in.
#[action(guard = signed_in)]
async fn delete_voice_channel(ctx: Ctx, input: VoiceChannelRef) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    let line = line(&ctx, &server).await?;
    for deleted in line.delete_channel(input.channel).await? {
        line.forget_picture(deleted, &ctx.state::<Art>().service).await?;
    }
    Ok(saved(&ctx, &server, "channels"))
}

/// Changes the picture of a channel or a divider, which TeamSpeak 5 and newer show in the list.
#[action(guard = signed_in)]
async fn set_voice_picture(ctx: Ctx, input: SetVoicePicture) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    let pick = Pick::one_of(input.preset, input.file, input.reset)?;
    line(&ctx, &server).await?.set_picture(input.channel, pick, &ctx.state::<Art>().service).await?;
    Ok(saved(&ctx, &server, "channels"))
}

/// Changes the icon of a channel, which every TeamSpeak shows.
#[action(guard = signed_in)]
async fn set_voice_icon(ctx: Ctx, input: SetVoiceIcon) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    let icon = input.icon.as_deref().filter(|icon| !icon.is_empty());
    line(&ctx, &server).await?.set_icon(input.channel, icon).await?;
    Ok(saved(&ctx, &server, "channels"))
}

/// Adds a ready set of channels for friends below those there are, and lets everyone open rooms of their own.
#[action(guard = signed_in)]
async fn add_voice_layout(ctx: Ctx, input: AddVoiceLayout) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    // It changes what a group may do, like the settings.
    server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    line(&ctx, &server).await?.add_layout(input.language).await?;
    Ok(saved(&ctx, &server, "channels"))
}

/// Moves, messages, kicks or bans a person on a TeamSpeak 3 server, or changes their groups, which needs the
/// server's settings.
#[action(guard = signed_in)]
async fn manage_voice_person(ctx: Ctx, input: ManageVoicePerson) -> Result<Notice> {
    let group = || input.group.ok_or_else(|| Error::validation([("group", "Choose a group")]));
    let (needs, change) = match input.action {
        VoicePersonAction::Move => {
            let channel = input.channel.ok_or_else(|| Error::validation([("channel", "Choose a channel")]))?;
            (Capability::ServerConsole, PersonChange::Move { channel })
        }
        VoicePersonAction::Message => (Capability::ServerConsole, PersonChange::Message { text: input.text }),
        VoicePersonAction::Kick => (Capability::ServerConsole, PersonChange::Kick { reason: input.text }),
        VoicePersonAction::Ban => {
            (Capability::ServerConsole, PersonChange::Ban { reason: input.text, minutes: input.minutes })
        }
        VoicePersonAction::Join => (Capability::ServerSettings, PersonChange::Group { group: group()?, member: true }),
        VoicePersonAction::Leave => {
            (Capability::ServerSettings, PersonChange::Group { group: group()?, member: false })
        }
    };
    let server = server_for(&ctx, &input.id, needs).await?;
    line(&ctx, &server).await?.change_person(input.person, input.who, change).await?;
    Ok(saved(&ctx, &server, &input.name))
}

/// Lets a banned person back in.
#[action(guard = signed_in)]
async fn lift_voice_ban(ctx: Ctx, input: VoiceBanRef) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    line(&ctx, &server).await?.lift_ban(input.ban).await?;
    Ok(saved(&ctx, &server, "bans"))
}

/// Changes the name, welcome, password and banner of a TeamSpeak 3 server.
#[action(guard = signed_in)]
async fn save_voice_settings(ctx: Ctx, input: SaveVoiceSettings) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let draft =
        SettingsDraft { name: input.name, welcome: input.welcome, password: input.password, banner: input.banner };
    line(&ctx, &server).await?.save_settings(draft).await?;
    Ok(saved(&ctx, &server, "TeamSpeak"))
}

/// Makes a privilege key, which puts the first person to use it into a group, such as the admins.
#[action(guard = signed_in)]
async fn create_voice_key(ctx: Ctx, input: CreateVoiceKey) -> Result<VoiceKey> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let key = line(&ctx, &server).await?.create_key(input.group).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "privilege key");
    Ok(VoiceKey { key })
}

/// The way to the server; other games have no voice.
async fn line<'a>(ctx: &'a Ctx, server: &'a Server) -> Result<Line<'a>> {
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    let egg = egg.filter(is_voice).ok_or_else(Error::not_found)?;
    ctx.state::<Voice>().service.open(server, &egg, &ctx.state::<Machines>().service)
}

fn saved(ctx: &Ctx, server: &Server, what: &str) -> Notice {
    audit(ctx, server, ConsoleEvent::Settings, what);
    Notice { message: "Saved.".into() }
}
