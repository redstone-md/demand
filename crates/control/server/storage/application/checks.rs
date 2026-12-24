//! Checks of backups: the server's agent restores the newest snapshot into a folder of its own and compares it. A
//! check never holds a server: for everyone else it is not there, and its agent ends it when the server starts.

use demand_protocol::v1::{
    CheckPostponed, CheckSnapshot, Feature, SnapshotCheck, SnapshotProblem, backup_request, backup_update,
    check_postponed::Reason,
};
use voltrs::{Error, Result, log};

use super::jobs::GAVE_WAY;
use super::runner::{BUSY, NO_MACHINE};
use super::{BackupJob, BackupJobKind, BackupServer, StorageService};
use crate::app::now;
use crate::machines::application::Hold;
use crate::notifications::{Event, What};
use crate::storage::domain::{BackupCheck, CheckProblem};

const OUTDATED: &str = "The agent on this machine is too old to check backups; update it.";
const OTHER_CHECK: &str = "Another backup is being checked on this machine; try again when it ends.";
/// Longer agent texts are cut.
const MAX_DETAIL: usize = 300;

impl StorageService {
    /// Checks the newest snapshot on the server's machine. `hold` keeps that machine awake; without one it may go
    /// to sleep in the middle, which ends the check.
    pub fn check(&self, server: &BackupServer, hold: Option<Hold>) -> Result<BackupJob> {
        let machine_id = server.machine_id.clone().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        if self.fleet()?.lacks(&machine_id, Feature::SnapshotChecks) {
            return Err(Error::bad_request(OUTDATED));
        }
        let me = self.me.upgrade().ok_or_else(|| Error::internal("backups are shutting down"))?;
        if self.busy(&server.id) {
            return Err(Error::conflict(BUSY));
        }
        let turn = self.checking.take(&machine_id).ok_or_else(|| Error::conflict(OTHER_CHECK))?;
        let job = self.jobs.open(&server.id, BackupJobKind::Check).ok_or_else(|| Error::conflict(BUSY))?;
        let (id, server_id) = (job.id, server.id.clone());
        // Until it ends with a verdict.
        self.check_later(&server_id);
        tokio::spawn(async move {
            let outcome = tokio::select! {
                outcome = me.run_check(id, &server_id, &machine_id) => outcome,
                // Another job took its place; what the agent still says is about files that job may change.
                () = me.jobs.postponed(id) => Ok(()),
            };
            if let Err(error) = &outcome {
                log::info(&format!("check of server {server_id}'s backup: {}", error.message()));
            }
            me.jobs.finish(id, &outcome);
            drop(turn);
            drop(hold);
        });
        Ok(job)
    }

    /// Whether the server's agent is connected and too old to check backups.
    pub fn cannot_check(&self, server: &BackupServer) -> bool {
        let lacks = |id: &str| self.fleet().is_ok_and(|fleet| fleet.lacks(id, Feature::SnapshotChecks));
        server.machine_id.as_deref().is_some_and(lacks)
    }

    /// The server's checks, newest first.
    pub async fn checks(&self, server_id: &str) -> Result<Vec<BackupCheck>> {
        self.checks.of_server(server_id).await
    }

    /// Whether the last check found the backups broken and nothing was backed up since.
    pub(super) async fn is_broken(&self, server_id: &str) -> Result<bool> {
        let newest = self.newest_known(server_id);
        Ok(self.checks(server_id).await?.first().is_some_and(|last| last.unresolved(newest.as_deref())))
    }

    async fn run_check(&self, job: u64, server_id: &str, machine_id: &str) -> Result<()> {
        let (_, target, password) = self.opened(server_id).await?;
        let op = backup_request::Op::CheckSnapshot(CheckSnapshot {});
        match self.run(job, &target, server_id, machine_id, password, op).await? {
            backup_update::Body::SnapshotCheck(found) => {
                // Another job may have taken its place while the verdict was on its way.
                if !self.jobs.running(job) {
                    return Ok(());
                }
                let check = self.verdict(server_id, found);
                self.checks.save(&check).await?;
                self.resting.invalidate(server_id);
                self.check_finished(&check);
                match check.problem {
                    None => Ok(()),
                    Some(_) => Err(Error::bad_request(format!("The backup does not restore: {}", check.detail))),
                }
            }
            backup_update::Body::CheckPostponed(postponed) => {
                self.jobs.postpone(job, &reason(&postponed));
                Ok(())
            }
            _ => Err(Error::bad_request(OUTDATED)),
        }
    }

    fn verdict(&self, server_id: &str, found: SnapshotCheck) -> BackupCheck {
        let problem = match found.problem {
            0 => None,
            _ => Some(match found.problem() {
                SnapshotProblem::Missing => CheckProblem::Missing,
                SnapshotProblem::Password => CheckProblem::Password,
                SnapshotProblem::Different => CheckProblem::Different,
                // Also one only a newer agent knows.
                SnapshotProblem::Damaged | SnapshotProblem::Unspecified => CheckProblem::Damaged,
            }),
        };
        let snapshot_id = match found.snapshot_id.is_empty() {
            true => self.newest_known(server_id).unwrap_or_default(),
            false => found.snapshot_id,
        };
        BackupCheck {
            server_id: server_id.to_owned(),
            snapshot_id,
            checked_at: now(),
            problem,
            detail: found.detail.chars().take(MAX_DETAIL).collect(),
        }
    }

    fn newest_known(&self, server_id: &str) -> Option<String> {
        self.snapshots.lists.get(server_id)?.first().map(|newest| newest.id.clone())
    }

    /// Every verdict passes here once, right after it is stored: the place to tell people about it.
    fn check_finished(&self, check: &BackupCheck) {
        match check.problem {
            None => log::info(&format!("server {}: its backup restores", check.server_id)),
            Some(_) => {
                log::warn(&format!("server {}: its backup does not restore: {}", check.server_id, check.detail));
                if let Some(notifier) = self.notifier.get() {
                    let broken = What::BackupBroken { reason: check.detail.clone() };
                    notifier.tell(Event::server(&check.server_id, broken));
                }
            }
        }
    }
}

/// Why nothing was learned about the backup.
fn reason(postponed: &CheckPostponed) -> String {
    let gib = |bytes: u64| format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
    match postponed.reason() {
        Reason::NoRoom => format!(
            "The machine has too little free disk space for a test copy: {} GiB is needed and {} GiB is free.",
            gib(postponed.needed_bytes),
            gib(postponed.free_bytes)
        ),
        Reason::GaveWay | Reason::Unspecified => GAVE_WAY.to_owned(),
    }
}
