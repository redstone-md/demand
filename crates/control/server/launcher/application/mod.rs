//! What the launcher asks of this instance: accounts of players, proof of who joins a server, and what a player's
//! game needs for each server.

mod accounts;
mod build;
mod joins;
mod launch;
mod look;
mod sessions;
mod signer;
mod skins;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::{OnceCell, Semaphore};
use voltrs::{AppHandle, Error, Result};

use crate::auth::application::AccountService;
use crate::auth::domain::SettingRepository;
use crate::clouds::application::Sealer;
use crate::launcher::domain::{Content, LauncherServer, LauncherServerRepository, PlayerRepository, TextureRepository};
use crate::launcher::infrastructure::{Records, Store, Web};

pub use accounts::NewInvite;
pub use build::{BuildPhase, BuildState};
pub use joins::Joins;
pub use signer::Signer;
pub use skins::DefaultSkins;

/// Servers whose files are gathered at once.
const BUILDS: usize = 2;
/// How long a player who pressed Play is taken to be on the way to the server.
const ON_THE_WAY: Duration = Duration::from_secs(60);

/// What is known about a file on the web once it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digested {
    pub sha256: String,
    pub size: u64,
}

/// Digests by the one a file's publisher gives, so each file is read once.
#[async_trait]
pub trait DigestBook: Send + Sync {
    async fn known(&self, published: &[String]) -> Result<HashMap<String, Digested>>;
    async fn learn(&self, published: &str, file: &Digested) -> Result<()>;
}

/// What a player's launcher does now.
struct Choice {
    server_id: String,
    /// When it started the game.
    played: Option<Instant>,
}

pub struct LauncherService {
    accounts: Arc<AccountService>,
    players: Arc<dyn PlayerRepository>,
    servers: Arc<dyn LauncherServerRepository>,
    digests: Arc<dyn DigestBook>,
    textures: Arc<dyn TextureRepository>,
    default_skins: OnceLock<Arc<dyn DefaultSkins>>,
    settings: Arc<dyn SettingRepository>,
    /// `None` when the instance has no usable master key.
    sealer: Option<Sealer>,
    signer: OnceCell<Arc<Signer>>,
    /// The look and the posts are kept whole: changed by one at a time.
    look_lock: tokio::sync::Mutex<()>,
    store: Arc<Store>,
    /// Lists of files are completed one at a time.
    settling: tokio::sync::Mutex<()>,
    web: Web,
    /// The panel's address, which is also the launcher's and the login server's.
    address: String,
    app: OnceLock<AppHandle>,
    joins: Joins,
    builds: Mutex<HashMap<String, BuildState>>,
    slots: Semaphore,
    /// A password's hash to compare with when there is no such player.
    nobody: OnceCell<String>,
    /// The server whose files each player's launcher asked for last, the one it starts next, and when it did.
    chosen: Mutex<HashMap<String, Choice>>,
}

impl LauncherService {
    pub fn new(
        accounts: Arc<AccountService>,
        records: Records,
        sealer: Option<Sealer>,
        store: Store,
        address: String,
    ) -> Arc<Self> {
        Arc::new(Self {
            accounts,
            players: records.players,
            servers: records.servers,
            digests: records.digests,
            textures: records.textures,
            default_skins: OnceLock::new(),
            settings: records.settings,
            sealer,
            signer: OnceCell::new(),
            look_lock: tokio::sync::Mutex::default(),
            store: Arc::new(store),
            settling: tokio::sync::Mutex::default(),
            web: Web::new(),
            address,
            app: OnceLock::new(),
            joins: Joins::default(),
            builds: Mutex::default(),
            slots: Semaphore::new(BUILDS),
            nobody: OnceCell::new(),
            chosen: Mutex::default(),
        })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    pub fn set_default_skins(&self, skins: Arc<dyn DefaultSkins>) {
        let _ = self.default_skins.set(skins);
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("the launcher is not ready yet"))
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    /// Whose servers the launcher shows at this address: the account that set the instance up.
    pub async fn owner(&self) -> Result<String> {
        self.accounts.first().await?.map(|user| user.id).ok_or_else(Error::not_found)
    }

    pub async fn server(&self, server_id: &str) -> Result<Option<LauncherServer>> {
        self.servers.get(server_id).await
    }

    /// The servers the launcher lists.
    pub async fn listed(&self) -> Result<Vec<LauncherServer>> {
        let owner = self.owner().await?;
        Ok(self.servers.enabled().await?.into_iter().filter(|server| server.owner_id == owner).collect())
    }

    pub async fn content(&self, server_id: &str) -> Option<Arc<Content>> {
        self.store.content(server_id).await
    }

    pub async fn kept(&self, sha256: &str) -> Option<bytes::Bytes> {
        self.store.read(sha256).await
    }

    pub async fn save(&self, server: &LauncherServer) -> Result<()> {
        self.servers.save(server).await
    }

    pub async fn note_address(&self, server_id: &str, address: &str) -> Result<()> {
        self.servers.note_address(server_id, address).await
    }

    /// Drops everything about a deleted server.
    pub async fn forget(&self, server_id: &str) -> Result<()> {
        self.builds().remove(server_id);
        self.store.forget(server_id).await;
        self.servers.delete(server_id).await
    }

    /// Notes which server a player's launcher prepares.
    pub fn choose(&self, player_id: &str, server_id: &str) {
        self.chosen().insert(player_id.to_owned(), Choice { server_id: server_id.to_owned(), played: None });
    }

    /// The player's game starts now; tells for which server.
    pub fn set_out(&self, player_id: &str) -> Option<String> {
        let mut chosen = self.chosen();
        let choice = chosen.get_mut(player_id)?;
        choice.played = Some(Instant::now());
        Some(choice.server_id.clone())
    }

    /// Whether the player's game loads now to join this server.
    pub fn expects(&self, player_id: &str, server_id: &str) -> bool {
        let chosen = self.chosen();
        let choice = chosen.get(player_id).filter(|choice| choice.server_id == server_id);
        choice.and_then(|choice| choice.played).is_some_and(|played| played.elapsed() < ON_THE_WAY)
    }

    fn chosen(&self) -> MutexGuard<'_, HashMap<String, Choice>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn builds(&self) -> MutexGuard<'_, HashMap<String, BuildState>> {
        self.builds.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
