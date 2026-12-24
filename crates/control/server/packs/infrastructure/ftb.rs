//! Feed The Beast's API. It has a hundred packs and no filters, so all of them are kept for an hour and searched
//! here.

use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{StreamExt, TryStreamExt, stream};
use reqwest::{Client, StatusCode as Status};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;
use voltrs::{Error, Result, StatusCode};

use crate::packs::domain::{FTB_UNKNOWN, FtbListing, FtbPack, FtbProject};

const API: &str = "https://api.feed-the-beast.com/v1/modpacks/public/modpack";
const TIMEOUT: Duration = Duration::from_secs(60);
const FRESH: Duration = Duration::from_secs(3600);
const PARALLEL: usize = 8;
const UNREACHABLE: &str = "Feed The Beast cannot be reached right now; try again in a minute.";

/// How long an old list serves after a refresh failed.
const RETRY: Duration = Duration::from_secs(60);

/// The packs, and until when they need no refresh.
type Listed = (Instant, Arc<Vec<FtbProject>>);

pub struct Ftb {
    http: Client,
    /// Held while the list is asked for, so that happens once.
    listed: Mutex<Option<Listed>>,
}

#[derive(Deserialize)]
struct Ids {
    packs: Vec<u64>,
}

#[derive(Deserialize)]
struct Changelog {
    #[serde(default)]
    content: String,
}

impl Ftb {
    pub fn new() -> Self {
        let http = Client::builder().user_agent("demand").timeout(TIMEOUT).build().unwrap_or_default();
        Self { http, listed: Mutex::default() }
    }

    /// Every public pack with a version Demand can install.
    pub async fn all(&self) -> Result<Arc<Vec<FtbProject>>> {
        let mut listed = self.listed.lock().await;
        if let Some((_, packs)) = listed.as_ref().filter(|(until, _)| Instant::now() < *until) {
            return Ok(packs.clone());
        }
        match self.ask_all().await {
            Ok(packs) => {
                let packs = Arc::new(packs);
                *listed = Some((Instant::now() + FRESH, packs.clone()));
                Ok(packs)
            }
            Err(error) => {
                let Some((until, old)) = listed.as_mut() else { return Err(error) };
                *until = Instant::now() + RETRY;
                Ok(old.clone())
            }
        }
    }

    async fn ask_all(&self) -> Result<Vec<FtbProject>> {
        let ids: Ids = self.get("all").await?;
        let asked = stream::iter(ids.packs).map(|id| async move { self.get::<FtbProject>(&id.to_string()).await });
        let packs: Vec<_> = asked.buffer_unordered(PARALLEL).try_collect().await?;
        Ok(packs.into_iter().filter(|pack| !pack.private && !pack.installable().is_empty()).collect())
    }

    pub async fn project(&self, id: u64) -> Result<FtbProject> {
        let listed = self.all().await?.iter().find(|pack| pack.id == id).cloned();
        listed.ok_or_else(|| answer(FTB_UNKNOWN))
    }

    pub async fn pack(&self, pack: u64, version: u64) -> Result<FtbPack> {
        let listing: FtbListing = self.get(&format!("{pack}/{version}")).await?;
        listing.try_into().map_err(|reason: String| Error::new(StatusCode::UNPROCESSABLE_ENTITY, reason).public())
    }

    /// Markdown.
    pub async fn changelog(&self, pack: u64, version: u64) -> Result<String> {
        Ok(self.get::<Changelog>(&format!("{pack}/{version}/changelog")).await?.content)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self.http.get(format!("{API}/{path}")).send().await.map_err(|_| answer(UNREACHABLE))?;
        match response.status() {
            Status::NOT_FOUND => Err(answer(FTB_UNKNOWN)),
            status if status.is_success() => response.json().await.map_err(|_| answer(FTB_UNKNOWN)),
            _ => Err(answer(UNREACHABLE)),
        }
    }
}

fn answer(text: &str) -> Error {
    Error::new(StatusCode::BAD_GATEWAY, text.to_owned()).public()
}
