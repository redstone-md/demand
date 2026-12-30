//! Which extensions a server can load: its software, the folder they live in and the Modrinth loaders it
//! accepts. The accepted loaders are the one source of truth for search filters, version lists and the
//! final check before an install.

use voltrs::prelude::*;

use crate::servers::domain::Server;

/// Plugins for a Bukkit-family server, or mods for a mod loader.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ContentKind {
    Plugins,
    Mods,
}

/// Server software whose extensions Demand can manage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Software {
    Paper,
    Purpur,
    Spigot,
    Bukkit,
    Folia,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
    /// Rust with uMod's Oxide.
    Oxide,
    /// Rust with Carbon, which runs Oxide plugins too.
    Carbon,
}

/// The variable of Rust eggs that picks the plugin framework: `vanilla`, `oxide` or `carbon`, or the
/// game's `new-engine` test branch, which has none.
pub const FRAMEWORK: &str = "FRAMEWORK";

impl Software {
    /// The software of a server: its egg names it, or for Rust the framework its settings choose.
    pub fn of(server: &Server) -> Option<Self> {
        Self::detect(&server.egg_name).or_else(|| match framework(server)? {
            "oxide" => Some(Self::Oxide),
            "carbon" => Some(Self::Carbon),
            _ => None,
        })
    }

    /// The software named by an egg, from the words of its name ("Paper", "Forge Minecraft"). Vanilla,
    /// proxies and other games are `None`.
    pub fn detect(egg_name: &str) -> Option<Self> {
        let lower = egg_name.to_lowercase();
        let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        let has = |word: &str| words.contains(&word);
        // Checked from the most specific name: a NeoForge egg says "forge" too, a Purpur egg may say "paper".
        let table = [
            ("neoforge", Self::NeoForge),
            ("folia", Self::Folia),
            // A fork of Folia that takes its plugins.
            ("canvas", Self::Folia),
            ("purpur", Self::Purpur),
            ("paper", Self::Paper),
            ("papermc", Self::Paper),
            ("spigot", Self::Spigot),
            ("craftbukkit", Self::Bukkit),
            ("bukkit", Self::Bukkit),
            ("quilt", Self::Quilt),
            ("fabric", Self::Fabric),
            ("forge", Self::Forge),
            // The loader of nearly all its packs.
            ("technic", Self::Forge),
        ];
        table.into_iter().find(|(word, _)| has(word)).map(|(_, software)| software)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Paper => "Paper",
            Self::Purpur => "Purpur",
            Self::Spigot => "Spigot",
            Self::Bukkit => "Bukkit",
            Self::Folia => "Folia",
            Self::Fabric => "Fabric",
            Self::Quilt => "Quilt",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
            Self::Oxide => "Oxide",
            Self::Carbon => "Carbon",
        }
    }

    pub fn kind(self) -> ContentKind {
        match self {
            Self::Paper | Self::Purpur | Self::Spigot | Self::Bukkit | Self::Folia => ContentKind::Plugins,
            Self::Oxide | Self::Carbon => ContentKind::Plugins,
            Self::Fabric | Self::Quilt | Self::Forge | Self::NeoForge => ContentKind::Mods,
        }
    }

    /// The loaders this software can run, as Modrinth names them. A plugin published only for `paper`
    /// is not offered to Spigot; one for `bukkit` runs everywhere in the family. Folia gets Folia builds
    /// only, since Paper plugins usually break there.
    pub fn loaders(self) -> &'static [&'static str] {
        match self {
            Self::Paper => &["paper", "spigot", "bukkit"],
            Self::Purpur => &["purpur", "paper", "spigot", "bukkit"],
            Self::Spigot | Self::Bukkit => &["spigot", "bukkit"],
            Self::Folia => &["folia"],
            Self::Fabric => &["fabric"],
            Self::Quilt => &["quilt", "fabric"],
            Self::Forge => &["forge"],
            Self::NeoForge => &["neoforge"],
            Self::Oxide | Self::Carbon => &["oxide"],
        }
    }

    /// Where its plugins come from: uMod for Rust, Modrinth for Minecraft.
    pub fn is_rust(self) -> bool {
        matches!(self, Self::Oxide | Self::Carbon)
    }

    /// The folder of its plugins or mods below the data directory.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Oxide => "oxide/plugins",
            Self::Carbon => "carbon/plugins",
            other => other.kind().folder(),
        }
    }

    /// The folder of its plugins' settings, one `<plugin>.json` each; `None` when every plugin does as it likes.
    pub fn settings_folder(self) -> Option<&'static str> {
        match self {
            Self::Oxide => Some("oxide/config"),
            Self::Carbon => Some("carbon/configs"),
            _ => None,
        }
    }

    /// What starts its console commands, such as `oxide.reload`.
    pub fn console(self) -> &'static str {
        if self == Self::Carbon { "c" } else { "oxide" }
    }

    /// The ending of a plugin's file; a disabled one has `.disabled` after it.
    pub fn extension(self) -> &'static str {
        if self.is_rust() { ".cs" } else { ".jar" }
    }

    /// Whether `name` is a plugin or mod, enabled or disabled.
    pub fn is_file(self, name: &str) -> bool {
        self.stem(name).is_some()
    }

    /// `name` without its ending; `None` for other files.
    pub fn stem(self, name: &str) -> Option<&str> {
        name.strip_suffix(".disabled").unwrap_or(name).strip_suffix(self.extension())
    }
}

/// The framework a Rust server is set to; `None` for every other game. "Rust" is also a language, so the egg must
/// have the variable too.
pub fn framework(server: &Server) -> Option<&str> {
    let rust =
        server.egg_name.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word.eq_ignore_ascii_case("rust"));
    let variable = server.variables.iter().find(|variable| variable.env == FRAMEWORK)?;
    rust.then_some(variable.value.as_str())
}

impl ContentKind {
    /// The folder below the data directory.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Plugins => "plugins",
            Self::Mods => "mods",
        }
    }

    /// Modrinth's `project_type`, also the path segment of its project pages.
    pub fn project_type(self) -> &'static str {
        match self {
            Self::Plugins => "plugin",
            Self::Mods => "mod",
        }
    }
}

/// What one server runs: its software and, when known, its exact Minecraft version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    pub software: Software,
    pub game_version: Option<String>,
}

impl Platform {
    pub fn kind(&self) -> ContentKind {
        self.software.kind()
    }

    /// Whether a version published for `loaders` can run here.
    pub fn accepts<S: AsRef<str>>(&self, loaders: &[S]) -> bool {
        loaders.iter().any(|loader| self.software.loaders().contains(&loader.as_ref()))
    }

    /// Whether a version made for `game_versions` fits; always true while the server's version is unknown.
    pub fn fits<S: AsRef<str>>(&self, game_versions: &[S]) -> bool {
        self.game_version.as_deref().is_none_or(|own| game_versions.iter().any(|version| version.as_ref() == own))
    }
}

/// A variable value that names an exact release such as `1.21.4`; `latest` and snapshots are not.
pub fn exact_game_version(value: &str) -> Option<String> {
    let value = value.trim();
    let parts: Vec<&str> = value.split('.').collect();
    let numeric =
        parts.len() >= 2 && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    numeric.then(|| value.to_owned())
}

/// The game version in Paper's `version_history.json`, whose current version ends in `(MC: 1.21.4)`.
pub fn version_from_history(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let current = value.get("currentVersion")?.as_str()?;
    let start = current.rfind("(MC: ")? + "(MC: ".len();
    let end = current[start..].find(')')? + start;
    exact_game_version(&current[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_comes_from_the_egg_name() {
        assert_eq!(Software::detect("Paper"), Some(Software::Paper));
        assert_eq!(Software::detect("Forge Minecraft"), Some(Software::Forge));
        assert_eq!(Software::detect("NeoForge"), Some(Software::NeoForge));
        assert_eq!(Software::detect("Purpur (Paper fork)"), Some(Software::Purpur));
        assert_eq!(Software::detect("Vanilla Minecraft"), None);
        assert_eq!(Software::detect("Velocity"), None);
        let spigot = Platform { software: Software::Spigot, game_version: None };
        assert!(!spigot.accepts(&["paper"]));
        assert!(spigot.accepts(&["paper", "bukkit"]));
        let quilt = Platform { software: Software::Quilt, game_version: Some("1.21.4".into()) };
        assert!(quilt.accepts(&["fabric"]) && !quilt.accepts(&["paper"]));
        assert_eq!(Software::Carbon.stem("Kits.cs.disabled"), Some("Kits"));
        assert!(!Software::Carbon.is_file("Kits.jar") && Software::Paper.is_file("a.jar"));
        assert!(quilt.fits(&["1.21.4"]) && !quilt.fits(&["1.21.3"]));
    }

    #[test]
    fn game_versions_are_exact_releases_only() {
        assert_eq!(exact_game_version(" 1.21.4 ").as_deref(), Some("1.21.4"));
        assert_eq!(exact_game_version("latest"), None);
        assert_eq!(exact_game_version("24w14a"), None);
        let history = r#"{"currentVersion":"1.21.4-232-12ab (MC: 1.21.4)"}"#;
        assert_eq!(version_from_history(history).as_deref(), Some("1.21.4"));
    }
}
