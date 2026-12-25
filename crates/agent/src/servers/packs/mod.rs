//! Modpacks: `ServerSpec.pack` installed into the data directory before the start, when it is not the pack that
//! is there already. Everything is downloaded and checked first; only then the server's files change.

mod apply;
pub(super) mod contents;
pub(super) mod download;
mod installer;
mod marker;
pub(super) mod sides;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::Duration;

use anyhow::{Result, anyhow};
use demand_protocol::v1::Pack;

use super::trees::site::Site;
use super::{Supervisor, lock};
use apply::{Change, Report};
use contents::{Contents, Source};
use download::{CACHE, Queue, open};
use marker::Installed;
pub(super) use sides::Mod;

/// How often a running download is reported.
const REPORT: Duration = Duration::from_secs(3);
/// Names listed in one console line.
const LISTED: usize = 30;
const KEPT: &str = "Kept because you or the game changed them";
/// Said when a start came without the files this machine needs.
pub const UNRESOLVED: &str = "The list of the modpack's files could not be loaded, and this version is not installed here. Start the server again.";

/// What a start has to do for the server's pack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// The installer has to set up another loader or game version.
    pub loader: bool,
    pub files: bool,
}

/// Compares the pack with what is installed in `data`.
pub async fn needs(data: &Path, pack: &Pack) -> Result<Needs> {
    let (data, id, loader) = (data.to_owned(), pack.id.clone(), pack.loader.clone());
    let installed = blocking(move || Ok(Installed::read(&open(&data)?))).await.map_err(|error| anyhow!(error))?;
    Ok(Needs { loader: installed.loader != loader, files: installed.id != id })
}

/// Notes the loader the installer set up; an empty one says it is about to change.
pub async fn note_loader(data: &Path, loader: &str) -> Result<()> {
    let (data, loader) = (data.to_owned(), loader.to_owned());
    let noted = blocking(move || {
        let dir = open(&data)?;
        Installed { loader, ..Installed::read(&dir) }.write(&dir)
    });
    noted.await.map_err(|error| anyhow!(error))
}

/// Notes the files the installer brought as those of `pack`.
pub async fn adopt(data: &Path, pack: &Pack) -> Result<()> {
    let (data, id, loader) = (data.to_owned(), pack.id.clone(), pack.loader.clone());
    blocking(move || installer::adopt(&data, id, loader)).await.map_err(|error| anyhow!(error))
}

impl Supervisor {
    /// Installs `pack`; returns false when the server was asked to stop meanwhile. What is downloaded by then
    /// stays for the next start.
    pub(super) async fn install_pack(&self, id: &str, data: &Path, pack: Pack) -> Result<bool> {
        self.tell(id, &format!("Installing {}", pack.title));
        self.tell_list(id, "Left out, they run only in the player's game", &pack.left_out);
        let installed = self.replace_pack(id, data, pack).await.map_err(|error| anyhow!("The modpack: {error}"))?;
        if let Some(report) = &installed {
            self.tell(
                id,
                &format!("The modpack is installed: {} files written, {} removed.", report.written, report.removed),
            );
            self.tell_list(id, KEPT, &report.kept);
        }
        Ok(installed.is_some())
    }

    /// Clears the way for a pack the egg's installer brings: what the one before left goes first.
    pub(super) async fn make_way(&self, id: &str, data: &Path, pack: &Pack) -> Result<()> {
        self.tell(id, &format!("Installing {}", pack.title));
        let root = data.to_owned();
        let report = blocking(move || installer::prepare(&root)).await.map_err(|error| anyhow!(error))?;
        self.tell_list(id, KEPT, &report.kept);
        Ok(())
    }

    async fn replace_pack(&self, id: &str, data: &Path, pack: Pack) -> Result<Option<Report>, String> {
        let (root, wanted) = (data.to_owned(), pack.clone());
        let queue = blocking(move || {
            let dir = open(&root)?;
            let before = Installed::read(&dir);
            let change = Change { site: Site { dir: &dir }, before: &before, first: false };
            Queue::of(&root, &dir, &wanted, |path, remote| {
                !remote.sha1.is_empty()
                    && change.present(path).is_some_and(|sha1| sha1.eq_ignore_ascii_case(&remote.sha1))
            })
        })
        .await?;
        if queue.len() > 0 && !self.download(id, data, queue).await? {
            return Ok(None);
        }
        self.tell(id, "Unpacking the modpack");
        let root = data.to_owned();
        let (report, dropped) = blocking(move || put_in_place(&root, &pack)).await?;
        self.tell_list(id, "Left out, their own metadata says they run only in the player's game", &dropped);
        Ok(Some(report))
    }

    /// Runs the downloads, reporting them, until they end or the server is asked to stop.
    async fn download(&self, id: &str, data: &Path, queue: Queue) -> Result<bool, String> {
        let mib = |bytes: u64| bytes.div_ceil(1 << 20);
        let (count, bytes) = (queue.len(), queue.bytes);
        self.tell(id, &format!("Downloading {}, {} MiB", files_of(count), mib(bytes)));
        let (had, had_bytes) = download::progress(data);
        let running = queue.run(data);
        tokio::pin!(running);
        let mut last = 0;
        loop {
            tokio::select! {
                ended = &mut running => return ended.map(|()| true),
                () = tokio::time::sleep(REPORT) => {}
            }
            if lock(&self.inner.halted).contains(id) || lock(&self.inner.removed).contains(id) {
                return Ok(false);
            }
            let root = data.to_owned();
            let (files, now) = blocking(move || Ok(download::progress(&root))).await?;
            let now = now.saturating_sub(had_bytes);
            if now != last {
                let files = files.saturating_sub(had).min(count);
                self.tell(
                    id,
                    &format!("Downloaded {files} of {}, {} of {} MiB", files_of(count), mib(now), mib(bytes)),
                );
                last = now;
            }
        }
    }

    fn tell(&self, id: &str, line: &str) {
        self.print(id, |output| output.push(id, &format!("[Demand] {line}\n")));
    }

    pub(super) fn tell_list(&self, id: &str, title: &str, names: &[String]) {
        if names.is_empty() {
            return;
        }
        let shown: Vec<&str> = names.iter().take(LISTED).map(|name| name.rsplit('/').next().unwrap_or(name)).collect();
        let more = if names.len() > LISTED { format!(" and {} more", names.len() - LISTED) } else { String::new() };
        self.tell(id, &format!("{title} ({}): {}{more}", names.len(), shown.join(", ")));
    }
}

fn files_of(count: usize) -> String {
    format!("{count} file{}", if count == 1 { "" } else { "s" })
}

/// Changes the server's files to the downloaded pack; returns the client mods it left out.
fn put_in_place(root: &Path, pack: &Pack) -> Result<(Report, Vec<String>), String> {
    let dir = open(root)?;
    let before = installer::noted(&dir)?;
    let change = Change { site: Site { dir: &dir }, before: &before, first: false };
    let mut contents = Contents::read(&dir, pack, |path| change.present(path))?;
    let dropped = if pack.drop_client_mods { drop_client_mods(&dir, &mut contents)? } else { Vec::new() };
    Site::room(root, contents.bytes)?;
    let report = apply::replace(&dir, before, &mut contents, &pack.id)?;
    installer::forget(&dir)?;
    let site = Site { dir: &dir };
    site.clear(Path::new(CACHE)).map_err(|error| super::browse::explain(CACHE, error))?;
    Ok((report, dropped))
}

fn drop_client_mods(dir: &cap_std::fs::Dir, contents: &mut Contents) -> Result<Vec<String>, String> {
    let mut mods = Vec::new();
    for (path, item) in contents.items.iter().filter(|(path, _)| path.starts_with("mods/") && path.ends_with(".jar")) {
        let info = match &item.source {
            Source::Download(cached) => sides::read(contents::open(dir, cached)?),
            Source::Present => sides::read(contents::open(dir, Path::new(path))?),
            Source::Entry(index) => {
                let Some(archive) = contents.archive.as_mut() else { continue };
                sides::read(contents::bytes(archive, *index)?)
            }
        };
        mods.extend(info.map(|info| (path.clone(), info)));
    }
    let dropped = sides::client_only(&mods);
    for path in &dropped {
        contents.items.remove(path);
    }
    Ok(dropped)
}

pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(work).await.map_err(|_| "The install was interrupted.".to_owned())?
}
