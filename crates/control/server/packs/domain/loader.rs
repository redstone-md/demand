//! Mod loaders: the built-in egg that installs each, the variables that pin its version, and the Java it needs.

use std::collections::BTreeMap;

use demand_eggs::Egg;
use voltrs::prelude::*;

/// Built-in eggs by id; an egg's id comes from its file, so it is the same on every instance.
const FORGE: &str = "495985ed-7be8-5a76-b9c3-758cb2cca9ea";
const NEOFORGE: &str = "e23e092f-b803-4f34-82cf-2d6518c6351a";
const FABRIC: &str = "5e4d6974-d5be-51e6-a95b-9b751d94d0fe";
const QUILT: &str = "2754b4d6-45be-5cd3-8b1d-d15c7a84acf5";

/// A mod loader modpacks are made for.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    Neoforge,
    Forge,
    Fabric,
    Quilt,
}

impl Loader {
    /// Its name among the dependencies of a pack in Modrinth's format.
    pub fn dependency(self) -> &'static str {
        match self {
            Self::Neoforge => "neoforge",
            Self::Forge => "forge",
            Self::Fabric => "fabric-loader",
            Self::Quilt => "quilt-loader",
        }
    }

    pub const ALL: [Self; 4] = [Self::Neoforge, Self::Forge, Self::Fabric, Self::Quilt];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neoforge => "neoforge",
            Self::Forge => "forge",
            Self::Fabric => "fabric",
            Self::Quilt => "quilt",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|loader| loader.as_str().eq_ignore_ascii_case(value))
    }

    /// The built-in egg that installs it.
    pub fn egg(self) -> &'static str {
        match self {
            Self::Neoforge => NEOFORGE,
            Self::Forge => FORGE,
            Self::Fabric => FABRIC,
            Self::Quilt => QUILT,
        }
    }
}

/// The loader and the game a pack version runs on, as exact versions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runtime {
    pub loader: Loader,
    pub loader_version: String,
    pub game_version: String,
}

impl Runtime {
    /// What the agent compares to know whether the loader has to be installed again.
    pub fn label(&self) -> String {
        format!("{} {} {}", self.loader.as_str(), self.loader_version, self.game_version)
    }

    /// The egg's variables that install exactly this loader.
    pub fn variables(&self) -> BTreeMap<String, String> {
        let game = &self.game_version;
        let (name, version) = match self.loader {
            // Its first release was still a build of Forge, numbered like one.
            Loader::Neoforge if game == "1.20.1" => ("NEOFORGE_VERSION", self.prefixed()),
            Loader::Neoforge => ("NEOFORGE_VERSION", self.loader_version.clone()),
            Loader::Forge if self.named_twice() => ("FORGE_VERSION", format!("{}-{game}", self.prefixed())),
            Loader::Forge => ("FORGE_VERSION", self.prefixed()),
            Loader::Fabric | Loader::Quilt => ("LOADER_VERSION", self.loader_version.clone()),
        };
        BTreeMap::from([("MC_VERSION".to_owned(), game.clone()), (name.to_owned(), version)])
    }

    /// Whether Forge ends the build's name with the game version as well, which it did for a while.
    fn named_twice(&self) -> bool {
        let build = self.loader_version.rsplit('.').next().and_then(|build| build.parse::<u32>().ok());
        let last_plain = match self.game_version.as_str() {
            "1.7.10" => 1291,
            "1.8.9" => 1875,
            _ => return false,
        };
        build.is_some_and(|build| build > last_plain)
    }

    /// `<game>-<loader>`, how Forge numbers its builds.
    fn prefixed(&self) -> String {
        let prefix = format!("{}-", self.game_version);
        if self.loader_version.starts_with(&prefix) {
            self.loader_version.clone()
        } else {
            prefix + &self.loader_version
        }
    }

    /// The Java release the game needs.
    pub fn java(&self) -> u32 {
        java_for(&self.game_version)
    }

    /// The egg's image with that Java.
    pub fn image(&self, egg: &Egg) -> Option<String> {
        let suffix = format!("java_{}", self.java());
        egg.images.iter().find(|image| image.reference.ends_with(&suffix)).map(|image| image.reference.clone())
    }
}

/// The Java release a version of the game needs.
pub fn java_for(game_version: &str) -> u32 {
    let mut parts = game_version.split('.').map(|part| part.parse::<u32>().unwrap_or_default());
    let (major, minor, patch) = (parts.next(), parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    match (major, minor, patch) {
        // Versions named after the year, from 26.1 on.
        (Some(major), ..) if major > 1 => 25,
        (_, ..=16, _) => 8,
        (_, 17..=19, _) | (_, 20, ..=4) => 17,
        _ => 21,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime(loader: Loader, loader_version: &str, game_version: &str) -> Runtime {
        Runtime { loader, loader_version: loader_version.into(), game_version: game_version.into() }
    }

    #[test]
    fn variables_pin_the_loader_the_way_each_installer_expects() {
        let value = |runtime: Runtime, name: &str| runtime.variables()[name].clone();
        assert_eq!(value(runtime(Loader::Forge, "47.3.0", "1.20.1"), "FORGE_VERSION"), "1.20.1-47.3.0");
        assert_eq!(value(runtime(Loader::Forge, "1.20.1-47.3.0", "1.20.1"), "FORGE_VERSION"), "1.20.1-47.3.0");
        assert_eq!(
            value(runtime(Loader::Forge, "10.13.4.1614", "1.7.10"), "FORGE_VERSION"),
            "1.7.10-10.13.4.1614-1.7.10"
        );
        assert_eq!(value(runtime(Loader::Forge, "10.13.2.1291", "1.7.10"), "FORGE_VERSION"), "1.7.10-10.13.2.1291");
        assert_eq!(value(runtime(Loader::Neoforge, "47.1.106", "1.20.1"), "NEOFORGE_VERSION"), "1.20.1-47.1.106");
        assert_eq!(value(runtime(Loader::Neoforge, "21.1.95", "1.21.1"), "NEOFORGE_VERSION"), "21.1.95");
    }

    #[test]
    fn every_builtin_loader_egg_takes_the_variables_and_has_the_java() {
        for (loader, version) in [
            (Loader::Forge, "47.3.0"),
            (Loader::Neoforge, "26.1.2.5-beta"),
            (Loader::Fabric, "0.16.9"),
            (Loader::Quilt, "0.27.1"),
        ] {
            let egg = crate::games::builtin_egg(loader.egg());
            for game in ["1.12.2", "1.20.1", "1.21.1", "26.1.2"] {
                let runtime = runtime(loader, version, game);
                assert!(runtime.image(&egg).is_some(), "{loader:?} has no Java {}", runtime.java());
                for (env, value) in runtime.variables() {
                    let variable = egg.variables.iter().find(|variable| variable.env == env);
                    let variable = variable.unwrap_or_else(|| panic!("{loader:?} has no {env}"));
                    assert!(variable.check(&value).is_ok(), "{loader:?} refuses {env}={value}");
                }
            }
        }
    }
}
