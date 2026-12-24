//! Checks of the newest snapshot in a local-disk repository: a good one passes, a broken one says what is wrong,
//! and a backup made after that restores again.

mod scratch;

use std::path::{Path, PathBuf};

use demand_protocol::v1::{CheckSnapshot, SnapshotCheck, SnapshotProblem, TakeSnapshot, backup_request, backup_update};

use scratch::{Scratch, write};

fn check(scratch: &Scratch) -> SnapshotCheck {
    let result = match scratch.run(backup_request::Op::CheckSnapshot(CheckSnapshot {})).0 {
        backup_update::Body::SnapshotCheck(check) => check,
        other => panic!("no verdict: {other:?}"),
    };
    assert!(!scratch.0.join("data.checking").exists(), "the test copy is deleted whatever the outcome");
    result
}

/// A server with two files and a link, backed up once.
fn backed_up(name: &str) -> Scratch {
    let scratch = Scratch::new(name);
    write(&scratch.data().join("level.dat"), "seed");
    write(&scratch.data().join("world/region/r.0.0.mca"), &"chunk".repeat(10_000));
    #[cfg(unix)]
    std::os::unix::fs::symlink("level.dat", scratch.data().join("link")).unwrap();
    scratch.snapshot(10, false);
    scratch
}

/// The repository's packs, largest first: the first holds the files, the last the folders.
fn packs(scratch: &Scratch) -> Vec<PathBuf> {
    let folders = std::fs::read_dir(scratch.0.join("repo/data")).unwrap().map(|folder| folder.unwrap().path());
    let mut packs: Vec<_> =
        folders.flat_map(|folder| std::fs::read_dir(folder).unwrap()).map(|pack| pack.unwrap().path()).collect();
    packs.sort_by_key(|pack| std::cmp::Reverse(pack.metadata().unwrap().len()));
    packs
}

fn flip_a_byte(file: &Path) {
    let mut content = std::fs::read(file).unwrap();
    content[10] ^= 1;
    let mut rights = file.metadata().unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    std::fs::set_permissions(file, rights).unwrap();
    std::fs::write(file, content).unwrap();
}

#[test]
fn a_good_snapshot_passes_and_the_live_data_is_left_alone() {
    let scratch = backed_up("check-good");
    let newest = scratch.list().snapshots[0].id.clone();
    write(&scratch.data().join("level.dat"), "played on");
    let found = check(&scratch);
    assert_eq!((found.problem(), found.detail.as_str()), (SnapshotProblem::Unspecified, ""));
    assert_eq!((found.snapshot_id, found.files, found.bytes), (newest, 2, 50_004));
    assert_eq!(std::fs::read_to_string(scratch.data().join("level.dat")).unwrap(), "played on");
}

#[test]
fn a_broken_repository_fails_with_the_reason() {
    let scratch = backed_up("check-broken");
    let packs = packs(&scratch);
    flip_a_byte(&packs[0]);
    let found = check(&scratch);
    assert_eq!(found.problem(), SnapshotProblem::Damaged);
    let name = packs[0].file_name().unwrap().to_str().unwrap();
    assert_eq!(found.detail, format!("data/{name} in the storage is damaged"));

    std::fs::remove_file(&packs[0]).unwrap();
    let found = check(&scratch);
    assert_eq!(found.problem(), SnapshotProblem::Missing);
    assert_eq!(found.detail, "1 data file is missing from the storage");

    std::fs::remove_dir_all(scratch.0.join("repo")).unwrap();
    assert_eq!(check(&scratch).problem(), SnapshotProblem::Missing);
}

#[test]
fn a_repairing_backup_restores_again_whatever_was_damaged() {
    // Folders are read through rustic's cache, so their loss shows only without it.
    for (name, folders) in [("check-repair-files", false), ("check-repair-folders", true)] {
        let scratch = backed_up(name);
        let packs = packs(&scratch);
        flip_a_byte(if folders { packs.last().unwrap() } else { &packs[0] });
        assert_eq!(check(&scratch).problem(), SnapshotProblem::Damaged, "{name}");
        write(&scratch.data().join("new.txt"), "after the damage");
        let take = TakeSnapshot { keep_snapshots: 1, repair: true, ..TakeSnapshot::default() };
        let result = scratch.run(backup_request::Op::Snapshot(take)).0;
        assert!(matches!(result, backup_update::Body::Snapshot(_)), "{name}: {result:?}");
        assert_eq!(check(&scratch).problem(), SnapshotProblem::Unspecified, "{name}");
    }
}
