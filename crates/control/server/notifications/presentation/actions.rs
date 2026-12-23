//! Connecting, changing, testing and removing the viewer's channels.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::mail::Lang;
use crate::notifications::Notifications;
use crate::notifications::application::Search;
use crate::notifications::domain::{EventChoice, Preferences};

const PAGE: &str = "/notifications";

#[model]
pub struct AddTelegram {
    /// The bot token from @BotFather.
    pub token: String,
}

#[model]
pub struct AddDiscord {
    /// A channel's webhook URL.
    pub url: String,
}

#[model]
pub struct ChannelId {
    pub id: String,
}

/// A chat to choose from.
#[model]
pub struct ChatView {
    pub id: String,
    pub title: String,
}

#[model]
pub struct ChatSearch {
    /// The bot knows where to write; there is nothing to choose.
    pub connected: bool,
    pub chats: Vec<ChatView>,
}

#[model]
pub struct ChooseChat {
    pub id: String,
    pub chat: String,
}

#[model]
pub struct SaveChannel {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// `en` or `ru`.
    pub language: String,
    pub events: Vec<EventChoice>,
}

/// The new channel is made in the language of the page.
#[action(guard = signed_in)]
async fn add_telegram_channel(ctx: Ctx, input: AddTelegram) -> Result<ChannelId> {
    let (owner, language) = (current_user(&ctx)?, Lang::from_locale(ctx.locale()));
    let channel = ctx.state::<Notifications>().service.add_telegram(&owner.id, &input.token, language).await?;
    ctx.revalidate_path(PAGE);
    Ok(ChannelId { id: channel.id })
}

#[action(guard = signed_in)]
async fn add_discord_channel(ctx: Ctx, input: AddDiscord) -> Result<ChannelId> {
    let (owner, language) = (current_user(&ctx)?, Lang::from_locale(ctx.locale()));
    let channel = ctx.state::<Notifications>().service.add_discord(&owner.id, &input.url, language).await?;
    ctx.revalidate_path(PAGE);
    Ok(ChannelId { id: channel.id })
}

/// Looks once for the chat a new Telegram bot writes to; the page asks again while it waits.
#[action(guard = signed_in)]
async fn find_telegram_chat(ctx: Ctx, input: ChannelId) -> Result<ChatSearch> {
    let owner = current_user(&ctx)?;
    Ok(match ctx.state::<Notifications>().service.find_chat(&owner.id, &input.id).await? {
        Search::Connected => ChatSearch { connected: true, chats: Vec::new() },
        Search::Offered(chats) => {
            let chats = chats.into_iter().map(|chat| ChatView { id: chat.id, title: chat.title }).collect();
            ChatSearch { connected: false, chats }
        }
    })
}

#[action(guard = signed_in)]
async fn choose_telegram_chat(ctx: Ctx, input: ChooseChat) -> Result<()> {
    let owner = current_user(&ctx)?;
    ctx.state::<Notifications>().service.choose_chat(&owner.id, &input.id, &input.chat).await?;
    ctx.revalidate_path(PAGE);
    Ok(())
}

#[action(guard = signed_in)]
async fn save_notification_channel(ctx: Ctx, input: SaveChannel) -> Result<()> {
    let owner = current_user(&ctx)?;
    let preferences = Preferences {
        name: input.name,
        enabled: input.enabled,
        language: Lang::from_locale(&input.language),
        choices: input.events.iter().map(|choice| (choice.kind.code().to_owned(), choice.on)).collect(),
    };
    ctx.state::<Notifications>().service.save(&owner.id, &input.id, preferences).await?;
    ctx.revalidate_path(PAGE);
    Ok(())
}

#[action(guard = signed_in)]
async fn test_notification_channel(ctx: Ctx, input: ChannelId) -> Result<Notice> {
    let sent = ctx.state::<Notifications>().service.test(&current_user(&ctx)?.id, &input.id).await;
    // Either way the channel may be marked differently now.
    ctx.revalidate_path(PAGE);
    sent.map(|()| Notice { message: "Sent. Check that it arrived.".into() })
}

#[action(guard = signed_in)]
async fn delete_notification_channel(ctx: Ctx, input: ChannelId) -> Result<()> {
    ctx.state::<Notifications>().service.remove(&current_user(&ctx)?.id, &input.id).await?;
    ctx.revalidate_path(PAGE);
    Ok(())
}
