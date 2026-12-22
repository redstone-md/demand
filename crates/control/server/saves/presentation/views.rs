//! Saves as the page and agents see them.

use voltrs::prelude::*;

use crate::saves::application::{SaveCard, SaveJob, Shelf};
use crate::saves::domain::{Origin, short_name};

/// Where an installed map came from.
#[model]
pub struct MapOrigin {
    /// `curseforge`.
    pub source: String,
    pub project: String,
    pub file: String,
    pub name: String,
}

impl From<Origin> for MapOrigin {
    fn from(origin: Origin) -> Self {
        Self { source: origin.source, project: origin.project, file: origin.file, name: origin.name }
    }
}

/// An egg variable that belongs to the save, such as the seed or the map it was made on.
#[model]
pub struct SaveVariable {
    pub env: String,
    pub name: String,
    pub value: String,
}

#[model]
pub struct SaveView {
    /// `current` for the save in play before it was given a name.
    pub id: String,
    pub active: bool,
    pub name: String,
    pub bytes: u64,
    /// Unix seconds of its newest file; 0 for a save the game has yet to make.
    pub played_at: i64,
    pub created_at: i64,
    /// The Minecraft version it was last played on.
    pub version: Option<String>,
    /// The world's seed, or the one it will be made with. Text, since it does not fit a JavaScript number.
    pub seed: Option<String>,
    /// The world's picture as a `data:` URL.
    pub icon: Option<String>,
    pub variables: Vec<SaveVariable>,
    pub origin: Option<MapOrigin>,
}

/// What the server's game allows.
#[model]
#[derive(Default)]
pub struct SaveRules {
    /// The game is one Demand knows; for others the owner chooses the folders.
    pub known: bool,
    /// Minecraft Java, the one game with a catalogue of maps.
    pub minecraft: bool,
    /// Files and folders that make up the save.
    pub paths: Vec<String>,
    /// The game makes a new save by itself.
    pub fresh: bool,
    /// New worlds take a seed.
    pub seed: bool,
    pub import: bool,
    /// The file ending an import has when it is not a ZIP of folders; empty otherwise.
    pub file: String,
    /// Values a new save may start with.
    pub variables: Vec<SaveVariable>,
}

#[model]
pub struct SaveList {
    /// False until the server has started once: it has no files yet, and everything else here is empty.
    pub started: bool,
    pub rules: SaveRules,
    /// The save in play first.
    pub saves: Vec<SaveView>,
    pub job: Option<SaveJob>,
}

impl SaveList {
    pub fn new(shelf: &Shelf, cards: Vec<SaveCard>, job: Option<SaveJob>) -> Self {
        Self {
            started: true,
            rules: rules(shelf),
            saves: cards.into_iter().map(|card| view(shelf, card)).collect(),
            job,
        }
    }

    pub fn unstarted() -> Self {
        Self { started: false, rules: SaveRules::default(), saves: Vec::new(), job: None }
    }
}

fn rules(shelf: &Shelf) -> SaveRules {
    let rule = shelf.rule;
    SaveRules {
        known: rule.is_some(),
        minecraft: rule.is_some_and(|rule| rule.is_java()),
        paths: shelf.layout.paths(),
        fresh: rule.is_none_or(|rule| rule.fresh),
        seed: rule.is_some_and(|rule| rule.seed),
        import: shelf.imports(),
        file: rule.and_then(|rule| rule.file.as_ref()).map(|file| file.extension.clone()).unwrap_or_default(),
        variables: shelf.save_variables().into_iter().map(|(env, value)| variable(shelf, env, value)).collect(),
    }
}

fn view(shelf: &Shelf, card: SaveCard) -> SaveView {
    let level = card.level.unwrap_or_default();
    let manifest = card.manifest;
    let variables = if card.active { shelf.save_variables() } else { manifest.variables };
    let seed = level.seed.map(|seed| seed.to_string()).or(Some(manifest.seed)).filter(|seed| !seed.is_empty());
    SaveView {
        id: card.id,
        active: card.active,
        name: if manifest.name.is_empty() { short_name(&level.name.unwrap_or_default(), "") } else { manifest.name },
        bytes: card.bytes,
        played_at: i64::try_from(card.played_at).unwrap_or_default(),
        created_at: manifest.created_at,
        version: level.version,
        seed,
        icon: card.icon,
        variables: variables.into_iter().map(|(env, value)| variable(shelf, env, value)).collect(),
        origin: manifest.origin.map(MapOrigin::from),
    }
}

fn variable(shelf: &Shelf, env: String, value: String) -> SaveVariable {
    let known = shelf.egg.variables.iter().find(|variable| variable.env == env);
    SaveVariable { name: known.map_or_else(|| env.clone(), |variable| variable.name.clone()), env, value }
}
