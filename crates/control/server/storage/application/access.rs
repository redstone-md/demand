//! Short-lived access tokens of drives. The control plane keeps each drive's refresh token sealed and trades
//! it for an access token when a job, a check or a space reading needs one.

use std::time::{Duration, Instant};

use moka::sync::Cache;
use tokio::sync::Mutex;
use voltrs::{Error, Result, log};

use super::StorageService;
use crate::storage::domain::StorageTarget;

/// A token is reused only while it has this much life left, so a long backup does not outlive it.
pub(super) const MIN_LIFE: Duration = Duration::from_secs(30 * 60);

const REMOVED: &str = "The storage was removed.";

/// Access tokens by target id, with the moment each expires. Refreshes run one at a time, so two jobs never
/// spend the same refresh token of a provider that rotates it.
pub struct Tokens {
    pub(super) cache: Cache<String, (String, Instant)>,
    refreshing: Mutex<()>,
}

impl Default for Tokens {
    fn default() -> Self {
        let cache = Cache::builder().max_capacity(10_000).time_to_live(Duration::from_secs(24 * 3600)).build();
        Self { cache, refreshing: Mutex::new(()) }
    }
}

impl Tokens {
    fn fresh(&self, target_id: &str) -> Option<String> {
        let (token, expires) = self.cache.get(target_id)?;
        (expires.saturating_duration_since(Instant::now()) >= MIN_LIFE).then_some(token)
    }
}

impl StorageService {
    /// A token with at least half an hour left, refreshed when needed. A refresh token the provider rotates
    /// is sealed and stored again.
    pub(super) async fn access_token(&self, target: &StorageTarget) -> Result<String> {
        if let Some(token) = self.access.fresh(&target.id) {
            return Ok(token);
        }
        let _refreshing = self.access.refreshing.lock().await;
        if let Some(token) = self.access.fresh(&target.id) {
            return Ok(token);
        }
        // The stored secret, not the caller's copy: another job may have rotated it, or the storage may be gone.
        let current = self.targets.get(&target.id).await?.ok_or_else(|| Error::bad_request(REMOVED))?;
        let refresh_token = self.secret(&current)?;
        let tokens = self.drives.refresh(target.kind, &refresh_token).await?;
        // The old refresh token is dead once the provider rotates it: a job must not run on a token we failed to keep.
        if let Some(rotated) = tokens.refresh_token.filter(|rotated| *rotated != refresh_token)
            && let Err(error) = self.targets.set_secret(&target.id, &self.sealer.seal(&rotated)?).await
        {
            log::error(&format!("storage {}: cannot keep the rotated token: {}", target.id, error.message()));
            return Err(error);
        }
        let expires = Instant::now() + tokens.lifetime;
        self.access.cache.insert(target.id.clone(), (tokens.access_token.clone(), expires));
        Ok(tokens.access_token)
    }
}
