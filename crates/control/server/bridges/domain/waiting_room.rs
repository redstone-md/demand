//! What players see while they wait for the server at the bridge.

use voltrs::prelude::*;

/// The islands the agent has, in its order (`crates/agent/tools/limbo_island.py`).
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Island {
    #[default]
    Cherry,
    Winter,
    Nether,
    End,
}

impl Island {
    pub const ALL: [Self; 4] = [Self::Cherry, Self::Winter, Self::Nether, Self::End];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cherry => "cherry",
            Self::Winter => "winter",
            Self::Nether => "nether",
            Self::End => "end",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|island| island.as_str() == value)
    }
}

/// The owner's choices for it; empty texts are the server's name and the usual hint.
#[model]
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct WaitingRoom {
    pub island: Island,
    pub title: String,
    pub hint: String,
}

/// Longer ones do not fit the screen of a client.
const MAX_TITLE: usize = 32;
const MAX_HINT: usize = 80;

impl WaitingRoom {
    /// Checks what the owner typed, reporting every invalid field at once.
    pub fn check(island: &str, title: &str, hint: &str) -> Result<Self> {
        let mut errors = Vec::new();
        let island = Island::parse(island).unwrap_or_else(|| {
            errors.push(("island", "Choose an island".to_owned()));
            Island::default()
        });
        for (name, text, most) in [("title", title, MAX_TITLE), ("hint", hint, MAX_HINT)] {
            if text.trim().chars().count() > most {
                errors.push((name, format!("Use at most {most} characters")));
            } else if text.trim().chars().any(char::is_control) {
                errors.push((name, "Use one line of plain text".to_owned()));
            }
        }
        if errors.is_empty() {
            Ok(Self { island, title: title.trim().into(), hint: hint.trim().into() })
        } else {
            Err(Error::validation(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wrong_field_of_a_waiting_room_is_reported() {
        let error = WaitingRoom::check("moon", &"a".repeat(33), "two\nlines").unwrap_err();
        assert_eq!(error.field_errors().unwrap().len(), 3);
        let room = WaitingRoom::check("end", " Хогвартс ", "").unwrap();
        assert_eq!((room.island, room.title.as_str()), (Island::End, "Хогвартс"));
    }
}
