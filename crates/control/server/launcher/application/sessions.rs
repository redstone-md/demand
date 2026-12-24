//! Signed-in launchers and games.

use uuid::Uuid;
use voltrs::Result;

use super::LauncherService;
use crate::app::now;
use crate::auth::application::secrets::{digest, random_token};
use crate::launcher::domain::{Player, Token, TokenKind, valid_name};

/// How long a launcher stays signed in, and how long a game may run, in seconds.
const LAUNCHER_TTL: i64 = 180 * 24 * 3600;
const GAME_TTL: i64 = 7 * 24 * 3600;

impl LauncherService {
    /// A new session of the player's launcher.
    pub(super) async fn open(&self, player: &Player) -> Result<String> {
        self.players.seen(&player.id, now()).await?;
        self.token(player, TokenKind::Launcher, "", LAUNCHER_TTL).await
    }

    /// What a game proves itself with; `client_token` is made up when the game names none.
    pub async fn open_game(&self, player: &Player, client_token: Option<String>) -> Result<(String, String)> {
        let client_token = client_token.unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        self.players.seen(&player.id, now()).await?;
        Ok((self.token(player, TokenKind::Game, &client_token, GAME_TTL).await?, client_token))
    }

    async fn token(&self, player: &Player, kind: TokenKind, client_token: &str, ttl: i64) -> Result<String> {
        let token = random_token();
        let stored = Token {
            digest: digest(&token),
            player_id: player.id.clone(),
            kind,
            client_token: client_token.to_owned(),
            expires_at: now() + ttl,
        };
        self.players.add_token(&stored).await?;
        Ok(token)
    }

    /// The player signed in with `token`; `None` when it ended or the player is blocked.
    pub async fn signed_in(&self, token: &str, kind: TokenKind) -> Result<Option<(Player, String)>> {
        let found = self.players.by_token(&digest(token), kind, now()).await?;
        Ok(found.filter(|(player, _)| !player.blocked))
    }

    pub async fn close(&self, token: &str) -> Result<()> {
        self.players.drop_token(&digest(token)).await
    }

    pub async fn close_games(&self, player: &Player) -> Result<()> {
        self.players.drop_games(&player.id).await
    }

    /// The game of `player` is about to enter a server.
    pub fn announce(&self, secret: &str, player: &Player) {
        self.joins.announce(secret, &player.id);
    }

    /// The player who announced `secret` under `name`, for the server that asks.
    pub async fn joined(&self, secret: &str, name: &str) -> Result<Option<Player>> {
        let Some(id) = self.joins.confirm(secret) else { return Ok(None) };
        let player = self.players.player(&id).await?;
        Ok(player.filter(|player| !player.blocked && player.name.eq_ignore_ascii_case(name)))
    }

    pub async fn by_profile(&self, profile_id: &str) -> Result<Option<Player>> {
        self.players.by_profile(&self.owner().await?, profile_id).await
    }

    /// The name with its capitals, whether or not it has an account yet: servers ask before they add someone to a
    /// whitelist, which must work before the invite is used.
    pub async fn spelled(&self, name: &str) -> Result<Option<String>> {
        if !valid_name(name) {
            return Ok(None);
        }
        let known = self.players.by_name(&self.owner().await?, name).await?;
        Ok(Some(known.map_or_else(|| name.to_owned(), |player| player.name)))
    }
}
