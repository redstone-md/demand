//! Accounts of players: made with a code from the owner, used in the launcher only.

use voltrs::{Error, Result, StatusCode};

use super::LauncherService;
use crate::app::now;
use crate::auth::application::secrets::{digest, hash_password, verify_password};
use crate::launcher::domain::{Invite, Player, TokenKind, new_code, profile_id, valid_name};

/// How long a code that sets a new password works, in seconds.
const RESET_TTL: i64 = 24 * 3600;
const DAY: i64 = 24 * 3600;
const MAX_DAYS: u32 = 365;
const MAX_USES: u32 = 100;
const MAX_INVITES: usize = 200;

const BAD_NAME: &str = "Use 3 to 16 letters, digits or underscores.";
const BAD_PASSWORD: &str = "Use 8 to 128 characters for the password.";
const BAD_CODE: &str = "This invite code is wrong, used up or expired. Ask for a new one.";
const TAKEN: &str = "This name is taken.";
const RESERVED: &str = "This name is kept for someone else; it needs the code that was made for it.";
const BAD_RESET: &str = "This code is wrong or expired. Ask for a new one.";
const WRONG: &str = "Wrong name or password.";
const BLOCKED: &str = "The owner of the server has blocked this account.";

/// What the owner asks for when they make a code.
pub struct NewInvite {
    /// The one name it is for.
    pub name: Option<String>,
    pub uses: u32,
    pub days: u32,
}

impl LauncherService {
    /// Makes an account with a code and signs its launcher in.
    pub async fn register(&self, name: &str, password: String, code: &str) -> Result<(Player, String)> {
        let owner_id = self.owner().await?;
        if !valid_name(name) {
            return Err(Error::bad_request(BAD_NAME));
        }
        let hash = checked(password).await?;
        let invite = self.open_invite(code).await?;
        let invite = invite.ok_or_else(|| Error::new(StatusCode::FORBIDDEN, BAD_CODE).public())?;
        let is = |kept: &Option<String>| kept.as_deref().is_some_and(|kept| kept.eq_ignore_ascii_case(name));
        let name = match &invite.name {
            // Spelled as the owner wrote it: the game's id depends on the capitals.
            Some(kept) if is(&invite.name) => kept.clone(),
            Some(_) => return Err(Error::bad_request("This code was made for another name.")),
            None if self.players.invites(&owner_id, now()).await?.iter().any(|other| is(&other.name)) => {
                return Err(conflict(RESERVED));
            }
            None => name.to_owned(),
        };
        let player = Player {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id,
            profile_id: profile_id(&name),
            name,
            password_hash: hash,
            blocked: false,
            reset: None,
            created_at: now(),
            seen_at: None,
        };
        if !self.players.register(&player, &invite.id).await? {
            return Err(conflict(TAKEN));
        }
        let token = self.open(&player).await?;
        Ok((player, token))
    }

    /// The invite with this code, while it still works.
    pub async fn open_invite(&self, code: &str) -> Result<Option<Invite>> {
        let code = code.trim().to_ascii_uppercase();
        let invite = self.players.invite_by_code(&self.owner().await?, &code).await?;
        Ok(invite.filter(|invite| invite.expires_at > now() && invite.uses_left > 0))
    }

    /// The player with this name and password.
    pub async fn verify(&self, name: &str, password: String) -> Result<Player> {
        let player = self.players.by_name(&self.owner().await?, name).await?;
        let hash = match &player {
            Some(player) => player.password_hash.clone(),
            // Spends as long on a name nobody has, so the answer's time does not tell which names exist.
            None => self.nobody.get_or_try_init(|| hash_password("nobody".into())).await?.clone(),
        };
        let right = verify_password(password, hash).await?;
        let player = player.filter(|_| right);
        let player = player.ok_or_else(|| Error::new(StatusCode::UNAUTHORIZED, WRONG).public())?;
        if player.blocked {
            return Err(Error::new(StatusCode::FORBIDDEN, BLOCKED).public());
        }
        Ok(player)
    }

    pub async fn sign_in(&self, name: &str, password: String) -> Result<(Player, String)> {
        let player = self.verify(name, password).await?;
        let token = self.open(&player).await?;
        Ok((player, token))
    }

    /// Changes the password; every session but the one of `token` ends.
    pub async fn change_password(&self, token: &str, current: String, new: String) -> Result<()> {
        let unknown = || Error::new(StatusCode::UNAUTHORIZED, WRONG).public();
        let (player, _) = self.signed_in(token, TokenKind::Launcher).await?.ok_or_else(unknown)?;
        let player = self.verify(&player.name, current).await?;
        self.set_password(player, new, Some(&digest(token))).await
    }

    /// Sets a new password with a code the owner gave out.
    pub async fn reset(&self, name: &str, code: &str, password: String) -> Result<()> {
        let player = self.players.by_name(&self.owner().await?, name).await?;
        let code = digest(&code.trim().to_ascii_uppercase());
        let player =
            player.filter(|player| player.reset.as_ref().is_some_and(|(hash, until)| *hash == code && *until > now()));
        let player = player.ok_or_else(|| Error::new(StatusCode::FORBIDDEN, BAD_RESET).public())?;
        self.set_password(player, password, None).await
    }

    /// Every session but `kept` ends.
    async fn set_password(&self, player: Player, password: String, kept: Option<&str>) -> Result<()> {
        let password_hash = checked(password).await?;
        self.players.drop_tokens(&player.id, kept).await?;
        self.players.save(&Player { password_hash, reset: None, ..player }).await
    }

    pub async fn players(&self) -> Result<Vec<Player>> {
        self.players.players(&self.owner().await?).await
    }

    pub async fn invites(&self) -> Result<Vec<Invite>> {
        self.players.invites(&self.owner().await?, now()).await
    }

    pub async fn invite(&self, new: NewInvite) -> Result<Invite> {
        let owner_id = self.owner().await?;
        let name = new.name.map(|name| name.trim().to_owned()).filter(|name| !name.is_empty());
        let days = new.days.clamp(1, MAX_DAYS);
        let others = self.players.invites(&owner_id, now()).await?;
        if others.len() >= MAX_INVITES {
            return Err(Error::bad_request("There are too many open invites. Delete some first."));
        }
        if let Some(name) = &name {
            if !valid_name(name) {
                return Err(Error::validation([("name", BAD_NAME)]));
            }
            if self.players.by_name(&owner_id, name).await?.is_some() {
                return Err(Error::validation([("name", TAKEN)]));
            }
            if others.iter().any(|other| other.name.as_deref().is_some_and(|kept| kept.eq_ignore_ascii_case(name))) {
                return Err(Error::validation([("name", "There is already a code for this name.")]));
            }
        }
        let invite = Invite {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id,
            code: new_code(),
            uses_left: if name.is_some() { 1 } else { new.uses.clamp(1, MAX_USES) },
            name,
            created_at: now(),
            expires_at: now() + i64::from(days) * DAY,
        };
        self.players.add_invite(&invite).await?;
        Ok(invite)
    }

    pub async fn revoke_invite(&self, id: &str) -> Result<()> {
        self.players.delete_invite(&self.owner().await?, id).await
    }

    /// One of this address's players.
    pub(super) async fn mine(&self, id: &str) -> Result<Player> {
        let owner = self.owner().await?;
        self.players.player(id).await?.filter(|player| player.owner_id == owner).ok_or_else(Error::not_found)
    }

    /// A code the player sets a new password with; the old password works until then.
    pub async fn reset_code(&self, id: &str) -> Result<(Player, String)> {
        let player = self.mine(id).await?;
        let code = new_code();
        let player = Player { reset: Some((digest(&code), now() + RESET_TTL)), ..player };
        self.players.save(&player).await?;
        Ok((player, code))
    }

    pub async fn block(&self, id: &str, blocked: bool) -> Result<Player> {
        let player = Player { blocked, ..self.mine(id).await? };
        self.players.save(&player).await?;
        if blocked {
            self.players.drop_tokens(&player.id, None).await?;
        }
        Ok(player)
    }

    /// Deletes the account; whoever takes the name next gets its things on the servers.
    pub async fn remove(&self, id: &str) -> Result<Player> {
        let player = self.mine(id).await?;
        self.textures.take_off(&player.id, None).await?;
        self.players.delete(&player.id).await?;
        Ok(player)
    }
}

async fn checked(password: String) -> Result<String> {
    if !(8..=128).contains(&password.chars().count()) {
        return Err(Error::bad_request(BAD_PASSWORD));
    }
    hash_password(password).await
}

fn conflict(text: &'static str) -> Error {
    Error::new(StatusCode::CONFLICT, text).public()
}
