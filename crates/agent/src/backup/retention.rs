//! Retention: the newest `keep_snapshots` snapshots stay, older ones are forgotten, and packs no snapshot
//! needs any more are pruned. Snapshots taken after a crash are counted apart, so a server that keeps crashing
//! cannot push the snapshots of its clean stops out.

use anyhow::Result;
use rustic_core::repofile::{SnapshotFile, SnapshotId};
use rustic_core::{KeepOptions, LimitOption, Open, PruneOptions, Repository};

use demand_backup_core::rustic;

use super::snapshot::after_crash;

/// Snapshots kept from after crashes, whatever the server keeps of the others.
const KEEP_CRASHED: u32 = 3;

/// Forgets what retention drops and prunes when something was forgotten; returns how many were forgotten.
pub fn apply<S: Open>(repository: &Repository<S>, keep: u32) -> Result<u32> {
    let doomed = doomed(repository.get_all_snapshots().map_err(rustic)?, keep)?;
    if doomed.is_empty() {
        return Ok(0);
    }
    repository.delete_snapshots(&doomed).map_err(rustic)?;
    // Pruning fails while an old snapshot needs data the storage lost; the new snapshot is good all the same, and
    // what is unused goes once that old one is forgotten.
    if let Err(error) = prune(repository) {
        crate::log(&format!("unused backup data stays in the storage for now: {error:#}"));
    }
    Ok(doomed.len() as u32)
}

fn prune<S: Open>(repository: &Repository<S>) -> Result<()> {
    // One writer per repository, so packs can go at once instead of waiting a prune cycle; partly used
    // packs are repacked only when a tenth of the repository is waste.
    let options = PruneOptions::default().instant_delete(true).max_unused("10%".parse::<LimitOption>()?);
    let plan = repository.prune_plan(&options).map_err(rustic)?;
    repository.prune(&options, plan).map_err(rustic)
}

/// The snapshots past the newest `keep` of clean stops, and past the newest [`KEEP_CRASHED`] taken after a
/// crash. The newest of each always stays, so the latest files can be restored whichever kind they are.
pub fn doomed(snapshots: Vec<SnapshotFile>, keep: u32) -> Result<Vec<SnapshotId>> {
    let (crashed, clean): (Vec<_>, Vec<_>) = snapshots.into_iter().partition(after_crash);
    let mut doomed = past_newest(clean, keep)?;
    doomed.extend(past_newest(crashed, KEEP_CRASHED)?);
    Ok(doomed)
}

fn past_newest(snapshots: Vec<SnapshotFile>, keep: u32) -> Result<Vec<SnapshotId>> {
    let keep = i32::try_from(keep.max(1)).unwrap_or(i32::MAX);
    let decided =
        KeepOptions::default().keep_last(keep).apply(snapshots, &rustic_core::jiff::Zoned::now()).map_err(rustic)?;
    Ok(decided.into_iter().filter(|snapshot| !snapshot.keep).map(|snapshot| snapshot.snapshot.id).collect())
}
