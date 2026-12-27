//! What the Notifications page shows. A channel's token or webhook never leaves the server again.

use voltrs::prelude::*;

use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, full_access, signed_in};
use crate::notifications::Notifications;
use crate::notifications::domain::{Channel, ChannelKind, EventChoice, EventKind, Refusal};

#[model]
struct NotificationsPage {
    viewer: User,
    channels: Vec<ChannelView>,
}

#[model]
pub struct ChannelView {
    pub id: String,
    pub kind: ChannelKind,
    pub name: String,
    pub enabled: bool,
    /// `en` or `ru`.
    pub language: String,
    /// The chat it writes to, when Telegram names one.
    pub place: String,
    /// The Telegram bot's username.
    pub bot: String,
    /// Set while the bot does not know where to write.
    pub setup: Option<ChatSetup>,
    /// Why the service takes nothing more for it.
    pub refused: Option<Refusal>,
    pub events: Vec<EventChoice>,
}

/// Links that tell the bot where to write.
#[model]
pub struct ChatSetup {
    /// Opens the bot, whose Start button makes the private chat.
    pub start_link: String,
    /// Asks which group to add the bot to.
    pub group_link: String,
}

impl From<Channel> for ChannelView {
    fn from(channel: Channel) -> Self {
        let setup = channel.waiting().then(|| {
            let (bot, code) = (&channel.bot, channel.start_code());
            ChatSetup {
                start_link: format!("https://t.me/{bot}?start={code}"),
                group_link: format!("https://t.me/{bot}?startgroup={code}"),
            }
        });
        let events = EventKind::ALL.into_iter().map(|kind| EventChoice { kind, on: channel.wants(kind) }).collect();
        Self {
            id: channel.id,
            kind: channel.kind,
            name: channel.preferences.name,
            enabled: channel.preferences.enabled,
            language: channel.preferences.language.code().into(),
            place: channel.place,
            bot: channel.bot,
            setup,
            refused: channel.refused,
            events,
        }
    }
}

#[loader("/notifications", guard = signed_in, guard = full_access)]
async fn notifications(ctx: Ctx) -> Result<NotificationsPage> {
    let viewer = current_user(&ctx)?;
    let channels = ctx.state::<Notifications>().service.list(&viewer.id).await?;
    Ok(NotificationsPage { viewer, channels: channels.into_iter().map(ChannelView::from).collect() })
}
