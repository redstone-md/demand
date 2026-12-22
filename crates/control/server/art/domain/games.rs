//! The games Demand knows on Steam: `eggs/art.json` names each one's app id and its files on Steam's CDN.
//! The panel fetches only what this table lists.

use std::sync::LazyLock;

use serde::Deserialize;
use sha2::{Digest, Sha256};

/// A picture of a game that Steam has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Asset {
    /// 1920 × 620.
    Banner,
    /// 600 × 900.
    Cover,
    /// Square, up to 256 px.
    Icon,
}

impl Asset {
    pub const ALL: [Self; 3] = [Self::Banner, Self::Cover, Self::Icon];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Banner => "banner",
            Self::Cover => "cover",
            Self::Icon => "icon",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|asset| asset.as_str() == value)
    }
}

/// A file of an app on Steam's CDN, and how an icon is cut out of it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteamAsset {
    pub file: String,
    /// `x, y, width, height`: many games ship only a 32 px icon, so theirs is cut from a larger picture.
    #[serde(default)]
    pub crop: Option<[u32; 4]>,
    /// `#rrggbb` behind a transparent logo.
    #[serde(default)]
    pub background: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    /// Steam's id of the game itself, not of its dedicated server.
    pub app: u32,
    #[serde(rename = "game")]
    pub title: String,
    /// Words an egg's name holds when it is this game. With a leading `=` they have to be the whole name:
    /// `rust` is also a programming language with eggs of its own.
    names: Vec<String>,
    banner: String,
    cover: String,
    icon: SteamAsset,
    /// Its eggs show `title`: their own name is an abbreviation such as "nmrih".
    #[serde(default)]
    rename: bool,
}

/// Part of an egg's name that does not tell games apart.
const NOISE: [&str; 6] = ["server", "dedicated", "vanilla", "copy", "reworked", "the"];

impl Game {
    pub fn asset(&self, asset: Asset) -> SteamAsset {
        let plain = |file: &str| SteamAsset { file: file.to_owned(), crop: None, background: None };
        match asset {
            Asset::Banner => plain(&self.banner),
            Asset::Cover => plain(&self.cover),
            Asset::Icon => self.icon.clone(),
        }
    }

    /// Changes when a release points the asset at another file or crop, so browsers and the cache drop the old one.
    pub fn version(&self, asset: Asset) -> String {
        hex::encode(&Sha256::digest(format!("{:?}", self.asset(asset)))[..4])
    }

    /// The panel's own address of the asset.
    pub fn url(&self, asset: Asset) -> String {
        format!("/art/steam/{}/{}?v={}", self.app, asset.as_str(), self.version(asset))
    }

    /// `name` is normalised by `words`.
    fn is_named(&self, name: &str) -> bool {
        self.names.iter().any(|known| match known.strip_prefix('=') {
            Some(whole) => name == whole,
            None => format!(" {name} ").contains(&format!(" {known} ")),
        })
    }
}

static GAMES: LazyLock<Vec<Game>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../eggs/art.json")).expect("eggs/art.json is valid"));

/// Every game of the table.
pub fn games() -> &'static [Game] {
    &GAMES
}

pub fn game(app: u32) -> Option<&'static Game> {
    GAMES.iter().find(|game| game.app == app)
}

/// The game's title for an egg whose own name says little to a player.
pub fn better_name(name: &str) -> Option<&'static str> {
    // A copy keeps its name, which sets it apart from the original.
    let copy = name.to_lowercase().contains("copy");
    game_named(name).filter(|game| game.rename && !copy).map(|game| game.title.as_str())
}

/// The game an egg called `name` runs, when the name says it beyond doubt.
pub fn game_named(name: &str) -> Option<&'static Game> {
    let name = words(name);
    GAMES.iter().find(|game| game.is_named(&name))
}

/// Lowercase words without punctuation and noise: "Garry's Mod - Reworked" becomes "garrys mod".
fn words(name: &str) -> String {
    let plain: String = name
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    plain.split_whitespace().filter(|word| !NOISE.contains(word)).collect::<Vec<_>>().join(" ")
}
