//! The ready pictures and icons of channels. The files are in `public/voice`.

use voltrs::prelude::*;

/// Scenes: `<name>.png` leaves room for a channel's name, `<name>-wide.jpg` is for dividers and
/// `<name>-host.jpg` for the server.
pub const DESIGNS: [&str; 11] =
    ["aurora", "glacier", "night", "sunset", "rose", "synth", "violet", "cyan", "amber", "ember", "scarlet"];

macro_rules! icons {
    ($($name:literal),+ $(,)?) => {
        /// Every icon with its file.
        const ICONS: &[(&str, &[u8])] =
            &[$(($name, include_bytes!(concat!("../../../public/voice/icons/", $name, ".png")))),+];
    };
}

icons!(
    "lobby", "talk", "kitchen", "two", "music", "cinema", "game", "five", "room", "own", "afk", "snow", "friend",
    "admin",
);

/// An icon TeamSpeak can show beside a channel.
#[derive(Clone, Copy, Debug)]
pub struct Icon {
    pub name: &'static str,
    pub content: &'static [u8],
}

impl Icon {
    pub fn named(name: &str) -> Option<Self> {
        Self::all().find(|icon| icon.name == name)
    }

    /// The icon a server calls `id`; `None` for one of its own.
    pub fn of(id: u32) -> Option<Self> {
        Self::all().find(|icon| icon.id() == id)
    }

    /// TeamSpeak's name for the file: its checksum.
    pub fn id(self) -> u32 {
        crc32fast::hash(self.content)
    }

    fn all() -> impl Iterator<Item = Self> {
        ICONS.iter().map(|(name, content)| Self { name, content })
    }
}

/// The address of a ready picture on the panel at `origin`; `None` for a name that is not in the set.
pub fn design_url(origin: &str, design: &str, divider: bool) -> Option<String> {
    let file = if divider { "-wide.jpg" } else { ".png" };
    DESIGNS.contains(&design).then(|| format!("{}/voice/{design}{file}", origin.trim_end_matches('/')))
}

/// What to choose from.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceLooks {
    pub designs: Vec<String>,
    pub icons: Vec<String>,
}

impl VoiceLooks {
    pub fn all() -> Self {
        Self {
            designs: DESIGNS.map(str::to_owned).to_vec(),
            icons: Icon::all().map(|icon| icon.name.to_owned()).collect(),
        }
    }
}
