//! The landscapes Relic brings along, each with a floating island of its own.

use voltrs::prelude::*;

/// Named as the launcher names them.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Scene {
    Mine,
    Deep,
    Forest,
    Desert,
    Snow,
}

/// What the launcher shows for a server.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backdrop {
    /// A picture in place of the landscape: an address, or a path at the panel's.
    pub banner_url: Option<String>,
    /// The landscape; behind a banner, players with the Island look still see its island.
    pub scene: Scene,
}

impl Scene {
    pub const ALL: [Self; 5] = [Self::Mine, Self::Deep, Self::Forest, Self::Desert, Self::Snow];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Deep => "deep",
            Self::Forest => "forest",
            Self::Desert => "desert",
            Self::Snow => "snow",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scene| scene.as_str() == name)
    }

    /// The one for a server whose owner chose none: next of kin to its design in the panel, else always the same
    /// one of the five, so that several servers do not look alike.
    pub fn fitting(design: Option<&str>, server_id: &str) -> Self {
        match design {
            Some("snow") => Self::Snow,
            Some("desert" | "mesa") => Self::Desert,
            Some("forest" | "cherry" | "swamp" | "ocean") => Self::Forest,
            Some("dusk" | "end") => Self::Deep,
            Some("nether") => Self::Mine,
            _ => {
                let sum: usize = server_id.bytes().map(usize::from).sum();
                Self::ALL[sum % Self::ALL.len()]
            }
        }
    }
}
