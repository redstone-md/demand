//! The recorded world of each Minecraft version: what a vanilla server sends a player who joins an island in
//! an empty world. `tools/record_limbo.py` makes the files, so no packet layout is written down here.
//!
//! A file is zlib data: the ids of the packets the room writes itself, each a VarInt in the order of
//! [`Ids`]; the end of the login answer, after the player's id and name, and of the packet that sends a player
//! elsewhere, after the address, each with its length; then lists of framed packets:
//! the configuration up to the question which packs the client has, the rest of it, the start of the world, and
//! one for each island.

use std::io::{self, Read};

use flate2::read::ZlibDecoder;

use crate::bridge::minecraft::packets::{Cursor, write_varint};

/// Far above any recorded world.
const MAX_ROOM: u64 = 4 << 20;

macro_rules! rooms {
    ($($protocol:literal),*) => {
        &[$(($protocol, include_bytes!(concat!("rooms/", $protocol, ".bin")))),*]
    };
}

/// By protocol version, from 1.20.5: the first version that can be sent on to another server.
const ROOMS: &[(i32, &[u8])] = rooms!(766, 767, 768, 769, 770, 771, 772, 773, 774, 775, 776, 777, 778, 779);

/// The ids of the packets written live, in this version.
#[derive(Clone, Copy, Debug)]
pub struct Ids {
    pub keep_alive: i32,
    pub transfer: i32,
    pub disconnect: i32,
    pub boss_bar: i32,
    pub action_bar: i32,
    pub title: i32,
    pub subtitle: i32,
    pub title_times: i32,
}

/// One version's world, ready to send.
pub struct Room {
    pub ids: Ids,
    pub login_end: Vec<u8>,
    pub transfer_end: Vec<u8>,
    pub offer: Vec<u8>,
    pub configuration: Vec<u8>,
    /// The start of the world, with the island the player waits on.
    pub world: Vec<u8>,
}

impl Room {
    pub fn exists(protocol: i32) -> bool {
        ROOMS.iter().any(|(known, _)| *known == protocol)
    }

    /// `island` counts from 0; an unknown one is the first.
    pub fn load(protocol: i32, island: usize) -> io::Result<Self> {
        let packed = ROOMS.iter().find(|(known, _)| *known == protocol).ok_or(io::ErrorKind::NotFound)?.1;
        let mut bytes = Vec::new();
        ZlibDecoder::new(packed).take(MAX_ROOM).read_to_end(&mut bytes)?;
        let mut file = Cursor::new(&bytes);
        let ids = Ids {
            keep_alive: file.varint()?,
            transfer: file.varint()?,
            disconnect: file.varint()?,
            boss_bar: file.varint()?,
            action_bar: file.varint()?,
            title: file.varint()?,
            subtitle: file.varint()?,
            title_times: file.varint()?,
        };
        let login_end = file.prefixed()?.to_vec();
        let transfer_end = file.prefixed()?.to_vec();
        let offer = packets(&mut file)?;
        let configuration = packets(&mut file)?;
        let mut world = packets(&mut file)?;
        let mut islands = Vec::new();
        while !file.rest().is_empty() {
            islands.push(packets(&mut file)?);
        }
        world.extend_from_slice(islands.get(island).or(islands.first()).ok_or(io::ErrorKind::InvalidData)?);
        Ok(Self { ids, login_end, transfer_end, offer, configuration, world })
    }
}

/// A counted list of framed packets, as one run of bytes.
fn packets(file: &mut Cursor) -> io::Result<Vec<u8>> {
    let mut run = Vec::new();
    for _ in 0..file.varint()? {
        let packet = file.prefixed()?;
        write_varint(packet.len() as i32, &mut run);
        run.extend_from_slice(packet);
    }
    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As many as control offers.
    const ISLANDS: usize = 4;

    #[test]
    fn every_recorded_room_reads_and_has_a_world() {
        for (protocol, _) in ROOMS {
            let rooms: Vec<Room> = (0..ISLANDS)
                .map(|island| Room::load(*protocol, island).unwrap_or_else(|error| panic!("{protocol}: {error}")))
                .collect();
            for (island, room) in rooms.iter().enumerate() {
                let sizes = [room.offer.len(), room.configuration.len(), room.world.len()];
                assert!(sizes[0] > 20 && sizes[1] > 5_000 && sizes[2] > 20_000, "{protocol}: {sizes:?}");
                assert!(island == 0 || room.world != rooms[0].world, "{protocol} has no island {island}");
            }
        }
    }
}
