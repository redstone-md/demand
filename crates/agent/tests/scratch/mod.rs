//! A server's data and a repository on the local disk, in a temporary folder of their own.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use demand_agent::backup::{Emit, execute};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{
    BackupRepository, BackupRequest, ListSnapshots, LocalLocation, SnapshotInfo, SnapshotList, TakeSnapshot,
    backup_repository, backup_request, backup_update,
};

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("demand-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data/world/region")).unwrap();
        Self(root)
    }

    pub fn data(&self) -> PathBuf {
        self.0.join("data")
    }

    pub fn run(&self, op: backup_request::Op) -> (backup_update::Body, Vec<backup_update::Body>) {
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

    pub fn snapshot(&self, keep_snapshots: u32, after_crash: bool) -> SnapshotInfo {
        let take =
            TakeSnapshot { keep_snapshots, exclude: vec!["*.lock".into()], after_crash, ..TakeSnapshot::default() };
        match self.run(backup_request::Op::Snapshot(take)).0 {
            backup_update::Body::Snapshot(info) => info,
            other => panic!("snapshot failed: {other:?}"),
        }
    }

    pub fn list(&self) -> SnapshotList {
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

pub fn write(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
}
