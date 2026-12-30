//! The start of a connection over RakNet as Rust uses it, as far as the player's SteamID: the client opens the
//! connection, is asked who it is, and says so in its first message. Then it is told why it cannot play yet.
//! The wire format is RakNet 4's as Rust builds it: numbers
//! are little-endian, ports aside, and datagrams carry the time they were sent at. The
//! messages after it are Rust's own.
//!
//! Every answer follows from the datagram alone and has fixed numbers, so nothing is remembered: a client that
//! misses one repeats itself, and gets the same again.

use std::net::SocketAddr;

const OPEN_REQUEST_1: u8 = 0x05;
const OPEN_REPLY_1: u8 = 0x06;
const OPEN_REQUEST_2: u8 = 0x07;
const OPEN_REPLY_2: u8 = 0x08;
const CONNECTION_REQUEST: u8 = 0x09;
const CONNECTION_ACCEPTED: u8 = 0x10;
const CONNECTED: u8 = 0x13;
const DISCONNECTED: u8 = 0x15;
/// Follows the id of every message sent outside of a connection.
const MAGIC: [u8; 16] =
    [0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe, 0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78];
/// What the IP and UDP headers add to a datagram; the client pads its first one to find the largest that arrives.
const HEADERS: usize = 28;
const MAX_MTU: usize = 1492;

/// Rust numbers its messages from here.
const RUST: u8 = 140;
const DISCONNECT_REASON: u8 = RUST + 14;
const REQUEST_USER_INFORMATION: u8 = RUST + 17;
const GIVE_USER_INFORMATION: u8 = RUST + 18;

/// Set in the first byte of a datagram of an open connection; the others mark receipts.
const VALID: u8 = 0x80;
const RECEIPTS: u8 = 0x40 | 0x20;
const RELIABLE_ORDERED: u8 = 3;
/// An address nobody has, in the list of a server's own addresses.
const NO_ADDRESS: [u8; 7] = [4, 0, 0, 0, 0, 0, 0];

/// What a datagram asks for or says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Something to answer with these datagrams.
    Asked(Vec<Vec<u8>>),
    /// The player's SteamID64.
    Is(u64),
}

/// `None` for anything but the start of a connection.
pub fn read(from: SocketAddr, datagram: &[u8]) -> Option<Said> {
    let (first, rest) = datagram.split_first()?;
    match *first {
        OPEN_REQUEST_1 if rest.starts_with(&MAGIC) => {
            let mtu = (datagram.len() + HEADERS).min(MAX_MTU) as u16;
            let reply = [&[OPEN_REPLY_1], &MAGIC[..], &SERVER, &[0], &mtu.to_le_bytes()].concat();
            // Never more than was sent: the address may be somebody else's.
            (reply.len() <= datagram.len()).then(|| Said::Asked(vec![reply]))
        }
        // Whole ones only, so the answer is at most a byte longer.
        OPEN_REQUEST_2 if rest.starts_with(&MAGIC) && datagram.len() >= OPEN_REQUEST_2_LEN => {
            // The address it dialled, the size of its datagrams, and its own id.
            let mtu = datagram.last_chunk::<10>()?.first_chunk::<2>()?;
            let reply = [&[OPEN_REPLY_2], &MAGIC[..], &SERVER, &address(from), mtu, &[0]].concat();
            Some(Said::Asked(vec![reply]))
        }
        flags if flags & VALID != 0 && flags & RECEIPTS == 0 => connected(from, rest),
        _ => None,
    }
}

const OPEN_REQUEST_2_LEN: usize = 1 + MAGIC.len() + 7 + 2 + 8;

/// Any id serves; a client compares it only with what the same server says later.
const SERVER: [u8; 8] = *b"\0\0demand";

fn connected(from: SocketAddr, rest: &[u8]) -> Option<Said> {
    let (_sent_at, rest) = rest.split_first_chunk::<4>()?;
    let (number, frames) = rest.split_first_chunk::<3>()?;
    let mut answers = Vec::new();
    for message in Messages(frames) {
        // A client has no reason to ask for more at once.
        if answers.len() == 2 {
            break;
        }
        match message.split_first()? {
            (&CONNECTION_REQUEST, body) => {
                let asked_at = body.get(8..16)?;
                let own = NO_ADDRESS.repeat(10);
                let accepted = [&[CONNECTION_ACCEPTED], &address(from)[..], &[0, 0], &own, asked_at, asked_at].concat();
                answers.push(datagram(0, &[&accepted]));
            }
            (&CONNECTED, _) => answers.push(datagram(1, &[&[REQUEST_USER_INFORMATION]])),
            (&GIVE_USER_INFORMATION, body) => {
                // After a byte for the version of this message.
                let steam_id = body.get(1..9)?.try_into().ok()?;
                return Some(Said::Is(u64::from_le_bytes(steam_id)));
            }
            _ => {}
        }
    }
    if !answers.is_empty() {
        // One receipt, for one datagram, so that the client does not send it again.
        answers.insert(0, [&[VALID | 0x40, 0, 0, 0, 0, 1, 0, 1], &number[..]].concat());
    }
    (!answers.is_empty()).then_some(Said::Asked(answers))
}

/// Ends the connection of a player who said who they are; their game shows `reason`.
pub fn farewell(reason: &str) -> Vec<u8> {
    let length = (reason.len() as u32).to_le_bytes();
    datagram(2, &[&[&[DISCONNECT_REASON], &length[..], reason.as_bytes()].concat(), &[DISCONNECTED]])
}

/// The datagram with this `number`, whose messages arrive in order and once.
fn datagram(number: u8, messages: &[&[u8]]) -> Vec<u8> {
    let mut out = vec![VALID, 0, 0, 0, 0, number, 0, 0];
    for (index, message) in (number..).zip(messages) {
        out.push(RELIABLE_ORDERED << 5);
        out.extend(((message.len() * 8) as u16).to_le_bytes());
        // Its number among the reliable ones, and among those of its channel, 0.
        out.extend([index, 0, 0, index, 0, 0, 0]);
        out.extend_from_slice(message);
    }
    out
}

/// IPv4 is written inverted. A client only takes note of what it is told here.
fn address(of: SocketAddr) -> [u8; 7] {
    let ip = match of.ip().to_canonical() {
        std::net::IpAddr::V4(ip) => ip.octets(),
        std::net::IpAddr::V6(_) => [0; 4],
    };
    let [high, low] = of.port().to_be_bytes();
    [4, !ip[0], !ip[1], !ip[2], !ip[3], high, low]
}

/// The messages in a datagram, and of one that is spread over several the first part.
struct Messages<'a>(&'a [u8]);

impl<'a> Iterator for Messages<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        loop {
            let (head, rest) = self.0.split_first_chunk::<3>()?;
            let bits = usize::from(u16::from_le_bytes([head[1], head[2]]));
            let numbers = match head[0] >> 5 {
                0 | 5 => 0,
                2 | 6 => 3,
                1 => 6 + 1,
                3 | 7 => 3 + 3 + 1,
                _ => 3 + 6 + 1,
            };
            let (mut at, mut part) = (numbers, 0);
            if head[0] & 0x10 != 0 {
                part = u32::from_le_bytes(rest.get(at + 6..at + 10)?.try_into().ok()?);
                at += 10;
            }
            let end = at + bits.div_ceil(8);
            let message = rest.get(at..end)?;
            self.0 = &rest[end..];
            if part == 0 && !message.is_empty() {
                return Some(message);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_of_rust_is_asked_who_they_are_and_told_why_they_wait() {
        let from: SocketAddr = "192.0.2.1:5000".parse().unwrap();
        // As the game's own library sends them.
        let asks = hex("84066700000000004090000000000900f007e4d96306001a0000000000000000");
        let Some(Said::Asked(answers)) = read(from, &asks) else { panic!("not accepted") };
        assert_eq!(answers[0], hex("c000000000010001000000"), "a receipt");
        assert_eq!(answers[1][18], CONNECTION_ACCEPTED);
        let says = hex("8455d80000030000605000020000010000009ee4ba56000001001001");
        assert_eq!(read(from, &says), Some(Said::Is(76_561_197_960_287_930)));
        assert!(farewell("Later").ends_with(&[DISCONNECTED]));
    }

    #[test]
    fn what_is_cut_short_or_of_another_kind_says_nothing() {
        let from: SocketAddr = "192.0.2.1:5000".parse().unwrap();
        let whole = datagram(3, &[&[&[GIVE_USER_INFORMATION, 228][..], &[1; 8]].concat()]);
        for end in 0..whole.len() {
            assert_eq!(read(from, &whole[..end]), None, "{end} bytes");
        }
        assert_eq!(read(from, b"\xff\xff\xff\xffTSource Engine Query\0"), None);
        assert_eq!(read(from, &[&[OPEN_REQUEST_1], &MAGIC[..]].concat()), None, "shorter than the answer");
    }

    fn hex(text: &str) -> Vec<u8> {
        hex::decode(text).unwrap()
    }
}
