//! The JSON lists a Minecraft Java server keeps of its players, and the console commands that change them.

use serde_json::{Map, Value};
use voltrs::prelude::*;

/// Java names are 1 to 16 letters, digits or `_`. Geyser puts a dot before Bedrock players.
const MAX_NAME: usize = 16;
const MAX_REASON: usize = 200;

/// One of the lists; each is a file in the server's folder.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PlayerList {
    Whitelist,
    Operators,
    Bans,
}

impl PlayerList {
    pub fn file(self) -> &'static str {
        match self {
            Self::Whitelist => "whitelist.json",
            Self::Operators => "ops.json",
            Self::Bans => "banned-players.json",
        }
    }

    /// The console command that puts `name` on the list or takes it off.
    pub(super) fn command(self, add: bool) -> &'static str {
        match (self, add) {
            (Self::Whitelist, true) => "whitelist add",
            (Self::Whitelist, false) => "whitelist remove",
            (Self::Operators, true) => "op",
            (Self::Operators, false) => "deop",
            (Self::Bans, true) => "ban",
            (Self::Bans, false) => "pardon",
        }
    }
}

/// A player on a list, as the game wrote them.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListEntry {
    pub name: String,
    /// The player's id, which leads to their skin: an account's rather than one made up in offline mode.
    pub id: Option<String>,
    /// How many ids the list holds for this name; a server that changed its online mode has two.
    pub records: u32,
    /// Operators: 1 to 4, what they may do.
    pub level: Option<u32>,
    /// Bans: why.
    pub reason: Option<String>,
    /// Bans: `forever` or when it ends, as the game writes it.
    pub expires: Option<String>,
}

/// `name` as it goes into a command: one word with no selector, so it can name one player and nothing else.
pub fn player_name(name: &str) -> Result<String> {
    let name = name.trim();
    let plain = name.strip_prefix('.').unwrap_or(name);
    let valid = !plain.is_empty()
        && name.len() <= MAX_NAME
        && plain.chars().all(|char| char.is_ascii_alphanumeric() || char == '_');
    if valid {
        Ok(name.to_owned())
    } else {
        Err(Error::validation([("name", "Use a player name: up to 16 letters, digits or _")]))
    }
}

/// A ban's reason, one line of plain text; empty when there is none. The console is a terminal, so control
/// characters would edit the line or interrupt the game.
pub fn ban_reason(reason: &str) -> Result<String> {
    let reason = reason.trim();
    if reason.chars().count() > MAX_REASON || reason.chars().any(char::is_control) {
        return Err(Error::validation([("reason", "Use one line of up to 200 characters")]));
    }
    Ok(reason.to_owned())
}

/// A list file as parsed; what Demand does not show stays in it.
#[derive(Debug, Default)]
pub struct ListDocument(Vec<Map<String, Value>>);

impl ListDocument {
    /// Reads a list file; an empty one, as a server killed while writing leaves it, is an empty list.
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self> {
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Self::default());
        }
        serde_json::from_slice(bytes)
            .map(Self)
            .map_err(|_| Error::bad_request(format!("{file} is not a list the game would read; fix it in Files.")))
    }

    /// Entries with a name, by name; several with the same name are one player.
    pub fn entries(&self) -> Vec<ListEntry> {
        let mut entries: Vec<_> = self
            .0
            .iter()
            .filter_map(|entry| {
                let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
                Some(ListEntry {
                    name: text("name")?,
                    id: text("uuid"),
                    records: 1,
                    level: entry.get("level").and_then(Value::as_u64).and_then(|level| u32::try_from(level).ok()),
                    reason: text("reason"),
                    expires: text("expires"),
                })
            })
            .collect();
        // An account's record leads those of the same name.
        entries.sort_by_key(|entry| (entry.name.to_lowercase(), !entry.id.as_deref().is_some_and(is_account)));
        entries.dedup_by(|next, kept| {
            let same = next.name.eq_ignore_ascii_case(&kept.name);
            if same {
                kept.records += 1;
                kept.level = kept.level.max(next.level);
                if outlasts(next.expires.as_deref(), kept.expires.as_deref()) {
                    kept.reason = next.reason.take();
                    kept.expires = next.expires.take();
                }
            }
            same
        });
        entries
    }

    /// How many records `name` has.
    pub fn count(&self, name: &str) -> usize {
        self.0.iter().filter(|entry| is(entry, name)).count()
    }

    /// Takes every record of `name` off the list; `false` when it is not on it.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|entry| !is(entry, name));
        self.0.len() != before
    }

    /// The file's new text, indented as the game does it.
    pub fn text(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(&self.0)?)
    }
}

/// Whether a ban until `one` ends after a ban until `other`. The game writes `forever` or a date that sorts as text.
fn outlasts(one: Option<&str>, other: Option<&str>) -> bool {
    let until = |expires: Option<&str>| expires.filter(|date| *date != "forever").map(str::to_owned);
    match (until(one), until(other)) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(one), Some(other)) => one > other,
    }
}

fn is(entry: &Map<String, Value>, name: &str) -> bool {
    entry.get("name").and_then(Value::as_str).is_some_and(|known| known.eq_ignore_ascii_case(name))
}

/// Whether an id is an account's; one made up from the name in offline mode has version 3.
fn is_account(id: &str) -> bool {
    uuid::Uuid::parse_str(id).is_ok_and(|id| id.get_version_num() == 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_carry_a_second_command_or_a_selector() {
        for name in ["Alex", "_x_9", ".Bedrock_Player", " Steve "] {
            assert_eq!(player_name(name).unwrap(), name.trim());
        }
        for name in
            ["", ".", "Alex\nop Eve", "Alex Eve", "@a", "Alex\rx", "minecraft:x", "..x", "Алекс", "ABCDEFGHIJKLMNOPQ"]
        {
            assert!(player_name(name).is_err(), "{name:?} was accepted");
        }
        assert_eq!(ban_reason(" griefing the spawn ").unwrap(), "griefing the spawn");
        for reason in ["a\nop Eve", "a\u{3}", "a\u{1b}[A", &"x".repeat(201)] {
            assert!(ban_reason(reason).is_err(), "{reason:?} was accepted");
        }
    }

    #[test]
    fn removing_a_player_keeps_what_demand_does_not_show() {
        let ops = br#"[{"uuid":"u-1","name":"Alex","level":4,"bypassesPlayerLimit":true},{"uuid":"u-2","name":"eve","level":2}]"#;
        let mut list = ListDocument::parse("ops.json", ops).unwrap();
        assert!(list.remove("Eve"));
        assert!(!list.remove("Eve"));
        let left = ListDocument::parse("ops.json", &list.text().unwrap()).unwrap();
        assert_eq!(left.entries().iter().map(|entry| entry.level).collect::<Vec<_>>(), [Some(4)]);
        assert_eq!(left.0[0]["bypassesPlayerLimit"], true);
        assert!(ListDocument::parse("ops.json", b"").unwrap().entries().is_empty());
        assert!(ListDocument::parse("ops.json", b"{}").is_err());
    }

    #[test]
    fn a_player_with_two_ids_is_listed_once_and_removed_with_both() {
        let text = br#"[{"uuid":"8d1a5b53-6f0e-3d51-9b5c-2b8e7f6d1a11","name":"W_zrd"},{"uuid":"97260e33-7006-4116-8ec8-c3570a32d366","name":"w_zrd"},{"uuid":"a4729843-d4d7-4fa1-9e17-fe93dfac439d","name":"sintra"}]"#;
        let mut list = ListDocument::parse("whitelist.json", text).unwrap();
        let shown: Vec<_> = list.entries().into_iter().map(|entry| (entry.name, entry.records)).collect();
        assert_eq!(shown, [("sintra".to_owned(), 1), ("w_zrd".to_owned(), 2)]);
        assert_eq!(list.entries()[1].id.as_deref(), Some("97260e33-7006-4116-8ec8-c3570a32d366"));
        assert!(list.remove("w_zrd"));
        assert_eq!((list.count("w_zrd"), list.count("sintra")), (0, 1));
    }

    #[test]
    fn of_two_bans_of_a_name_the_one_that_lasts_longer_is_shown() {
        let text = br#"[{"uuid":"97260e33-7006-4116-8ec8-c3570a32d366","name":"eve","reason":"spam","expires":"2026-01-02 10:00:00 +0000"},{"uuid":"8d1a5b53-6f0e-3d51-9b5c-2b8e7f6d1a11","name":"Eve","reason":"griefing","expires":"forever"}]"#;
        let bans = ListDocument::parse("banned-players.json", text).unwrap().entries();
        assert_eq!((bans[0].reason.as_deref(), bans[0].expires.as_deref()), (Some("griefing"), Some("forever")));
    }
}
