//! The default command: pick a server and a snapshot, restore it into a folder, and check the file count.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use demand_backup_core::Archive;
use indicatif::{HumanBytes, HumanCount};
use rustic_core::repofile::SnapshotFile;

use super::Recovery;
use super::verify::folder_totals;
use crate::cli::RestoreArgs;
use crate::console::{Prompter, describe, short_id};
use crate::kit::KitServer;

pub fn restore(args: &RestoreArgs) -> Result<()> {
    let recovery = Recovery::connect(&args.source, Prompter::detect())?;
    let prompter = &recovery.prompter;
    let server = recovery.server(args.source.server.as_deref())?;
    let store = recovery.store(server)?;
    ensure!(store.exists()?, "{} has no backups in this storage", server.label());
    eprintln!("Reading the backups of {}.", server.label());
    let archive = Archive::open(store)?;
    let snapshots = archive.snapshots()?;
    ensure!(!snapshots.is_empty(), "{} has no snapshots", server.label());
    let snapshot = choose(prompter, &archive, &snapshots, args.snapshot.as_deref())?;
    let out = output(prompter, args.out.as_deref(), server, &snapshot)?;
    let expected = archive.totals(&snapshot)?;
    eprintln!(
        "Restoring {} files ({}) of snapshot {} into {}.",
        HumanCount(expected.files),
        HumanBytes(expected.bytes),
        short_id(&snapshot),
        out.display()
    );
    archive
        .restore(&snapshot, &out, || {})
        .with_context(|| format!("the restore failed; what was restored so far is in {}", out.display()))?;
    let restored = folder_totals(&out)?;
    ensure!(
        restored == expected,
        "the folder holds {} files and {} bytes, the snapshot {} files and {} bytes",
        restored.files,
        restored.bytes,
        expected.files,
        expected.bytes
    );
    println!("Restored {} files ({}) into {}.", HumanCount(restored.files), HumanBytes(restored.bytes), out.display());
    Ok(())
}

/// The snapshot named by the flag; otherwise the person's pick, or the latest when nobody can be asked.
fn choose(
    prompter: &Prompter,
    archive: &Archive,
    snapshots: &[SnapshotFile],
    wanted: Option<&str>,
) -> Result<SnapshotFile> {
    if let Some(wanted) = wanted {
        return archive.snapshot(wanted);
    }
    if !prompter.interactive() {
        return Ok(snapshots[0].clone());
    }
    let items: Vec<String> = snapshots.iter().map(describe).collect();
    Ok(snapshots[prompter.select("Snapshot (newest first)", &items, 0, "--snapshot")?].clone())
}

/// An empty or new folder; restoring over existing files could mix two servers' data.
fn output(prompter: &Prompter, out: Option<&Path>, server: &KitServer, snapshot: &SnapshotFile) -> Result<PathBuf> {
    let out = match out {
        Some(out) => out.to_owned(),
        None => {
            let suggested = format!("{}-{}", server.server_name, snapshot.time.strftime("%Y%m%d-%H%M"));
            let suggested: String =
                suggested.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '-' }).collect();
            prompter.text("Restore into folder", Some(&suggested), "--out")?.into()
        }
    };
    ensure!(!out.as_os_str().is_empty(), "choose a folder to restore into");
    if out.exists() {
        ensure!(out.is_dir(), "{} is not a folder", out.display());
        if std::fs::read_dir(&out)?.next().is_some() {
            bail!("{} is not empty; choose an empty or new folder", out.display());
        }
    } else {
        std::fs::create_dir_all(&out).with_context(|| format!("cannot create {}", out.display()))?;
    }
    Ok(out)
}
