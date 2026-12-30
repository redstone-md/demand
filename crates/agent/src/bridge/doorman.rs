//! Finds out whose UDP connection knocks at a server that wakes only for some players, by speaking the first
//! words of the protocols that carry a SteamID.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

use super::raknet::{self, Said};
use super::steam::{Challenges, Visitor};

/// Datagrams a second to one address, and to all together. A player needs a handful; more would serve somebody
/// who has the bridge flood an address that is not theirs, or who keeps it busy so that no player is heard.
const TO_ONE: usize = 20;
const TO_ALL: usize = 500;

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
    /// What was sent within this second.
    sent: HashMap<IpAddr, usize>,
    sent_to_all: usize,
}

impl Default for Doorman {
    fn default() -> Self {
        Self { challenges: Challenges::default(), second: Instant::now(), sent: HashMap::new(), sent_to_all: 0 }
    }
}

impl Doorman {
    /// `None` for what no connection starts with, such as a server browser's query.
    pub fn meet(&mut self, from: SocketAddr, datagram: &[u8]) -> Option<Verdict> {
        let answers = match self.challenges.meet(from, datagram) {
            Some(Visitor::Asks(challenge)) => vec![challenge],
            Some(Visitor::Is(steam_id)) => return Some(Verdict::Caller(Caller { steam_id, listens: false })),
            None => match raknet::read(from, datagram)? {
                Said::Asked(answers) => answers,
                // Heard even when nothing more may be sent.
                Said::Is(steam_id) => {
                    return Some(Verdict::Caller(Caller { steam_id, listens: self.may_send(from.ip(), 1) }));
                }
            },
        };
        self.may_send(from.ip(), answers.len()).then_some(Verdict::Answer(answers))
    }

    fn may_send(&mut self, to: IpAddr, datagrams: usize) -> bool {
        if self.second.elapsed() >= Duration::from_secs(1) {
            (self.second, self.sent_to_all) = (Instant::now(), 0);
            self.sent.clear();
        }
        let sent = self.sent.get(&to).copied().unwrap_or_default() + datagrams;
        if sent > TO_ONE || self.sent_to_all + datagrams > TO_ALL {
            return false;
        }
        self.sent.insert(to, sent);
        self.sent_to_all += datagrams;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flood_from_one_address_neither_grows_nor_keeps_players_out() {
        let mut doorman = Doorman::default();
        let flooder: SocketAddr = "192.0.2.1:5000".parse().unwrap();
        let player: SocketAddr = "192.0.2.2:5000".parse().unwrap();
        // Many "I am connected" in one datagram.
        let packed = [&[0x84, 0, 0, 0, 0, 0, 0, 0][..], &[0, 8, 0, 19].repeat(300)].concat();
        let sent = |verdict| match verdict {
            Some(Verdict::Answer(answers)) => answers.len(),
            _ => 0,
        };
        let total: usize = (0..200).map(|_| sent(doorman.meet(flooder, &packed))).sum();
        assert!((1..=2 * TO_ONE).contains(&total), "{total}");
        assert!(sent(doorman.meet(player, &packed)) > 0);
        let says = hex::decode("8455d80000030000605000020000010000009ee4ba56000001001001").unwrap();
        let Some(Verdict::Caller(caller)) = doorman.meet(flooder, &says) else { panic!("not heard") };
        assert_eq!(caller.steam_id, 76_561_197_960_287_930);
    }
}
