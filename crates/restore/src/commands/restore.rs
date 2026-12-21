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
    // Each run restores into a folder only it created, and moves it into place once checked, so two runs
    // aimed at the same folder cannot mix their files.
    let staging = Staging::create(&out)?;
    eprintln!(
        "Restoring {} files ({}) of snapshot {} into {}.",
        HumanCount(expected.files),
        HumanBytes(expected.bytes),
        short_id(&snapshot),
        out.display()
    );
    archive
        .restore(&snapshot, staging.path(), || {})
        .with_context(|| format!("the restore failed; what was restored so far is in {}", staging.path().display()))?;
    let restored = folder_totals(staging.path())?;
    // Windows gets no symbolic links from a restore; every file is there, so the result is still worth keeping.
    let links_complete = restored.links == expected.links || cfg!(windows);
    ensure!(
        restored.files == expected.files && restored.bytes == expected.bytes && links_complete,
        "{} holds {} files, {} bytes and {} links; the snapshot {} files, {} bytes and {} links",
        staging.path().display(),
        restored.files,
        restored.bytes,
        restored.links,
        expected.files,
        expected.bytes,
        expected.links
    );
    staging.publish(&out)?;
    if restored.links != expected.links {
        eprintln!(
            "{} symbolic links were not restored: Windows does not get them. Reinstall the server software if it needs them.",
            expected.links - restored.links
        );
    }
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
    let out = std::path::absolute(&out).with_context(|| format!("cannot resolve {}", out.display()))?;
    if out.exists() {
        ensure!(out.is_dir(), "{} is not a folder", out.display());
        if std::fs::read_dir(&out)?.next().is_some() {
            bail!("{} is not empty; choose an empty or new folder", out.display());
        }
    }
    Ok(out)
}

/// A new folder beside the destination that this run alone writes into.
struct Staging(PathBuf);

impl Staging {
    fn create(out: &Path) -> Result<Self> {
        let parent = out.parent().context("cannot restore into a filesystem root")?;
        std::fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
        let name = out.file_name().context("choose a folder to restore into")?.to_string_lossy();
        let path = parent.join(format!(".{name}.restoring-{}", std::process::id()));
        // `create_dir` fails if the folder exists, so no other run shares it.
        std::fs::create_dir(&path).with_context(|| format!("cannot create {}", path.display()))?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Moves the checked files into `out`, which must still be missing or empty.
    fn publish(self, out: &Path) -> Result<()> {
        if out.exists() {
            // Fails unless empty, so files another run put there are never replaced.
            std::fs::remove_dir(out).with_context(|| {
                format!("{} is no longer empty; the restored files are in {}", out.display(), self.0.display())
            })?;
        }
        std::fs::rename(&self.0, out).with_context(|| {
            format!("cannot move {} to {}; the restored files are there", self.0.display(), out.display())
        })
    }
}
