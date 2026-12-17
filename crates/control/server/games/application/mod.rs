//! Use cases of the game catalogue: import an egg from text or a URL, list, read and remove eggs.

mod fetch;

use std::sync::Arc;

use demand_eggs::{Egg, Format};
use voltrs::{Error, Result};

pub use fetch::{EggFetcher, MAX_EGG_BYTES};

use crate::app::now;
use crate::auth::domain::User;
use crate::games::domain::{EggPage, EggRecord, EggRepository, EggSummary};

/// The catalogue of one instance. Importing an egg with a known id replaces it.
pub struct CatalogService {
    eggs: Arc<dyn EggRepository>,
    fetcher: EggFetcher,
}

impl CatalogService {
    pub fn new(eggs: Arc<dyn EggRepository>, fetcher: EggFetcher) -> Self {
        Self { eggs, fetcher }
    }

    /// Parses `source` as a Pterodactyl or Pelican egg and stores it.
    pub async fn import(&self, source: String, by: &User) -> Result<EggSummary> {
        let egg = Egg::parse(&source).map_err(|error| Error::bad_request(format!("not a usable egg: {error}")))?;
        let summary = summarize(&egg);
        self.eggs.save(&EggRecord { summary: summary.clone(), source, imported_by: by.id.clone() }).await?;
        Ok(summary)
    }

    pub async fn import_url(&self, url: &str, by: &User) -> Result<EggSummary> {
        let source = self.fetcher.fetch(url).await?;
        self.import(source, by).await
    }

    pub async fn list(&self, query: &str, offset: u64, limit: u64) -> Result<EggPage> {
        self.eggs.list(query, offset, limit).await
    }

    /// The parsed egg, for servers created from it.
    #[allow(dead_code, reason = "used by the servers module")]
    pub async fn egg(&self, id: &str) -> Result<Option<Egg>> {
        match self.eggs.source(id).await? {
            Some(source) => Egg::parse(&source).map(Some).map_err(|error| Error::internal(error.to_string())),
            None => Ok(None),
        }
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        self.eggs.delete(id).await
    }
}

fn summarize(egg: &Egg) -> EggSummary {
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
        updated_at: now(),
    }
}

/// The `meta.version` text of a format, as egg authors know it.
fn format_label(format: Format) -> &'static str {
    match format {
        Format::PtdlV2 => "PTDL_v2",
        Format::PlcnV1 => "PLCN_v1",
        Format::PlcnV2 => "PLCN_v2",
        Format::PlcnV3 => "PLCN_v3",
    }
}
