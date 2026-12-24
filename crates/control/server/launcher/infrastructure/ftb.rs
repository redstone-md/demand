//! Feed The Beast's list of a pack's files. It gives SHA-256 digests, so nothing has to be downloaded to learn them.

use std::collections::HashSet;
use std::time::Duration;

use reqwest::{Client, StatusCode as Status};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use url::Url;
use voltrs::{Error, Result, StatusCode};

use crate::launcher::domain::Engine;
use crate::packs::domain::Loader;

const API: &str = "https://api.feed-the-beast.com/v1/modpacks/public/modpack";
const TIMEOUT: Duration = Duration::from_secs(60);
/// Tried first; CurseForge's own host serves what FTB has no copy of.
const HOSTS: [&str; 2] = ["files.feed-the-beast.com", "cdn.feed-the-beast.com"];
const CURSEFORGE_HOST: &str = "edge.forgecdn.net";
const UNREACHABLE: &str = "Feed The Beast cannot be reached right now; try again in a minute.";
const UNKNOWN: &str = "Feed The Beast has no such modpack version.";

pub struct Ftb {
    http: Client,
    base: String,
}

/// One version of a pack, as a player's game needs it.
pub struct FtbPack {
    pub engine: Engine,
    pub files: Vec<FtbFile>,
    /// Names of files only a server gets.
    pub server_only: HashSet<String>,
}

pub struct FtbFile {
    pub path: String,
    pub url: String,
    pub sha1: String,
    pub sha256: String,
    pub size: u64,
    pub optional: bool,
}

#[derive(Deserialize)]
struct Version {
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    files: Vec<File>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    version: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct File {
    /// Such as `./mods`.
    path: String,
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    mirrors: Vec<String>,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    serveronly: bool,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    hashes: Hashes,
}

#[derive(Default, Deserialize)]
struct Hashes {
    #[serde(default)]
    sha1: String,
    #[serde(default)]
    sha256: String,
}

impl Ftb {
    pub fn new() -> Self {
        Self { http: Client::builder().timeout(TIMEOUT).build().unwrap_or_default(), base: API.to_owned() }
    }

    pub async fn pack(&self, pack: u64, version: u64) -> Result<FtbPack> {
        read(self.get(&format!("{}/{pack}/{version}", self.base)).await?)
    }

    async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self.http.get(url).send().await.map_err(|_| answer(UNREACHABLE))?;
        match response.status() {
            Status::NOT_FOUND => Err(answer(UNKNOWN)),
            status if status.is_success() => response.json().await.map_err(|_| answer(UNKNOWN)),
            _ => Err(answer(UNREACHABLE)),
        }
    }
}

fn read(version: Version) -> Result<FtbPack> {
    let game = version.targets.iter().find(|target| target.kind == "game").ok_or_else(|| answer(UNKNOWN))?;
    let loader = version.targets.iter().find_map(|target| {
        let loader = Loader::parse(&target.name).filter(|_| target.kind == "modloader")?;
        Some((loader, target.version.clone()))
    });
    let engine = Engine {
        loader: loader.as_ref().map(|(loader, _)| *loader),
        loader_version: loader.map(|(_, version)| version).unwrap_or_default(),
        game_version: game.version.clone(),
    };
    let mut files = Vec::with_capacity(version.files.len());
    let mut server_only = HashSet::new();
    for file in version.files {
        if file.serveronly {
            server_only.insert(file.name);
            continue;
        }
        let folder = file.path.trim_start_matches("./").trim_matches('/');
        let path = if folder.is_empty() { file.name } else { format!("{folder}/{}", file.name) };
        let known: Vec<String> = std::iter::once(file.url).chain(file.mirrors).collect();
        let on = |hosts: &[&str]| known.iter().find(|url| host(url).is_some_and(|host| hosts.contains(&host.as_str())));
        let url = on(&HOSTS).or_else(|| on(&[CURSEFORGE_HOST])).cloned();
        let Some(url) = url.filter(|_| file.hashes.sha256.len() == 64) else {
            return Err(answer(format!("Feed The Beast does not hand out {path}.")));
        };
        files.push(FtbFile {
            path,
            url,
            sha1: file.hashes.sha1,
            sha256: file.hashes.sha256.to_ascii_lowercase(),
            size: file.size,
            optional: file.optional,
        });
    }
    Ok(FtbPack { engine, files, server_only })
}

/// The host of an address over HTTPS.
fn host(url: &str) -> Option<String> {
    Url::parse(url).ok().filter(|url| url.scheme() == "https")?.host_str().map(str::to_owned)
}

fn answer(text: impl Into<String>) -> Error {
    Error::new(StatusCode::BAD_GATEWAY, text.into()).public()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_gives_what_the_player_needs() {
        let sha256 = "ab".repeat(32);
        let file = |path: &str, name: &str, more: &str| {
            format!(
                r#"{{"path":"{path}","name":"{name}","size":3,"hashes":{{"sha1":"c","sha256":"{sha256}"}},{more}}}"#
            )
        };
        let own = r#""url":"https://cdn.feed-the-beast.com/a""#;
        let files = [
            file("./mods", "a.jar", own),
            file("./", "options.txt", own),
            file("./mods", "server.jar", &format!(r#""serveronly":true,{own}"#)),
        ];
        let targets = r#"[{"name":"minecraft","version":"1.21.1","type":"game"},
            {"name":"neoforge","version":"21.1.268","type":"modloader"},{"name":"java","version":"21","type":"runtime"}]"#;
        let json = format!(r#"{{"targets":{targets},"files":[{}]}}"#, files.join(","));
        let pack = read(serde_json::from_str(&json).unwrap()).unwrap();
        assert_eq!(pack.engine.label(), "neoforge 21.1.268 1.21.1");
        assert_eq!(pack.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["mods/a.jar", "options.txt"]);
        assert!(pack.server_only.contains("server.jar"));
    }
}
