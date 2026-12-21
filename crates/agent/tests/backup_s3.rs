//! A round trip against real S3-compatible storage, run by hand:
//!
//! ```sh
//! DEMAND_TEST_S3_BUCKET=demand-test DEMAND_TEST_S3_ACCESS_KEY_ID=... DEMAND_TEST_S3_SECRET_ACCESS_KEY=... \
//! DEMAND_TEST_S3_ENDPOINT=http://localhost:9000 DEMAND_TEST_S3_REGION=us-east-1 \
//!     cargo test -p demand-agent --test backup_s3 -- --ignored
//! ```
//!
//! `DEMAND_TEST_S3_ENDPOINT` is left empty for AWS; `DEMAND_TEST_S3_PREFIX` defaults to `demand-test`.

use std::path::PathBuf;
use std::sync::Arc;

use demand_agent::backup::{Emit, execute};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{
    BackupRepository, BackupRequest, CheckStorage, DeleteRepository, ListSnapshots, RestoreSnapshot, S3Location,
    TakeSnapshot, backup_repository, backup_request, backup_update,
};

fn env(name: &str) -> String {
    std::env::var(format!("DEMAND_TEST_S3_{name}")).unwrap_or_default()
}

struct Bucket {
    scratch: PathBuf,
    location: S3Location,
}

impl Bucket {
    fn from_env() -> Self {
        let prefix = Some(env("PREFIX")).filter(|prefix| !prefix.is_empty()).unwrap_or("demand-test".into());
        let location = S3Location {
            endpoint: env("ENDPOINT"),
            region: env("REGION"),
            bucket: env("BUCKET"),
            root: format!("{prefix}/{}", std::process::id()),
            access_key_id: env("ACCESS_KEY_ID"),
            secret_access_key: env("SECRET_ACCESS_KEY"),
            session_token: env("SESSION_TOKEN"),
        };
        assert!(!location.bucket.is_empty(), "set DEMAND_TEST_S3_BUCKET and the other DEMAND_TEST_S3_* variables");
        let scratch = std::env::temp_dir().join(format!("demand-backup-s3-{}", std::process::id()));
        std::fs::create_dir_all(scratch.join("data/world")).unwrap();
        Self { scratch, location }
    }

    fn run(&self, op: backup_request::Op) -> backup_update::Body {
        let request = BackupRequest {
            request_id: 1,
            server_id: std::process::id().to_string(),
            repository: Some(BackupRepository {
                password: "correct horse".into(),
                location: Some(backup_repository::Location::S3(self.location.clone())),
            }),
            op: Some(op),
        };
        let emit: Emit = Arc::new(|_| {});
        execute(&request, &self.scratch.join("data"), &self.scratch.join("cache"), &SharedToken::default(), emit)
    }
}

impl Drop for Bucket {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

#[test]
#[ignore = "needs S3 storage named by DEMAND_TEST_S3_* variables"]
fn a_snapshot_in_s3_restores_the_files_it_saved() {
    let bucket = Bucket::from_env();
    let data = bucket.scratch.join("data");
    assert_eq!(bucket.run(backup_request::Op::Check(CheckStorage {})), backup_update::Body::Done(true));

    std::fs::write(data.join("server.properties"), "motd=Friends\n").unwrap();
    std::fs::write(data.join("world/level.dat"), "level".repeat(1000)).unwrap();
    let op = backup_request::Op::Snapshot(TakeSnapshot { keep_snapshots: 2, ..TakeSnapshot::default() });
    let backup_update::Body::Snapshot(taken) = bucket.run(op) else { panic!("snapshot failed") };
    assert_eq!(taken.files, 2);

    let backup_update::Body::Snapshots(list) = bucket.run(backup_request::Op::List(ListSnapshots {})) else {
        panic!("list failed")
    };
    assert_eq!(list.snapshots.iter().map(|info| &info.id).collect::<Vec<_>>(), [&taken.id]);

    std::fs::write(data.join("server.properties"), "motd=Changed\n").unwrap();
    let restore = backup_request::Op::Restore(RestoreSnapshot { snapshot_id: taken.id.clone() });
    assert_eq!(bucket.run(restore), backup_update::Body::Done(true));
    assert_eq!(std::fs::read_to_string(data.join("server.properties")).unwrap(), "motd=Friends\n");
    assert_eq!(std::fs::read(data.join("world/level.dat")).unwrap().len(), 5000);

    let delete = || bucket.run(backup_request::Op::DeleteRepository(DeleteRepository { must_exist: true }));
    assert_eq!(delete(), backup_update::Body::Done(true));
    assert!(matches!(delete(), backup_update::Body::Error(_)), "nothing of the repository is left");
}
