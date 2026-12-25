//! Files on the sites that publish them: read once to learn their SHA-256, or unpacked when they are a pack's archive.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

use reqwest::{Client, Response, redirect};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use zip::ZipArchive;

use crate::launcher::application::Digested;
use crate::packs::domain::{RemoteFile, download_allowed};

const TIMEOUT: Duration = Duration::from_secs(20 * 60);
const SILENCE: Duration = Duration::from_secs(60);
/// The largest file of a pack, and the most its archive may unpack to.
const MAX_FILE: u64 = 1 << 30;
const MAX_UNPACKED: u64 = 4 << 30;
/// The largest single file kept from an archive: it is served from memory.
const MAX_KEPT: u64 = 256 << 20;
/// The largest icon of a mod, and how long one may take: the list of files waits for them.
const MAX_ICON: usize = 4 << 20;
const ICON_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ENTRIES: usize = 50_000;

pub struct Web {
    http: Client,
    allowed: fn(&str) -> bool,
}

/// The three digests of a stream, and its length.
#[derive(Default)]
struct Tally {
    sha1: Sha1,
    sha256: Sha256,
    sha512: Sha512,
    size: u64,
}

impl Web {
    pub fn new() -> Self {
        Self::with(download_allowed)
    }

    pub(in crate::launcher) fn with(allowed: fn(&str) -> bool) -> Self {
        let policy = redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() < 5 && allowed(attempt.url().as_str()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let http = Client::builder().timeout(TIMEOUT).read_timeout(SILENCE).redirect(policy);
        Self { http: http.build().unwrap_or_default(), allowed }
    }

    /// Reads the file through and drops it; what its publisher says about it must be true.
    pub async fn digest(&self, file: &RemoteFile) -> Result<Digested, String> {
        self.fetch(file, |_| Ok(())).await
    }

    pub async fn download(&self, file: &RemoteFile, into: &Path) -> Result<Digested, String> {
        let mut target = File::create(into).map_err(|error| error.to_string())?;
        let got = self.fetch(file, |chunk| target.write_all(chunk)).await?;
        target.flush().map_err(|error| error.to_string())?;
        Ok(got)
    }

    /// A mod's icon; `None` when there is none to be had.
    pub async fn picture(&self, url: &str) -> Option<Vec<u8>> {
        if !(self.allowed)(url) {
            return None;
        }
        let request = self.http.get(url).timeout(ICON_TIMEOUT).send().await;
        let mut response = request.and_then(Response::error_for_status).ok()?;
        let mut picture = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            picture.extend_from_slice(&chunk);
            if picture.len() > MAX_ICON {
                return None;
            }
        }
        Some(picture)
    }

    async fn fetch(
        &self,
        file: &RemoteFile,
        mut each: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> Result<Digested, String> {
        let name = file.url.rsplit('/').next().unwrap_or_default().to_owned();
        let failed = |why: String| format!("{name} could not be loaded: {why}");
        if !(self.allowed)(&file.url) {
            return Err(failed("it is on a site packs may not load files from".into()));
        }
        let response = self.http.get(&file.url).send().await.and_then(Response::error_for_status);
        let mut response = response.map_err(|error| failed(error.without_url().to_string()))?;
        let mut tally = Tally::default();
        while let Some(chunk) = response.chunk().await.map_err(|error| failed(error.without_url().to_string()))? {
            tally.add(&chunk);
            if tally.size > MAX_FILE {
                return Err(failed("it is too large".into()));
            }
            each(&chunk).map_err(|error| failed(error.to_string()))?;
        }
        tally.finish(file).ok_or_else(|| failed("it does not match its checksum".into()))
    }
}

impl Tally {
    fn add(&mut self, chunk: &[u8]) {
        self.sha1.update(chunk);
        self.sha256.update(chunk);
        self.sha512.update(chunk);
        self.size += chunk.len() as u64;
    }

    /// `None` when a digest the publisher gave is another one, or it gave none.
    fn finish(self, file: &RemoteFile) -> Option<Digested> {
        let (sha1, sha512) = (hex::encode(self.sha1.finalize()), hex::encode(self.sha512.finalize()));
        let holds = |given: &Option<String>, got: &str| given.as_ref().map(|given| given.eq_ignore_ascii_case(got));
        let checks = [holds(&file.sha512, &sha512), holds(&file.sha1, &sha1)];
        let known = checks.iter().any(Option::is_some) && checks.iter().flatten().all(|holds| *holds);
        known.then(|| Digested { sha256: hex::encode(self.sha256.finalize()), size: self.size })
    }
}

/// Calls `each` with the path, below the folder, and the content of every file in `folders` of an archive, in the
/// order of the folders. Blocks: archives are read from a file.
pub fn unpack(
    archive: &Path,
    folders: &[String],
    mut each: impl FnMut(String, Vec<u8>) -> Result<(), String>,
) -> Result<(), String> {
    let unreadable = |_| "The pack's archive cannot be read.".to_owned();
    let mut archive = ZipArchive::new(File::open(archive).map_err(|error| error.to_string())?).map_err(unreadable)?;
    if archive.len() > MAX_ENTRIES {
        return Err("The pack's archive holds too many files.".into());
    }
    let mut left = MAX_UNPACKED;
    for folder in folders {
        let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
        for at in 0..archive.len() {
            let entry = archive.by_index(at).map_err(unreadable)?;
            let name = entry.name().map_err(unreadable)?.replace('\\', "/");
            let Some(path) = name.strip_prefix(&prefix).filter(|path| !path.is_empty() && !path.ends_with('/')) else {
                continue;
            };
            let path = path.to_owned();
            let mut content = Vec::new();
            entry.take(MAX_KEPT + 1).read_to_end(&mut content).map_err(|_| format!("{path} cannot be unpacked."))?;
            let size = content.len() as u64;
            if size > MAX_KEPT || size > left {
                return Err(format!("{path} makes the pack too large."));
            }
            left -= size;
            each(path, content)?;
        }
    }
    Ok(())
}
