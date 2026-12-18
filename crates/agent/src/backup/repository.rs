//! Opening a server's restic repository in the owner's storage through OpenDAL, creating it on first use.

use std::collections::BTreeMap;
use std::path::{Component, Path};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use demand_protocol::v1::{BackupRepository, S3Location, backup_repository};
use rustic_backend::OpenDALBackend;
use rustic_core::{
    ConfigOptions, Credentials, FileType, Id, KeyOptions, OpenStatus, Repository, RepositoryBackends,
    RepositoryOptions, WriteBackend,
};

use super::progress::Reporter;

/// zstd level 3: restic's default, a fair trade of CPU for size on small machines.
const COMPRESSION: i32 = 3;
const DEFAULT_REGION: &str = "us-east-1";
const PROBE: &[u8] = b"demand storage check\n";

/// The storage behind a repository; kept to read packs back when verifying.
pub fn backend(repository: &BackupRepository) -> Result<Arc<dyn WriteBackend>> {
    let location = repository.location.as_ref().context("the request names no storage")?;
    let backend = match location {
        backup_repository::Location::S3(s3) => OpenDALBackend::new("s3", s3_options(s3)),
        backup_repository::Location::Local(local) => {
            let path = Path::new(&local.path);
            if !path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir)) {
                bail!("the backup folder must be an absolute path without `..`");
            }
            OpenDALBackend::new("fs", BTreeMap::from([("root".to_owned(), local.path.clone())]))
        }
    };
    Ok(Arc::new(backend.map_err(|error| anyhow::anyhow!("{error}"))?))
}

/// OpenDAL settings for an S3 location. Only what the user entered counts: by default OpenDAL would also read
/// the agent machine's `AWS_*` variables, `~/.aws` profile and EC2 metadata, so an AWS target (no endpoint)
/// could land at another endpoint or be signed with the machine's own credentials.
fn s3_options(s3: &S3Location) -> BTreeMap<String, String> {
    let region = if s3.region.is_empty() { DEFAULT_REGION } else { &s3.region };
    let mut options = BTreeMap::from([
        ("bucket".to_owned(), s3.bucket.clone()),
        ("root".to_owned(), format!("/{}", s3.root.trim_matches('/'))),
        ("access_key_id".to_owned(), s3.access_key_id.clone()),
        ("secret_access_key".to_owned(), s3.secret_access_key.clone()),
        ("region".to_owned(), region.to_owned()),
        ("disable_config_load".to_owned(), "true".to_owned()),
        ("disable_ec2_metadata".to_owned(), "true".to_owned()),
    ]);
    if !s3.endpoint.is_empty() {
        options.insert("endpoint".into(), s3.endpoint.trim_end_matches('/').to_owned());
    }
    options
}

/// A repository handle with Demand's options: its cache lives in `cache`, progress goes to `reporter`.
pub struct Store {
    pub backend: Arc<dyn WriteBackend>,
    repository: Repository<()>,
    credentials: Credentials,
}

impl Store {
    pub fn new(request: &BackupRepository, cache: &Path, reporter: &Reporter) -> Result<Self> {
        let backend = backend(request)?;
        let options = RepositoryOptions::default().cache_dir(cache.to_owned());
        let backends = RepositoryBackends::new(backend.clone(), None);
        let repository = Repository::new_with_progress(&options, &backends, reporter.clone()).map_err(rustic)?;
        Ok(Self { backend, repository, credentials: Credentials::password(&request.password) })
    }

    /// Whether the repository has been created.
    pub fn exists(&self) -> Result<bool> {
        Ok(self.repository.config_id().map_err(rustic)?.is_some())
    }

    pub fn open(self) -> Result<Repository<OpenStatus>> {
        self.repository.open(&self.credentials).map_err(rustic).context("cannot open the backup repository")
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
}

/// Writes, reads back and deletes a small file under `.demand-check` at the location.
pub fn check(request: &BackupRepository) -> Result<()> {
    let mut probe = request.clone();
    match probe.location.as_mut() {
        Some(backup_repository::Location::S3(s3)) => {
            s3.root = format!("{}/.demand-check", s3.root.trim_end_matches('/'))
        }
        Some(backup_repository::Location::Local(local)) => {
            local.path = format!("{}/.demand-check", local.path.trim_end_matches('/'))
        }
        None => bail!("the request names no storage"),
    }
    let backend = backend(&probe)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_ignores_the_machines_aws_configuration() {
        let location = S3Location { bucket: "b".into(), root: "/owner/server/".into(), ..S3Location::default() };
        let options = s3_options(&location);
        assert_eq!(options["disable_config_load"], "true");
        assert_eq!(options["disable_ec2_metadata"], "true");
        assert_eq!(options["root"], "/owner/server");
        assert_eq!(options["region"], DEFAULT_REGION);
        assert!(!options.contains_key("endpoint"));
    }
}
