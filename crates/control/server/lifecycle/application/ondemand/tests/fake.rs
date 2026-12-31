//! A server's machine, storage and game that only write down what is asked of them.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::Notify;
use voltrs::{Error, Result};

use super::super::release::ReleaseSteps;
use super::super::wake::{Follow, Placed, WakeSteps};
use crate::lifecycle::domain::Stage;
use crate::machines::domain::RunPhase;
use crate::servers::domain::{Server, ServerState};

pub type Calls = Arc<Mutex<Vec<&'static str>>>;

#[derive(Default)]
pub struct Fake {
    pub calls: Calls,
    pub cloud: bool,
    /// Another server uses the same cloud machine.
    pub shared: bool,
    /// The agent never reports the start.
    pub silent: bool,
    pub backup_fails: bool,
    /// Someone started the server or changed its files after the backup.
    pub changed: bool,
    /// The server leaves the machine `home`.
    pub moves: bool,
    pub no_backup: bool,
    /// It takes its data along without a backup.
    pub carries: bool,
    pub carry_fails: bool,
    /// The game ends right after the start.
    pub crashes: bool,
    /// Holds `place` until notified, so a second wake can try meanwhile.
    pub gate: Option<Arc<Notify>>,
}

/// A machine hold that writes down when it ends.
pub struct Guard(Calls);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.lock().unwrap().push("unhold");
    }
}

impl Fake {
    fn guard(&self) -> Guard {
        self.call("hold");
        Guard(self.calls.clone())
    }

    fn call(&self, name: &'static str) {
        self.calls.lock().unwrap().push(name);
    }

    pub fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl ReleaseSteps for Fake {
    type Guard = ();
    fn hold(&self, _: &str) {}
    async fn stop(&self, _: &Server, _: &str) -> Result<()> {
        self.call("stop");
        Ok(())
    }
    async fn backup(&self, _: &Server, _: &str, _: ()) -> Result<()> {
        self.call("backup");
        if self.backup_fails { Err(Error::bad_request("Google Drive answered 429: rate limited")) } else { Ok(()) }
    }
    async fn may_delete(&self, _: &Server, _: &str) -> Result<bool> {
        Ok(self.cloud && !self.shared)
    }
    async fn untouched(&self, _: &Server, _: &str) -> Result<bool> {
        Ok(!self.changed)
    }
    async fn delete_machine(&self, _: &Server, _: &str) -> Result<()> {
        self.call("delete_machine");
        Ok(())
    }
    async fn free_slot(&self, _: &Server, _: &str) -> Result<()> {
        self.call("free_slot");
        Ok(())
    }
    async fn unassign(&self, _: &Server, _: &str) -> Result<()> {
        self.call("unassign");
        Ok(())
    }
    fn note(&self, _: &Server, _: &str, _: Stage, _: &str) {}
}

#[async_trait]
impl WakeSteps for Fake {
    type Guard = Guard;
    fn hold(&self, _: &str) -> Guard {
        self.guard()
    }
    async fn place(&self, _: &Server, _: &(dyn Fn(Stage) + Send + Sync)) -> Result<Placed> {
        self.call("place");
        if let Some(gate) = &self.gate {
            gate.notified().await;
        }
        let from = self.moves.then(|| "home".to_owned());
        Ok(Placed {
            machine_id: "new-vm".into(),
            created: true,
            reused: false,
            restore: true,
            from,
            carry: self.carries,
        })
    }
    async fn wait_ready(&self, _: &str) -> Result<()> {
        self.call("wait_ready");
        Ok(())
    }
    async fn has_backup(&self, _: &Server) -> Result<bool> {
        Ok(!self.no_backup)
    }
    async fn restore(&self, server: &Server, _: Guard) -> Result<()> {
        assert_eq!(server.machine_id.as_deref(), Some("new-vm"), "the restore goes to the new machine");
        self.call("restore");
        Ok(())
    }
    async fn carry(&self, _: &Server, from: &str) -> Result<()> {
        assert_eq!(from, "home");
        self.call("carry");
        if self.carry_fails { Err(Error::bad_request("not enough disk space")) } else { Ok(()) }
    }
    async fn restored(&self, _: &Server) -> Result<()> {
        self.call("restored");
        Ok(())
    }
    async fn leave(&self, _: &Server, _: &Placed, machine_id: &str) {
        assert_eq!(machine_id, "home");
        self.call("leave");
    }
    async fn undo(&self, _: &Server, placed: &Placed) -> Result<()> {
        self.call(if placed.from.is_some() { "return_home" } else { "undo" });
        Ok(())
    }
    fn rest(&self, _: &str) {
        self.call("rest");
    }
    async fn start(&self, _: &Server) -> Result<()> {
        self.call("start");
        Ok(())
    }
    fn phase(&self, _: &Server) -> Option<RunPhase> {
        let phase = if self.crashes { RunPhase::Failed } else { RunPhase::Online };
        (!self.silent && self.calls().contains(&"start")).then_some(phase)
    }
    fn follow(&self) -> Follow {
        Follow { every: Duration::from_millis(1), limit: Duration::from_secs(5), silence: Duration::from_millis(50) }
    }
    fn note(&self, _: &Server, _: Stage, _: &str) {}
}

pub fn server(machine_id: Option<&str>) -> Server {
    Server {
        id: "s1".into(),
        owner_id: "u1".into(),
        name: "Survival".into(),
        egg_id: "paper".into(),
        egg_name: "Paper".into(),
        image: "java".into(),
        memory_mb: 2048,
        machine_id: machine_id.map(str::to_owned),
        auto_placed: true,
        auto_spot: false,
        auto_cloud: false,
        port: 25565,
        idle_after: 10,
        idle_policy: None,
        restore_pending: false,
        eula_accepted: false,
        auto_restart: false,
        own_ports: Vec::new(),
        variables: Vec::new(),
        state: ServerState::Archived,
        created_at: 0,
        updated_at: 0,
    }
}
