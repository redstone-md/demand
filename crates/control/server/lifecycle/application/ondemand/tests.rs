//! The release and wake flows over recorded fake steps: what runs, in which order, and what is kept.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::Notify;
use voltrs::{Error, Result};

use super::interruption::save;
use super::journal::Journal;
use super::release::{ReleaseSteps, release};
use super::wake::{Follow, Placed, WakeSteps, wake};
use crate::lifecycle::domain::Stage;
use crate::machines::domain::RunPhase;
use crate::servers::application::WakeClaims;
use crate::servers::domain::{Server, ServerState};

type Calls = Arc<Mutex<Vec<&'static str>>>;

#[derive(Default)]
struct Fake {
    calls: Calls,
    cloud: bool,
    /// Another server uses the same cloud machine.
    shared: bool,
    /// The agent never reports the start.
    silent: bool,
    backup_fails: bool,
    /// The server leaves the machine `home`.
    moves: bool,
    no_backup: bool,
    /// Holds `place` until notified, so a second wake can try meanwhile.
    gate: Option<Arc<Notify>>,
}

/// A machine hold that writes down when it ends.
struct Guard(Calls);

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

    fn calls(&self) -> Vec<&'static str> {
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
    async fn still_stopped(&self, _: &Server, _: &str) -> Result<bool> {
        Ok(true)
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
        Ok(Placed { machine_id: "new-vm".into(), created: true, reused: false, restore: true, from })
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
    async fn restored(&self, _: &Server) -> Result<()> {
        self.call("restored");
        Ok(())
    }
    async fn leave(&self, _: &Server, machine_id: &str) {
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
        (!self.silent && self.calls().contains(&"start")).then_some(RunPhase::Online)
    }
    fn follow(&self) -> Follow {
        Follow { every: Duration::from_millis(1), limit: Duration::from_secs(5), silence: Duration::from_millis(50) }
    }
    fn note(&self, _: &Server, _: Stage, _: &str) {}
}

fn server(machine_id: Option<&str>) -> Server {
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
        port: 25565,
        idle_after: 10,
        idle_policy: None,
        restore_pending: false,
        eula_accepted: false,
        auto_restart: false,
        variables: Vec::new(),
        state: ServerState::Archived,
        created_at: 0,
        updated_at: 0,
    }
}

#[tokio::test]
async fn a_failed_backup_keeps_the_machine_and_says_why() {
    let fake = Fake { cloud: true, backup_fails: true, ..Fake::default() };
    let journal = Journal::default();
    let error = release(&fake, &journal, &server(Some("vm"))).await.unwrap_err();
    assert_eq!(fake.calls(), ["stop", "backup"], "nothing is deleted or forgotten");
    assert!(error.message().contains("machine was kept") && error.message().contains("rate limited"));
    assert!(journal.get("s1").unwrap().error.is_some());
}

#[tokio::test]
async fn a_verified_backup_lets_the_cloud_machine_go_with_its_disk() {
    let fake = Fake { cloud: true, ..Fake::default() };
    let journal = Journal::default();
    release(&fake, &journal, &server(Some("vm"))).await.unwrap();
    assert_eq!(fake.calls(), ["stop", "backup", "delete_machine", "unassign"]);
    let stages: Vec<Stage> = journal.get("s1").unwrap().stages.iter().map(|time| time.stage).collect();
    assert_eq!(stages, [Stage::Stopping, Stage::BackingUp, Stage::DeletingMachine, Stage::Released]);
}

#[tokio::test]
async fn a_server_on_a_machine_taken_back_is_stopped_before_its_backup_and_nothing_is_deleted() {
    let fake = Fake { cloud: true, ..Fake::default() };
    save(&fake, &server(Some("vm")), "vm", true).await.unwrap();
    save(&fake, &server(Some("vm")), "vm", false).await.unwrap();
    assert_eq!(fake.calls(), ["stop", "backup", "stop"], "without a target there is only the clean stop");
}

#[tokio::test]
async fn a_cloud_machine_another_server_uses_is_kept_and_only_freed() {
    let fake = Fake { cloud: true, shared: true, ..Fake::default() };
    release(&fake, &Journal::default(), &server(Some("vm"))).await.unwrap();
    assert_eq!(fake.calls(), ["stop", "backup", "free_slot", "unassign"]);
}

#[tokio::test]
async fn an_own_machine_is_never_deleted_only_freed() {
    let fake = Fake { cloud: false, ..Fake::default() };
    release(&fake, &Journal::default(), &server(Some("home-box"))).await.unwrap();
    assert_eq!(fake.calls(), ["stop", "backup", "free_slot", "unassign"]);
}

#[tokio::test]
async fn a_knock_on_a_released_server_provisions_restores_and_starts_once() {
    let gate = Arc::new(Notify::new());
    let fake = Arc::new(Fake { gate: Some(gate.clone()), ..Fake::default() });
    let (journal, claims) = (Arc::new(Journal::default()), WakeClaims::default());
    let claim = claims.take("s1").unwrap();
    let running = {
        let (fake, journal) = (fake.clone(), journal.clone());
        tokio::spawn(async move { wake(&*fake, &journal, claim, &server(None)).await })
    };
    while fake.calls().is_empty() {
        tokio::task::yield_now().await;
    }
    assert!(claims.take("s1").is_none(), "a second knock while the machine is created gets no wake");
    gate.notify_one();
    running.await.unwrap().unwrap();
    // The restore's hold ends with the job; the wake's own hold keeps the machine up until the agent reports.
    assert_eq!(
        fake.calls(),
        ["place", "hold", "wait_ready", "hold", "restore", "unhold", "restored", "start", "unhold"]
    );
    let stages: Vec<Stage> = journal.get("s1").unwrap().stages.iter().map(|time| time.stage).collect();
    assert_eq!(stages, [Stage::CreatingMachine, Stage::RestoringBackup, Stage::Starting, Stage::Online]);
    assert!(claims.take("s1").is_some(), "the claim ends with the wake");
}

#[tokio::test]
async fn a_start_the_agent_never_reports_gives_the_new_machine_back() {
    let fake = Fake { silent: true, ..Fake::default() };
    let claim = WakeClaims::default().take("s1").unwrap();
    let error = wake(&fake, &Journal::default(), claim, &server(None)).await.unwrap_err();
    assert!(error.message().contains("did not report"));
    assert_eq!(fake.calls().last(), Some(&"undo"), "the created machine goes, after its hold ended");
    let calls = fake.calls();
    assert_eq!(calls[calls.len() - 2], "unhold");
}

#[tokio::test]
async fn a_moving_server_leaves_its_files_only_after_they_are_restored() {
    let fake = Fake { moves: true, ..Fake::default() };
    let claim = WakeClaims::default().take("s1").unwrap();
    wake(&fake, &Journal::default(), claim, &server(Some("home"))).await.unwrap();
    let order: Vec<_> = fake.calls().into_iter().filter(|call| !call.contains("hold")).collect();
    assert_eq!(order, ["place", "wait_ready", "restore", "restored", "leave", "start"]);
}

#[tokio::test]
async fn a_move_without_a_backup_goes_back_home_instead_of_starting_empty() {
    let fake = Fake { moves: true, no_backup: true, ..Fake::default() };
    let claim = WakeClaims::default().take("s1").unwrap();
    wake(&fake, &Journal::default(), claim, &server(Some("home"))).await.unwrap_err();
    assert_eq!(fake.calls().last(), Some(&"return_home"));
    assert!(!fake.calls().contains(&"start"));
}
