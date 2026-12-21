//! Snapshots against a local-disk repository in a temporary folder: a round trip and retention.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use demand_agent::backup::{Emit, execute};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{
    BackupRepository, BackupRequest, ListSnapshots, LocalLocation, RestoreSnapshot, SnapshotInfo, SnapshotList,
    TakeSnapshot, backup_repository, backup_request, backup_update,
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
            server_id: "server".into(),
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

    fn snapshot(&self, keep: u32) -> SnapshotInfo {
        let op = backup_request::Op::Snapshot(TakeSnapshot { keep_snapshots: keep, exclude: vec!["*.lock".into()] });
        match self.run(op).0 {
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

    let (result, updates) =
        scratch.run(backup_request::Op::Snapshot(TakeSnapshot { keep_snapshots: 10, exclude: vec!["*.lock".into()] }));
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

    scratch.snapshot(10);
    // The second one finds the link unchanged and counts its size in the summary, unlike the first.
    let snapshot = scratch.snapshot(10);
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
        taken.push(scratch.snapshot(2));
    }
    assert_eq!(taken.iter().map(|info| info.forgotten).collect::<Vec<_>>(), [0, 0, 1]);
    let kept: Vec<String> = scratch.list().snapshots.into_iter().map(|info| info.id).collect();
    assert_eq!(kept, [taken[2].id.clone(), taken[1].id.clone()]);

    let (result, _) = scratch.run(backup_request::Op::Restore(RestoreSnapshot::default()));
    assert_eq!(result, backup_update::Body::Done(true));
    assert_eq!(std::fs::read_to_string(scratch.data().join("level.dat")).unwrap(), "round 2");
}
