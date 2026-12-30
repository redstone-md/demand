//! The first packets of a connection over Steam's sockets (SteamNetworkingSockets, direct UDP), as far as they
//! say who connects: the client asks for a challenge, and its answer to one carries its certificate with the
//! SteamID in it. The wire format is that of Valve's GameNetworkingSockets, `steamnetworkingsockets_udp`.
//!
//! The certificate's signature is not checked: Steam signs it with keys only its own clients are told.

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::net::SocketAddr;
use std::time::Instant;

use prost::Message;

const CHALLENGE_REQUEST: u8 = 32;
const CHALLENGE_REPLY: u8 = 33;
const CONNECT_REQUEST: u8 = 34;
/// What Valve's library says of itself; clients refuse servers much older than themselves.
const PROTOCOL: u32 = 13;
/// A shorter challenge request is ignored, so that the reply is never larger than what asked for it.
const PADDED: usize = 512;
/// How long a challenge may be answered, in seconds.
const CHALLENGE_AGE: u16 = 10;

#[derive(Clone, PartialEq, Message)]
struct ChallengeRequest {
    #[prost(fixed32, optional, tag = "1")]
    connection_id: Option<u32>,
    #[prost(fixed64, optional, tag = "3")]
    my_timestamp: Option<u64>,
}

#[derive(Clone, PartialEq, Message)]
struct ChallengeReply {
    #[prost(fixed32, optional, tag = "1")]
    connection_id: Option<u32>,
    #[prost(fixed64, optional, tag = "2")]
    challenge: Option<u64>,
    #[prost(fixed64, optional, tag = "3")]
    your_timestamp: Option<u64>,
    #[prost(uint32, optional, tag = "4")]
    protocol_version: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct ConnectRequest {
    #[prost(fixed64, optional, tag = "2")]
    challenge: Option<u64>,
    #[prost(fixed64, optional, tag = "3")]
    steam_id: Option<u64>,
    #[prost(message, optional, tag = "4")]
    cert: Option<SignedCertificate>,
    #[prost(string, optional, tag = "10")]
    identity: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
struct SignedCertificate {
    #[prost(bytes = "vec", optional, tag = "4")]
    cert: Option<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
struct Certificate {
    #[prost(fixed64, optional, tag = "4")]
    steam_id: Option<u64>,
    #[prost(string, optional, tag = "12")]
    identity: Option<String>,
}

/// Who a datagram is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Visitor {
    /// Somebody who starts to connect; the answer makes them say who they are.
    Asks(Vec<u8>),
    /// The player with this SteamID64, at the address they say they are at.
    Is(u64),
}

/// Asks those who connect who they are, and remembers nothing about them.
pub struct Challenges {
    secret: RandomState,
    began: Instant,
}

impl Default for Challenges {
    fn default() -> Self {
        Self { secret: RandomState::new(), began: Instant::now() }
    }
}

impl Challenges {
    /// `None` for anything but a Steam connection being opened, such as a server browser's query.
    pub fn meet(&self, from: SocketAddr, datagram: &[u8]) -> Option<Visitor> {
        let (kind, body) = datagram.split_first()?;
        match *kind {
            CHALLENGE_REQUEST if datagram.len() >= PADDED => {
                let (length, body) = body.split_first_chunk::<2>()?;
                let request = ChallengeRequest::decode(body.get(..usize::from(u16::from_le_bytes(*length)))?).ok()?;
                let reply = ChallengeReply {
                    connection_id: Some(request.connection_id.filter(|id| *id != 0)?),
                    challenge: Some(self.challenge(from, self.now())),
                    your_timestamp: request.my_timestamp,
                    protocol_version: Some(PROTOCOL),
                };
                Some(Visitor::Asks([&[CHALLENGE_REPLY], reply.encode_to_vec().as_slice()].concat()))
            }
            CONNECT_REQUEST => {
                let request = ConnectRequest::decode(body).ok()?;
                let challenge = request.challenge?;
                let asked = challenge as u16;
                let answers =
                    self.now().wrapping_sub(asked) <= CHALLENGE_AGE && challenge == self.challenge(from, asked);
                answers.then(|| request.player()).flatten().map(Visitor::Is)
            }
            _ => None,
        }
    }

    /// Only who gets mail at `from` can know it. The time it was made at is its lowest 16 bits.
    fn challenge(&self, from: SocketAddr, at: u16) -> u64 {
        self.secret.hash_one((from, at)) & !0xffff | u64::from(at)
    }

    fn now(&self) -> u16 {
        self.began.elapsed().as_secs() as u16
    }
}

impl ConnectRequest {
    /// From the certificate, else beside it, which is where a certificate for many leaves it.
    fn player(&self) -> Option<u64> {
        let cert = self.cert.as_ref().and_then(|signed| Certificate::decode(signed.cert.as_deref()?).ok());
        let certified = cert.and_then(|cert| identified(cert.identity.as_deref(), cert.steam_id));
        certified.or_else(|| identified(self.identity.as_deref(), self.steam_id))
    }
}

fn identified(identity: Option<&str>, steam_id: Option<u64>) -> Option<u64> {
    match identity {
        Some(identity) => identity.strip_prefix("steamid:")?.parse().ok(),
        None => steam_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER: u64 = 76_561_197_960_287_930;

    fn asks(padded: usize) -> Vec<u8> {
        let request = ChallengeRequest { connection_id: Some(7), my_timestamp: Some(99) }.encode_to_vec();
        let mut datagram = [&[CHALLENGE_REQUEST][..], &(request.len() as u16).to_le_bytes(), &request].concat();
        datagram.resize(padded, 0);
        datagram
    }

    fn connects(challenge: u64) -> Vec<u8> {
        let cert = Certificate { steam_id: None, identity: Some(format!("steamid:{PLAYER}")) }.encode_to_vec();
        let request = ConnectRequest {
            challenge: Some(challenge),
            steam_id: None,
            cert: Some(SignedCertificate { cert: Some(cert) }),
            identity: None,
        };
        [&[CONNECT_REQUEST][..], &request.encode_to_vec()].concat()
    }

    #[test]
    fn a_player_is_known_only_by_the_answer_to_the_challenge_sent_to_their_address() {
        let (challenges, home): (_, SocketAddr) = (Challenges::default(), "192.0.2.1:5000".parse().unwrap());
        let Some(Visitor::Asks(reply)) = challenges.meet(home, &asks(512)) else { panic!("no challenge") };
        assert_eq!(reply[0], CHALLENGE_REPLY);
        let reply = ChallengeReply::decode(&reply[1..]).unwrap();
        assert_eq!((reply.connection_id, reply.your_timestamp), (Some(7), Some(99)));

        let answer = connects(reply.challenge.unwrap());
        assert_eq!(challenges.meet(home, &answer), Some(Visitor::Is(PLAYER)));
        assert_eq!(challenges.meet("192.0.2.2:5000".parse().unwrap(), &answer), None, "sent in another's name");
    }

    #[test]
    fn nothing_else_is_answered() {
        let (challenges, home): (_, SocketAddr) = (Challenges::default(), "192.0.2.1:5000".parse().unwrap());
        assert_eq!(challenges.meet(home, &asks(100)), None, "the reply could be larger than the request");
        assert_eq!(challenges.meet(home, b"\xff\xff\xff\xffTSource Engine Query\0"), None);
        assert_eq!(challenges.meet(home, &[]), None);
    }
}
