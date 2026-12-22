//! Copies between two folders over a pair of channels, as the gateway pairs two machines.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use demand_agent::transfer::{Copy, Link, Source, Summary, Vault, receive, send};
use demand_protocol::v1::transfer_frame::Body;
use demand_protocol::v1::{TransferEntries, TransferEntry, TransferFrame, TransferKind};
use tokio::sync::mpsc;

const ID: &str = "s1";

struct Machine {
    base: PathBuf,
    vault: Vault,
}

impl Machine {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("demand-transfer-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("servers")).unwrap();
        let vault = Vault::new(base.join("servers"));
        Self { base, vault }
    }

    fn live(&self) -> PathBuf {
        self.vault.live(ID).unwrap()
    }

    fn spare(&self) -> PathBuf {
        self.vault.path(ID, Copy::Spare).unwrap()
    }

    fn source(&self) -> Source {
        let hashes = self.vault.hashes(ID, None).unwrap();
        self.vault.prepare(ID).unwrap();
        Source { data: self.live(), hashes, exclude: vec!["*.tmp".into()], installed: true, live: false }
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// Copies from one machine to another; `break_after` cuts the connection after that many frames.
fn copy(from: &Machine, to: &Machine, break_after: Option<usize>) -> anyhow::Result<Summary> {
    let (to_receiver, receiver_in) = mpsc::channel(4);
    let (to_sender, sender_in) = mpsc::channel(4);
    let (outbound, mut relay) = mpsc::channel::<TransferFrame>(4);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let mut frames = 0;
            while let Some(frame) = relay.blocking_recv() {
                frames += 1;
                if break_after.is_some_and(|limit| frames > limit) || to_receiver.blocking_send(frame).is_err() {
                    return;
                }
            }
        });
        scope.spawn(|| {
            let mut link = Link::new(outbound, sender_in);
            send(&from.source(), &mut link, &mut |_, _| {})
        });
        receive(&to.vault, ID, &mut Link::new(to_sender, receiver_in), &mut |_, _| {})
    })
}

fn tree(root: &Path) -> Vec<(PathBuf, u32, i64, Vec<u8>)> {
    fn walk(root: &Path, at: &Path, found: &mut Vec<(PathBuf, u32, i64, Vec<u8>)>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            let meta = path.symlink_metadata().unwrap();
            let content = match () {
                () if meta.is_symlink() => fs::read_link(&path).unwrap().into_os_string().into_encoded_bytes(),
                () if meta.is_file() => fs::read(&path).unwrap(),
                () => Vec::new(),
            };
            let time = if meta.is_symlink() { 0 } else { meta.mtime() };
            found.push((path.strip_prefix(root).unwrap().to_owned(), meta.mode(), time, content));
            if meta.is_dir() {
                walk(root, &path, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(root, root, &mut found);
    found.sort();
    found
}

fn world(root: &Path) {
    fs::create_dir_all(root.join("world/region")).unwrap();
    fs::write(root.join("world/region/r.0.0.mca"), vec![7; 3_000_000]).unwrap();
    fs::write(root.join("world/level.dat"), "level").unwrap();
    fs::write(root.join("empty"), "").unwrap();
    fs::write(root.join("start.sh"), "#!/bin/sh").unwrap();
    fs::set_permissions(root.join("start.sh"), fs::Permissions::from_mode(0o750)).unwrap();
    symlink("/etc/passwd", root.join("outside")).unwrap();
    symlink("world/level.dat", root.join("level")).unwrap();
}

#[test]
fn a_server_goes_round_three_machines_and_only_changes_travel() {
    let machines = [Machine::new("a"), Machine::new("b"), Machine::new("c")];
    world(&machines[0].live());
    for step in 0..4 {
        let (from, to) = (&machines[step % 3], &machines[(step + 1) % 3]);
        fs::write(from.live().join("world/level.dat"), format!("day {step}")).unwrap();
        fs::write(from.live().join("left-out.tmp"), "x").unwrap();
        let before = tree(&from.live());
        let summary = copy(from, to, None).unwrap();
        to.vault.adopt(ID, Copy::Spare).unwrap();
        from.vault.retire(ID, Copy::Spare).unwrap();

        let expected: Vec<_> = before.into_iter().filter(|(path, ..)| path != Path::new("left-out.tmp")).collect();
        assert_eq!(tree(&to.live()), expected, "step {step}");
        assert!(to.vault.installed(ID).unwrap().exists(), "the installer must not run again");
        assert!(!from.live().exists() && from.spare().exists());
        // The third machine still had the region file from the first round.
        assert_eq!(summary.sent < 1000, step >= 2, "step {step} sent {}", summary.sent);
    }
}

#[test]
fn a_broken_transfer_goes_on_and_leaves_the_earlier_copy_whole() {
    let (a, b) = (Machine::new("resume-a"), Machine::new("resume-b"));
    world(&a.live());
    copy(&a, &b, None).unwrap();
    let earlier = tree(&b.spare());
    fs::write(a.live().join("world/region/r.0.0.mca"), vec![9; 3_000_000]).unwrap();

    assert!(copy(&a, &b, Some(8)).is_err());
    assert_eq!(tree(&b.spare()), earlier);
    assert!(a.live().join("world/level.dat").exists());

    let summary = copy(&a, &b, None).unwrap();
    assert!(summary.sent < 2_900_000, "sent {} again", summary.sent);
    assert_eq!(fs::read(b.spare().join("world/region/r.0.0.mca")).unwrap(), vec![9; 3_000_000]);
}

#[test]
fn a_sender_cannot_write_outside_the_copy() {
    let entry = |path: &str, kind: TransferKind| TransferEntry {
        path: path.into(),
        kind: kind.into(),
        link: b"/tmp".to_vec(),
        ..TransferEntry::default()
    };
    let lists = [
        vec![entry("../evil", TransferKind::File)],
        vec![entry("/evil", TransferKind::File)],
        vec![entry("up", TransferKind::Link), entry("up/evil", TransferKind::File)],
        vec![entry("a", TransferKind::File), entry("a", TransferKind::File)],
    ];
    for entries in lists {
        let machine = Machine::new("evil");
        let (outbound, _kept) = mpsc::channel(16);
        let (sender, inbound) = mpsc::channel(16);
        let body = Body::Entries(TransferEntries { entries, last: true, installed: false });
        sender.blocking_send(TransferFrame { body: Some(body) }).unwrap();
        let received = receive(&machine.vault, ID, &mut Link::new(outbound, inbound), &mut |_, _| {});
        assert!(received.unwrap_err().to_string().contains("path"));
    }
}

#[test]
fn live_data_in_the_way_of_a_copy_is_set_aside() {
    let (a, b) = (Machine::new("aside-a"), Machine::new("aside-b"));
    world(&a.live());
    copy(&a, &b, None).unwrap();
    fs::create_dir_all(b.live()).unwrap();
    fs::write(b.live().join("newer"), "played offline").unwrap();
    b.vault.adopt(ID, Copy::Spare).unwrap();
    assert!(b.live().join("world/level.dat").exists());
    let aside = b.vault.asides();
    assert_eq!((aside.len(), aside[0].bytes), (1, 14));
    b.vault.adopt(ID, Copy::Aside).unwrap();
    assert!(b.live().join("newer").exists() && b.spare().join("world").exists());
}
