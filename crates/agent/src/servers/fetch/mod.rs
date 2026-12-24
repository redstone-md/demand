//! Downloads into a server's data directory: plugins, mods, modpacks and maps.
//!
//! The agent runs as root and fetches what the control plane names, so it fetches only over HTTPS from the file
//! servers of Modrinth, CurseForge and Feed The Beast, redirects included, or from the gateway it is connected to, caps the size,
//! and accepts a file only when its digest matches.

mod digest;
mod gateway;
mod install;

use std::sync::OnceLock;
use std::time::Duration;

use bytes::Bytes;
use demand_protocol::v1::RemoteFile;
use futures_util::{Stream, StreamExt};
use reqwest::{Client, Url, redirect};
use tokio::io::AsyncWriteExt;

use digest::Expected;
pub use gateway::reach;
pub use install::download;

/// Hosts files may come from: Modrinth's CDN, then CurseForge's, whose first host redirects to the second.
/// Then those Modrinth lets its packs name besides, with the hosts GitHub redirects releases to.
const ALLOWED_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "cdn-raw.modrinth.com",
    "edge.forgecdn.net",
    "mediafilez.forgecdn.net",
    "github.com",
    "raw.githubusercontent.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitlab.com",
    "files.feed-the-beast.com",
    "cdn.feed-the-beast.com",
    // The Java agent that lets launcher players in.
    "authlib-injector.yushi.moe",
];
const MAX_REDIRECTS: usize = 5;
/// The control plane sets a lower cap per download; this bounds a misbehaving one.
const HARD_LIMIT: u64 = 4 << 30;
/// A slow home line still gets a gigabyte in this time.
const TIMEOUT: Duration = Duration::from_secs(30 * 60);
const TOO_LARGE: &str = "The file is larger than allowed.";

/// Whether the agent may fetch from `url`.
pub fn allowed(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str().is_some_and(|host| ALLOWED_HOSTS.contains(&host))
}

/// Refuses a file the agent would not fetch: from another host, or without a checksum.
pub fn check(file: &RemoteFile) -> Result<(Url, Expected), String> {
    let url = Url::parse(&file.url).map_err(|_| "The download address is not valid.".to_owned())?;
    if !allowed(&url) && gateway::file(&url).is_none() {
        return Err("Downloads from this address are not allowed.".into());
    }
    Ok((url, Expected::of(file)?))
}

/// Downloads `file` into `into`, at most `max_bytes` of it (0: the agent's own limit), and checks its digest.
/// `into` is left with whatever arrived when this fails: write to a temporary file and drop it then.
pub async fn save(file: &RemoteFile, into: std::fs::File, max_bytes: u64) -> Result<(), String> {
    let (url, expected) = check(file)?;
    let limit = if max_bytes == 0 { HARD_LIMIT } else { max_bytes.min(HARD_LIMIT) };
    if file.size > limit {
        return Err(TOO_LARGE.into());
    }
    let into = tokio::fs::File::from_std(into);
    match gateway::file(&url) {
        Some(sha512) => write(gateway::stream(sha512).await?, into, limit, expected).await,
        None => write(Box::pin(web(url, limit).await?), into, limit, expected).await,
    }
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
        .timeout(TIMEOUT)
        .build()
        .map_err(|error| format!("Cannot prepare downloads: {error}"))?;
    Ok(CLIENT.get_or_init(|| client))
}

fn failed(error: impl std::fmt::Display) -> String {
    format!("The download failed: {error}")
}

async fn web(url: Url, limit: u64) -> Result<impl Stream<Item = Result<Bytes, String>>, String> {
    let response = client()?.get(url).send().await.map_err(failed)?;
    let response = response.error_for_status().map_err(failed)?;
    if response.content_length().is_some_and(|length| length > limit) {
        return Err(TOO_LARGE.into());
    }
    Ok(response.bytes_stream().map(|chunk| chunk.map_err(failed)))
}

/// Writes `body` to `file`, at most `limit` bytes, and checks its digest.
async fn write(
    mut body: impl Stream<Item = Result<Bytes, String>> + Unpin,
    mut file: tokio::fs::File,
    limit: u64,
    expected: Expected,
) -> Result<(), String> {
    let mut hasher = expected.hasher();
    let mut written = 0u64;
    while let Some(chunk) = body.next().await {
        let chunk = chunk?;
        written += chunk.len() as u64;
        if written > limit {
            return Err(TOO_LARGE.into());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_file_servers_over_https_are_fetched() {
        let url = |text: &str| Url::parse(text).unwrap();
        assert!(allowed(&url("https://cdn.modrinth.com/data/AANobbMI/versions/x/a.jar")));
        assert!(allowed(&url("https://edge.forgecdn.net/files/4984/19/Map.zip")));
        for refused in [
            "http://cdn.modrinth.com/data/a.jar",
            "https://cdn.modrinth.com.evil.example/a.jar",
            "https://evil.example/cdn.modrinth.com/a.jar",
            "https://user@169.254.169.254/latest",
        ] {
            assert!(!allowed(&url(refused)), "{refused} was allowed");
        }
    }
}
