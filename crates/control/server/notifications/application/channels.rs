//! An account's channels: connecting, changing, testing and removing them.

use voltrs::{Error, Result};

use super::NotificationService;
use crate::app::now;
use crate::mail::Lang;
use crate::notifications::domain::{Channel, ChannelKind, Failure, Message, Preferences, Refusal};
use crate::notifications::infrastructure::{Discord, Telegram};

const MAX_CHANNELS: usize = 10;
const MAX_NAME: usize = 60;

impl NotificationService {
    pub async fn list(&self, owner_id: &str) -> Result<Vec<Channel>> {
        self.channels.list(owner_id).await
    }

    /// The channel if it is `owner_id`'s; anyone else learns nothing about it.
    pub async fn own(&self, owner_id: &str, id: &str) -> Result<Channel> {
        let channel = self.channels.get(id).await?;
        channel.filter(|channel| channel.owner_id == owner_id).ok_or_else(Error::not_found)
    }

    /// Connects a Telegram bot. It writes nowhere until its chat is found, see `chat.rs`.
    pub async fn add_telegram(&self, owner_id: &str, token: &str, language: Lang) -> Result<Channel> {
        let token = token.trim();
        if !Telegram::plausible(token) {
            return Err(invalid("token", "Paste the whole token @BotFather sent you, such as 123456789:AAE…"));
        }
        self.has_room(owner_id).await?;
        let bot = self.telegram.bot(token).await.map_err(|failure| telling(ChannelKind::Telegram, &failure))?;
        let bot = bot.ok_or_else(|| invalid("token", "Telegram does not know this token. Copy it again."))?;
        let mut channel = self.draft(owner_id, ChannelKind::Telegram, &bot.name, language, token)?;
        channel.bot = bot.username;
        self.channels.insert(&channel).await?;
        Ok(channel)
    }

    /// Connects a Discord webhook, once a first message got through.
    pub async fn add_discord(&self, owner_id: &str, url: &str, language: Lang) -> Result<Channel> {
        let webhook = Discord::webhook(url).ok_or_else(|| {
            invalid("url", "Paste the webhook URL Discord shows, such as https://discord.com/api/webhooks/…")
        })?;
        self.has_room(owner_id).await?;
        let refused = |failure: Failure| match failure {
            Failure::Refused(_) => invalid("url", "Discord does not know this webhook. Copy its URL again."),
            failure => telling(ChannelKind::Discord, &failure),
        };
        let name = self.discord.name(&webhook).await.map_err(refused)?;
        let channel = self.draft(owner_id, ChannelKind::Discord, &name, language, &webhook)?;
        self.send(&channel, &Message::test(language)).await?.map_err(refused)?;
        self.channels.insert(&channel).await?;
        Ok(channel)
    }

    pub async fn save(&self, owner_id: &str, id: &str, preferences: Preferences) -> Result<()> {
        self.own(owner_id, id).await?;
        let name = preferences.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(invalid("name", &format!("Use 1 to {MAX_NAME} characters.")));
        }
        self.channels.set_preferences(id, &Preferences { name, ..preferences }).await
    }

    /// Sends a message now and says how it went. It also revives a channel that was refused.
    pub async fn test(&self, owner_id: &str, id: &str) -> Result<()> {
        let mut channel = self.own(owner_id, id).await?;
        if channel.waiting() {
            return Err(Error::bad_request("Choose where the bot writes first."));
        }
        self.greet(&mut channel).await
    }

    /// Sends the test message, and follows a Telegram group that got a new id.
    pub(super) async fn greet(&self, channel: &mut Channel) -> Result<()> {
        let message = Message::test(channel.preferences.language);
        let mut sent = self.send(channel, &message).await?;
        if let Err(Failure::Moved(chat)) = &sent {
            channel.chat = chat.clone();
            sent = self.send(channel, &message).await?;
        }
        sent.map_err(|failure| telling(channel.kind, &failure))
    }

    pub async fn remove(&self, owner_id: &str, id: &str) -> Result<()> {
        self.own(owner_id, id).await?;
        self.drop_lane(id);
        self.channels.delete(id).await
    }

    /// Drops the channels of a deleted account.
    pub async fn forget_owner(&self, owner_id: &str) -> Result<()> {
        self.channels.delete_owner(owner_id).await
    }

    async fn has_room(&self, owner_id: &str) -> Result<()> {
        if self.channels.list(owner_id).await?.len() >= MAX_CHANNELS {
            return Err(Error::bad_request(format!("An account has up to {MAX_CHANNELS} channels. Delete one first.")));
        }
        Ok(())
    }

    fn draft(&self, owner_id: &str, kind: ChannelKind, name: &str, language: Lang, secret: &str) -> Result<Channel> {
        let name: String = name.trim().chars().take(MAX_NAME).collect();
        let fallback = match kind {
            ChannelKind::Telegram => "Telegram",
            ChannelKind::Discord => "Discord",
        };
        let name = if name.is_empty() { fallback.to_owned() } else { name };
        Ok(Channel {
            // Random as a whole: it is also the start code that proves whose chat it is.
            id: uuid::Uuid::new_v4().to_string(),
            owner_id: owner_id.to_owned(),
            kind,
            preferences: Preferences { name, enabled: true, language, choices: Default::default() },
            sealed_secret: self.sealer()?.seal(secret)?,
            bot: String::new(),
            chat: String::new(),
            place: String::new(),
            refused: None,
            created_at: now(),
        })
    }
}

/// A failure in words the owner can act on.
pub(super) fn telling(kind: ChannelKind, failure: &Failure) -> Error {
    let service = match kind {
        ChannelKind::Telegram => "Telegram",
        ChannelKind::Discord => "Discord",
    };
    Error::bad_request(match failure {
        Failure::Refused(Refusal::BotBlocked) => {
            "The bot may not write there. Unblock it or add it to the group again, then test again.".to_owned()
        }
        Failure::Refused(Refusal::ChatGone) => {
            "The chat is gone. Delete this channel and connect the bot again.".to_owned()
        }
        Failure::Refused(Refusal::BadToken) => {
            "Telegram does not accept the bot's token any more. Delete this channel and add it with the new token."
                .to_owned()
        }
        Failure::Refused(Refusal::WebhookGone) => {
            "The webhook was deleted in Discord. Delete this channel and add a new one.".to_owned()
        }
        Failure::Later(wait) => {
            format!("{service} asks to wait {} seconds. Try again then.", wait.as_secs().max(1))
        }
        Failure::Moved(_) | Failure::Unreachable => format!("{service} does not answer. Try again in a minute."),
        Failure::Rejected(status) => format!("{service} did not take the message (error {status})."),
    })
}

pub(super) fn invalid(field: &str, message: &str) -> Error {
    Error::validation([(field, message.to_owned())])
}
