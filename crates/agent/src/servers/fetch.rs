//! Downloads into a server's data directory, used to install plugins and mods.
//!
//! The agent runs as root and fetches what the control plane names, so it fetches only over HTTPS from
//! Modrinth's CDN, redirects included, caps the size, and keeps the file only when its digest matches.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::{DownloadFile, file_reply};
use futures_util::StreamExt;
use reqwest::{Client, Url, redirect};
use sha1::Sha1;
use sha2::{Digest, Sha512};
use tokio::io::AsyncWriteExt;

use super::browse::{entry, explain, give_to_game, refuse_link};

/// Hosts files may come from.
const ALLOWED_HOSTS: &[&str] = &["cdn.modrinth.com", "cdn-raw.modrinth.com"];
const MAX_REDIRECTS: usize = 5;
/// The control plane sets a lower cap per download; this bounds a misbehaving one.
const HARD_LIMIT: u64 = 512 << 20;

/// Downloads one file; failures come back as a message for the user.
pub async fn download(root: PathBuf, request: DownloadFile) -> file_reply::Result {
    match fetch(root, request).await {
        Ok(()) => file_reply::Result::Done(true),
        Err(message) => file_reply::Result::Error(message),
    }
}

/// The digest a download must have.
enum Expected {
    Sha512(String),
    Sha1(String),
}

enum Hasher {
    Sha512(Sha512),
    Sha1(Sha1),
}

impl Expected {
    fn of(request: &DownloadFile) -> Result<Self, String> {
        let hex = |value: &str, len: usize| value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit());
        if hex(&request.sha512, 128) {
            Ok(Self::Sha512(request.sha512.to_ascii_lowercase()))
        } else if hex(&request.sha1, 40) {
            Ok(Self::Sha1(request.sha1.to_ascii_lowercase()))
        } else {
            Err("The download has no valid checksum.".into())
        }
    }

    fn hasher(&self) -> Hasher {
        match self {
            Self::Sha512(_) => Hasher::Sha512(Sha512::new()),
            Self::Sha1(_) => Hasher::Sha1(Sha1::new()),
        }
    }

    fn matches(&self, hasher: Hasher) -> bool {
        match (self, hasher) {
            (Self::Sha512(want), Hasher::Sha512(hasher)) => hex::encode(hasher.finalize()) == *want,
            (Self::Sha1(want), Hasher::Sha1(hasher)) => hex::encode(hasher.finalize()) == *want,
            _ => false,
        }
    }
}

impl Hasher {
    fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha512(hasher) => hasher.update(data),
            Self::Sha1(hasher) => hasher.update(data),
        }
    }
}

/// Whether the agent may fetch from `url`.
pub fn allowed(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str().is_some_and(|host| ALLOWED_HOSTS.contains(&host))
}

fn client() -> Result<&'static Client, String> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let policy = redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else if allowed(attempt.url()) {
            attempt.follow()
        } else {
            attempt.error("the download was redirected to a host the agent does not trust")
        }
    });
    let client = Client::builder()
        .user_agent(concat!("demand-agent/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .redirect(policy)
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|error| format!("Cannot prepare downloads: {error}"))?;
    Ok(CLIENT.get_or_init(|| client))
}

async fn fetch(root: PathBuf, request: DownloadFile) -> Result<(), String> {
    let url = Url::parse(&request.url).map_err(|_| "The download address is not valid.".to_owned())?;
    if !allowed(&url) {
        return Err("Downloads are allowed only from Modrinth's CDN.".into());
    }
    let expected = Expected::of(&request)?;
    let target = entry(&request.path)?;
    let replace = if request.replace.is_empty() { None } else { Some(entry(&request.replace)?) };
    let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = target.with_file_name(format!(".{name}.part"));
    let limit = if request.max_bytes == 0 { HARD_LIMIT } else { request.max_bytes.min(HARD_LIMIT) };

    let (path, prepared) = (request.path.clone(), (target.clone(), temp.clone()));
    let (dir, file) = blocking(move || prepare(&root, &path, &prepared.0, &prepared.1)).await?;
    let file = tokio::fs::File::from_std(file);
    let streamed = stream(url, file, limit, expected).await;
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

/// Writes the response body to `file`, at most `limit` bytes, and checks its digest.
async fn stream(url: Url, mut file: tokio::fs::File, limit: u64, expected: Expected) -> Result<(), String> {
    let failed = |error: reqwest::Error| format!("The download failed: {error}");
    let response = client()?.get(url).send().await.map_err(failed)?;
    let response = response.error_for_status().map_err(failed)?;
    if response.content_length().is_some_and(|length| length > limit) {
        return Err("The file is larger than allowed.".into());
    }
    let mut hasher = expected.hasher();
    let mut written = 0u64;
    let mut body = response.bytes_stream();
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(failed)?;
        written += chunk.len() as u64;
        if written > limit {
            return Err("The file is larger than allowed.".into());
        }
        hasher.update(&chunk);
        file.write_all(&chunk).await.map_err(|error| format!("Cannot write the file: {error}"))?;
    }
    file.flush().await.map_err(|error| format!("Cannot write the file: {error}"))?;
    file.sync_all().await.map_err(|error| format!("Cannot write the file: {error}"))?;
    if !expected.matches(hasher) {
        return Err("The integrity check failed: the file does not match its checksum.".into());
    }
    Ok(())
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
    fn only_modrinth_cdn_over_https_is_fetched() {
        let url = |text: &str| Url::parse(text).unwrap();
        assert!(allowed(&url("https://cdn.modrinth.com/data/AANobbMI/versions/x/a.jar")));
        for refused in [
            "http://cdn.modrinth.com/data/a.jar",
            "https://cdn.modrinth.com.evil.example/a.jar",
            "https://evil.example/cdn.modrinth.com/a.jar",
            "https://user@169.254.169.254/latest",
        ] {
            assert!(!allowed(&url(refused)), "{refused} was allowed");
        }
    }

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
