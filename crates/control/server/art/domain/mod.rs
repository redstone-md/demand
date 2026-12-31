//! Pictures of servers and eggs: the choice made for one, and what a page shows after a server's own choice,
//! its egg's and the game's Steam artwork are laid over each other.

mod games;
#[cfg(test)]
mod tests;
mod view;

use async_trait::async_trait;
use bytes::Bytes;
use voltrs::prelude::*;

pub use games::{Asset, Game, SteamAsset, better_name, game, game_named, games};
pub use view::{ArtView, Subject};

/// The pictures an owner can change. The cover always comes from the game.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ArtSlot {
    Banner,
    Icon,
}

impl ArtSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Banner => "banner",
            Self::Icon => "icon",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Banner, Self::Icon].into_iter().find(|slot| slot.as_str() == value)
    }
}

/// What a picture belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtScope {
    Server,
    Egg,
    /// A channel of a voice server, as `<server id>/<channel>`.
    Voice,
    /// The players' launcher: the place itself, or a post in it.
    Launcher,
}

impl ArtScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Server => "server",
            Self::Egg => "egg",
            Self::Voice => "voice",
            Self::Launcher => "launcher",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Server, Self::Egg, Self::Voice, Self::Launcher].into_iter().find(|scope| scope.as_str() == value)
    }
}

/// What someone picked instead of the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtSource {
    /// A design the UI draws, by its id.
    Preset(String),
    /// An uploaded picture, by the id in its URL.
    Image(String),
}

/// One stored choice, without the bytes of its picture.
#[derive(Clone, Debug)]
pub struct ArtChoice {
    pub scope: ArtScope,
    /// The server's or the egg's id.
    pub subject_id: String,
    pub slot: ArtSlot,
    pub source: ArtSource,
}

/// A picture as uploaded, with the type its first bytes show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub content_type: &'static str,
    pub bytes: Bytes,
}

/// The choices and the uploaded pictures.
#[async_trait]
pub trait ArtRepository: Send + Sync {
    /// Stores a choice in place of the slot's previous one, whose picture goes with it.
    async fn save(&self, choice: &ArtChoice, picture: Option<Picture>) -> Result<()>;
    /// Every choice of these servers and eggs, without the pictures.
    async fn of(&self, servers: &[&str], eggs: &[&str]) -> Result<Vec<ArtChoice>>;
    async fn picture(&self, id: &str) -> Result<Option<Picture>>;
    /// Drops the choice of `slot`, or of every slot, with the pictures; without a slot, a server's channels lose
    /// theirs too.
    async fn remove(&self, scope: ArtScope, subject_id: &str, slot: Option<ArtSlot>) -> Result<()>;
}
