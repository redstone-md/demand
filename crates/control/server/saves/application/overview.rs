//! The saves as the tab lists them, with sizes and what Minecraft worlds say about themselves.

use std::collections::BTreeMap;

use tokio::task::JoinSet;
use voltrs::Result;

use super::level::{Level, icon};
use super::shelf::{CURRENT, Saves, Shelf};
use crate::saves::domain::Manifest;
use crate::saves::domain::layout;

/// One save with everything its card shows.
pub struct SaveCard {
    pub id: String,
    pub active: bool,
    pub manifest: Manifest,
    pub bytes: u64,
    /// Unix seconds of its newest file; 0 while it has none.
    pub played_at: u64,
    pub level: Option<Level>,
    pub icon: Option<String>,
}

impl Shelf {
    /// The save in play first, then the stored ones, the last played first.
    pub async fn overview(&self, saves: Saves) -> Result<Vec<SaveCard>> {
        let active = saves.active.clone();
        let mut manifests: BTreeMap<String, Manifest> = saves.all;
        let current = active.as_ref().and_then(|id| manifests.remove(id));
        let current = current.unwrap_or_else(|| Manifest { name: self.default_name(), ..Manifest::default() });

        let live = self.layout.paths();
        let paths = live.iter().cloned().chain(manifests.keys().map(|id| layout::data(id))).collect();
        let sizes = self.disk.measure(paths).await?;
        let size = |path: &str| sizes.get(path).map_or((0, 0), |size| (size.bytes, size.modified));

        let (bytes, played_at) =
            live.iter().map(|path| size(path)).fold((0, 0), |all, one| (all.0 + one.0, all.1.max(one.1)));
        let mut cards = vec![SaveCard {
            id: active.unwrap_or_else(|| CURRENT.into()),
            active: true,
            manifest: current,
            bytes,
            played_at,
            level: None,
            icon: None,
        }];
        let mut stored: Vec<SaveCard> = manifests
            .into_iter()
            .map(|(id, manifest)| {
                let (bytes, played_at) = size(&layout::data(&id));
                SaveCard { id, active: false, manifest, bytes, played_at, level: None, icon: None }
            })
            .collect();
        stored.sort_by_key(|card| {
            std::cmp::Reverse((card.manifest.stored_at.max(card.manifest.created_at), card.id.clone()))
        });
        cards.append(&mut stored);
        if self.rule.is_some_and(|rule| rule.is_minecraft()) {
            self.describe(&mut cards).await;
        }
        Ok(cards)
    }

    /// What the Minecraft world in play says about itself.
    pub async fn live_level(&self) -> Option<Level> {
        let folder = self.layout.parts.first().map(|part| part.path.as_str())?;
        Level::read(&self.disk, folder).await
    }

    /// Reads the worlds side by side; what cannot be read is left out of the card.
    async fn describe(&self, cards: &mut [SaveCard]) {
        let mut reads = JoinSet::new();
        for (index, card) in cards.iter().enumerate().filter(|(_, card)| card.bytes > 0) {
            let folder = match card.active {
                true => self.layout.parts.first().map(|part| part.path.clone()).unwrap_or_default(),
                false => layout::stored(&card.id, "world"),
            };
            let disk = self.disk.clone();
            reads.spawn(async move { (index, Level::read(&disk, &folder).await, icon(&disk, &folder).await) });
        }
        while let Some(read) = reads.join_next().await {
            if let Ok((index, level, icon)) = read {
                (cards[index].level, cards[index].icon) = (level, icon);
            }
        }
    }
}
