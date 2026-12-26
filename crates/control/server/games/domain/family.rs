//! Games that run on several server programs: Minecraft is one game whether an egg is Paper, Forge or Velocity.
//! Eggs carry no such field, so the game and the program are read from the egg's name.

use voltrs::prelude::*;

use super::{EggOrigin, EggSummary};
use crate::art::domain::{ArtView, better_name};
use crate::plugins::domain::{ContentKind, Software};

/// What a server program adds to the plain game.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum EditionKind {
    /// The game as its makers ship it.
    Vanilla,
    /// Extended on the server only; players join with an unchanged game.
    Plugins,
    /// Players need the same mods.
    Mods,
    /// Installs a set of mods picked by others, which players need too.
    Packs,
    /// Proxies, Bedrock and whatever else belongs to the game.
    Other,
}

/// Where an egg belongs: its game, and what it is called among the game's programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edition {
    pub family: &'static Family,
    pub kind: EditionKind,
    /// The program's name without the game's: "Forge Minecraft" is "Forge".
    pub label: String,
    /// Names a known program in lower case, such as `paper`; the UI has a description for each.
    pub software: Option<&'static str>,
}

/// A game with several server programs.
#[derive(Debug, PartialEq, Eq)]
pub struct Family {
    /// The path segment of the game's pages.
    pub id: &'static str,
    pub name: &'static str,
    /// Its programs name the game by themselves: "Paper" is Minecraft, "BepInEx" could be any game.
    implied: bool,
    /// Words of an egg's name that tell its program, most specific first.
    programs: &'static [(&'static str, EditionKind)],
}

use EditionKind::{Mods, Other, Packs, Plugins, Vanilla};

/// Minecraft programs beside those `Software` knows.
const MINECRAFT: Family = Family {
    id: "minecraft",
    name: "Minecraft",
    implied: true,
    programs: &[
        ("bedrock", Other),
        ("nukkit", Other),
        ("powernukkitx", Other),
        ("pocketmine", Other),
        ("endstone", Other),
        ("waterdogpe", Other),
        ("velocity", Other),
        ("bungeecord", Other),
        ("waterfall", Other),
        ("travertine", Other),
        ("viaproxy", Other),
        ("limbo", Other),
        ("nanolimbo", Other),
        ("geyser", Plugins),
        ("cuberite", Plugins),
        ("ketting", Mods),
        ("mohist", Mods),
        ("magma", Mods),
        ("arclight", Mods),
        ("youer", Mods),
        ("curseforge", Packs),
        ("modrinth", Packs),
        ("ftb", Packs),
        ("tekkit 2", Packs),
        ("tekkit classic", Packs),
        ("tekkit legends", Packs),
        ("tekkit smp", Packs),
        ("tekkit", Packs),
        ("b team", Packs),
        ("blightfall", Packs),
        ("1 12 2 pack", Packs),
        ("1 7 10 pack", Packs),
        ("technic", Packs),
        ("spongeforge", Mods),
        ("spongevanilla", Plugins),
        ("sponge", Plugins),
        ("pufferfish", Plugins),
    ],
};

/// A game whose servers are the plain one and a few with extras.
const fn modded(id: &'static str, name: &'static str, programs: &'static [(&'static str, EditionKind)]) -> Family {
    Family { id, name, implied: false, programs }
}

static FAMILIES: [Family; 7] = [
    MINECRAFT,
    Family { id: "terraria", name: "Terraria", implied: true, programs: &[("tmodloader", Mods), ("tshock", Plugins)] },
    modded("valheim", "Valheim", &[("bepinex", Mods), ("plus", Mods)]),
    modded("v-rising", "V Rising", &[("bepinex", Mods)]),
    modded("stationeers", "Stationeers", &[("bepinex", Mods)]),
    modded("space-engineers", "Space Engineers", &[("torch", Plugins)]),
    modded("assetto-corsa", "Assetto Corsa", &[("freeroam", Plugins)]),
];

impl Family {
    pub fn find(id: &str) -> Option<&'static Self> {
        FAMILIES.iter().find(|family| family.id == id)
    }

    /// The program that `words`, an egg's name in lower case with single spaces, tells.
    fn program(&self, words: &str) -> Option<(&'static str, EditionKind)> {
        self.programs.iter().copied().find(|(program, _)| holds(words, program))
    }
}

/// Whether `phrase` stands in `words` as whole words.
fn holds(words: &str, phrase: &str) -> bool {
    format!(" {words} ").contains(&format!(" {phrase} "))
}

impl Edition {
    /// The game and program an egg called `name` runs; `None` for a game with a single program.
    pub fn of(name: &str) -> Option<Self> {
        let lower = name.to_lowercase();
        let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).collect();
        let words = words.join(" ");
        let (family, program) = FAMILIES.iter().find_map(|family| {
            let program = family.program(&words).or_else(|| (family.id == MINECRAFT.id).then(|| java(name)).flatten());
            let named = holds(&words, &family.name.to_lowercase());
            (named || family.implied && program.is_some()).then_some((family, program))
        })?;
        let label = label(name, family);
        // "Minecraft" alone is the plain game; "Minecraft Something" is a program Demand does not know.
        let plain = program.is_none() && (holds(&words, "vanilla") || label.is_empty());
        let (software, kind) = match program {
            Some((software, kind)) => (Some(software), kind),
            None if plain => (Some("vanilla"), Vanilla),
            None => (None, Other),
        };
        Some(Self { family, kind, label: if label.is_empty() { "Vanilla".into() } else { label }, software })
    }

    /// "Minecraft · Paper", or the egg's own name for a game with a single program.
    pub fn title(name: &str) -> String {
        Self::of(name)
            .map_or_else(|| single(name).to_owned(), |edition| format!("{} · {}", edition.family.name, edition.label))
    }
}

/// The plugin servers and mod loaders the extensions page already tells apart.
fn java(name: &str) -> Option<(&'static str, EditionKind)> {
    let software = Software::detect(name)?;
    let id = match software {
        Software::Paper => "paper",
        Software::Purpur => "purpur",
        Software::Spigot => "spigot",
        Software::Bukkit => "bukkit",
        Software::Folia => "folia",
        Software::Fabric => "fabric",
        Software::Quilt => "quilt",
        Software::Forge => "forge",
        Software::NeoForge => "neoforge",
    };
    Some((id, if software.kind() == ContentKind::Plugins { Plugins } else { Mods }))
}

/// What a game with a single program is called.
fn single(name: &str) -> &str {
    better_name(name).unwrap_or(name)
}

/// `name` without the game's own name; "Vanilla" also goes when another word is left.
fn label(name: &str, family: &Family) -> String {
    let own = |word: &str| family.name.split(' ').any(|part| part.eq_ignore_ascii_case(word));
    let words: Vec<&str> = name.split_whitespace().filter(|word| !own(word) && *word != "-").collect();
    let rest: Vec<&str> = words.iter().copied().filter(|word| !word.eq_ignore_ascii_case("vanilla")).collect();
    // "Vanilla (copy)" keeps its name.
    let label =
        if rest.iter().any(|word| word.starts_with(char::is_alphanumeric)) { rest.join(" ") } else { words.join(" ") };
    // "Stationeers (BepInEx)" leaves only the brackets' content.
    match label.strip_prefix('(').and_then(|inner| inner.strip_suffix(')')) {
        Some(inner) if !inner.eq_ignore_ascii_case("copy") => inner.to_owned(),
        _ => label,
    }
}

/// Programs most people want, listed before the others of their kind.
const USUAL: [&str; 5] = ["paper", "neoforge", "forge", "fabric", "bedrock"];

/// One egg of a game, as the pages list it.
#[model]
#[derive(Clone)]
pub struct EditionView {
    pub egg: EggSummary,
    pub label: String,
    pub kind: EditionKind,
    pub software: Option<String>,
}

/// One game of the library: an egg of its own, or a family with every egg that runs it.
#[model]
#[derive(Clone)]
pub struct GameEntry {
    /// The family's id, or the egg's.
    pub id: String,
    pub name: String,
    pub art: ArtView,
    /// The game has a page of its own where its program is picked.
    pub family: bool,
    /// Sorted by kind, the usual choices first, then name; one for a game with a single program.
    pub editions: Vec<EditionView>,
}

impl GameEntry {
    /// `eggs` as games by name, each family once, without the built-in eggs that install a pack.
    pub fn group(eggs: Vec<EggSummary>) -> Vec<Self> {
        let mut games: Vec<Self> = Vec::new();
        for egg in eggs {
            let Some(edition) = Edition::of(&egg.name) else {
                let view = EditionView { label: single(&egg.name).to_owned(), kind: Other, software: None, egg };
                games.push(Self {
                    id: view.egg.id.clone(),
                    name: view.label.clone(),
                    art: ArtView::default(),
                    family: false,
                    editions: vec![view],
                });
                continue;
            };
            // The pack catalogue installs those by itself; servers that run one keep it.
            if edition.kind == Packs && egg.origin == EggOrigin::Builtin {
                continue;
            }
            let Edition { family, kind, label, software } = edition;
            let view = EditionView { egg, label, kind, software: software.map(str::to_owned) };
            match games.iter_mut().find(|game| game.family && game.id == family.id) {
                Some(game) => game.editions.push(view),
                None => games.push(Self {
                    id: family.id.into(),
                    name: family.name.into(),
                    art: ArtView::default(),
                    family: true,
                    editions: vec![view],
                }),
            }
        }
        games.sort_by_cached_key(|game| (game.name.to_lowercase(), game.id.clone()));
        for game in &mut games {
            game.editions.sort_by_cached_key(|edition| {
                let usual = USUAL.iter().position(|program| edition.software.as_deref() == Some(program));
                (edition.kind, usual.unwrap_or(USUAL.len()), edition.label.to_lowercase())
            });
        }
        games
    }

    /// Whether the game, or a program or author of it, has `query` in its name.
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&query);
        has(&self.name) || self.editions.iter().any(|edition| has(&edition.egg.name) || has(&edition.egg.author))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> Option<(&'static str, EditionKind, String)> {
        Edition::of(name).map(|edition| (edition.family.id, edition.kind, edition.label))
    }

    #[test]
    fn eggs_of_one_game_share_a_family() {
        let minecraft = |kind, label: &str| Some(("minecraft", kind, label.to_owned()));
        assert_eq!(place("Vanilla Minecraft"), minecraft(Vanilla, "Vanilla"));
        assert_eq!(place("Paper"), minecraft(Plugins, "Paper"));
        assert_eq!(place("Paper (copy)"), minecraft(Plugins, "Paper (copy)"));
        assert_eq!(place("Forge Minecraft"), minecraft(Mods, "Forge"));
        assert_eq!(place("NeoForge"), minecraft(Mods, "NeoForge"));
        assert_eq!(place("Vanilla Bedrock"), minecraft(Other, "Bedrock"));
        assert_eq!(place("Velocity"), minecraft(Other, "Velocity"));
        assert_eq!(place("Terraria Vanilla"), Some(("terraria", Vanilla, "Vanilla".into())));
        assert_eq!(place("tModloader"), Some(("terraria", Mods, "tModloader".into())));
        assert_eq!(place("Attack of the B-Team"), minecraft(Packs, "Attack of the B-Team"));
        assert_eq!(place("Valheim"), Some(("valheim", Vanilla, "Vanilla".into())));
        assert_eq!(place("Stationeers (BepInEx)"), Some(("stationeers", Mods, "BepInEx".into())));
        assert_eq!(place("Space Engineers - Torch Server"), Some(("space-engineers", Plugins, "Torch Server".into())));
        for other in ["Rust", "Garry's Mod - Reworked", "Factorio", "Empyrion BepInEx"] {
            assert_eq!(place(other), None, "{other}");
        }
        assert_eq!(Edition::title("nmrih"), "No More Room in Hell");
    }
}
