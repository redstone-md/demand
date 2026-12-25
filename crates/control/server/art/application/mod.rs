//! Use cases of pictures: what a list or a page shows, and changing a server's or an egg's own.

mod picture;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use voltrs::{Error, Result};

pub use picture::sniff;

use super::domain::{ArtChoice, ArtRepository, ArtScope, ArtSlot, ArtSource, ArtView, Picture, Subject};

const MAX_PRESET: usize = 40;

/// What someone picks for a slot.
pub enum Pick {
    /// Back to the egg's picture or the game's.
    Default,
    /// A design the UI owns and draws; only its id is checked here.
    Preset(String),
    Upload(bytes::Bytes),
}

pub struct ArtService {
    art: Arc<dyn ArtRepository>,
    /// Whether this instance fetches artwork from Steam.
    steam: bool,
}

impl ArtService {
    pub fn new(art: Arc<dyn ArtRepository>, steam: bool) -> Self {
        Self { art, steam }
    }

    /// The pictures of every subject, in their order, with one query for all of them.
    pub async fn views(&self, subjects: &[Subject<'_>]) -> Result<Vec<ArtView>> {
        let servers: Vec<&str> = subjects.iter().filter_map(|subject| subject.server_id).collect();
        let mut eggs: Vec<&str> = subjects.iter().map(|subject| subject.egg_id).collect();
        eggs.sort_unstable();
        eggs.dedup();
        let choices = if eggs.is_empty() { Vec::new() } else { self.art.of(&servers, &eggs).await? };
        Ok(subjects.iter().map(|subject| ArtView::resolve(*subject, &choices, self.steam)).collect())
    }

    pub async fn view(&self, subject: Subject<'_>) -> Result<ArtView> {
        Ok(self.views(&[subject]).await?.pop().unwrap_or_default())
    }

    /// Changes one slot and returns what it shows now. The caller has checked that the actor may edit it.
    pub async fn choose(
        &self,
        scope: ArtScope,
        subject_id: &str,
        slot: ArtSlot,
        pick: Pick,
    ) -> Result<Option<ArtSource>> {
        let (source, picture) = match pick {
            Pick::Default => {
                self.art.remove(scope, subject_id, Some(slot)).await?;
                return Ok(None);
            }
            Pick::Preset(preset) => (ArtSource::Preset(preset_id(preset)?), None),
            // A random id that no one can guess: the picture's address is its key, see `presentation::routes`.
            Pick::Upload(bytes) => {
                (ArtSource::Image(uuid::Uuid::new_v4().simple().to_string()), Some(picture::check(slot, bytes)?))
            }
        };
        let choice = ArtChoice { scope, subject_id: subject_id.to_owned(), slot, source };
        self.art.save(&choice, picture).await?;
        Ok(Some(choice.source))
    }

    /// An uploaded picture by the id in its address.
    pub async fn picture(&self, id: &str) -> Result<Option<Picture>> {
        self.art.picture(id).await
    }

    /// Drops everything chosen for a removed server or egg.
    pub async fn forget(&self, scope: ArtScope, subject_id: &str) -> Result<()> {
        self.art.remove(scope, subject_id, None).await
    }
}

fn preset_id(preset: String) -> Result<String> {
    let known = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    if preset.is_empty() || preset.len() > MAX_PRESET || !preset.bytes().all(known) {
        return Err(Error::validation([("preset", "Choose one of the listed designs")]));
    }
    Ok(preset)
}
