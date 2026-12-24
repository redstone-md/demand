//! A pack's files downloaded into a folder of the data directory, several at a time. Each gets its final name
//! only once its digest matched, so an interrupted install goes on where it stopped.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::GATEWAY_FILE;
use demand_protocol::v1::{Pack, RemoteFile};
use futures_util::{StreamExt, TryStreamExt, stream};

use super::blocking;
use crate::servers::browse::explain;
use crate::servers::fetch;
use crate::servers::trees::site::Site;

pub const CACHE: &str = ".demand/pack";
/// Feed The Beast lists every small config on its own, so many are on their way at once.
const PARALLEL: usize = 16;
const ATTEMPTS: u32 = 3;
const MAX_FILES: usize = 40_000;
/// Larger packs do not exist; this bounds a misbehaving control plane.
const MAX_BYTES: u64 = 40 << 30;
/// The size a list states can be off, so a file may be somewhat larger; its digest decides.
const LEEWAY: u64 = 64 << 20;

/// Where a verified download is kept: its digest is its name.
pub fn cached(file: &RemoteFile) -> PathBuf {
    let digest = if file.sha512.is_empty() { &file.sha1 } else { &file.sha512 };
    Path::new(CACHE).join(digest.to_ascii_lowercase())
}

/// What still has to be downloaded.
pub struct Queue {
    files: Vec<RemoteFile>,
    pub bytes: u64,
}

impl Queue {
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Checks everything the pack names, then lists what is neither in the cache nor, by `present`, in place.
    pub fn of(
        root: &Path,
        dir: &Dir,
        pack: &Pack,
        present: impl Fn(&str, &RemoteFile) -> bool,
    ) -> Result<Self, String> {
        if pack.files.len() > MAX_FILES {
            return Err("The pack lists too many files.".into());
        }
        let site = Site { dir };
        site.make_parents(&Path::new(CACHE).join("x"))?;
        let mut wanted = BTreeMap::new();
        for file in &pack.files {
            let remote = file.file.as_ref().ok_or("The pack lists a file without an address.")?;
            fetch::check(remote).map_err(|error| format!("{}: {error}", file.path))?;
            site.entry(&file.path)?;
            if !present(&file.path, remote) {
                wanted.insert(cached(remote), remote);
            }
        }
        if let Some(archive) = &pack.archive {
            fetch::check(archive)?;
            wanted.insert(cached(archive), archive);
        }
        let files: Vec<_> =
            wanted.into_iter().filter(|(path, _)| !site.exists(path)).map(|(_, file)| file.clone()).collect();
        let bytes = files.iter().fold(0u64, |total, file| total.saturating_add(file.size));
        if bytes > MAX_BYTES {
            return Err("The pack is larger than this agent installs.".into());
        }
        // The downloads and, at worst, what comes out of the archive.
        Site::room(root, bytes.saturating_add(pack.archive.as_ref().map_or(0, |archive| archive.size)))?;
        Ok(Self { files, bytes })
    }

    pub async fn run(self, root: &Path) -> Result<(), String> {
        stream::iter(self.files.into_iter().map(|file| one(root.to_owned(), file)))
            .buffer_unordered(PARALLEL)
            .try_collect::<Vec<()>>()
            .await
            .map(drop)
    }
}

async fn one(root: PathBuf, remote: RemoteFile) -> Result<(), String> {
    let (done, temp) = (cached(&remote), cached(&remote).with_extension("part"));
    let uploaded = remote.url.starts_with(GATEWAY_FILE);
    let name = if uploaded { "the pack" } else { remote.url.rsplit('/').next().unwrap_or_default() }.to_owned();
    for attempt in 1.. {
        let (at, to) = (root.clone(), temp.clone());
        let file = blocking(move || {
            let dir = open(&at)?;
            let site = Site { dir: &dir };
            site.clear(&to).map_err(|error| explain(CACHE, error))?;
            site.make_file(&to).map_err(|error| explain(CACHE, error))
        })
        .await?;
        let limit = if remote.size == 0 { 0 } else { remote.size.saturating_add(LEEWAY) };
        match fetch::save(&remote, file, limit).await {
            Ok(()) => break,
            Err(error) if attempt == ATTEMPTS => return Err(format!("{name}: {error}")),
            Err(_) => tokio::time::sleep(Duration::from_secs(u64::from(attempt) * 2)).await,
        }
    }
    blocking(move || open(&root)?.rename(&temp, &open(&root)?, &done).map_err(|error| explain(CACHE, error))).await
}

pub fn open(root: &Path) -> Result<Dir, String> {
    Dir::open_ambient_dir(root, ambient_authority()).map_err(|error| format!("Cannot open the server's files: {error}"))
}

/// Files and bytes in the cache so far, unfinished ones included.
pub fn progress(root: &Path) -> (usize, u64) {
    let Ok(folder) = open(root).and_then(|dir| dir.open_dir(CACHE).map_err(|error| error.to_string())) else {
        return (0, 0);
    };
    let entries = folder.entries().into_iter().flatten().flatten();
    entries.fold((0, 0), |(files, bytes), entry| {
        let done = !entry.file_name().to_string_lossy().ends_with(".part");
        (files + usize::from(done), bytes + entry.metadata().map_or(0, |meta| meta.len()))
    })
}
