//! What a running Rust server knows about its plugins: which could not be loaded, and what players and admins may
//! do. The framework keeps permissions in memory, so they are read and changed through the console.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::{Instant, sleep};
use voltrs::{Error, Result};

use super::manage::plugin_file;
use crate::machines::application::MachineService;
use crate::machines::domain::{ConsoleLine, RunPhase};
use crate::plugins::domain::{Software, group_permissions, load_problems, permission_of};
use crate::servers::application::ServerService;
use crate::servers::domain::Server;

/// The groups Oxide and Carbon always have: every player, and the server's admins.
pub const GROUPS: [&str; 2] = ["default", "admin"];
const PATIENCE: Duration = Duration::from_secs(6);
const PAUSE: Duration = Duration::from_millis(150);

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
    pub fn problems(&self) -> HashMap<String, String> {
        load_problems(self.printed(None).iter().map(String::as_str))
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
        // Carbon was seen to pass over the first change after its start without a word.
        for _ in 0..2 {
            self.send(&format!("{verb} group {group} {permission}")).await?;
            if self.group(group).await?.contains(&permission) == allowed {
                return Ok(());
            }
        }
        Err(Error::bad_request("The game did not take the change. Check that the plugin is loaded."))
    }

    async fn group(&self, name: &str) -> Result<Vec<String>> {
        let after = self.servers.console(self.server, self.machines, None).map(|slice| (slice.session, slice.next));
        self.send(&format!("show group {name}")).await?;
        let deadline = Instant::now() + PATIENCE;
        loop {
            let lines = self.printed(after);
            if let Some(permissions) = group_permissions(name, lines.iter().map(String::as_str)) {
                return Ok(permissions);
            }
            if Instant::now() >= deadline {
                return Err(Error::bad_request("The game did not answer. It may be busy; try again in a minute."));
            }
            sleep(PAUSE).await;
        }
    }

    async fn send(&self, command: &str) -> Result<()> {
        let command = format!("{}.{command}", self.software.console());
        self.servers.command(self.server, &command, self.actor, self.machines).await
    }

    fn printed(&self, after: Option<(u64, u64)>) -> Vec<String> {
        let slice = self.servers.console(self.server, self.machines, after);
        let lines = slice.map(|slice| slice.lines).unwrap_or_default();
        lines.into_iter().filter(ConsoleLine::is_output).map(|line| line.text).collect()
    }
}
