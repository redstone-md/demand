//! What a running Rust server knows about its plugins: which could not be loaded, and what players and admins may
//! do. The framework keeps permissions in memory, so they are read and changed through the console.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::{Instant, sleep};
use voltrs::{Error, Result};

use super::manage::plugin_file;
use crate::machines::application::{LINE_CHARS, MachineService};
use crate::machines::domain::{ConsoleLine, RunPhase};
use crate::plugins::domain::{Software, group_line, load_problems, permission_of, permissions_in};
use crate::servers::application::ServerService;
use crate::servers::domain::Server;

/// The groups Oxide and Carbon always have: every player, and the server's admins.
pub const GROUPS: [&str; 2] = ["default", "admin"];
const PATIENCE: Duration = Duration::from_secs(6);
const PAUSE: Duration = Duration::from_millis(150);
/// Where agents before 0.2.2 cut a line of the console.
const OLD_LINE_CHARS: usize = 1000;
const BUSY: &str = "The game did not answer. It may be busy; try again in a minute.";
const CUT: &str = "The list of permissions is too long for the console. Update the agent of this server's machine.";

/// What is granted to one group.
pub struct Group {
    pub name: &'static str,
    pub permissions: Vec<String>,
}

/// What a change on disk means for the running game.
#[derive(Clone, Copy)]
pub enum Live {
    Load,
    Unload,
    /// After its settings changed.
    Reload,
}

/// The console of one Rust server, used by `actor`.
pub struct Framework<'a> {
    pub servers: &'a ServerService,
    pub machines: &'a MachineService,
    pub server: &'a Server,
    pub software: Software,
    pub actor: &'a str,
}

impl Framework<'_> {
    pub fn is_online(&self) -> bool {
        let machine_id = self.server.machine_id.as_deref();
        let run = machine_id.and_then(|id| self.machines.live().server_run(id, &self.server.id)).flatten();
        run.is_some_and(|run| run.phase == RunPhase::Online)
    }

    /// Why plugins did not load, by class name, as far as the console still shows it.
    /// `titles` has the class name and title of the installed ones.
    pub fn problems(&self, titles: &[(&str, &str)]) -> HashMap<String, String> {
        load_problems(self.printed(None).0.iter().map(String::as_str), titles)
    }

    /// Tells the running game about a change to the plugin in `file`; whether it was there to be told.
    pub async fn apply(&self, file: &str, change: Live) -> Result<bool> {
        if !self.is_online() {
            return Ok(false);
        }
        let name = plugin_file(self.software, file)?;
        let verb = match change {
            Live::Load => "load",
            Live::Unload => "unload",
            Live::Reload => "reload",
        };
        self.send(&format!("{verb} {}", self.software.stem(&name).unwrap_or(&name))).await?;
        Ok(true)
    }

    /// What every group may do.
    pub async fn groups(&self) -> Result<Vec<Group>> {
        let mut groups = Vec::new();
        for name in GROUPS {
            groups.push(Group { name, permissions: self.group(name).await? });
        }
        Ok(groups)
    }

    /// Gives or takes a permission of the plugin in `file`.
    pub async fn permit(&self, file: &str, group: &str, permission: &str, allowed: bool) -> Result<()> {
        let name = plugin_file(self.software, file)?;
        let permission = permission_of(self.software.stem(&name).unwrap_or(&name), permission)
            .ok_or_else(|| Error::bad_request("This is not a permission of the plugin."))?;
        if !GROUPS.contains(&group) {
            return Err(Error::bad_request("Choose a group."));
        }
        let verb = if allowed { "grant" } else { "revoke" };
        // The game may answer the question before it makes the change, so ask twice.
        for _ in 0..2 {
            self.send(&format!("{verb} group {group} {permission}")).await?;
            if self.group(group).await?.contains(&permission) == allowed {
                return Ok(());
            }
        }
        Err(Error::bad_request("The game did not take the change. Check that the plugin is loaded."))
    }

    async fn group(&self, name: &str) -> Result<Vec<String>> {
        for _ in 0..2 {
            if let Some(line) = self.answer(name).await? {
                // A part of the list would show what is granted as not granted.
                let length = line.chars().count();
                if length == OLD_LINE_CHARS || length >= LINE_CHARS {
                    return Err(Error::bad_request(CUT));
                }
                return Ok(permissions_in(&line));
            }
        }
        Err(Error::bad_request(BUSY))
    }

    /// The line with the group's permissions; `None` when the console started over meanwhile: its kept lines may have
    /// an older answer.
    async fn answer(&self, group: &str) -> Result<Option<String>> {
        let after = self.servers.console(self.server, self.machines, None).map(|slice| (slice.session, slice.next));
        self.send(&format!("show group {group}")).await?;
        let deadline = Instant::now() + PATIENCE;
        loop {
            let (lines, reset) = self.printed(after);
            if reset {
                return Ok(None);
            }
            if let Some(line) = group_line(group, lines.iter().map(String::as_str)) {
                return Ok(Some(line.to_owned()));
            }
            if Instant::now() >= deadline {
                return Err(Error::bad_request(BUSY));
            }
            sleep(PAUSE).await;
        }
    }

    async fn send(&self, command: &str) -> Result<()> {
        let command = format!("{}.{command}", self.software.console());
        self.servers.command(self.server, &command, self.actor, self.machines).await
    }

    /// What the game printed after `after`, and whether these are the kept lines instead.
    fn printed(&self, after: Option<(u64, u64)>) -> (Vec<String>, bool) {
        let slice = self.servers.console(self.server, self.machines, after).unwrap_or_default();
        (slice.lines.into_iter().filter(ConsoleLine::is_output).map(|line| line.text).collect(), slice.reset)
    }
}
