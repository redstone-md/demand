//! What a launcher player wears who chose no skin: the skin of the Minecraft account with the same name, else
//! Steve's. Both come from Mojang and are kept beside the heads.

use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{FRESH_HEAD, FRESH_NOTHING, HeadService, PATIENCE, Skin};
use crate::heads::domain::Lookup;
use crate::launcher::domain::SkinPart;

const STEVE: &str = "skin-steve";
const SLIM: &str = "slim";
/// How long nobody asks for Steve's skin again after it could not be fetched.
const STEVE_AGAIN: Duration = Duration::from_secs(60);

/// A kept skin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worn {
    pub sha256: String,
    /// Thin arms.
    pub slim: bool,
}

impl HeadService {
    /// `None` when Mojang is not asked, or did not answer and nothing is kept.
    pub async fn skin(self: &Arc<Self>, name: &str) -> Option<Worn> {
        self.skins.as_ref()?;
        let own = match Lookup::of(name, None) {
            Some(lookup) => self.own_skin(&name.to_ascii_lowercase(), lookup).await,
            None => None,
        };
        match own {
            Some(skin) => Some(skin),
            None => self.steve().await,
        }
    }

    /// The file of a kept skin.
    pub async fn skin_file(&self, sha256: &str) -> Option<Bytes> {
        // The digest comes from an address and becomes a file name.
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        Some(self.shelf.get(&file_key(sha256)).await?.0)
    }

    async fn own_skin(self: &Arc<Self>, name: &str, lookup: Lookup) -> Option<Worn> {
        if let Some((found, fresh)) = self.kept_skin(name).await {
            if !fresh {
                drop(self.ask(lookup));
            }
            return found;
        }
        let _ = tokio::time::timeout(PATIENCE, self.ask(lookup)).await;
        self.kept_skin(name).await?.0
    }

    /// The kept skin of the account called `name`, or that there is none, and whether that is recent.
    async fn kept_skin(&self, name: &str) -> Option<(Option<Worn>, bool)> {
        let (account, known) = self.kept_account(name).await?;
        let Some(account) = account else { return Some((None, known)) };
        let (record, age) = self.shelf.get(&skin_key(account)).await?;
        if record.is_empty() {
            return Some((None, known && age < FRESH_NOTHING));
        }
        Some((Some(self.whole(&record).await?), known && age < FRESH_HEAD))
    }

    async fn steve(self: &Arc<Self>) -> Option<Worn> {
        if let Some(kept) = self.kept_steve().await {
            return Some(kept);
        }
        let service = self.clone();
        // In a task of its own: a download slower than a caller's patience is still kept for the next one.
        let fetched = tokio::spawn(async move {
            let mut failed = service.steve.lock().await;
            if let Some(kept) = service.kept_steve().await {
                return Some(kept);
            }
            if failed.is_some_and(|at| at.elapsed() < STEVE_AGAIN) {
                return None;
            }
            let _slot = service.slots.acquire().await.ok()?;
            let fetched = service.gate.pass(service.skins.as_ref()?.steve()).await;
            let kept = match fetched {
                Some(png) => service.keep_skin(STEVE, Some(&Skin { png, slim: false })).await,
                None => None,
            };
            *failed = kept.is_none().then(Instant::now);
            kept
        });
        tokio::time::timeout(PATIENCE, fetched).await.ok()?.ok()?
    }

    async fn kept_steve(&self) -> Option<Worn> {
        let (record, _) = self.shelf.get(STEVE).await?;
        self.whole(&record).await
    }

    /// Reads a record; `None` when its file is gone.
    async fn whole(&self, record: &[u8]) -> Option<Worn> {
        let (sha256, arms) = std::str::from_utf8(record).ok()?.split_once(' ')?;
        self.skin_file(sha256).await?;
        Some(Worn { sha256: sha256.to_owned(), slim: arms == SLIM })
    }

    pub(super) async fn keep_skin(&self, key: &str, skin: Option<&Skin>) -> Option<Worn> {
        // Drawn anew like an uploaded skin, so games get nothing but pixels.
        let png = skin.and_then(|skin| SkinPart::Skin.picture(&skin.png).ok());
        let (Some(skin), Some(png)) = (skin, png) else {
            self.keep(key, &[]).await;
            return None;
        };
        let sha256 = hex::encode(Sha256::digest(&png));
        // Games are sent to this file, so without it there is no skin.
        if !self.keep(&file_key(&sha256), &png).await {
            return None;
        }
        let arms = if skin.slim { SLIM } else { "classic" };
        self.keep(key, format!("{sha256} {arms}").as_bytes()).await;
        Some(Worn { sha256, slim: skin.slim })
    }
}

pub(super) fn skin_key(account: Uuid) -> String {
    format!("skin-{}", account.simple())
}

fn file_key(sha256: &str) -> String {
    format!("file-{}", sha256.to_ascii_lowercase())
}
