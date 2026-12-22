//! What a save is, where each game keeps it, and how two saves change places.

pub mod archive;
mod games;
pub mod layout;
mod maps;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use voltrs::{Error, Result};

pub use games::{GameRule, LEVEL_NAME, NameRule, PartRule};
pub use layout::{Layout, Part};
pub use maps::{MapFit, newest_first};

pub const MAX_NAME: usize = 60;
/// Stored saves of one server.
pub const MAX_SAVES: usize = 100;

/// Where an installed map came from. Only what names it: the catalogue's own data is not kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub source: String,
    pub project: String,
    pub file: String,
    pub name: String,
}

/// `save.json` beside a save's files, so saves travel with the server and its backups.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub name: String,
    /// Unix seconds.
    pub created_at: i64,
    /// When it was last taken out of play; 0 for a save that never was in play.
    pub stored_at: i64,
    /// Part id to the path it was live at.
    pub parts: BTreeMap<String, String>,
    /// Egg variables that belong to the save, set again when it comes back.
    pub variables: BTreeMap<String, String>,
    /// For the world the game will generate; empty for a random one.
    pub seed: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
}

/// A save's name as the owner typed it.
pub fn clean_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(Error::validation([("name", format!("Use 1 to {MAX_NAME} characters"))]));
    }
    Ok(name.to_owned())
}

/// `name` cut to what a save may be called, for names Demand takes from a file or a catalogue. Minecraft's colour
/// codes, `§` and the character after it, are left out.
pub fn short_name(name: &str, fallback: &str) -> String {
    let mut chars = name.chars();
    let mut clean = String::new();
    while let Some(char) = chars.next() {
        match char {
            '§' => drop(chars.next()),
            _ if char.is_control() => {}
            _ => clean.push(char),
        }
    }
    let short: String = clean.trim().chars().take(MAX_NAME).collect();
    if short.is_empty() { fallback.to_owned() } else { short.trim_end().to_owned() }
}
