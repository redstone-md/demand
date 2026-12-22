//! Where a machine keeps the data of servers: live in the servers' folder, spares and data set aside in a
//! folder no game sees. All on one disk, so data changes its place by a rename: at once or not at all.

use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::{SetAside, TransferKind};

use super::tree::{excluded, walk};

/// Data of a server that does not run from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copy {
    /// An exact copy of one moment, replaced by the next.
    Spare,
    /// Data that lost its home; only the owner decides about it.
    Aside,
}

impl Copy {
    /// `aside` as the messages carry it.
    pub fn of(aside: bool) -> Self {
        if aside { Self::Aside } else { Self::Spare }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Spare => "spare",
            Self::Aside => "aside",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Vault {
    servers: PathBuf,
    root: PathBuf,
}

impl Vault {
    /// `servers` holds the live data; the copies go beside it.
    pub fn new(servers: PathBuf) -> Self {
        let root = servers.with_file_name("copies");
        Self { servers, root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn live(&self, id: &str) -> Result<PathBuf> {
        ensure!(
            !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "invalid server id {id:?}"
        );
        Ok(self.servers.join(id))
    }

    /// Whether the installer ran for the live data; the same file the supervisor keeps.
    pub fn installed(&self, id: &str) -> Result<PathBuf> {
        Ok(self.live(id)?.with_extension("installed"))
    }

    pub fn path(&self, id: &str, copy: Copy) -> Result<PathBuf> {
        Ok(self.folder(id)?.join(copy.name()))
    }

    /// The remembered hashes of a copy, or of the live data.
    pub fn hashes(&self, id: &str, copy: Option<Copy>) -> Result<PathBuf> {
        Ok(self.folder(id)?.join(format!("{}.hashes", copy.map_or("live", Copy::name))))
    }

    /// Creates the server's folder here, closed to everyone but the agent.
    pub fn prepare(&self, id: &str) -> Result<()> {
        let folder = self.folder(id)?;
        let made = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder);
        made.context("cannot create the folder for the copy")
    }

    /// Makes `copy` the live data. Live data in its way is never lost: it takes the other place.
    pub fn adopt(&self, id: &str, copy: Copy) -> Result<()> {
        self.recover(id)?;
        let source = self.path(id, copy)?;
        ensure!(source.is_dir(), "this machine has no copy of the server");
        self.retire(id, if copy == Copy::Spare { Copy::Aside } else { Copy::Spare })?;
        std::fs::create_dir_all(&self.servers)?;
        shift(&self.marker(id, copy)?, &self.installed(id)?)?;
        shift(&self.hashes(id, Some(copy))?, &self.hashes(id, None)?)?;
        std::fs::rename(source, self.live(id)?).context("cannot put the copy in place")
    }

    /// Puts the live data away as `copy`; without any there is nothing to do.
    pub fn retire(&self, id: &str, copy: Copy) -> Result<()> {
        let live = self.live(id)?;
        if !live.is_dir() {
            return Ok(());
        }
        // Starting made the folder and failed before anything was in it.
        if std::fs::read_dir(&live)?.next().is_none() {
            std::fs::remove_dir(&live)?;
            return shift(&self.installed(id)?, Path::new(""));
        }
        self.prepare(id)?;
        let target = self.path(id, copy)?;
        if copy == Copy::Aside && target.exists() {
            bail!("this machine still keeps other data of the server set aside; decide about it first");
        }
        let old = self.old(id)?;
        remove(&old)?;
        if target.exists() {
            std::fs::rename(&target, &old)?;
        }
        shift(&self.installed(id)?, &self.marker(id, copy)?)?;
        shift(&self.hashes(id, None)?, &self.hashes(id, Some(copy))?)?;
        std::fs::rename(live, target).context("cannot put the server's data away")?;
        remove(&old)
    }

    pub fn drop(&self, id: &str, copy: Copy) -> Result<()> {
        if copy == Copy::Spare {
            remove(&self.incoming(id)?)?;
            remove(&self.old(id)?)?;
        }
        remove(&self.path(id, copy)?)?;
        shift(&self.marker(id, copy)?, Path::new(""))?;
        shift(&self.hashes(id, Some(copy))?, Path::new(""))
    }

    /// Deletes every copy of a deleted server.
    pub fn forget(&self, id: &str) -> Result<()> {
        remove(&self.folder(id)?)
    }

    /// What this machine keeps set aside.
    pub fn asides(&self) -> Vec<SetAside> {
        let Ok(folders) = std::fs::read_dir(&self.root) else { return Vec::new() };
        let ids = folders.filter_map(|folder| folder.ok()?.file_name().into_string().ok());
        ids.filter_map(|id| self.aside(&id)).collect()
    }

    pub fn aside(&self, id: &str) -> Option<SetAside> {
        let path = self.path(id, Copy::Aside).ok().filter(|path| path.is_dir())?;
        let root = Dir::open_ambient_dir(path, ambient_authority()).ok()?;
        let entries = walk(&root, &excluded(&[]).ok()?).ok()?;
        let files = || entries.iter().filter(|entry| entry.kind() == TransferKind::File);
        Some(SetAside {
            server_id: id.to_owned(),
            bytes: files().map(|entry| entry.size).sum(),
            modified_at: files().map(|entry| entry.modified_ns).max().unwrap_or(0) / 1_000_000_000,
        })
    }

    /// Finishes a swap the machine went down in.
    pub(super) fn recover(&self, id: &str) -> Result<()> {
        let (spare, old) = (self.path(id, Copy::Spare)?, self.old(id)?);
        if old.exists() && !spare.exists() {
            std::fs::rename(old, spare)?;
            return Ok(());
        }
        remove(&old)
    }

    pub(super) fn parts(&self, id: &str) -> Result<PathBuf> {
        self.prepare(id)?;
        Ok(self.incoming(id)?.join("parts"))
    }

    /// An empty place to put a copy together.
    pub(super) fn fresh_tree(&self, id: &str) -> Result<PathBuf> {
        let tree = self.incoming(id)?.join("tree");
        remove(&tree)?;
        std::fs::create_dir_all(&tree)?;
        Ok(tree)
    }

    /// The copy just put together becomes the spare.
    pub(super) fn replace_spare(&self, id: &str, installed: bool) -> Result<()> {
        let (spare, old) = (self.path(id, Copy::Spare)?, self.old(id)?);
        if spare.exists() {
            std::fs::rename(&spare, &old)?;
        }
        std::fs::rename(self.incoming(id)?.join("tree"), &spare)?;
        let marker = self.marker(id, Copy::Spare)?;
        if installed {
            std::fs::write(marker, b"")?;
        } else {
            shift(&marker, Path::new(""))?;
        }
        remove(&self.incoming(id)?)?;
        remove(&old)
    }

    fn folder(&self, id: &str) -> Result<PathBuf> {
        // Checked by the same rule as the live path.
        self.live(id)?;
        Ok(self.root.join(id))
    }

    fn marker(&self, id: &str, copy: Copy) -> Result<PathBuf> {
        Ok(self.folder(id)?.join(format!("{}.installed", copy.name())))
    }

    fn incoming(&self, id: &str) -> Result<PathBuf> {
        Ok(self.folder(id)?.join("incoming"))
    }

    fn old(&self, id: &str) -> Result<PathBuf> {
        Ok(self.folder(id)?.join("spare.old"))
    }
}

/// Moves a small file that may not exist, replacing the other; an empty target deletes it.
fn shift(from: &Path, to: &Path) -> Result<()> {
    let deleted = |path: &Path| match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    if to.as_os_str().is_empty() {
        return Ok(deleted(from)?);
    }
    match std::fs::rename(from, to) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(deleted(to)?),
        other => Ok(other?),
    }
}

/// Deletes a folder if it is there. Links in it are deleted, not followed.
fn remove(folder: &Path) -> Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("cannot delete {}", folder.display()))
        }
        _ => Ok(()),
    }
}
