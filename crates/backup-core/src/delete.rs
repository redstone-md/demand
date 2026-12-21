//! Deleting one server's repository, and nothing else, from the owner's storage.

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use opendal::layers::RetryLayer;
use opendal::options::{DeleteOptions, ListOptions};
use opendal::{ErrorKind, Operator};

use crate::Location;

/// Deletes the repository at `location`, whose folder must be named `server_id`. `must_exist` makes an absent
/// repository an error: backups were made, so the storage is not the one that holds them.
pub fn delete_repository(location: &Location, server_id: &str, must_exist: bool) -> Result<()> {
    let parent = parent_of(location, server_id)?;
    if let Location::Local { path } = location {
        // Checked before OpenDAL opens the storage, which creates a missing root.
        if !local_exists(Path::new(path.trim_end_matches('/')))? {
            return if must_exist { Err(anyhow!(ABSENT)) } else { Ok(()) };
        }
    }
    let (service, options) = parent.options()?;
    let operator = Operator::via_iter(service, options).context("cannot open the storage")?;
    let operator = operator.layer(RetryLayer::new().with_jitter());
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(delete_folder(&operator, server_id, must_exist))
}

/// The folder that holds the repository, once it is certain that `location` is the repository of `server_id`:
/// an empty or odd id would otherwise name the folder of every server.
fn parent_of(location: &Location, server_id: &str) -> Result<Location> {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if server_id.is_empty() || !server_id.chars().all(plain) {
        bail!("`{server_id}` is not a server id; nothing was deleted");
    }
    match location.split() {
        Some((parent, name)) if name == server_id => Ok(parent),
        _ => bail!("the folder is not the repository of server {server_id}; nothing was deleted"),
    }
}

/// Whether a local repository's folder is there. Behind a link the data would stay when only the link goes.
fn local_exists(folder: &Path) -> Result<bool> {
    match folder.symlink_metadata() {
        Ok(found) if found.is_symlink() => {
            bail!("{} is a link; delete the backups it leads to by hand", folder.display())
        }
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).context("cannot read the storage"),
    }
}

async fn delete_folder(operator: &Operator, name: &str, must_exist: bool) -> Result<()> {
    // The slash ends the prefix, so `ab/` never reaches a neighbour named `abc`.
    let folder = format!("{name}/");
    if is_empty(operator, &folder).await? {
        if must_exist {
            bail!(ABSENT);
        }
        return Ok(());
    }
    let recursive = DeleteOptions { recursive: true, ..DeleteOptions::default() };
    operator.delete_options(&folder, recursive).await.context("cannot delete the backups")?;
    if !is_empty(operator, &folder).await? {
        bail!("some of the backups are still in the storage; try again");
    }
    Ok(())
}

async fn is_empty(operator: &Operator, folder: &str) -> Result<bool> {
    let first = ListOptions { limit: Some(2), ..ListOptions::default() };
    match operator.list_options(folder, first).await {
        // Some services list the folder itself, even when it is empty.
        Ok(entries) => Ok(entries.iter().all(|entry| entry.path() == folder)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error).context("cannot list the backups"),
    }
}

const ABSENT: &str = "the backups are not in the storage; if it is a disk or a share, check that it is mounted";

#[cfg(test)]
mod tests {
    use opendal::services::Memory;

    use super::*;
    use crate::S3Location;

    async fn storage(files: &[&str]) -> Operator {
        let operator = Operator::new(Memory::default()).unwrap();
        for file in files {
            operator.write(file, "x").await.unwrap();
        }
        operator
    }

    #[tokio::test]
    async fn only_the_servers_own_folder_goes() {
        let operator = storage(&["ab/config", "ab/data/00/pack", "abc/config", "other/config", "notes.txt"]).await;
        delete_folder(&operator, "ab", true).await.unwrap();
        assert!(!operator.exists("ab/config").await.unwrap() && !operator.exists("ab/data/00/pack").await.unwrap());
        for kept in ["abc/config", "other/config", "notes.txt"] {
            assert!(operator.exists(kept).await.unwrap(), "{kept} stays");
        }
        let again = delete_folder(&operator, "ab", true).await.unwrap_err();
        assert!(again.to_string().contains("mounted"), "backups that were made are missed");
        delete_folder(&operator, "ab", false).await.unwrap();
    }

    #[test]
    fn a_path_that_is_not_the_servers_repository_is_refused() {
        let s3 = |root: &str| Location::S3(S3Location { root: root.into(), ..S3Location::default() });
        let local = |path: &str| Location::Local { path: path.into() };
        let Ok(Location::S3(parent)) = parent_of(&s3("account/s-1"), "s-1") else { panic!("the server's own") };
        assert_eq!(parent.root, "account");
        assert_eq!(parent_of(&local("/s-1"), "s-1").unwrap(), local("/"));
        for (location, id) in [
            (local("/backups/"), ""),
            (s3(""), ""),
            (local("/backups"), "s-1"),
            (local("/backups/.."), ".."),
            (s3("account/s-1/data"), "s-1"),
            (s3("account/a/b"), "a/b"),
        ] {
            assert!(parent_of(&location, id).is_err(), "{location:?} for `{id}`");
        }
    }
}
