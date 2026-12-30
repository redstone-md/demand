//! Finds a player's head: kept on this instance, else asked from Mojang once and with care, else drawn.

mod gate;
mod skins;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use bytes::Bytes;
use tokio::sync::{OnceCell, Semaphore};
use uuid::Uuid;
use voltrs::log;

use super::domain::{Lookup, cut, draw};
use super::infrastructure::Shelf;
use gate::Gate;
use skins::skin_key;

const HOUR: Duration = Duration::from_secs(3600);
/// How long a kept answer is taken as it is; an older one is still shown while it is asked again.
const FRESH_HEAD: Duration = Duration::from_secs(24 * 3600);
const FRESH_NAME: Duration = Duration::from_secs(7 * 24 * 3600);
/// The same for "no such player".
const FRESH_NOTHING: Duration = Duration::from_secs(12 * 3600);
/// A picture waits this long for Mojang; then the drawn head stands in and the answer is kept for the next time.
const PATIENCE: Duration = Duration::from_millis(1800);
const AT_ONCE: usize = 4;

/// A skin file as Mojang has it.
#[derive(Clone, Debug)]
pub struct Skin {
    pub png: Bytes,
    /// Thin arms.
    pub slim: bool,
}

/// Mojang's records of players.
#[async_trait]
pub trait Skins: Send + Sync {
    /// The account called `name`; `None` when there is none.
    async fn account(&self, name: &str) -> Result<Option<Uuid>, String>;
    /// The skin file of an account; `None` when it uses one of the game's own.
    async fn skin(&self, account: Uuid) -> Result<Option<Skin>, String>;
    /// The file of Steve, the game's best-known skin of its own.
    async fn steve(&self) -> Result<Bytes, String>;
}

/// A head to show, and how long a browser may keep it.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub picture: Bytes,
    pub keep: Duration,
}

/// `None` for a player known to have no skin.
type Found = Option<Bytes>;

pub struct HeadService {
    /// `None` when this instance asks no other site.
    skins: Option<Arc<dyn Skins>>,
    shelf: Shelf,
    /// Lookups on their way, so a player shown twice is asked for once.
    open: Mutex<HashMap<Lookup, Arc<OnceCell<Option<Found>>>>>,
    slots: Semaphore,
    /// Held while Steve's skin is downloaded, so it is downloaded once.
    /// Held while Steve's skin is fetched; when that last failed, since those who waited must not try in turn.
    steve: tokio::sync::Mutex<Option<Instant>>,
    gate: Gate,
}

impl HeadService {
    pub fn new(skins: Option<Arc<dyn Skins>>, shelf: Shelf) -> Self {
        Self {
            skins,
            shelf,
            open: Mutex::default(),
            slots: Semaphore::new(AT_ONCE),
            steve: tokio::sync::Mutex::default(),
            gate: Gate::default(),
        }
    }

    pub async fn head(self: &Arc<Self>, name: &str, id: Option<Uuid>) -> Head {
        let drawn = |keep| Head { picture: draw(name), keep };
        let Some(lookup) = Lookup::of(name, id).filter(|_| self.skins.is_some()) else {
            return drawn(24 * HOUR);
        };
        let shown = |found: Found| match found {
            Some(picture) => Head { picture, keep: 6 * HOUR },
            None => drawn(HOUR),
        };
        if let Some((found, fresh)) = self.kept(&lookup).await {
            if !fresh {
                drop(self.ask(lookup));
            }
            return shown(found);
        }
        match tokio::time::timeout(PATIENCE, self.ask(lookup)).await {
            Ok(Ok(Some(found))) => shown(found),
            // Soon asked again: by then the answer may be here.
            _ => drawn(Duration::from_secs(30)),
        }
    }

    /// What is kept for a player, and whether it is recent.
    async fn kept(&self, lookup: &Lookup) -> Option<(Found, bool)> {
        let (account, known) = match lookup {
            Lookup::Account(id) => (Some(*id), true),
            Lookup::Name(name) => self.kept_account(name).await?,
        };
        let Some(account) = account else { return Some((None, known)) };
        let (bytes, age) = self.shelf.get(&head_key(account)).await?;
        let found = (!bytes.is_empty()).then_some(bytes);
        let fresh = age < if found.is_some() { FRESH_HEAD } else { FRESH_NOTHING };
        Some((found, known && fresh))
    }

    async fn kept_account(&self, name: &str) -> Option<(Option<Uuid>, bool)> {
        let (bytes, age) = self.shelf.get(&name_key(name)).await?;
        let account = Uuid::try_parse_ascii(&bytes).ok();
        Some((account, age < if account.is_some() { FRESH_NAME } else { FRESH_NOTHING }))
    }

    /// Asks in a task of its own, which goes on when the browser stops waiting.
    fn ask(self: &Arc<Self>, lookup: Lookup) -> tokio::task::JoinHandle<Option<Found>> {
        let cell = {
            let mut open = self.open.lock().unwrap_or_else(|broken| broken.into_inner());
            open.entry(lookup.clone()).or_default().clone()
        };
        let service = self.clone();
        tokio::spawn(async move {
            let found = cell.get_or_init(|| service.fetch(&lookup)).await.clone();
            service.open.lock().unwrap_or_else(|broken| broken.into_inner()).remove(&lookup);
            found
        })
    }

    /// `None` when Mojang cannot be asked now or did not answer; nothing is kept then.
    async fn fetch(&self, lookup: &Lookup) -> Option<Found> {
        let skins = self.skins.as_ref()?;
        let _slot = self.slots.acquire().await.ok()?;
        let account = match lookup {
            Lookup::Account(id) => Some(*id),
            Lookup::Name(name) => match self.kept_account(name).await {
                Some((account, true)) => account,
                _ => {
                    let account = self.gate.pass(skins.account(name)).await?;
                    let text = account.map(|id| id.simple().to_string()).unwrap_or_default();
                    self.keep(&name_key(name), text.as_bytes()).await;
                    account
                }
            },
        };
        let Some(account) = account else { return Some(None) };
        let skin = self.gate.pass(skins.skin(account)).await?;
        let head = skin.as_ref().and_then(|skin| cut(&skin.png));
        self.keep_skin(&skin_key(account), skin.as_ref()).await;
        self.keep(&head_key(account), head.as_deref().unwrap_or_default()).await;
        Some(head)
    }

    /// Whether it was kept.
    async fn keep(&self, key: &str, bytes: &[u8]) -> bool {
        let kept = self.shelf.put(key, bytes).await;
        kept.inspect_err(|error| log::warn(&format!("a player's head or skin is not kept: {error}"))).is_ok()
    }
}

fn name_key(name: &str) -> String {
    format!("name-{name}")
}

fn head_key(account: Uuid) -> String {
    format!("head-{}", account.simple())
}
