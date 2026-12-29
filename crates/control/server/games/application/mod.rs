//! Use cases of the game catalogue: built-in eggs, import from text or a URL, copies an admin edits,
//! list, read and remove.

mod fetch;

use std::sync::Arc;

use async_trait::async_trait;
use demand_eggs::{Egg, Format, with_identity};
use voltrs::{Error, Result};

pub use fetch::{EggFetcher, MAX_EGG_BYTES};

use crate::app::now;
use crate::art::application::ArtService;
use crate::art::domain::{ArtScope, ArtView, Subject};
use crate::auth::domain::User;
use crate::games::domain::{EggOrigin, EggRecord, EggRepository, EggSummary, Family, GameEntry, GameList};
use crate::machines::domain::{AUTO_DISK_GB, STEAM_DISK_GB};
use crate::servers::domain::GameDirectory;

/// The `imported_by` of built-in eggs.
const BUILTIN_AUTHOR: &str = "demand";
/// The shelf is filtered by genre in the browser, so one page holds a whole usual library.
const GAMES_PER_PAGE: usize = 240;

/// The catalogue of one instance. Importing an egg with a known id replaces it, unless that egg is built in or a copy.
pub struct CatalogService {
    eggs: Arc<dyn EggRepository>,
    fetcher: EggFetcher,
    art: Arc<ArtService>,
}

impl CatalogService {
    pub fn new(eggs: Arc<dyn EggRepository>, fetcher: EggFetcher, art: Arc<ArtService>) -> Self {
        Self { eggs, fetcher, art }
    }

    /// Stores the eggs that ship with Demand, replacing older built-in versions. An egg an admin imported
    /// under the same id stays as it is.
    pub async fn seed(&self, sources: &[&str]) -> Result<()> {
        for source in sources {
            let egg = Egg::parse(source).map_err(|error| Error::internal(format!("a built-in egg: {error}")))?;
            let existing = self.eggs.get(&egg.id.to_string()).await?;
            if existing.is_some_and(|record| record.summary.origin != EggOrigin::Builtin) {
                continue;
            }
            let summary = summarize(&egg, EggOrigin::Builtin);
            let record = EggRecord { summary, source: (*source).to_owned(), imported_by: BUILTIN_AUTHOR.into() };
            self.eggs.save(&record).await?;
        }
        Ok(())
    }

    /// Parses `source` as a Pterodactyl or Pelican egg and stores it. Only an imported egg is replaced:
    /// built-in eggs change with a release, and a copy keeps an admin's edits.
    pub async fn import(&self, source: String, by: &User) -> Result<EggSummary> {
        let egg = parse(&source)?;
        if let Some(existing) = self.eggs.get(&egg.id.to_string()).await? {
            writable(&existing.summary)?;
            if existing.summary.origin == EggOrigin::Copy {
                return Err(Error::bad_request(format!(
                    "{} is an edited copy with the same id. Edit it or remove it first.",
                    existing.summary.name
                )));
            }
        }
        self.store(&egg, source, EggOrigin::Imported, by).await
    }

    pub async fn import_url(&self, url: &str, by: &User) -> Result<EggSummary> {
        let source = self.fetcher.fetch(url).await?;
        self.import(source, by).await
    }

    /// Copies egg `id` under a new id, so an admin can change it; the copy no longer follows upstream updates.
    pub async fn duplicate(&self, id: &str, by: &User) -> Result<EggSummary> {
        let original = self.record(id).await?;
        let name = format!("{} (copy)", original.summary.name);
        let source = with_identity(&original.source, uuid::Uuid::now_v7(), Some(&name)).map_err(unusable)?;
        self.store(&parse(&source)?, source, EggOrigin::Copy, by).await
    }

    /// Replaces the source of an egg that is not built in. The egg keeps its id whatever the text says.
    pub async fn edit(&self, id: &str, source: &str, by: &User) -> Result<EggSummary> {
        let current = self.record(id).await?;
        writable(&current.summary)?;
        let egg_id = parse(&current.source)?.id;
        let source = with_identity(source, egg_id, None).map_err(unusable)?;
        self.store(&parse(&source)?, source, current.summary.origin, by).await
    }

    /// Page `page` of the games `query` finds. A page past the end (a stale link, a removed egg) is the last one.
    pub async fn games(&self, query: &str, page: u64) -> Result<GameList> {
        let mut games = GameEntry::group(self.eggs.all().await?);
        games.retain(|game| game.matches(query));
        let pages = games.len().div_ceil(GAMES_PER_PAGE).max(1);
        let page = usize::try_from(page).unwrap_or(usize::MAX).clamp(1, pages);
        let mut games: Vec<_> = games.into_iter().skip((page - 1) * GAMES_PER_PAGE).take(GAMES_PER_PAGE).collect();
        let subjects: Vec<_> = games.iter().map(cover).collect();
        let views = self.art.views(&subjects).await?;
        for (game, view) in games.iter_mut().zip(views) {
            game.art = view;
        }
        Ok(GameList { games, page: page as u64, pages: pages as u64 })
    }

    /// The game with several programs `id`, with the art of each, or 404.
    pub async fn family(&self, id: &str) -> Result<GameEntry> {
        let family = Family::find(id).ok_or_else(Error::not_found)?;
        let games = GameEntry::group(self.eggs.all().await?);
        let mut game =
            games.into_iter().find(|game| game.family && game.id == family.id).ok_or_else(Error::not_found)?;
        game.art = self.art.view(cover(&game)).await?;
        let subjects: Vec<_> = game.editions.iter().map(|edition| subject(&edition.egg)).collect();
        let views = self.art.views(&subjects).await?;
        for (edition, view) in game.editions.iter_mut().zip(views) {
            edition.egg.art = view;
        }
        Ok(game)
    }

    /// The stored egg `id`, or 404.
    pub async fn record(&self, id: &str) -> Result<EggRecord> {
        let mut record = self.eggs.get(id).await?.ok_or_else(Error::not_found)?;
        record.summary.art = self.art.view(subject(&record.summary)).await?;
        Ok(record)
    }

    /// The egg `id` if admins may change it: any but a built-in one.
    pub async fn editable(&self, id: &str) -> Result<EggSummary> {
        let summary = self.record(id).await?.summary;
        writable(&summary)?;
        Ok(summary)
    }

    /// The parsed egg, for servers created from it.
    pub async fn egg(&self, id: &str) -> Result<Option<Egg>> {
        match self.eggs.get(id).await? {
            Some(record) => Egg::parse(&record.source).map(Some).map_err(|error| Error::internal(error.to_string())),
            None => Ok(None),
        }
    }

    /// Removes an egg that is not built in.
    pub async fn delete(&self, id: &str) -> Result<()> {
        self.editable(id).await?;
        self.eggs.delete(id).await?;
        self.art.forget(ArtScope::Egg, id).await
    }

    async fn store(&self, egg: &Egg, source: String, origin: EggOrigin, by: &User) -> Result<EggSummary> {
        let summary = summarize(egg, origin);
        self.eggs.save(&EggRecord { summary: summary.clone(), source, imported_by: by.id.clone() }).await?;
        Ok(summary)
    }
}

fn subject(egg: &EggSummary) -> Subject<'_> {
    Subject { server_id: None, egg_id: &egg.id, egg_name: &egg.name }
}

fn cover(game: &GameEntry) -> Subject<'_> {
    Subject { server_id: None, egg_id: &game.id, egg_name: &game.name }
}

fn parse(source: &str) -> Result<Egg> {
    Egg::parse(source).map_err(unusable)
}

fn unusable(error: demand_eggs::EggError) -> Error {
    Error::bad_request(format!("not a usable egg: {error}"))
}

/// Built-in eggs change only with a Demand release; admins change a copy instead.
fn writable(summary: &EggSummary) -> Result<()> {
    match summary.origin {
        EggOrigin::Builtin => {
            Err(Error::bad_request(format!("{} is built into Demand. Duplicate it to change it.", summary.name)))
        }
        _ => Ok(()),
    }
}

#[async_trait]
impl GameDirectory for CatalogService {
    async fn runs_on_arm(&self, egg_id: &str) -> Result<bool> {
        Ok(self.egg(egg_id).await?.is_some_and(|egg| egg.arm_image.is_some()))
    }

    async fn disk_gb(&self, egg_id: &str) -> Result<u32> {
        Ok(self.egg(egg_id).await?.map_or(AUTO_DISK_GB, |egg| disk_gb(&egg)))
    }
}

/// The disk a machine created for a server of `egg` needs, in GB.
pub fn disk_gb(egg: &Egg) -> u32 {
    // The `steam_disk_space` feature is missing from some of them.
    let steam = egg.install.as_ref().is_some_and(|install| install.script.to_lowercase().contains("steamcmd"));
    if steam { STEAM_DISK_GB } else { AUTO_DISK_GB }
}

fn summarize(egg: &Egg, origin: EggOrigin) -> EggSummary {
    EggSummary {
        id: egg.id.to_string(),
        name: egg.name.clone(),
        author: egg.author.clone(),
        description: egg.description.clone(),
        format: format_label(egg.format).into(),
        image: egg.images.first().map(|image| image.reference.clone()),
        tags: egg.tags.clone(),
        variables: u32::try_from(egg.variables.len()).unwrap_or(u32::MAX),
        update_url: egg.update_url.clone(),
        origin,
        art: ArtView::default(),
        updated_at: now(),
    }
}

/// The `meta.version` text of a format, as egg authors know it.
fn format_label(format: Format) -> &'static str {
    match format {
        Format::PtdlV1 => "PTDL_v1",
        Format::PtdlV2 => "PTDL_v2",
        Format::PlcnV1 => "PLCN_v1",
        Format::PlcnV2 => "PLCN_v2",
        Format::PlcnV3 => "PLCN_v3",
    }
}
