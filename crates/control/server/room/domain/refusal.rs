//! Why there is no room for a start, naming who holds it.

use voltrs::Error;
use voltrs::prelude::*;

use super::{Holding, Member};

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    /// Every place of the limit is taken by a server that is not known to be empty.
    Full,
    /// The servers that run leave too little memory on the machine.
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
    pub fn of(member: &Member) -> Self {
        let players = match member.holding {
            Holding::Online(players) => players,
            _ => None,
        };
        Self { id: member.id.clone(), name: member.may_see.then(|| member.name.clone()), players }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: Reason,
    pub holders: Vec<Holder>,
}

impl Refusal {
    /// The refusal as the person who pressed Start reads it. Servers they may not see are left out.
    pub fn error(&self) -> Error {
        let count = |holder: &Holder| holder.players.map_or("?".to_owned(), |players| players.to_string());
        let names: Vec<String> = self
            .holders
            .iter()
            .filter_map(|holder| holder.name.as_ref().map(|name| format!("{name} ({})", count(holder))))
            .collect();
        if names.is_empty() {
            return Error::conflict("There is no room: the servers that run now are not shared with you.");
        }
        let names = names.join(", ");
        Error::conflict(match self.reason {
            Reason::Full => {
                format!("The limit of servers at once is reached. Running now (players in brackets): {names}.")
            }
            Reason::Memory => {
                format!("The machine has too little memory left. Running now (players in brackets): {names}.")
            }
            Reason::Denied => {
                format!("An empty server has to go to sleep first, and you have no right to stop it: {names}.")
            }
        })
    }
}
