//! The game catalogue: eggs imported into this instance, kept as their source text plus a summary for lists.

mod family;
mod guide;

use async_trait::async_trait;
use voltrs::prelude::*;

use crate::art::domain::ArtView;

pub use family::{Edition, EditionKind, Family, GameEntry};
pub use guide::{GameGuide, SettingControl, SettingGroup, Words};

/// Where an egg came from, which decides who may change it.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EggOrigin {
    /// Ships with Demand and is refreshed on every start; read-only, changed through a copy.
    Builtin,
    /// Imported by an admin from a URL or a file.
    Imported,
    /// A copy of another egg, edited on this instance.
    Copy,
}

impl EggOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Imported => "imported",
            Self::Copy => "copy",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "builtin" => Self::Builtin,
            "copy" => Self::Copy,
            _ => Self::Imported,
        }
    }
}

/// What the catalogue shows of an egg without parsing its source again.
#[model]
#[derive(Clone)]
pub struct EggSummary {
    /// The egg's UUID, or the one derived at import (see `demand_eggs::identity`).
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    /// `PTDL_v1`, `PTDL_v2`, `PLCN_v1`, `PLCN_v2` or `PLCN_v3`.
    pub format: String,
    /// The default runtime image.
    pub image: Option<String>,
    pub tags: Vec<String>,
    pub variables: u32,
    pub update_url: Option<String>,
    pub origin: EggOrigin,
    /// Filled in by the catalogue service; the repository leaves it empty.
    pub art: ArtView,
    /// Unix seconds of the last import of this egg.
    pub updated_at: i64,
}

/// An egg as stored: its summary and the file it was imported from, which stays the source of truth.
pub struct EggRecord {
    pub summary: EggSummary,
    pub source: String,
    /// The user who imported this version; `demand` for built-in eggs.
    pub imported_by: String,
}

/// One page of the library, sorted by name.
pub struct GameList {
    pub games: Vec<GameEntry>,
    pub page: u64,
    pub pages: u64,
}

/// Imported eggs. `save` replaces an egg with the same id, so a re-import updates it.
#[async_trait]
pub trait EggRepository: Send + Sync {
    async fn save(&self, egg: &EggRecord) -> Result<()>;
    /// Every egg, by name.
    async fn all(&self) -> Result<Vec<EggSummary>>;
    async fn get(&self, id: &str) -> Result<Option<EggRecord>>;
    async fn delete(&self, id: &str) -> Result<()>;
}
