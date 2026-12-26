//! Where each game keeps its save: `eggs/saves.json` says it for the built-in eggs, and Minecraft Java servers of
//! any egg are recognised by their program.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use demand_eggs::Egg;
use serde::Deserialize;

use super::layout::{Layout, Part};
use crate::games::domain::Edition;
use crate::servers::application::java_properties;

/// The placeholder of `server.properties`' world folder.
pub const LEVEL_NAME: &str = "level-name";
/// Programs that read `server.properties` but keep no Minecraft Java world in it.
const NO_WORLD: [&str; 8] =
    ["limbo", "cuberite", "viaproxy", "nukkit", "powernukkitx", "pocketmine", "velocity", "bungeecord"];

/// A file or folder of a save, relative to the data directory.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartRule {
    /// The folder that holds it inside a stored save.
    pub id: String,
    /// With `{{ENV}}` for egg variables and `{{level-name}}`.
    pub path: String,
    /// A file every such folder has, `*.ext` or a whole name: it finds the part in an imported archive.
    #[serde(default)]
    pub holds: Option<String>,
    /// For a game that keeps every world of the part in a folder of its own: a file each such folder has.
    #[serde(default)]
    pub inside: Option<String>,
    /// The end of its path in an archive; the last folder of `path` when absent.
    #[serde(default)]
    pub tail: Option<String>,
}

impl From<&Part> for PartRule {
    fn from(part: &Part) -> Self {
        Self { id: part.id.clone(), path: part.path.clone(), holds: None, inside: None, tail: None }
    }
}

/// The game reads the world whose files are named by a variable, or by a fixed name.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameRule {
    pub files: String,
    #[serde(default)]
    pub variable: Option<String>,
    #[serde(default)]
    pub rename: Option<String>,
}

/// The game's save is itself one archive file, so an uploaded one is kept packed.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRule {
    pub extension: String,
    pub variable: String,
}

/// One game of the table.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRule {
    pub game: String,
    eggs: Vec<String>,
    pub parts: Vec<PartRule>,
    /// Settings of the server inside a part: they stay when the save changes.
    #[serde(default)]
    pub keep: Vec<String>,
    /// Egg variables that belong to the save, such as the map it was made on.
    #[serde(default)]
    pub variables: Vec<String>,
    #[serde(default)]
    pub name: Option<NameRule>,
    #[serde(default)]
    pub file: Option<FileRule>,
    /// The game makes a new save by itself when it finds none.
    #[serde(default = "yes")]
    pub fresh: bool,
    /// An archive of the save can be unpacked into place.
    #[serde(default = "yes")]
    pub archive: bool,
    /// The game needs the empty folder to be there.
    #[serde(default)]
    pub folder: bool,
    /// New worlds take their seed from `server.properties`.
    #[serde(default)]
    pub seed: bool,
}

fn yes() -> bool {
    true
}

static GAMES: LazyLock<Vec<GameRule>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../eggs/saves.json")).unwrap_or_default());

static JAVA: LazyLock<GameRule> = LazyLock::new(|| {
    let part = |id: &str, suffix: &str| PartRule {
        id: id.into(),
        path: format!("{{{{{LEVEL_NAME}}}}}{suffix}"),
        holds: Some("level.dat".into()),
        inside: None,
        tail: None,
    };
    GameRule {
        game: "minecraft".into(),
        eggs: Vec::new(),
        // Bukkit servers keep the Nether and the End beside the world, the others inside it.
        parts: vec![part("world", ""), part("nether", "_nether"), part("end", "_the_end")],
        keep: Vec::new(),
        variables: Vec::new(),
        name: None,
        file: None,
        fresh: true,
        archive: true,
        folder: false,
        seed: true,
    }
});

impl GameRule {
    /// The rule for servers of `egg`; `None` when nobody told Demand where its game saves.
    pub fn of(egg: &Egg) -> Option<&'static Self> {
        if java_properties(egg).is_some() {
            let program = Edition::of(&egg.name).and_then(|edition| edition.software);
            return program.is_none_or(|program| !NO_WORLD.contains(&program)).then_some(&*JAVA);
        }
        // A copied or imported egg has another id but keeps its name; it must also have the variables.
        let name = egg.name.trim().trim_end_matches("(copy)").trim();
        GAMES.iter().find(|game| {
            let named = game.eggs.iter().any(|known| known.eq_ignore_ascii_case(name));
            named && game.needs().all(|env| egg.variables.iter().any(|variable| variable.env == env))
        })
    }

    pub fn is_java(&self) -> bool {
        self.game == JAVA.game
    }

    /// Whether its worlds are Minecraft's, with a `level.dat`.
    pub fn is_minecraft(&self) -> bool {
        self.is_java() || self.game == "bedrock"
    }

    /// The egg variables the rule reads.
    fn needs(&self) -> impl Iterator<Item = &str> {
        let paths = self.parts.iter().flat_map(|part| placeholders(&part.path)).filter(|name| *name != LEVEL_NAME);
        paths.chain(self.variables.iter().map(String::as_str))
    }

    /// Whether a path depends on `server.properties`.
    pub fn reads_level_name(&self) -> bool {
        self.parts.iter().any(|part| placeholders(&part.path).any(|name| name == LEVEL_NAME))
    }

    /// The paths of a server with these `values` of its variables.
    pub fn layout(&self, values: &BTreeMap<String, String>) -> Option<Layout> {
        let parts = self.parts.iter().map(|part| Some(Part { id: part.id.clone(), path: fill(&part.path, values)? }));
        Some(Layout { parts: parts.collect::<Option<_>>()?, keep: self.keep.clone() })
    }
}

fn placeholders(path: &str) -> impl Iterator<Item = &str> {
    path.split("{{").skip(1).filter_map(|rest| rest.split_once("}}")).map(|(name, _)| name)
}

/// `path` with its placeholders filled; `None` when a value is missing or leads to another folder.
fn fill(path: &str, values: &BTreeMap<String, String>) -> Option<String> {
    let mut filled = path.to_owned();
    for name in placeholders(path) {
        let value = values.get(name).map(|value| value.trim()).filter(|value| !value.is_empty())?;
        if value.contains(['/', '\\', '\0']) || value.starts_with('.') {
            return None;
        }
        filled = filled.replace(&format!("{{{{{name}}}}}"), value);
    }
    Some(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::infrastructure::BUILTIN_EGGS;

    #[test]
    fn every_rule_belongs_to_a_built_in_egg_and_fills_its_paths() {
        let eggs: Vec<Egg> = BUILTIN_EGGS.iter().map(|source| Egg::parse(source).unwrap()).collect();
        assert!(GAMES.len() > 30);
        for game in GAMES.iter() {
            for name in &game.eggs {
                let egg = eggs.iter().find(|egg| &egg.name == name).unwrap_or_else(|| panic!("no egg {name}"));
                let rule = GameRule::of(egg).unwrap_or_else(|| panic!("{name} lacks a variable"));
                assert_eq!(rule.game, game.game);
                let values = egg.variables.iter().map(|item| (item.env.clone(), item.default.clone())).collect();
                let layout = game.layout(&values).unwrap_or_else(|| panic!("{name} has no paths"));
                assert!(layout.parts.iter().all(|part| !part.path.contains("{{")), "{name}");
            }
        }
        let java = |name: &str| {
            let egg = eggs.iter().find(|egg| egg.name == name).unwrap_or_else(|| panic!("no egg {name}"));
            GameRule::of(egg).is_some_and(GameRule::is_java)
        };
        for name in ["Vanilla Minecraft", "Paper", "Forge Minecraft", "Fabric", "Tekkit"] {
            assert!(java(name), "{name}");
        }
        for name in ["Velocity", "Bungeecord", "Vanilla Bedrock", "Limbo", "Cuberite"] {
            assert!(!java(name), "{name}");
        }
    }

    #[test]
    fn a_world_name_cannot_lead_out_of_its_folder() {
        let values = |name: &str| BTreeMap::from([(LEVEL_NAME.to_owned(), name.to_owned())]);
        assert_eq!(JAVA.layout(&values("my world")).unwrap().parts[1].path, "my world_nether");
        for name in ["", "..", "../other", "a/b", ".demand"] {
            assert!(JAVA.layout(&values(name)).is_none(), "{name:?}");
        }
    }
}
