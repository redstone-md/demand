//! What players read about a mod, and what tells it from others across its versions.

use std::collections::HashSet;
use std::io::Cursor;

use image::{ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};

/// Longer than any project id, and short enough for a key of every database.
const MAX_KEY: usize = 120;
/// Pixels on a side of the icon launchers get, and of the largest picture one is drawn from.
const ICON: u32 = 128;
const MAX_PICTURE: u32 = 2048;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// Stays the same when the mod is updated: its project on Modrinth, else its file's name without versions.
    pub key: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The address of its icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// The digest of the icon this instance keeps for launchers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Keys of the mods it does not work without.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// Its author says that server and player both have to have it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub both: bool,
    /// The pack leaves it to the player.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
}

/// Starts the keys of mods no site knows.
const FILE: &str = "file:";
/// Parts of a version that are words.
const PRERELEASE: [&str; 7] = ["alpha", "beta", "pre", "rc", "release", "snapshot", "build"];

impl About {
    pub fn known(&self) -> bool {
        !self.key.starts_with(FILE)
    }

    /// The server cannot do without it on the player's side, so nobody gets to choose. A pack that leaves it to
    /// the player knows better than its author.
    pub fn fixed(&self) -> bool {
        self.both && !self.optional
    }

    /// All there is to say about a mod no site knows. `taken` holds the keys given to others of its server.
    pub fn of_file(path: &str, taken: &mut HashSet<String>) -> Self {
        let file = path.rsplit('/').next().unwrap_or(path);
        let name = file.strip_suffix(".jar").unwrap_or(file);
        let key = |stem: &str| -> String { format!("{FILE}{}", stem.to_lowercase()).chars().take(MAX_KEY).collect() };
        // The number comes first so that cutting a long name cannot take it off.
        let numbered = (2..).map(|n| key(&format!("{n}-{name}")));
        let key = [key(&unversioned(name)), key(name)]
            .into_iter()
            .chain(numbered)
            .find(|key| key != FILE && !taken.contains(key))
            .unwrap_or_default();
        taken.insert(key.clone());
        Self { key, name: name.to_owned(), ..Self::default() }
    }
}

/// A file's name without its versions: `lib-1.2-beta-api+mc1.20` is `lib-api`.
fn unversioned(name: &str) -> String {
    let mut parts = name.split('+').next().unwrap_or(name).split(['-', '_', ' ']);
    let first = parts.next().unwrap_or_default();
    let versioned = |part: &str| {
        let part = part.to_ascii_lowercase();
        let number = part.strip_prefix("mc").or_else(|| part.strip_prefix('v')).unwrap_or(&part);
        number.starts_with(|c: char| c.is_ascii_digit())
            || PRERELEASE.contains(&part.trim_end_matches(|c: char| c == '.' || c.is_ascii_digit()))
    };
    let named = parts.filter(|part| !part.is_empty() && !versioned(part));
    std::iter::once(first).chain(named).collect::<Vec<_>>().join("-")
}

/// A picture from the web as the small PNG launchers take; `None` when it is none this can read.
pub fn icon(picture: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(picture)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(MAX_PICTURE), Some(MAX_PICTURE));
    reader.limits(limits);
    let mut png = Vec::new();
    reader.decode().ok()?.thumbnail(ICON, ICON).write_to(&mut Cursor::new(&mut png), ImageFormat::Png).ok()?;
    Some(png)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_keeps_its_key_when_its_file_gets_a_new_version() {
        let key = |name: &str| About::of_file(&format!("mods/{name}"), &mut HashSet::new()).key;
        assert_eq!(key("Xaeros_Minimap_24.6.jar"), key("Xaeros_Minimap_25.0-beta.jar"));
        assert_ne!(key("create-1.21.1-6.0.jar"), key("create-addition-1.21.1.jar"));
        // Two mods of one family keep theirs whichever of them is there.
        assert_ne!(key("custom-1.0-api.jar"), key("custom-1.0-client.jar"));
        assert_eq!(key("custom-1.0-client.jar"), key("custom-2.0-rc.1-client+mc1.21.jar"));
        let mut taken = HashSet::new();
        assert_eq!(key("AE2-Things-1.4.jar"), "file:ae2-things");
        for path in ["mods/lib-1.jar", "mods/lib-2.jar", "mods/a/lib-2.jar", "mods/b/lib-2.jar"] {
            About::of_file(path, &mut taken);
        }
        assert_eq!(taken.len(), 4);
        assert_ne!(key("-1.jar"), key("-2.jar"));
    }
}
