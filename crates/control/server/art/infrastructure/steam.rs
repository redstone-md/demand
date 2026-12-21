//! Steam's artwork of the games in the table, fetched once and kept in a folder. A folder rather than the
//! database: the files can always be fetched again, so they should not grow the database or its backups.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::sync::Mutex;
use voltrs::{Result, log};

use super::icon;
use crate::app::ResultExt;
use crate::art::application::sniff;
use crate::art::domain::{Asset, Game, Picture, SteamAsset, game, games};

const LIBRARY: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";
/// Client icons are kept apart from the other files.
const CLIENT_ICONS: &str = "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps";
const TIMEOUT: Duration = Duration::from_secs(15);
const MAX_BYTES: usize = 4 * 1024 * 1024;
/// How long an asset is not asked for again after a failure.
const RETRY_AFTER: Duration = Duration::from_secs(300);

pub struct SteamArt {
    client: reqwest::Client,
    folder: PathBuf,
    /// One entry per asset of the table: held while it is fetched, so a page of viewers makes one request,
    /// and remembering the last failure.
    failures: HashMap<(u32, Asset), Mutex<Option<Instant>>>,
}

impl SteamArt {
    pub fn new(folder: impl Into<PathBuf>) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .https_only(true)
            .build()
            .or_internal("cannot build the HTTP client")?;
        let assets = games().iter().flat_map(|game| Asset::ALL.map(|asset| ((game.app, asset), Mutex::default())));
        Ok(Self { client, folder: folder.into(), failures: assets.collect() })
    }

    /// The asset from the folder, or from Steam the first time; `None` for an app outside the table and while
    /// Steam cannot be reached.
    pub async fn get(&self, app: u32, asset: Asset) -> Option<Picture> {
        let (game, failed) = (game(app)?, self.failures.get(&(app, asset))?);
        let path = self.folder.join(format!("{app}-{}-{}", asset.as_str(), game.version(asset)));
        if let Some(picture) = read(&path).await {
            return Some(picture);
        }
        let mut failed = failed.lock().await;
        if failed.is_some_and(|at| at.elapsed() < RETRY_AFTER) {
            return None;
        }
        // Someone else may have fetched it while this request waited.
        if let Some(picture) = read(&path).await {
            return Some(picture);
        }
        match self.fetch(game, asset).await {
            Ok(picture) => {
                if let Err(error) = self.keep(&path, &picture.bytes).await {
                    log::warn(&format!("artwork is not kept in {}: {error}", self.folder.display()));
                }
                *failed = None;
                Some(picture)
            }
            Err(error) => {
                log::warn(&format!("no {} of {} from Steam: {error}", asset.as_str(), game.title));
                *failed = Some(Instant::now());
                None
            }
        }
    }

    async fn fetch(&self, game: &Game, asset: Asset) -> std::result::Result<Picture, String> {
        let source = game.asset(asset);
        let bytes = self.download(&address(game.app, &source)).await?;
        let bytes = match asset {
            Asset::Banner | Asset::Cover => bytes,
            Asset::Icon => tokio::task::spawn_blocking(move || icon::render(&bytes, &source))
                .await
                .map_err(|error| error.to_string())??,
        };
        picture(bytes).ok_or_else(|| "the answer is not a picture".into())
    }

    async fn download(&self, address: &str) -> std::result::Result<Vec<u8>, String> {
        let mut response = self.client.get(address).send().await.map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            return Err(format!("{address} answered {}", response.status()));
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|error| error.to_string())? {
            if body.len() + chunk.len() > MAX_BYTES {
                return Err(format!("{address} is larger than {MAX_BYTES} bytes"));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    /// Written under another name first, so a read never sees half a file.
    async fn keep(&self, path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
        tokio::fs::create_dir_all(&self.folder).await?;
        let partial = path.with_extension("part");
        tokio::fs::write(&partial, bytes).await?;
        tokio::fs::rename(&partial, path).await
    }
}

fn address(app: u32, asset: &SteamAsset) -> String {
    let base = if asset.file.ends_with(".ico") { CLIENT_ICONS } else { LIBRARY };
    format!("{base}/{app}/{}", asset.file)
}

async fn read(path: &std::path::Path) -> Option<Picture> {
    picture(tokio::fs::read(path).await.ok()?)
}

fn picture(bytes: Vec<u8>) -> Option<Picture> {
    let (_, content_type) = sniff(&bytes)?;
    Some(Picture { content_type, bytes: Bytes::from(bytes) })
}
