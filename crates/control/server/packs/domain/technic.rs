//! Technic's records. Its platform publishes one version of a pack at a time, and a server gets the archive its
//! author made for servers, from wherever the author keeps it.

use serde::Deserialize;
use url::Url;

/// The built-in egg that installs such an archive; its variable names the address.
pub const TECHNIC_EGG: &str = "b2ed79c9-fa0a-5082-8a0d-0468fdacea0c";
pub const TECHNIC_ARCHIVE: &str = "SERVER_PACK_URL";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TechnicPack {
    /// The slug, which names a pack in the API.
    pub name: String,
    pub display_name: String,
    #[serde(default)]
    pub user: String,
    pub platform_url: Option<String>,
    pub minecraft: Option<String>,
    #[serde(default)]
    pub installs: u64,
    pub description: Option<String>,
    pub version: Option<String>,
    #[serde(default)]
    pub feed: Vec<Post>,
    pub icon: Option<Picture>,
    pub logo: Option<Picture>,
    pub background: Option<Picture>,
    pub solder: Option<String>,
    pub server_pack_url: Option<String>,
}

/// News by the author.
#[derive(Clone, Debug, Deserialize)]
pub struct Post {
    /// Unix seconds.
    #[serde(default)]
    pub date: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Picture {
    pub url: Option<String>,
}

impl TechnicPack {
    /// The server archive the installer can load, `None` for packs without one.
    pub fn archive(&self) -> Option<String> {
        archive(self.server_pack_url.as_deref()?)
    }

    pub fn game_version(&self) -> String {
        self.minecraft.clone().unwrap_or_default()
    }
}

/// A direct link to a ZIP over HTTPS. Authors also enter pages, cloud folders and other kinds of archives.
fn archive(url: &str) -> Option<String> {
    let mut url = Url::parse(url.trim()).ok().filter(|url| url.scheme() == "https" && url.host_str().is_some())?;
    if !url.path().to_ascii_lowercase().ends_with(".zip") {
        return None;
    }
    // CurseForge's older host, which many links name, does not serve files any more.
    if url.host_str() == Some("media.forgecdn.net") {
        url.set_host(Some("mediafilez.forgecdn.net")).ok()?;
    }
    // Dropbox shows a page unless asked for the file.
    if url.host_str().is_some_and(|host| host == "dropbox.com" || host.ends_with(".dropbox.com")) {
        let kept: Vec<(String, String)> = url.query_pairs().into_owned().filter(|(name, _)| name != "dl").collect();
        url.query_pairs_mut().clear().extend_pairs(kept).append_pair("dl", "1");
    }
    Some(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_direct_archives_are_taken() {
        let zip = "https://servers.technicpack.net/Technic/servers/tekkit-2/Tekkit-2_Server_v1.2.6.zip";
        assert_eq!(archive(zip).as_deref(), Some(zip));
        assert_eq!(
            archive("https://www.dropbox.com/scl/fi/x/Server.zip?rlkey=a&dl=0").as_deref(),
            Some("https://www.dropbox.com/scl/fi/x/Server.zip?rlkey=a&dl=1")
        );
        for other in [
            "http://example.com/server.zip",
            "https://mega.nz/file/EpUGSDQS#key",
            "https://www.gtnewhorizons.com/downloads/",
            "https://example.com/server.7z",
        ] {
            assert!(archive(other).is_none(), "{other}");
        }
    }
}
