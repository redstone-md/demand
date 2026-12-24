//! The server's files on the host: who owns them, and paths the agent may touch as root.

use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};

use super::docker::CONTAINER_USER;

/// Gives the data to the user the game runs as; installers and patches leave root-owned files.
pub async fn own(data: &Path) -> Result<()> {
    let data = data.to_owned();
    tokio::task::spawn_blocking(move || chown_tree(&data)).await?.context("cannot hand the data to the game user")
}

fn chown_tree(path: &Path) -> std::io::Result<()> {
    let meta = path.symlink_metadata()?;
    // Even a chown that changes nothing marks the file as changed, and a copy would read it all again.
    if (meta.uid(), meta.gid()) != (CONTAINER_USER, CONTAINER_USER) {
        std::os::unix::fs::lchown(path, Some(CONTAINER_USER), Some(CONTAINER_USER))?;
    }
    if meta.is_dir() {
        for entry in std::fs::read_dir(path)? {
            chown_tree(&entry?.path())?;
        }
    }
    Ok(())
}

/// The container's `/etc/passwd`, written under `root`. Images do not name the user the game runs as, and some
/// games, Valheim among them, crash when they look their user up.
pub async fn passwd(root: &Path) -> Result<PathBuf> {
    let path = root.join("container.passwd");
    let text = format!(
        "root:x:0:0:root:/root:/bin/sh\ncontainer:x:{CONTAINER_USER}:{CONTAINER_USER}::/home/container:/bin/sh\n"
    );
    // Rewriting it on every start would empty it for a moment under the servers that run.
    if tokio::fs::read_to_string(&path).await.ok().as_deref() != Some(&text) {
        tokio::fs::write(&path, text).await.context("cannot write the container's user list")?;
    }
    Ok(path)
}

/// `root` joined with a relative path that cannot leave it, lexically or through a symbolic link.
///
/// The game owns its files and can plant links; the agent runs as root, so a followed link
/// would let a server read or overwrite any file on the machine.
pub fn inside(root: &Path, relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative.trim_start_matches('/'));
    if path.components().any(|part| !matches!(part, Component::Normal(_))) {
        bail!("{relative} is outside the server's files");
    }
    let mut current = root.to_owned();
    for part in path.components() {
        current.push(part);
        match current.symlink_metadata() {
            Ok(meta) if meta.file_type().is_symlink() => bail!("{relative} goes through a symbolic link"),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
            Err(error) => return Err(error).with_context(|| format!("cannot check {relative}")),
        }
    }
    Ok(root.join(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_that_leave_the_server_directory_are_refused() {
        let root = std::env::temp_dir().join(format!("demand-files-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::os::unix::fs::symlink("/etc", root.join("link")).unwrap();
        assert!(inside(&root, "../etc/passwd").is_err());
        assert!(inside(&root, "link/passwd").is_err());
        assert_eq!(inside(&root, "/config/a.txt").unwrap(), root.join("config/a.txt"));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
