//! Where an account gets its notifications.

use std::collections::BTreeMap;

use async_trait::async_trait;
use voltrs::prelude::*;

use super::EventKind;
use crate::mail::Lang;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Telegram,
    Discord,
}

impl ChannelKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Telegram => "telegram",
            Self::Discord => "discord",
        }
    }

    pub fn parse(value: &str) -> Self {
        if value == "discord" { Self::Discord } else { Self::Telegram }
    }
}

/// Why a service refuses a channel for good; nothing is sent there until its owner acts.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// The bot was blocked, or removed from the group.
    BotBlocked,
    ChatGone,
    /// The bot was deleted or its token replaced.
    BadToken,
    /// The webhook was deleted.
    WebhookGone,
}

impl Refusal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BotBlocked => "bot_blocked",
            Self::ChatGone => "chat_gone",
            Self::BadToken => "bad_token",
            Self::WebhookGone => "webhook_gone",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::BotBlocked, Self::ChatGone, Self::BadToken, Self::WebhookGone]
            .into_iter()
            .find(|refusal| refusal.as_str() == value)
    }
}

/// One switch of a channel.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventChoice {
    pub kind: EventKind,
    pub on: bool,
}

/// What the owner sets on a channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub name: String,
    pub enabled: bool,
    pub language: Lang,
    /// Only what was decided, by the event's code: a kind added later follows its default.
    pub choices: BTreeMap<String, bool>,
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub id: String,
    pub owner_id: String,
    pub kind: ChannelKind,
    pub preferences: Preferences,
    /// The bot token or the webhook, sealed.
    pub sealed_secret: String,
    /// The Telegram bot's username.
    pub bot: String,
    /// The Telegram chat it writes to; empty until one is found, and always for Discord.
    pub chat: String,
    /// What people call that place, such as the group's title.
    pub place: String,
    pub refused: Option<Refusal>,
    pub created_at: i64,
}

impl Channel {
    /// Whether it still has to be told where to write.
    pub fn waiting(&self) -> bool {
        self.kind == ChannelKind::Telegram && self.chat.is_empty()
    }

    pub fn active(&self) -> bool {
        self.preferences.enabled && self.refused.is_none() && !self.waiting()
    }

    pub fn wants(&self, kind: EventKind) -> bool {
        self.preferences.choices.get(kind.code()).copied().unwrap_or(kind.on_by_default())
    }

    /// The word that ties a Telegram chat to this channel when its link is followed.
    pub fn start_code(&self) -> String {
        self.id.replace('-', "")
    }
}

#[async_trait]
pub trait ChannelRepository: Send + Sync {
    async fn insert(&self, channel: &Channel) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Channel>>;
    /// An owner's channels, oldest first.
    async fn list(&self, owner_id: &str) -> Result<Vec<Channel>>;
    /// Every account with a channel.
    async fn owners(&self) -> Result<Vec<String>>;
    async fn set_preferences(&self, id: &str, preferences: &Preferences) -> Result<()>;
    async fn set_chat(&self, id: &str, chat: &str, place: &str) -> Result<()>;
    async fn set_refused(&self, id: &str, refused: Option<Refusal>) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
    async fn delete_owner(&self, owner_id: &str) -> Result<()>;
}

/// When each event was last sent, so a restart of the panel does not repeat it.
#[async_trait]
pub trait MarkRepository: Send + Sync {
    /// Unix seconds.
    async fn last(&self, key: &str) -> Result<Option<i64>>;
    async fn mark(&self, key: &str, at: i64) -> Result<()>;
    /// Forgets what was sent before `at`.
    async fn prune(&self, at: i64) -> Result<()>;
}
