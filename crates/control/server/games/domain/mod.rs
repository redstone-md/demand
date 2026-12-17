//! The game catalogue: eggs imported into this instance, kept as their source text plus a summary for lists.

use async_trait::async_trait;
use voltrs::prelude::*;

/// What the catalogue shows of an egg without parsing its source again.
#[model]
#[derive(Clone)]
pub struct EggSummary {
    /// The egg's UUID, or the one derived at import (see `demand_eggs::identity`).
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    /// `PTDL_v2`, `PLCN_v1`, `PLCN_v2` or `PLCN_v3`.
    pub format: String,
    /// The default runtime image.
    pub image: Option<String>,
    pub tags: Vec<String>,
    pub variables: u32,
    pub update_url: Option<String>,
    /// Unix seconds of the last import of this egg.
    pub updated_at: i64,
}

/// An egg as stored: its summary and the file it was imported from, which stays the source of truth.
pub struct EggRecord {
    pub summary: EggSummary,
    pub source: String,
    /// The user who imported this version.
    pub imported_by: String,
}

/// One page of the catalogue, sorted by name.
pub struct EggPage {
    pub eggs: Vec<EggSummary>,
    pub total: u64,
}

/// Imported eggs. `save` replaces an egg with the same id, so a re-import updates it.
#[async_trait]
pub trait EggRepository: Send + Sync {
    async fn save(&self, egg: &EggRecord) -> Result<()>;
    /// `query` matches the name or the author.
    async fn list(&self, query: &str, offset: u64, limit: u64) -> Result<EggPage>;
    async fn source(&self, id: &str) -> Result<Option<String>>;
    async fn delete(&self, id: &str) -> Result<()>;
}
