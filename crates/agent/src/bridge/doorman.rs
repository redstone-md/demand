//! Finds out whose UDP connection knocks at a server that wakes only for some players, by speaking the first
//! words of the protocols that carry a SteamID.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use super::raknet::{self, Said};
use super::steam::{Challenges, Visitor};

/// Answers a second, to everybody together. Players need a handful; more would serve somebody who has the
/// bridge flood an address that is not theirs.
const ANSWERS: u32 = 100;

/// What to do about a datagram.
pub enum Verdict {
    /// It is no player, or not yet: send these back.
    Answer(Vec<Vec<u8>>),
    /// The player with this SteamID64. They read `Caller::farewell`, where their protocol has a place for it.
    Caller(Caller),
}

pub struct Caller {
    pub steam_id: u64,
    listens: bool,
}

impl Caller {
    pub fn farewell(&self, reason: &str) -> Option<Vec<u8>> {
        self.listens.then(|| raknet::farewell(reason))
    }
}

pub struct Doorman {
    challenges: Challenges,
    second: Instant,
    answered: u32,
}

impl Default for Doorman {
    fn default() -> Self {
        Self { challenges: Challenges::default(), second: Instant::now(), answered: 0 }
    }
}

impl Doorman {
    /// `None` for what no connection starts with, such as a server browser's query.
    pub fn meet(&mut self, from: SocketAddr, datagram: &[u8]) -> Option<Verdict> {
        let verdict = match self.challenges.meet(from, datagram) {
            Some(Visitor::Asks(challenge)) => Verdict::Answer(vec![challenge]),
            Some(Visitor::Is(steam_id)) => Verdict::Caller(Caller { steam_id, listens: false }),
            None => match raknet::read(from, datagram)? {
                Said::Asked(answers) => Verdict::Answer(answers),
                Said::Is(steam_id) => Verdict::Caller(Caller { steam_id, listens: true }),
            },
        };
        if self.second.elapsed() >= Duration::from_secs(1) {
            (self.second, self.answered) = (Instant::now(), 0);
        }
        self.answered += 1;
        (self.answered <= ANSWERS).then_some(verdict)
    }
}
