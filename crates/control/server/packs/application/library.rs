//! An account's own packs: found, handed out as files and deleted.

use std::path::PathBuf;

use voltrs::{Error, Result};

use super::{PackService, Results, iso, refused};
use crate::packs::domain::{MAX_SAVED, MAX_SAVED_BYTES, PackQuery, SavedPack};

const FULL: &str = "Your own packs take all the space they may. Delete some you no longer need first.";

impl PackService {
    /// The account's own packs that fit the query, newest first.
    pub async fn search_library(&self, owner_id: &str, query: &PackQuery) -> Result<Results> {
        if query.page > 0 {
            return Ok(super::empty().into());
        }
        let text = query.text.to_lowercase();
        let fits = |pack: &SavedPack| {
            pack.title.to_lowercase().contains(&text)
                && query.loader.is_none_or(|loader| pack.loader == loader)
                && query.game_version.as_ref().is_none_or(|version| pack.game_version == *version)
        };
        let packs = self.library.list(owner_id).await?.into_iter().filter(fits);
        let cards = packs.map(|pack| {
            let updated = iso(pack.created_at);
            pack.card(updated)
        });
        Ok(Results { cards: cards.collect(), more: false, problems: Vec::new() })
    }

    /// One of the account's packs with its file on this instance's disk.
    pub async fn saved_file(&self, owner_id: &str, sha512: &str) -> Result<(SavedPack, PathBuf)> {
        let packs = self.library.list(owner_id).await?;
        let pack = packs.into_iter().find(|pack| pack.sha512 == sha512).ok_or_else(Error::not_found)?;
        let path = self.uploads.path(sha512).ok_or_else(Error::not_found)?;
        Ok((pack, path))
    }

    /// Servers made from the pack keep their file.
    pub async fn delete_saved(&self, owner_id: &str, sha512: &str) -> Result<()> {
        self.library.delete(owner_id, sha512).await?;
        self.tidy_uploads().await;
        Ok(())
    }

    /// For an account that was deleted.
    pub async fn forget_owner(&self, owner_id: &str) -> Result<()> {
        self.library.forget_owner(owner_id).await?;
        self.tidy_uploads().await;
        Ok(())
    }

    /// Refuses when `size` more bytes are too much for the account.
    pub(super) async fn room_for(&self, owner_id: &str, size: u64) -> Result<()> {
        let packs = self.library.list(owner_id).await?;
        let taken: u64 = packs.iter().map(|pack| pack.size).sum();
        if packs.len() >= MAX_SAVED || taken + size > MAX_SAVED_BYTES {
            return Err(refused(FULL));
        }
        Ok(())
    }
}
