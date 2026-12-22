//! Archives unpacked into a new folder, from the data directory or from a file server.

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::unpack_archive::Source;
use demand_protocol::v1::{UnpackArchive, file_reply};
use zip::ZipArchive;

use super::archive::{Limits, broken, plan, too_large};
use super::site::Site;
use super::unfinished;
use crate::servers::browse::explain;
use crate::servers::fetch;

/// Unpacks one archive; failures come back as a message for the user.
pub async fn unpack(root: PathBuf, request: UnpackArchive) -> file_reply::Result {
    match run(root, request).await {
        Ok(()) => file_reply::Result::Done(true),
        Err(message) => file_reply::Result::Error(message),
    }
}

async fn run(root: PathBuf, mut request: UnpackArchive) -> Result<(), String> {
    match request.source.take() {
        Some(Source::Path(path)) => {
            blocking(move || {
                let dir = open(&root)?;
                let site = Site { dir: &dir };
                let archive = site.entry(&path)?;
                let meta = dir.symlink_metadata(&archive).map_err(|error| explain(&path, error))?;
                if !meta.is_file() {
                    return Err(format!("{path} is not a file"));
                }
                let file = dir.open(&archive).map_err(|error| explain(&path, error))?.into_std();
                extract(&root, &site, file, &request)?;
                dir.remove_file(&archive).map_err(|error| explain(&path, error))
            })
            .await
        }
        Some(Source::Remote(remote)) => {
            fetch::check(&remote)?;
            let (at, to) = (root.clone(), request.to.clone());
            let (temp, file) = blocking(move || {
                let dir = open(&at)?;
                let site = Site { dir: &dir };
                let target = site.entry(&to)?;
                if site.exists(&target) {
                    return Err(format!("{to} already exists"));
                }
                Site::room(&at, remote.size)?;
                let temp = unfinished(&target, "zip");
                site.make_parents(&target)?;
                site.clear(&temp).map_err(|error| explain(&to, error))?;
                let file = site.make_file(&temp).map_err(|error| explain(&to, error))?;
                Ok((temp, (file, remote)))
            })
            .await?;
            let (file, remote) = file;
            let saved = fetch::save(&remote, file, 0).await;
            blocking(move || {
                let dir = open(&root)?;
                let site = Site { dir: &dir };
                let unpacked = saved.and_then(|()| {
                    let file = dir.open(&temp).map_err(|error| explain(&request.to, error))?.into_std();
                    extract(&root, &site, file, &request)
                });
                let _ = dir.remove_file(&temp);
                unpacked
            })
            .await
        }
        None => Err("No archive was named.".into()),
    }
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(work).await.map_err(|_| "Unpacking was interrupted.".to_owned())?
}

fn open(root: &Path) -> Result<Dir, String> {
    Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|_| "This server has no files yet: start it once.".to_owned())
}

fn extract(root: &Path, site: &Site, file: std::fs::File, request: &UnpackArchive) -> Result<(), String> {
    let target = site.entry(&request.to)?;
    if site.exists(&target) {
        return Err(format!("{} already exists", request.to));
    }
    let limits = Limits::new(request.max_bytes, request.max_files);
    let mut archive = ZipArchive::new(io::BufReader::new(file)).map_err(broken)?;
    let (items, bytes) = plan(&mut archive, &request.holding, &limits)?;
    Site::room(root, bytes)?;

    let failed = |error| explain(&request.to, error);
    let temp = unfinished(&target, "part");
    site.make_parents(&target)?;
    site.clear(&temp).map_err(failed)?;
    let written = site.make_folder(&temp).map_err(failed).and_then(|()| {
        // What the archive states can be a lie, so the bytes that really come out are counted too.
        let mut left = limits.bytes;
        for item in items {
            let path = temp.join(&item.path);
            if item.folder {
                if !site.exists(&path) {
                    site.make_parents(&path)?;
                    site.make_folder(&path).map_err(failed)?;
                }
                continue;
            }
            site.make_parents(&path)?;
            let mut entry = archive.by_index(item.index).map_err(broken)?;
            let mut file = site.make_file(&path).map_err(|error| explain(&item.path.to_string_lossy(), error))?;
            let copied = io::copy(&mut (&mut entry).take(left + 1), &mut file)
                .map_err(|error| format!("Cannot unpack {}: {error}", item.path.display()))?;
            if copied > left {
                return Err(too_large(&limits));
            }
            left -= copied;
        }
        site.dir.rename(&temp, site.dir, &target).map_err(failed)
    });
    if written.is_err() {
        let _ = site.clear(&temp);
    }
    written
}
