//! A repository handle with Demand's options, and checks of the storage behind it.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use rustic_core::repofile::SnapshotFile;
use rustic_core::{
    ConfigOptions, Credentials, FileType, Id, KeyOptions, OpenStatus, ProgressBars, Repository, RepositoryBackends,
    RepositoryOptions, WriteBackend,
};

use crate::Location;

/// zstd level 3: restic's default, a fair trade of CPU for size on small machines.
const COMPRESSION: i32 = 3;
const PROBE: &[u8] = b"demand storage check\n";

/// An unopened repository: the backend is reachable, the password is not checked yet.
pub struct Store {
    pub backend: Arc<dyn WriteBackend>,
    repository: Repository<()>,
    credentials: Credentials,
}

/// The repository is there, and its password is another one.
#[derive(Debug)]
pub struct WrongPassword;

impl std::fmt::Display for WrongPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cannot open the backup repository: its password is not the one given")
    }
}

impl std::error::Error for WrongPassword {}

impl Store {
    /// `cache` is where rustic keeps its local cache; `None` reads everything from the storage.
    pub fn new(location: &Location, password: &str, cache: Option<&Path>, progress: impl ProgressBars) -> Result<Self> {
        Self::with_backend(location.backend()?, password, cache, progress)
    }

    /// The same over a backend the caller opened, such as a [`crate::TokenBackend`].
    pub fn with_backend(
        backend: Arc<dyn WriteBackend>,
        password: &str,
        cache: Option<&Path>,
        progress: impl ProgressBars,
    ) -> Result<Self> {
        let options = match cache {
            Some(cache) => RepositoryOptions::default().cache_dir(cache.to_owned()),
            None => RepositoryOptions::default().no_cache(true),
        };
        let backends = RepositoryBackends::new(backend.clone(), None);
        let repository = Repository::new_with_progress(&options, &backends, progress).map_err(rustic)?;
        Ok(Self { backend, repository, credentials: Credentials::password(password) })
    }

    /// Whether the repository has been created.
    pub fn exists(&self) -> Result<bool> {
        Ok(self.repository.config_id().map_err(rustic)?.is_some())
    }

    pub fn open(self) -> Result<Repository<OpenStatus>> {
        self.repository.open(&self.credentials).map_err(|error| match error.is_incorrect_password() {
            true => anyhow::Error::new(WrongPassword),
            false => rustic(error).context("cannot open the backup repository"),
        })
    }

    /// Opens the repository, creating it first if the location is empty.
    pub fn open_or_init(self) -> Result<Repository<OpenStatus>> {
        if self.exists()? {
            return self.open();
        }
        let config = ConfigOptions::default().set_compression(COMPRESSION);
        self.repository
            .init(&self.credentials, &KeyOptions::default(), &config)
            .map_err(rustic)
            .context("cannot create the backup repository")
    }

    /// Every snapshot, newest first; none when the repository does not exist yet.
    pub fn snapshots(self) -> Result<Vec<SnapshotFile>> {
        if !self.exists()? {
            return Ok(Vec::new());
        }
        Ok(newest_first(self.open()?.get_all_snapshots().map_err(rustic)?))
    }
}

pub(crate) fn newest_first(mut snapshots: Vec<SnapshotFile>) -> Vec<SnapshotFile> {
    snapshots.sort_unstable_by(|a, b| b.time.cmp(&a.time));
    snapshots
}

/// The bytes the repository's packs take in the storage; packs hold nearly all of a repository.
pub fn size(backend: &dyn WriteBackend) -> Result<u64> {
    let packs = backend.list_with_size(FileType::Pack).map_err(rustic)?;
    Ok(packs.into_iter().map(|(_, size)| u64::from(size)).sum())
}

/// Writes, reads back and deletes a small file under `.demand-check` at the location.
pub fn probe(location: &Location) -> Result<()> {
    let backend = location.child(".demand-check").backend()?;
    let id = Id::default();
    backend.write_bytes(FileType::Config, &id, false, PROBE.to_vec().into()).map_err(rustic).context("cannot write")?;
    let read = backend.read_full(FileType::Config, &id).map_err(rustic).context("cannot read back");
    backend.remove(FileType::Config, &id, false).map_err(rustic).context("cannot delete")?;
    if read?.as_ref() != PROBE {
        bail!("the file read back differs from the one written");
    }
    Ok(())
}

/// rustic's errors carry their context in `Display`; anyhow keeps it as the message.
pub fn rustic(error: Box<rustic_core::RusticError>) -> anyhow::Error {
    anyhow::anyhow!("{error}")
}
