//! Reads the player lists of a Minecraft Java server and changes them: through its console while it runs,
//! since the game keeps them in memory and overwrites the files, and in the files while it is stopped.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use demand_protocol::v1::FileKind;
use voltrs::{Error, Result};

use super::lists::{ListDocument, ListEntry, PlayerList, ban_reason, player_name};
use crate::machines::application::MachineService;
use crate::machines::domain::RunPhase;
use crate::servers::application::properties::{PROPERTIES_FILE, PropertiesDocument};
use crate::servers::application::{MAX_TEXT, ServerService};
use crate::servers::domain::Server;

/// How often, and how many times, a list is read again to see a command's effect. The game asks Mojang for
/// the id of a player it has not met, which takes a moment.
const CHECK_EVERY: Duration = Duration::from_millis(400);
const CHECKS: usize = 15;

/// One change of player lists runs per server at a time: the files are read, changed and written back.
#[derive(Default)]
pub struct PlayerQueues(Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>);

impl PlayerQueues {
    fn of(&self, server_id: &str) -> Arc<tokio::sync::Mutex<()>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).entry(server_id.to_owned()).or_default().clone()
    }
}

/// The lists as the machine has them now.
pub struct PlayerLists {
    pub whitelist: Vec<ListEntry>,
    pub operators: Vec<ListEntry>,
    pub bans: Vec<ListEntry>,
    /// Whether the server lets in only whitelisted players; `None` before it wrote `server.properties`.
    pub whitelist_on: Option<bool>,
}

/// What to do with a player.
pub enum PlayerChange {
    Add { list: PlayerList, reason: String },
    Remove { list: PlayerList },
    Kick,
}

impl ServerService {
    pub async fn player_lists(&self, server: &Server, machines: &MachineService) -> Result<PlayerLists> {
        let root = self.list_files(server, machines, "").await?;
        let there = |file: &str| root.entries.iter().any(|entry| entry.name == file && entry.kind() == FileKind::File);
        let read = async |list: PlayerList| match there(list.file()) {
            true => Ok(self.player_list(server, machines, list).await?.entries()),
            false => Ok::<_, Error>(Vec::new()),
        };
        let whitelist_on = match there(PROPERTIES_FILE) {
            true => {
                let bytes = self.read_bytes(server, machines, PROPERTIES_FILE).await?;
                let entries = PropertiesDocument::parse(&String::from_utf8_lossy(&bytes)).entries();
                Some(entries.iter().any(|(key, value)| key == "white-list" && value.trim() == "true"))
            }
            false => None,
        };
        Ok(PlayerLists {
            whitelist: read(PlayerList::Whitelist).await?,
            operators: read(PlayerList::Operators).await?,
            bans: read(PlayerList::Bans).await?,
            whitelist_on,
        })
    }

    /// Applies `change` to player `name` of a running server by typing the game's own command as `actor`,
    /// then waits for the list to show it: the console answers only in words.
    pub async fn command_player(
        &self,
        server: &Server,
        machines: &MachineService,
        name: &str,
        change: PlayerChange,
        actor: &str,
    ) -> Result<()> {
        let name = player_name(name)?;
        let queue = self.player_queues.of(&server.id);
        let _turn = queue.lock().await;
        let (list, command) = match change {
            PlayerChange::Kick => return self.command(server, &format!("kick {name}"), actor, machines).await,
            PlayerChange::Add { list, reason } => {
                let reason = if list == PlayerList::Bans { ban_reason(&reason)? } else { String::new() };
                (list, format!("{} {name} {reason}", list.command(true)))
            }
            PlayerChange::Remove { list } => return self.command_removal(server, machines, &name, list, actor).await,
        };
        self.command(server, &command, actor, machines).await?;
        if self.settles(server, machines, list, |now| now.count(&name) > 0).await {
            return Ok(());
        }
        Err(unchanged(list))
    }

    /// The game's command removes the id the name has now. An id from before the server changed its online mode
    /// stays, so what is left goes from the file: the game reads the whitelist again at once, the other lists at
    /// its next start. Until then it may write such an id back, but nobody can join with it.
    ///
    /// Without a change by the game itself only the whitelist goes on, since its reload brings the game in line.
    async fn command_removal(
        &self,
        server: &Server,
        machines: &MachineService,
        name: &str,
        list: PlayerList,
        actor: &str,
    ) -> Result<()> {
        let before = self.player_list(server, machines, list).await?.count(name);
        self.command(server, &format!("{} {name}", list.command(false)), actor, machines).await?;
        let done = self.settles(server, machines, list, |now| now.count(name) == 0 || now.count(name) < before).await;
        if !done && list != PlayerList::Whitelist {
            return Err(unchanged(list));
        }
        let mut document = self.player_list(server, machines, list).await?;
        if document.remove(name) {
            self.write_file(server, machines, list.file(), document.text()?, MAX_TEXT).await?;
            if list == PlayerList::Whitelist {
                self.command(server, "whitelist reload", actor, machines).await?;
            }
        }
        Ok(())
    }

    /// Reads a list until `done` or for a few seconds; whether it got there.
    async fn settles(
        &self,
        server: &Server,
        machines: &MachineService,
        list: PlayerList,
        done: impl Fn(&ListDocument) -> bool,
    ) -> bool {
        for _ in 0..CHECKS {
            tokio::time::sleep(CHECK_EVERY).await;
            // A read can meet the file half written; the next one settles it.
            if self.player_list(server, machines, list).await.is_ok_and(|now| done(&now)) {
                return true;
            }
        }
        false
    }

    /// Takes `name` off a stopped server's list. Adding needs the player's id, which only the running game
    /// looks up.
    pub async fn unlist_player(
        &self,
        server: &Server,
        machines: &MachineService,
        name: &str,
        list: PlayerList,
    ) -> Result<()> {
        let stopped = self
            .run(server, machines)
            .await?
            .is_some_and(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed));
        if !stopped {
            return Err(Error::bad_request("The server is starting or stopping. Try again when that ends."));
        }
        let queue = self.player_queues.of(&server.id);
        let _turn = queue.lock().await;
        let mut document = self.player_list(server, machines, list).await?;
        if !document.remove(name) {
            return Err(Error::bad_request(format!("This player is no longer in {}.", list.file())));
        }
        self.write_file(server, machines, list.file(), document.text()?, MAX_TEXT).await
    }

    async fn player_list(&self, server: &Server, machines: &MachineService, list: PlayerList) -> Result<ListDocument> {
        let bytes = self.read_bytes(server, machines, list.file()).await?;
        ListDocument::parse(list.file(), &bytes)
    }
}

fn unchanged(list: PlayerList) -> Error {
    Error::bad_request(format!(
        "The command was sent, but {} did not change. The console shows what the game answered.",
        list.file()
    ))
}
