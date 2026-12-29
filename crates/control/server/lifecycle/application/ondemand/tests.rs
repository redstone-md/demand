//! The release and wake flows over recorded fake steps: what runs, in which order, and what is kept.

mod fake;

use std::sync::Arc;

use tokio::sync::Notify;

use fake::{Fake, server};

use super::interruption::save;
use super::journal::Journal;
use super::release::release;
use super::wake::wake;
use crate::lifecycle::domain::Stage;
use crate::servers::application::WakeClaims;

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
async fn a_server_changed_after_its_backup_keeps_the_machine() {
    let fake = Fake { cloud: true, changed: true, ..Fake::default() };
    release(&fake, &Journal::default(), &server(Some("vm"))).await.unwrap_err();
    assert_eq!(fake.calls(), ["stop", "backup"]);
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

async fn carried(fake: Fake) -> Vec<&'static str> {
    let fake = Fake { moves: true, carries: true, no_backup: true, ..fake };
    let claim = WakeClaims::default().take("s1").unwrap();
    let _ = wake(&fake, &Journal::default(), claim, &server(Some("home"))).await;
    fake.calls().into_iter().filter(|call| !call.contains("hold")).collect()
}

#[tokio::test]
async fn a_carried_server_leaves_its_old_machine_only_once_it_runs() {
    let order = carried(Fake::default()).await;
    assert_eq!(order, ["place", "wait_ready", "carry", "restored", "start", "leave"]);
}

#[tokio::test]
async fn a_carried_server_that_cannot_arrive_or_start_goes_back_home() {
    let order = carried(Fake { carry_fails: true, ..Fake::default() }).await;
    assert_eq!(order, ["place", "wait_ready", "carry", "return_home"]);
    let order = carried(Fake { crashes: true, ..Fake::default() }).await;
    assert_eq!(order, ["place", "wait_ready", "carry", "restored", "start", "return_home"]);
}
