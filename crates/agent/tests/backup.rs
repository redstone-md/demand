//! Snapshots against a local-disk repository in a temporary folder: a round trip and retention.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use demand_agent::backup::{Emit, execute};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{
    BackupRepository, BackupRequest, DeleteRepository, ListSnapshots, LocalLocation, RestoreSnapshot, SnapshotInfo,
    SnapshotList, TakeSnapshot, backup_repository, backup_request, backup_update,
};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("demand-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data/world/region")).unwrap();
        Self(root)
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }

    fn run(&self, op: backup_request::Op) -> (backup_update::Body, Vec<backup_update::Body>) {
        let request = BackupRequest {
            request_id: 1,
            server_id: "repo".into(),
            repository: Some(BackupRepository {
                password: "correct horse".into(),
                location: Some(backup_repository::Location::Local(LocalLocation {
                    path: self.0.join("repo").display().to_string(),
                })),
            }),
            op: Some(op),
        };
        let updates = Arc::new(Mutex::new(Vec::new()));
        let sink = updates.clone();
        let emit: Emit = Arc::new(move |body| sink.lock().unwrap().push(body));
        let result = execute(&request, &self.data(), &self.0.join("cache"), &SharedToken::default(), emit);
        let updates = updates.lock().unwrap().clone();
        (result, updates)
    }

    fn snapshot(&self, keep_snapshots: u32, after_crash: bool) -> SnapshotInfo {
        let take = TakeSnapshot { keep_snapshots, exclude: vec!["*.lock".into()], after_crash, free_bytes: None };
        match self.run(backup_request::Op::Snapshot(take)).0 {
            backup_update::Body::Snapshot(info) => info,
            other => panic!("snapshot failed: {other:?}"),
        }
    }

    fn list(&self) -> SnapshotList {
        match self.run(backup_request::Op::List(ListSnapshots {})).0 {
            backup_update::Body::Snapshots(list) => list,
            other => panic!("list failed: {other:?}"),
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_snapshot_restores_the_files_it_saved() {
    let scratch = Scratch::new("round-trip");
    let data = scratch.data();
    write(&data.join("server.properties"), "motd=Friends\n");
    write(&data.join("world/region/r.0.0.mca"), &"chunk".repeat(10_000));
    write(&data.join("session.lock"), "busy");
    assert!(scratch.list().snapshots.is_empty());

    let take =
        TakeSnapshot { keep_snapshots: 10, exclude: vec!["*.lock".into()], after_crash: false, free_bytes: None };
    let (result, updates) = scratch.run(backup_request::Op::Snapshot(take));
    let backup_update::Body::Snapshot(first) = result else { panic!("snapshot failed: {result:?}") };
    assert_eq!(first.files, 2);
    assert_eq!(first.bytes, 13 + 50_000);
    assert!(updates.iter().any(|update| matches!(update, backup_update::Body::Progress(p) if p.stage == "verify")));
    let listed = scratch.list();
    assert!(listed.repository_bytes.is_some_and(|bytes| bytes > 0), "the list reports the repository's size for usage");
    assert!(listed.space.is_some_and(|space| space.total_bytes >= space.free_bytes));

    write(&data.join("server.properties"), "motd=Changed\n");
    write(&data.join("griefed.txt"), "x");
    let (result, _) = scratch.run(backup_request::Op::Restore(RestoreSnapshot { snapshot_id: first.id.clone() }));
    assert_eq!(result, backup_update::Body::Done(true));
    assert_eq!(std::fs::read_to_string(data.join("server.properties")).unwrap(), "motd=Friends\n");
    assert_eq!(std::fs::read(data.join("world/region/r.0.0.mca")).unwrap().len(), 50_000);
    assert!(!data.join("griefed.txt").exists());
    assert!(!data.join("session.lock").exists());
    assert!(!data.with_extension("restoring").exists() && !data.with_extension("previous").exists());
}

/// NeoForge's installer leaves `unix_args.txt` as a link, and every backup of such a server failed.
#[cfg(unix)]
#[test]
fn a_snapshot_with_a_symbolic_link_passes_its_check_and_restores_the_link() {
    let scratch = Scratch::new("links");
    let data = scratch.data();
    write(&data.join("args.txt"), "-Xmx4G");
    std::os::unix::fs::symlink("args.txt", data.join("unix_args.txt")).unwrap();

    scratch.snapshot(10, false);
    // The second one finds the link unchanged and counts its size in the summary, unlike the first.
    let snapshot = scratch.snapshot(10, false);
    std::fs::remove_file(data.join("unix_args.txt")).unwrap();
    let (result, _) = scratch.run(backup_request::Op::Restore(RestoreSnapshot { snapshot_id: snapshot.id }));
    assert_eq!(result, backup_update::Body::Done(true));
    assert_eq!(std::fs::read_link(data.join("unix_args.txt")).unwrap(), Path::new("args.txt"));
}

#[test]
fn retention_keeps_the_newest_snapshots() {
    let scratch = Scratch::new("retention");
    let mut taken = Vec::new();
    for round in 0..3 {
        write(&scratch.data().join("level.dat"), &format!("round {round}"));
        taken.push(scratch.snapshot(2, false));
    }
    assert_eq!(taken.iter().map(|info| info.forgotten).collect::<Vec<_>>(), [0, 0, 1]);
    let kept: Vec<String> = scratch.list().snapshots.into_iter().map(|info| info.id).collect();
    assert_eq!(kept, [taken[2].id.clone(), taken[1].id.clone()]);

    let (result, _) = scratch.run(backup_request::Op::Restore(RestoreSnapshot::default()));
    assert_eq!(result, backup_update::Body::Done(true));
    assert_eq!(std::fs::read_to_string(scratch.data().join("level.dat")).unwrap(), "round 2");
}

#[test]
fn snapshots_after_crashes_do_not_push_the_clean_one_out() {
    let scratch = Scratch::new("crashes");
    let clean = scratch.snapshot(1, false);
    let crashed: Vec<_> = (0..4)
        .map(|round| {
            write(&scratch.data().join("level.dat"), &format!("crash {round}"));
            scratch.snapshot(1, true)
        })
        .collect();
    let kept: Vec<_> = scratch.list().snapshots.into_iter().map(|info| (info.id, info.after_crash)).collect();
    let mut expected: Vec<_> = crashed[1..].iter().rev().map(|info| (info.id.clone(), true)).collect();
    expected.push((clean.id, false));
    assert_eq!(kept, expected);
}

#[test]
fn a_backup_that_does_not_fit_is_refused_before_it_writes() {
    let scratch = Scratch::new("room");
    write(&scratch.data().join("level.dat"), &"x".repeat(5000));
    let take = |free: u64| {
        let take = TakeSnapshot { keep_snapshots: 5, free_bytes: Some(free), ..TakeSnapshot::default() };
        scratch.run(backup_request::Op::Snapshot(take)).0
    };
    let backup_update::Body::Error(error) = take(4999) else { panic!("the first backup may need every byte") };
    assert!(error.contains("not enough space"), "{error}");
    assert!(!scratch.0.join("repo/config").exists());
    assert!(matches!(take(5000), backup_update::Body::Snapshot(_)));
    assert!(matches!(take(0), backup_update::Body::Snapshot(_)), "nothing changed since, so nothing is needed");
}

#[test]
fn deleting_a_repository_leaves_its_neighbours() {
    let scratch = Scratch::new("delete");
    scratch.snapshot(5, false);
    let neighbour = scratch.0.join("repo-2/config");
    std::fs::create_dir_all(neighbour.parent().unwrap()).unwrap();
    write(&neighbour, "another server's");
    let delete = || scratch.run(backup_request::Op::DeleteRepository(DeleteRepository { must_exist: true })).0;
    assert_eq!(delete(), backup_update::Body::Done(true));
    assert!(!scratch.0.join("repo").exists() && neighbour.exists() && scratch.data().exists());
    assert!(matches!(delete(), backup_update::Body::Error(_)), "backups that were made are missed");
}
