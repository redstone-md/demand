//! Why a library has no place for a start, naming who holds it.

use voltrs::Error;
use voltrs::prelude::*;

use super::{Holding, Occupant};

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    /// Every place is taken by a server that is not known to be empty.
    Full,
    /// There is a place but not enough memory on the library's machine.
    Memory,
    /// An empty server could go, but whoever asks has no power over it.
    Denied,
}

/// A server that keeps its place.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    pub id: String,
    /// `None` when the viewer may not see the server.
    pub name: Option<String>,
    /// `None` while it starts or when nobody counts its players.
    pub players: Option<u32>,
}

impl Holder {
    pub fn of(occupant: &Occupant) -> Self {
        let players = match occupant.holding {
            Holding::Online(players) => players,
            _ => None,
        };
        Self { id: occupant.id.clone(), name: occupant.may_see.then(|| occupant.name.clone()), players }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: Reason,
    pub holders: Vec<Holder>,
}

impl Refusal {
    /// The refusal as the person who pressed Start reads it. Servers they may not see are left out.
    pub fn error(&self, library: &str) -> Error {
        let count = |holder: &Holder| holder.players.map_or("?".to_owned(), |players| players.to_string());
        let names: Vec<String> = self
            .holders
            .iter()
            .filter_map(|holder| holder.name.as_ref().map(|name| format!("{name} ({})", count(holder))))
            .collect();
        if names.is_empty() {
            return Error::conflict(format!(
                "The library {library} is full: its running servers are not shared with you."
            ));
        }
        let names = names.join(", ");
        Error::conflict(match self.reason {
            Reason::Full => format!("The library {library} is full. Running now (players in brackets): {names}."),
            Reason::Memory => {
                format!(
                    "The machine of the library {library} has too little memory left. Running now (players in brackets): {names}."
                )
            }
            Reason::Denied => {
                format!("The library {library} is full, and you may not stop its empty servers: {names}.")
            }
        })
    }
}
