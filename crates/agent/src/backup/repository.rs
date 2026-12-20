//! The storage a request names, as the shared backup code opens it.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use demand_backup_core::{Location, S3Location, SharedToken, Store, TokenBackend};
use demand_protocol::v1::{BackupRepository, DiskSpace, backup_repository};
use rustic_core::WriteBackend;

use super::progress::Reporter;

/// The location the request names.
pub fn location(repository: &BackupRepository) -> Result<Location> {
    Ok(match repository.location.as_ref().context("the request names no storage")? {
        backup_repository::Location::S3(s3) => Location::S3(S3Location {
            endpoint: s3.endpoint.clone(),
            region: s3.region.clone(),
            bucket: s3.bucket.clone(),
            root: s3.root.clone(),
            access_key_id: s3.access_key_id.clone(),
            secret_access_key: s3.secret_access_key.clone(),
            session_token: s3.session_token.clone(),
        }),
        backup_repository::Location::Local(local) => Location::Local { path: local.path.clone() },
        backup_repository::Location::Oauth(drive) => Location::Drive {
            service: drive.service.clone(),
            root: drive.root.clone(),
            access_token: drive.access_token.clone(),
        },
    })
}

/// The request's repository with its cache in `cache` and progress going to `reporter`. A drive follows
/// `token`, which the control plane renews while a long job runs.
pub fn store(repository: &BackupRepository, cache: &Path, token: &SharedToken, reporter: &Reporter) -> Result<Store> {
    let location = location(repository)?;
    let backend: Arc<dyn WriteBackend> = match location {
        Location::Drive { .. } => Arc::new(TokenBackend::new(location, token.clone())?),
        _ => location.backend()?,
    };
    Store::with_backend(backend, &repository.password, Some(cache), reporter.clone())
}

/// Free and total space of the disk under a local folder; cloud storage reports its own through its API.
pub fn space(request: &BackupRepository) -> Option<DiskSpace> {
    let Some(backup_repository::Location::Local(local)) = request.location.as_ref() else { return None };
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    let disk = crate::disks::disk_of(&disks, Path::new(&local.path))?;
    Some(DiskSpace { total_bytes: disk.total_space(), free_bytes: disk.available_space() })
}
