//! Checking that the newest snapshot restores: it goes into a folder of its own beside the server's data, which is
//! never touched, and what arrived is compared with the snapshot. The folder goes whatever the outcome.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;
use demand_backup_core::{Archive, Difference, Flaw, Store, WrongPassword, diagnose};
use demand_protocol::v1::{CheckPostponed, SnapshotCheck, SnapshotProblem, backup_update, check_postponed::Reason};

use super::progress::Reporter;
use super::restore::{remove, sibling};
use super::room;

/// Server ids hold no dot, so no server's data has such a name; a restore uses `restoring` and `previous`.
const SUFFIX: &str = "checking";
const REPORT_EVERY: Duration = Duration::from_millis(500);

/// Checks the newest snapshot for the server whose data is in `data`. An error means that nothing was learned about
/// the backups, such as when the storage does not answer.
pub fn newest(open: &dyn Fn() -> Result<Store>, data: &Path, reporter: &Reporter) -> Result<backup_update::Body> {
    let mut found = SnapshotCheck::default();
    let ended = attempt(open, data, reporter, &mut found);
    // What was learned stands. The next check and the start of the agent delete the folder again.
    if let Err(error) = discard_trial(data) {
        crate::log(&format!("cannot delete a checked copy: {error:#}"));
    }
    let (problem, detail) = match ended {
        Ok(Ended::Postponed(postponed)) => return Ok(backup_update::Body::CheckPostponed(postponed)),
        Ok(Ended::Compared(None)) => return Ok(backup_update::Body::SnapshotCheck(found)),
        Ok(Ended::Compared(Some(Difference(what)))) => (SnapshotProblem::Different, what),
        Ok(Ended::NoSnapshot) => (SnapshotProblem::Missing, "the storage holds no snapshot".to_owned()),
        Err(error) if error.is::<WrongPassword>() => (SnapshotProblem::Password, error.to_string()),
        Err(error) => {
            reporter.stage("diagnose");
            // With a whole repository, the machine or the way to the storage failed.
            let Some(flaw) = diagnose(open).map_err(|unknown| unknown.context(format!("{error:#}")))? else {
                return Err(error);
            };
            let problem = match flaw {
                Flaw::NoRepository | Flaw::Missing(_) => SnapshotProblem::Missing,
                Flaw::Damaged(..) | Flaw::Unreadable(..) => SnapshotProblem::Damaged,
            };
            (problem, flaw.to_string())
        }
    };
    Ok(backup_update::Body::SnapshotCheck(SnapshotCheck { problem: problem.into(), detail, ..found }))
}

enum Ended {
    /// With the difference, if any.
    Compared(Option<Difference>),
    NoSnapshot,
    Postponed(CheckPostponed),
}

fn attempt(
    open: &dyn Fn() -> Result<Store>,
    data: &Path,
    reporter: &Reporter,
    found: &mut SnapshotCheck,
) -> Result<Ended> {
    reporter.stage("prepare");
    let archive = Archive::open(open()?)?;
    let Some(snapshot) = archive.snapshots()?.into_iter().next() else { return Ok(Ended::NoSnapshot) };
    found.snapshot_id = snapshot.id.to_hex().to_string();
    let totals = archive.totals(&snapshot)?;
    (found.files, found.bytes) = (totals.files, totals.bytes);
    let free = crate::disks::space(data).map(|space| space.free_bytes);
    if let Some(free_bytes) = free
        && let Err(needed_bytes) = room::for_trial(totals.bytes, free_bytes)
    {
        let reason = Reason::NoRoom.into();
        return Ok(Ended::Postponed(CheckPostponed { reason, needed_bytes, free_bytes }));
    }
    let folder = sibling(data, SUFFIX);
    remove(&folder)?;
    std::fs::create_dir_all(&folder)?;
    archive.restore(&snapshot, &folder, || reporter.stage("trial"))?;
    reporter.stage("compare");
    let mut last = Instant::now();
    let compared = archive.compare(&snapshot, &folder, |bytes| {
        if last.elapsed() >= REPORT_EVERY {
            last = Instant::now();
            reporter.send(bytes, totals.bytes);
        }
    })?;
    Ok(Ended::Compared(compared))
}

/// Deletes the folder a check of the server with its data in `data` leaves when it is killed.
pub fn discard_trial(data: &Path) -> Result<()> {
    remove(&sibling(data, SUFFIX))
}

/// Deletes the folders of checks that ran when the agent ended, in the folder of all servers.
pub fn sweep_trials(servers: &Path) -> Result<()> {
    let entries = match std::fs::read_dir(servers) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == SUFFIX) {
            remove(&path)?;
        }
    }
    Ok(())
}
