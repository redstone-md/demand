//! Players of the launcher: accounts apart from the panel's, with a game name and a password.

use async_trait::async_trait;
use md5::{Digest, Md5};
use uuid::Uuid;
use voltrs::Result;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: String,
    /// The panel's account whose servers the player may join.
    pub owner_id: String,
    /// The name in the game, with its capitals.
    pub name: String,
    /// The game's id of the player, 32 hex digits.
    pub profile_id: String,
    pub password_hash: String,
    /// Blocked players keep their name but can neither sign in nor join.
    pub blocked: bool,
    /// Digest of a code the owner gave out that sets a new password, and when it ends.
    pub reset: Option<(String, i64)>,
    /// Unix seconds.
    pub created_at: i64,
    pub seen_at: Option<i64>,
}

/// A code that lets someone make an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    pub id: String,
    pub owner_id: String,
    /// Kept readable, so the owner can copy it again; all it gives is a player's account.
    pub code: String,
    /// The one name it is for, which nobody can take without it.
    pub name: Option<String>,
    /// Accounts it can still make.
    pub uses_left: u32,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// The launcher's own session.
    Launcher,
    /// What a running game proves itself with.
    Game,
}

impl TokenKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Launcher => "launcher",
            Self::Game => "game",
        }
    }
}

/// A signed-in launcher or game; only the token's digest is kept.
#[derive(Clone, Debug)]
pub struct Token {
    pub digest: String,
    pub player_id: String,
    pub kind: TokenKind,
    /// What the game names its side of the session.
    pub client_token: String,
    pub expires_at: i64,
}

#[async_trait]
pub trait PlayerRepository: Send + Sync {
    /// Creates the account and uses `invite` up by one; `false` when the invite has no use left or the name is taken.
    async fn register(&self, player: &Player, invite_id: &str) -> Result<bool>;
    async fn player(&self, id: &str) -> Result<Option<Player>>;
    async fn by_name(&self, owner_id: &str, name: &str) -> Result<Option<Player>>;
    async fn by_profile(&self, owner_id: &str, profile_id: &str) -> Result<Option<Player>>;
    /// Every player of `owner_id`, by name.
    async fn players(&self, owner_id: &str) -> Result<Vec<Player>>;
    /// Stores the password, the block and the reset code.
    async fn save(&self, player: &Player) -> Result<()>;
    async fn seen(&self, id: &str, at: i64) -> Result<()>;
    /// Deletes the player with every session.
    async fn delete(&self, id: &str) -> Result<()>;

    async fn invite_by_code(&self, owner_id: &str, code: &str) -> Result<Option<Invite>>;
    /// Invites that still work at `now`, newest first; others are deleted.
    async fn invites(&self, owner_id: &str, now: i64) -> Result<Vec<Invite>>;
    async fn add_invite(&self, invite: &Invite) -> Result<()>;
    async fn delete_invite(&self, owner_id: &str, id: &str) -> Result<()>;

    async fn add_token(&self, token: &Token) -> Result<()>;
    /// The player behind a token that works at `now`, and the game's name of the session.
    async fn by_token(&self, digest: &str, kind: TokenKind, now: i64) -> Result<Option<(Player, String)>>;
    async fn drop_token(&self, digest: &str) -> Result<()>;
    /// Ends every session of a player but the one with the digest `kept`.
    async fn drop_tokens(&self, player_id: &str, kept: Option<&str>) -> Result<()>;
    async fn drop_games(&self, player_id: &str) -> Result<()>;
}

/// A name the game accepts.
pub fn valid_name(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// The id a server without Mojang's check gives `name`, so players keep what they had on such a server.
pub fn profile_id(name: &str) -> String {
    let digest: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}")).into();
    uuid::Builder::from_md5_bytes(digest).into_uuid().simple().to_string()
}

/// A code people can read out: 12 letters and digits without look-alikes, in groups of four.
pub fn new_code() -> String {
    const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let random = Uuid::new_v4().into_bytes();
    // Bytes 6 and 8 of a random UUID hold its version and variant.
    let bytes = random.iter().enumerate().filter(|(at, _)| *at != 6 && *at != 8).map(|(_, byte)| byte);
    let letters: Vec<u8> = bytes.take(12).map(|byte| LETTERS[usize::from(byte % 32)]).collect();
    letters.chunks(4).map(String::from_utf8_lossy).collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_has_the_id_an_offline_server_gave_them() {
        // What Java makes of `UUID.nameUUIDFromBytes("OfflinePlayer:Notch")`.
        assert_eq!(profile_id("Notch"), "b50ad385829d3141a2167e7d7539ba7f");
        assert_ne!(profile_id("notch"), profile_id("Notch"));
    }

    #[test]
    fn codes_are_readable_and_names_are_the_games() {
        let code = new_code();
        assert_eq!((code.len(), code.matches('-').count()), (14, 2));
        assert!(valid_name("w_zrd") && !valid_name("no") && !valid_name("имя") && !valid_name("a b c"));
    }
}
