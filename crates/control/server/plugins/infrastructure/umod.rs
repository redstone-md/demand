//! uMod's catalog of Rust plugins. It has no documented API; these are the JSON answers its own pages use. Answers
//! are cached the way uMod's own headers allow, so a list of installed plugins does not ask for each at every look.

use std::sync::Arc;
use std::time::Duration;

use moka::sync::Cache;
use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use sha1::{Digest, Sha1};
use voltrs::{Error, Result};

use crate::plugins::domain::{PluginSource, UmodPage, UmodPlugin};

const SITE: &str = "https://umod.org/plugins";
const USER_AGENT: &str = concat!("redstone-md/demand/", env!("CARGO_PKG_VERSION"), " (github.com/redstone-md/demand)");
const TIMEOUT: Duration = Duration::from_secs(15);
/// The largest plugins are around 600 KiB; the agent takes files of this size in one message.
pub const MAX_SOURCE: usize = 4 << 20;
const DOWN: &str = "uMod cannot be reached right now; try again in a minute.";

pub struct Umod {
    http: Client,
    searches: Cache<String, Arc<UmodPage>>,
    /// By name in lower case; `None` for names uMod does not know, so plugins added by hand are not asked about again.
    plugins: Cache<String, Option<Arc<UmodPlugin>>>,
}

/// A plugin's file, checked against uMod's digest of it.
pub struct Download {
    pub bytes: Vec<u8>,
    pub source: PluginSource,
}

impl Default for Umod {
    fn default() -> Self {
        let http = Client::builder().user_agent(USER_AGENT).timeout(TIMEOUT).redirect(Policy::none()).build();
        Self {
            http: http.unwrap_or_default(),
            searches: Cache::builder().max_capacity(500).time_to_live(Duration::from_secs(120)).build(),
            plugins: Cache::builder().max_capacity(20_000).time_to_live(Duration::from_secs(900)).build(),
        }
    }
}

impl Umod {
    /// One page of Rust plugins, 10 each; `page` counts from 0.
    pub async fn search(&self, query: &str, sort: &str, page: u64) -> Result<Arc<UmodPage>> {
        let order = match sort {
            "updated" => "latest_release_at",
            "newest" => "published_at",
            _ => "downloads",
        };
        let key = format!("{order}:{page}:{query}");
        if let Some(found) = self.searches.get(&key) {
            return Ok(found);
        }
        let page = (page + 1).to_string();
        let params =
            [("query", query), ("page", &page), ("sort", order), ("sortdir", "desc"), ("categories[]", "rust")];
        let answer = self.http.get(format!("{SITE}/search.json")).query(&params).send().await.map_err(|_| down())?;
        let found: Arc<UmodPage> = Arc::new(ok(answer)?.json().await.map_err(|_| down())?);
        self.searches.insert(key, found.clone());
        Ok(found)
    }

    /// The plugin with the class name `name`; `None` when uMod has none for Rust.
    pub async fn plugin(&self, name: &str) -> Result<Option<Arc<UmodPlugin>>> {
        if !valid(name) {
            return Ok(None);
        }
        let key = name.to_lowercase();
        if let Some(known) = self.plugins.get(&key) {
            return Ok(known);
        }
        let answer = self.http.get(format!("{SITE}/{name}.json")).send().await.map_err(|_| down())?;
        let found = if answer.status() == StatusCode::NOT_FOUND {
            None
        } else {
            let plugin: UmodPlugin = ok(answer)?.json().await.map_err(|_| down())?;
            // uMod also answers to the name in a page's address, which another plugin's file may have.
            let same = plugin.name.eq_ignore_ascii_case(name);
            (same && valid(&plugin.name) && plugin.for_rust()).then(|| Arc::new(plugin))
        };
        self.plugins.insert(key, found.clone());
        Ok(found)
    }

    /// The newest file of `plugin`.
    pub async fn download(&self, plugin: &UmodPlugin) -> Result<Download> {
        let answer = self.http.get(format!("{SITE}/{}", plugin.file_name())).send().await.map_err(|_| down())?;
        let mut answer = ok(answer)?;
        let mut bytes = Vec::new();
        while let Some(chunk) = answer.chunk().await.map_err(|_| down())? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > MAX_SOURCE {
                return Err(Error::bad_request("This file is too large to install here."));
            }
        }
        let Some(listed) = &plugin.latest_release_version_checksum else {
            return Err(Error::bad_request("uMod lists no checksum for this plugin. Upload its file instead."));
        };
        if !listed.eq_ignore_ascii_case(&hex::encode(Sha1::digest(&bytes))) {
            // A version published since the record was cached; the next try asks for the record again.
            self.plugins.invalidate(&plugin.name.to_lowercase());
            return Err(Error::bad_request("uMod sent another file than it lists; try again in a minute."));
        }
        let source = PluginSource::read(&plugin.name, &String::from_utf8_lossy(&bytes));
        Ok(Download { bytes, source })
    }
}

/// A C# class name, which is also one safe segment of an address and a file name.
fn valid(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn ok(answer: Response) -> Result<Response> {
    if answer.status().is_success() { Ok(answer) } else { Err(down()) }
}

fn down() -> Error {
    Error::new(StatusCode::BAD_GATEWAY, DOWN).public()
}
