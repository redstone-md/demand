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
    /// The owner's choice; `text` has a player per line, or several with spaces or commas between. It counts only
    /// for `Listed`: the page hides it otherwise, and what was written before is kept.
    pub fn chosen(self, ids: PlayerIds, wakers: &str, text: &str) -> Result<Self> {
        let wakers = Wakers::parse(wakers)
            .filter(|it| *it != Wakers::Whitelist || ids == PlayerIds::MinecraftNames)
            .ok_or_else(|| Error::validation([("wakers", "Choose who starts the server")]))?;
        let listed = match wakers {
            Wakers::Listed => ids.read_all(text).map_err(|message| Error::validation([("players", message)]))?,
            _ => self.listed,
        };
        Ok(Self { wakers, listed, ..self })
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
    fn read_all(self, text: &str) -> std::result::Result<Vec<String>, String> {
        let written = text.split(|char: char| char.is_whitespace() || char == ',').filter(|word| !word.is_empty());
        let mut listed = written.map(|word| self.read(word)).collect::<Option<Vec<_>>>().ok_or(self.advice())?;
        let mut seen = BTreeSet::new();
        listed.retain(|player| seen.insert(player.to_lowercase()));
        match listed.len() {
            0 => Err("Add at least one player".into()),
            1..=MOST => Ok(listed),
            _ => Err(format!("Use at most {MOST} players")),
        }
    }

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
    fn players_are_read_from_what_an_owner_pastes_and_kept_while_others_count() {
        let steam = |text| WakeList::default().chosen(PlayerIds::SteamIds, "listed", text);
        let list =
            steam("https://steamcommunity.com/profiles/76561197960287930/\n76561197960287930, 76561198000000001");
        assert_eq!(list.unwrap().listed, ["76561197960287930", "76561198000000001"]);
        for wrong in ["https://steamcommunity.com/id/gaben", "12345", ""] {
            assert!(steam(wrong).unwrap_err().field_errors().unwrap().contains_key("players"), "{wrong}");
        }
        let names = WakeList::default().chosen(PlayerIds::MinecraftNames, "listed", "w_zrd Andy\nandy").unwrap();
        assert_eq!(names.listed, ["w_zrd", "Andy"]);
        let anyone = names.clone().chosen(PlayerIds::MinecraftNames, "anyone", "not-a-name").unwrap();
        assert_eq!((anyone.players(), &anyone.listed), (None, &names.listed));
        assert!(names.chosen(PlayerIds::SteamIds, "whitelist", "").is_err(), "these games have none");
    }
}
