//! Feed The Beast's records: <https://api.feed-the-beast.com>, which needs no key.

use std::collections::HashSet;

use serde::Deserialize;
use url::Url;

use super::{Loader, Runtime, sort_versions};

/// Tried first; CurseForge's own host serves what FTB has no copy of.
const HOSTS: [&str; 2] = ["files.feed-the-beast.com", "cdn.feed-the-beast.com"];
const CURSEFORGE_HOST: &str = "edge.forgecdn.net";
pub const UNKNOWN: &str = "Feed The Beast has no such modpack version.";
/// The oldest game whose Forge the built-in egg installs.
const OLDEST: &str = "1.7.10";
const TOO_OLD: &str = "This version is for a Minecraft older than 1.7.10, whose Forge Demand does not install.";
const NO_LOADER: &str = "The pack has no mod loader Demand can install.";

/// A pack with its versions, as the catalogue uses it.
#[derive(Clone, Debug, Deserialize)]
pub struct FtbProject {
    pub id: u64,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub synopsis: String,
    /// Markdown.
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub installs: u64,
    #[serde(default)]
    pub plays_14d: u64,
    /// Unix seconds.
    #[serde(default)]
    pub released: i64,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub tags: Vec<Named>,
    #[serde(default)]
    pub authors: Vec<Named>,
    #[serde(default)]
    pub art: Vec<Art>,
    #[serde(default)]
    pub versions: Vec<FtbVersion>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Named {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Art {
    pub url: String,
    /// `square`, `splash` or `screenshot`.
    #[serde(rename = "type")]
    pub kind: String,
    pub title: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FtbVersion {
    pub id: u64,
    pub name: String,
    /// `release`, `beta` or `alpha`.
    #[serde(rename = "type", default)]
    pub channel: String,
    /// Unix seconds.
    #[serde(default)]
    pub updated: i64,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Target {
    pub name: String,
    pub version: String,
    #[serde(rename = "type")]
    kind: String,
}

impl FtbProject {
    /// Versions Demand can install, newest first.
    pub fn installable(&self) -> Vec<&FtbVersion> {
        let mut versions: Vec<_> = self.versions.iter().filter(|v| !v.private && runtime(&v.targets).is_ok()).collect();
        versions.sort_by_key(|version| std::cmp::Reverse((version.updated, version.id)));
        versions
    }

    pub fn picture(&self, kind: &str) -> Option<String> {
        self.art.iter().find(|art| art.kind == kind).map(|art| art.url.clone())
    }

    pub fn updated(&self) -> i64 {
        self.versions.iter().map(|version| version.updated).max().unwrap_or(self.released)
    }

    pub fn tagged(&self, tag: &str) -> bool {
        self.tags.iter().any(|own| own.name == tag)
    }
}

impl FtbVersion {
    pub fn runtime(&self) -> Option<Runtime> {
        runtime(&self.targets).ok()
    }
}

/// One version of a pack with its files.
#[derive(Deserialize)]
pub struct FtbListing {
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    files: Vec<File>,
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
    clientonly: bool,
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

pub struct FtbPack {
    pub runtime: Runtime,
    pub files: Vec<FtbFile>,
}

pub struct FtbFile {
    pub path: String,
    pub url: String,
    pub sha1: String,
    pub sha256: String,
    pub size: u64,
    pub optional: bool,
    pub client_only: bool,
    pub server_only: bool,
}

impl FtbPack {
    /// Refuses versions Demand cannot install on a server; the launcher runs them all the same.
    pub fn for_server(&self) -> Result<(), String> {
        // `sort_versions` puts the newer one first.
        let mut both = vec![self.runtime.game_version.clone(), OLDEST.to_owned()];
        sort_versions(&mut both);
        if both.last().is_some_and(|oldest| oldest == OLDEST) { Ok(()) } else { Err(TOO_OLD.into()) }
    }

    /// Names of files only a server gets.
    pub fn server_only(&self) -> HashSet<String> {
        let own = self.files.iter().filter(|file| file.server_only);
        own.map(|file| file.path.rsplit('/').next().unwrap_or_default().to_owned()).collect()
    }
}

impl TryFrom<FtbListing> for FtbPack {
    type Error = String;

    fn try_from(listing: FtbListing) -> Result<Self, String> {
        let runtime = runtime(&listing.targets)?;
        let mut files = Vec::with_capacity(listing.files.len());
        for file in listing.files {
            let folder = file.path.trim_start_matches("./").trim_matches('/');
            let path = if folder.is_empty() { file.name } else { format!("{folder}/{}", file.name) };
            if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
                return Err(format!("The pack names a file outside the server: {path}"));
            }
            let known: Vec<String> = std::iter::once(file.url).chain(file.mirrors).collect();
            let on =
                |hosts: &[&str]| known.iter().find(|url| host(url).is_some_and(|host| hosts.contains(&host.as_str())));
            let url = on(&HOSTS).or_else(|| on(&[CURSEFORGE_HOST])).cloned();
            let Some(url) = url.filter(|_| file.hashes.sha256.len() == 64) else {
                return Err(format!("Feed The Beast does not hand out {path}."));
            };
            files.push(FtbFile {
                path,
                url,
                sha1: file.hashes.sha1,
                sha256: file.hashes.sha256.to_ascii_lowercase(),
                size: file.size,
                optional: file.optional,
                client_only: file.clientonly,
                server_only: file.serveronly,
            });
        }
        Ok(Self { runtime, files })
    }
}

fn runtime(targets: &[Target]) -> Result<Runtime, String> {
    let game = targets.iter().find(|target| target.kind == "game").ok_or(UNKNOWN)?;
    let loader = targets.iter().filter(|target| target.kind == "modloader");
    let loader = loader.filter_map(|target| Some((Loader::parse(&target.name)?, target.version.clone()))).next();
    let (loader, loader_version) = loader.ok_or(NO_LOADER)?;
    Ok(Runtime { loader, loader_version, game_version: game.version.clone() })
}

/// The host of an address over HTTPS.
fn host(url: &str) -> Option<String> {
    Url::parse(url).ok().filter(|url| url.scheme() == "https")?.host_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(game: &str, files: &[String]) -> Result<FtbPack, String> {
        let targets = format!(
            r#"[{{"name":"minecraft","version":"{game}","type":"game"}},
            {{"name":"neoforge","version":"21.1.268","type":"modloader"}},{{"name":"java","version":"21","type":"runtime"}}]"#
        );
        let json = format!(r#"{{"targets":{targets},"files":[{}]}}"#, files.join(","));
        serde_json::from_str::<FtbListing>(&json).unwrap().try_into()
    }

    #[test]
    fn a_version_tells_whose_each_file_is() {
        let sha256 = "ab".repeat(32);
        let file = |path: &str, name: &str, more: &str| {
            format!(
                r#"{{"path":"{path}","name":"{name}","size":3,"hashes":{{"sha1":"c","sha256":"{sha256}"}},{more}}}"#
            )
        };
        let own = r#""url":"https://cdn.feed-the-beast.com/a""#;
        let files = [
            file("./mods", "a.jar", own),
            file("./", "options.txt", &format!(r#""clientonly":true,{own}"#)),
            file("./mods", "server.jar", &format!(r#""serveronly":true,{own}"#)),
        ];
        let pack = listing("1.21.1", &files).unwrap();
        assert_eq!(pack.runtime.label(), "neoforge 21.1.268 1.21.1");
        let paths: Vec<_> = pack.files.iter().map(|file| (file.path.as_str(), file.client_only)).collect();
        assert_eq!(paths, [("mods/a.jar", false), ("options.txt", true), ("mods/server.jar", false)]);
        assert!(pack.server_only().contains("server.jar"));
        assert!(listing("1.7.10", &[]).unwrap().for_server().is_ok());
        assert!(listing("1.6.4", &[]).unwrap().for_server().is_err());
        assert!(listing("1.21.1", &[file("./mods/../..", "a.jar", own)]).is_err());
        assert!(listing("1.21.1", &[file("./mods", "a.jar", r#""url":"https://evil.example/a""#)]).is_err());
    }
}
