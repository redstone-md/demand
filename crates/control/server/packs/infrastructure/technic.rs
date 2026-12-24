//! Technic's platform, which its launcher asks the same way: without a key, but with a launcher's build number.

use std::sync::Arc;
use std::time::Duration;

use futures_util::{StreamExt, stream};
use moka::sync::Cache;
use reqwest::{Client, StatusCode as Status};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use url::Url;
use voltrs::{Error, Result, StatusCode};

use crate::packs::domain::TechnicPack;

const API: &str = "https://api.technicpack.net";
/// Any recent build is accepted.
const BUILD: &str = "999";
/// Technic's own packs give their builds here; the platform names a wrong game version for some.
const SOLDER: &str = "https://solder.technicpack.net/api/";
const TIMEOUT: Duration = Duration::from_secs(20);
const FRESH: Duration = Duration::from_secs(3600);
const PARALLEL: usize = 10;
const UNREACHABLE: &str = "Technic cannot be reached right now; try again in a minute.";

pub struct Technic {
    http: Client,
    packs: Cache<String, Arc<TechnicPack>>,
}

#[derive(Deserialize)]
struct Found {
    #[serde(default)]
    modpacks: Vec<Hit>,
}

#[derive(Deserialize)]
struct Hit {
    slug: String,
}

#[derive(Deserialize)]
struct Build {
    minecraft: Option<String>,
}

impl Technic {
    pub fn new() -> Self {
        let http = Client::builder().user_agent("demand").timeout(TIMEOUT).build().unwrap_or_default();
        Self { http, packs: Cache::builder().max_capacity(2000).time_to_live(FRESH).build() }
    }

    /// Packs with `text` in their name, or those people play now, in Technic's order. Those without a server
    /// archive are left out.
    pub async fn search(&self, text: &str) -> Result<Vec<Arc<TechnicPack>>> {
        let found: Found = if text.is_empty() {
            self.get(address(&["trending"], &[])).await?
        } else {
            self.get(address(&["search"], &[("q", text)])).await?
        };
        let asked = stream::iter(found.modpacks).map(|hit| async move { self.pack(&hit.slug).await });
        let answers: Vec<_> = asked.buffered(PARALLEL).collect().await;
        if !answers.is_empty()
            && answers
                .iter()
                .all(|answer| answer.as_ref().is_err_and(|error| error.status() == StatusCode::BAD_GATEWAY))
        {
            return Err(unreachable());
        }
        Ok(answers.into_iter().flatten().filter(|pack| pack.archive().is_some()).collect())
    }

    pub async fn pack(&self, slug: &str) -> Result<Arc<TechnicPack>> {
        if let Some(pack) = self.packs.get(slug) {
            return Ok(pack);
        }
        let mut pack: TechnicPack = self.get(address(&["modpack", slug], &[])).await?;
        if let Some(version) = pack.version.as_deref().filter(|_| pack.solder.as_deref() == Some(SOLDER)) {
            let mut url = Url::parse(SOLDER).expect("the address is well formed");
            url.path_segments_mut().expect("it has a path").pop_if_empty().extend(["modpack", &pack.name, version]);
            if let Ok(Build { minecraft: Some(game) }) = self.get(url).await {
                pack.minecraft = Some(game);
            }
        }
        let pack = Arc::new(pack);
        self.packs.insert(slug.to_owned(), pack.clone());
        Ok(pack)
    }

    async fn get<T: DeserializeOwned>(&self, url: Url) -> Result<T> {
        let response = self.http.get(url).send().await.map_err(|_| unreachable())?;
        match response.status() {
            Status::NOT_FOUND => Err(Error::not_found()),
            status if status.is_success() => response.json().await.map_err(|_| Error::not_found()),
            _ => Err(unreachable()),
        }
    }
}

fn address(path: &[&str], query: &[(&str, &str)]) -> Url {
    let mut url = Url::parse(API).expect("the address is well formed");
    url.path_segments_mut().expect("it has a path").extend(path);
    url.query_pairs_mut().extend_pairs(query).append_pair("build", BUILD);
    url
}

fn unreachable() -> Error {
    Error::new(StatusCode::BAD_GATEWAY, UNREACHABLE.to_owned()).public()
}
