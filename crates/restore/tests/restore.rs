//! Restoring from a recovery kit without Demand: a repository written with the shared backup code on a local
//! folder, a kit pointing at it, and the binary run unattended.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use demand_backup_core::{Location, SNAPSHOT_ROOT, Store};
use rustic_core::{BackupOptions, NoProgressBars, PathList, SnapshotOptions};

const PASSWORD: &str = "correct horse";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("demand-restore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data/world/region")).unwrap();
        Self(root)
    }

    /// Backs up `data` the way the agent does: under the snapshot root, into a repository it creates.
    fn back_up(&self, repository: &Path) {
        let location = Location::Local { path: repository.display().to_string() };
        let store = Store::new(&location, PASSWORD, None, NoProgressBars).unwrap();
        let repository = store.open_or_init().unwrap().to_indexed_ids().unwrap();
        let options = BackupOptions::default().as_path(PathBuf::from(SNAPSHOT_ROOT));
        let sources = PathList::from_iter([self.0.join("data")]).sanitize().unwrap();
        repository.backup(&options, &sources, SnapshotOptions::default().to_snapshot().unwrap()).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        let output =
            Command::new(env!("CARGO_BIN_EXE_demand-restore")).args(args).stdin(Stdio::null()).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        output
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_kit_restores_a_snapshot_without_demand() {
    let scratch = Scratch::new();
    let files =
        [("server.properties", "motd=Friends\n".to_owned()), ("world/region/r.0.0.mca", "chunk".repeat(10_000))];
    for (name, text) in &files {
        std::fs::write(scratch.0.join("data").join(name), text).unwrap();
    }
    let root = scratch.0.join("repos");
    scratch.back_up(&root.join("server-1"));
    let kit = serde_json::json!({
        "format": "demand-recovery-kit",
        "version": 1,
        "createdAt": 1_797_592_669,
        "target": { "name": "NAS", "kind": "local", "service": "fs", "root": root },
        "servers": [{
            "serverId": "server-1",
            "serverName": "Survival",
            "repository": root.join("server-1"),
            "password": PASSWORD,
        }],
    });
    let kit_path = scratch.0.join("kit.json");
    std::fs::write(&kit_path, kit.to_string()).unwrap();
    let kit_arg = kit_path.to_str().unwrap();

    let listed = String::from_utf8(scratch.run(&["list", "--kit", kit_arg]).stdout).unwrap();
    assert!(listed.contains("Survival (server-1)") && listed.contains("latest"), "{listed}");

    let out = scratch.0.join("out");
    scratch.run(&["--kit", kit_arg, "--server", "survival", "--snapshot", "latest", "--out", out.to_str().unwrap()]);
    for (name, text) in &files {
        assert_eq!(&std::fs::read_to_string(out.join(name)).unwrap(), text, "{name}");
    }
}
