//! Finding the chat a Telegram bot writes to. The links of the setup carry the channel's start code; a chat that
//! sent it is the owner's and is taken at once. Any other chat, such as one where Start was pressed without the
//! link, is only offered: anybody can find a bot and write to it.

use voltrs::{Error, Result};

use super::NotificationService;
use super::channels::telling;
use crate::notifications::domain::{Channel, ChannelKind, Failure, Message};
use crate::notifications::infrastructure::{Chat, SearchFailure};

/// Where the search stands.
pub enum Search {
    /// The bot knows where to write.
    Connected,
    /// Chats to choose from; empty while nobody wrote to the bot.
    Offered(Vec<Chat>),
}

impl NotificationService {
    /// Looks once for the channel's chat; the page asks again while it waits.
    pub async fn find_chat(&self, owner_id: &str, id: &str) -> Result<Search> {
        let channel = self.own(owner_id, id).await?;
        if !channel.waiting() {
            return Ok(Search::Connected);
        }
        let chats = self.chats(&channel).await?;
        match chats.iter().rfind(|chat| chat.proven) {
            Some(chat) => self.connect(channel, chat).await.map(|()| Search::Connected),
            None => Ok(Search::Offered(chats)),
        }
    }

    /// Takes the chat the owner chose among those offered.
    pub async fn choose_chat(&self, owner_id: &str, id: &str, chat_id: &str) -> Result<()> {
        let channel = self.own(owner_id, id).await?;
        let chats = self.chats(&channel).await?;
        let chat = chats.iter().find(|chat| chat.id == chat_id);
        let chat = chat.ok_or_else(|| Error::bad_request("This chat is gone. Write to the bot again."))?;
        self.connect(channel, chat).await
    }

    async fn chats(&self, channel: &Channel) -> Result<Vec<Chat>> {
        let token = self.sealer()?.open(&channel.sealed_secret)?;
        self.telegram.chats(&token, &channel.start_code()).await.map_err(|failure| match failure {
            SearchFailure::BadToken => {
                telling(ChannelKind::Telegram, &Failure::Refused(crate::notifications::domain::Refusal::BadToken))
            }
            SearchFailure::Busy => Error::bad_request(
                "Another program uses this bot. Make a new bot for Demand in @BotFather and add it here instead.",
            ),
            SearchFailure::Unreachable => telling(ChannelKind::Telegram, &Failure::Unreachable),
        })
    }

    /// Keeps the chat once a first message got through, so a chat that is kept is one that works.
    async fn connect(&self, mut channel: Channel, chat: &Chat) -> Result<()> {
        channel.chat = chat.id.clone();
        self.send(&channel, &Message::test(channel.preferences.language))
            .await?
            .map_err(|failure| telling(channel.kind, &failure))?;
        self.channels.set_chat(&channel.id, &chat.id, &chat.title).await
    }
}
