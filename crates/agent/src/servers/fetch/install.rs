//! One file downloaded into a server's data directory: a plugin or a mod.

use std::path::{Path, PathBuf};

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::{DownloadFile, RemoteFile, file_reply};

use crate::servers::browse::{entry, explain, give_to_game, refuse_link};

/// Downloads one file; failures come back as a message for the user.
pub async fn download(root: PathBuf, request: DownloadFile) -> file_reply::Result {
    match fetch(root, request).await {
        Ok(()) => file_reply::Result::Done(true),
        Err(message) => file_reply::Result::Error(message),
    }
}

async fn fetch(root: PathBuf, request: DownloadFile) -> Result<(), String> {
    let remote = RemoteFile { url: request.url, sha512: request.sha512, sha1: request.sha1, size: 0 };
    super::check(&remote)?;
    let target = entry(&request.path)?;
    let replace = if request.replace.is_empty() { None } else { Some(entry(&request.replace)?) };
    let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = target.with_file_name(format!(".{name}.part"));

    let (path, prepared) = (request.path.clone(), (target.clone(), temp.clone()));
    let (dir, file) = blocking(move || prepare(&root, &path, &prepared.0, &prepared.1)).await?;
    let streamed = super::save(&remote, file, request.max_bytes).await;
    blocking(move || finish(&dir, &request.path, streamed, &temp, &target, replace.as_deref())).await
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(work).await.map_err(|_| "The download was interrupted.".to_owned())?
}

/// Opens the data directory, creates the target's folder if needed and an empty temporary file next to it.
fn prepare(root: &Path, path: &str, target: &Path, temp: &Path) -> Result<(Dir, std::fs::File), String> {
    let dir = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|_| "This server has no files yet: start it once.".to_owned())?;
    if let Some(folder) = target.parent().filter(|folder| !folder.as_os_str().is_empty())
        && dir.symlink_metadata(folder).is_err()
    {
        dir.create_dir(folder).map_err(|error| explain(path, error))?;
        let handle = dir.open(folder).map_err(|error| explain(path, error))?;
        give_to_game(&dir, &handle.into_std()).map_err(|error| explain(path, error))?;
    }
    refuse_link(&dir, target, path)?;
    if dir.symlink_metadata(target).is_ok_and(|meta| meta.is_dir()) {
        return Err(format!("{path} is a folder"));
    }
    refuse_link(&dir, temp, path)?;
    let file = dir.create(temp).map_err(|error| explain(path, error))?.into_std();
    give_to_game(&dir, &file).map_err(|error| explain(path, error))?;
    Ok((dir, file))
}

/// Puts a verified download in place, removing the version it replaces; drops the temporary file otherwise.
fn finish(
    dir: &Dir,
    path: &str,
    streamed: Result<(), String>,
    temp: &Path,
    target: &Path,
    replace: Option<&Path>,
) -> Result<(), String> {
    if let Err(message) = streamed {
        let _ = dir.remove_file(temp);
        return Err(message);
    }
    // The new file goes in first, so a failure never leaves the server with neither version.
    dir.rename(temp, dir, target).map_err(|error| {
        let _ = dir.remove_file(temp);
        explain(path, error)
    })?;
    match replace.filter(|old| *old != target).map(|old| dir.remove_file(old)) {
        Some(Err(error)) if error.kind() != std::io::ErrorKind::NotFound => Err(explain(path, error)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checked_download_replaces_the_old_version_and_a_failed_one_leaves_nothing() {
        let root = std::env::temp_dir().join(format!("demand-fetch-{}", std::process::id()));
        std::fs::create_dir_all(root.join("plugins")).unwrap();
        let dir = Dir::open_ambient_dir(&root, ambient_authority()).unwrap();
        let (temp, target, old) =
            (Path::new("plugins/.b.jar.part"), Path::new("plugins/b.jar"), Path::new("plugins/a.jar"));
        std::fs::write(root.join(old), "old").unwrap();

        std::fs::write(root.join(temp), "bad").unwrap();
        let failed = finish(&dir, "plugins/b.jar", Err("mismatch".into()), temp, target, Some(old));
        assert!(failed.is_err() && !root.join(temp).exists() && !root.join(target).exists() && root.join(old).exists());

        std::fs::write(root.join(temp), "new").unwrap();
        finish(&dir, "plugins/b.jar", Ok(()), temp, target, Some(old)).unwrap();
        assert_eq!(std::fs::read_to_string(root.join(target)).unwrap(), "new");
        assert!(!root.join(old).exists() && !root.join(temp).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
