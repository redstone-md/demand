//! Whose knock starts a sleeping server.

use std::collections::BTreeSet;

use voltrs::prelude::*;

/// Who may start a sleeping server by joining.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Wakers {
    #[default]
    Anyone,
    /// The players on the game's own whitelist, and its operators.
    Whitelist,
    /// The players the owner wrote down.
    Listed,
}

impl Wakers {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anyone => "anyone",
            Self::Whitelist => "whitelist",
            Self::Listed => "listed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Anyone, Self::Whitelist, Self::Listed].into_iter().find(|wakers| wakers.as_str() == value)
    }
}

/// How a game's first packets name the player.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlayerIds {
    MinecraftNames,
    /// SteamID64.
    SteamIds,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct WakeList {
    pub wakers: Wakers,
    /// Whom the owner wrote down; kept while something else is chosen.
    pub listed: Vec<String>,
    /// The game's whitelist as last read: a sleeping server's files may be in a backup.
    pub whitelist: Vec<String>,
}

const MOST: usize = 200;
/// The first SteamID64 of a person, and one past the last.
const PEOPLE: std::ops::Range<u64> = 76_561_197_960_265_728..76_561_202_255_233_024;

impl WakeList {
    /// Checks what the owner chose; `text` has a player per line, or several with spaces or commas between.
    pub fn check(ids: PlayerIds, wakers: &str, text: &str) -> Result<(Wakers, Vec<String>)> {
        let mut errors: Vec<(&str, String)> = Vec::new();
        let wakers = Wakers::parse(wakers).filter(|it| *it != Wakers::Whitelist || ids == PlayerIds::MinecraftNames);
        if wakers.is_none() {
            errors.push(("wakers", "Choose who starts the server".into()));
        }
        let mut seen = BTreeSet::new();
        let written = text.split(|char: char| char.is_whitespace() || char == ',').filter(|word| !word.is_empty());
        let read: Vec<_> = written.map(|word| ids.read(word).ok_or(word)).collect();
        let listed: Vec<String> =
            read.iter().flatten().filter(|player| seen.insert(player.to_lowercase())).cloned().collect();
        if read.iter().any(Result::is_err) {
            errors.push(("players", ids.advice().into()));
        } else if listed.len() > MOST {
            errors.push(("players", format!("Use at most {MOST} players")));
        } else if listed.is_empty() && wakers == Some(Wakers::Listed) {
            errors.push(("players", "Add at least one player".into()));
        }
        match wakers {
            Some(wakers) if errors.is_empty() => Ok((wakers, listed)),
            _ => Err(Error::validation(errors)),
        }
    }

    /// Whose knocks count; `None` for everybody's.
    pub fn players(&self) -> Option<&[String]> {
        match self.wakers {
            Wakers::Anyone => None,
            Wakers::Whitelist => Some(&self.whitelist),
            Wakers::Listed => Some(&self.listed),
        }
    }
}

impl PlayerIds {
    /// One player as the owner wrote them; a SteamID also as the address of a profile.
    fn read(self, word: &str) -> Option<String> {
        match self {
            Self::MinecraftNames => {
                let fits = word.len() <= 16 && word.chars().all(|char| char.is_ascii_alphanumeric() || char == '_');
                fits.then(|| word.to_owned())
            }
            Self::SteamIds => {
                let id = word.trim_end_matches('/').rsplit('/').next()?.parse().ok()?;
                PEOPLE.contains(&id).then(|| id.to_string())
            }
        }
    }

    fn advice(self) -> &'static str {
        match self {
            Self::MinecraftNames => "Use a player name: up to 16 letters, digits or _",
            Self::SteamIds => "Use SteamID64: 17 digits that start with 7656119",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_are_read_from_what_an_owner_pastes() {
        let steam = |text| WakeList::check(PlayerIds::SteamIds, "listed", text);
        let (_, listed) =
            steam("https://steamcommunity.com/profiles/76561197960287930/\n76561197960287930, 76561198000000001")
                .unwrap();
        assert_eq!(listed, ["76561197960287930", "76561198000000001"]);
        for wrong in ["https://steamcommunity.com/id/gaben", "12345", ""] {
            assert!(steam(wrong).unwrap_err().field_errors().unwrap().contains_key("players"), "{wrong}");
        }
        let (_, names) = WakeList::check(PlayerIds::MinecraftNames, "listed", "w_zrd Andy\nandy").unwrap();
        assert_eq!(names, ["w_zrd", "Andy"]);
        assert!(WakeList::check(PlayerIds::SteamIds, "whitelist", "").is_err(), "these games have none");
    }
}
