//! The few Minecraft Java packets a bridge speaks for a sleeping server: the handshake, the status
//! exchange and the login disconnect. Every packet is `length, id, data`, with VarInt length and id.
//! No crate covers the server side of these alone without pulling in a whole protocol stack.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Packets of the handshake and status states are small; a larger length is not a Minecraft client.
pub const MAX_PACKET: usize = 1024;
/// The handshake's address field is at most 255 characters, each up to 4 bytes.
const MAX_ADDRESS: usize = 255 * 4;

/// A login starts with the length, the id and the name, which is at most 16 characters of up to 4 bytes.
pub const NAME_WITHIN: usize = 5 + 1 + 5 + 16 * 4;

/// What the client wants after the handshake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    /// The multiplayer screen's Server List Ping.
    Status,
    /// Joining, or a transfer from another server.
    Login,
}

/// The first packet of every connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handshake {
    /// The client's protocol version number.
    pub protocol: i32,
    pub intent: Intent,
    /// The address and port the player joined by.
    pub address: String,
    pub port: u16,
    /// The packet's data, to pass on.
    data: Vec<u8>,
}

impl Handshake {
    /// Whether another server sent the player here.
    pub fn transferred(&self) -> bool {
        self.data.last() == Some(&3)
    }

    /// The packet as the game should read it: `as_plain_login` turns a transfer into a login. Of a player this
    /// bridge sent back to itself the game must not hear that they were transferred: it refuses those unless
    /// its owner allowed them.
    pub fn framed(&self, as_plain_login: bool) -> Vec<u8> {
        let mut data = self.data.clone();
        if as_plain_login
            && self.transferred()
            && let Some(intent) = data.last_mut()
        {
            *intent = 2;
        }
        packet(0, &data)
    }
}

pub fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// Reads one VarInt from the stream: 7 bits per byte, low bits first, at most 5 bytes.
pub async fn read_varint<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<i32> {
    let mut value: u32 = 0;
    for index in 0..5 {
        let byte = reader.read_u8().await?;
        value |= u32::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return Ok(value as i32);
        }
    }
    Err(invalid("VarInt longer than 5 bytes"))
}

/// Reads one packet: its id and the bytes after the id.
pub async fn read_packet<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<(i32, Vec<u8>)> {
    let length = usize::try_from(read_varint(reader).await?).map_err(|_| invalid("negative length"))?;
    if length == 0 || length > MAX_PACKET {
        return Err(invalid("packet length out of range"));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).await?;
    let mut cursor = Cursor::new(&body);
    let id = cursor.varint()?;
    Ok((id, body[cursor.at..].to_vec()))
}

/// Asks the server behind `stream` for its status and returns the JSON as sent, if it fits in `limit` bytes.
/// Read raw: a mod loader's additions must not make the whole answer unreadable.
pub async fn ask_status<S>(stream: &mut S, limit: usize) -> io::Result<Vec<u8>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut hello = Vec::new();
    // -1: the client's version is not known.
    write_varint(-1, &mut hello);
    hello.extend(string("localhost"));
    hello.extend(25565u16.to_be_bytes());
    write_varint(1, &mut hello);
    let mut request = packet(0, &hello);
    request.extend(packet(0, &[]));
    stream.write_all(&request).await?;
    stream.flush().await?;
    let (_length, id) = (read_varint(stream).await?, read_varint(stream).await?);
    let length = usize::try_from(read_varint(stream).await?).map_err(|_| invalid("negative length"))?;
    if id != 0 || length > limit {
        return Err(invalid("not a status answer"));
    }
    let mut json = vec![0; length];
    stream.read_exact(&mut json).await?;
    Ok(json)
}

/// Reads the handshake packet.
pub async fn read_handshake<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<Handshake> {
    let (id, data) = read_packet(reader).await?;
    if id != 0 {
        return Err(invalid("expected a handshake"));
    }
    let mut cursor = Cursor::new(&data);
    let protocol = cursor.varint()?;
    let address = usize::try_from(cursor.varint()?).map_err(|_| invalid("negative address length"))?;
    if address > MAX_ADDRESS {
        return Err(invalid("address too long"));
    }
    let address = String::from_utf8_lossy(cursor.take(address)?).into_owned();
    let port = cursor.take(2)?.iter().fold(0, |port, byte| port << 8 | u16::from(*byte));
    let intent = match cursor.varint()? {
        1 => Intent::Status,
        2 | 3 => Intent::Login,
        _ => return Err(invalid("unknown next state")),
    };
    Ok(Handshake { protocol, intent, address, port, data })
}

/// The player's name from the start of a login start packet, whatever a version puts after it.
pub fn login_name(start: &[u8]) -> io::Result<String> {
    let mut cursor = Cursor::new(start);
    let (_length, id) = (cursor.varint()?, cursor.varint()?);
    if id != 0 {
        return Err(invalid("expected the start of a login"));
    }
    String::from_utf8(cursor.prefixed()?.to_vec()).map_err(|_| invalid("a name that is not UTF-8"))
}

/// A packet with `id` and `data`, framed with its length.
pub fn packet(id: i32, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(data.len() + 5);
    write_varint(id, &mut body);
    body.extend_from_slice(data);
    let mut framed = Vec::with_capacity(body.len() + 5);
    write_varint(body.len() as i32, &mut framed);
    framed.extend(body);
    framed
}

/// A length-prefixed UTF-8 string.
pub fn string(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 5);
    write_varint(text.len() as i32, &mut out);
    out.extend_from_slice(text.as_bytes());
    out
}

pub fn write_varint(value: i32, out: &mut Vec<u8>) {
    let mut value = value as u32;
    loop {
        if value < 0x80 {
            out.push(value as u8);
            return;
        }
        out.push((value & 0x7f) as u8 | 0x80);
        value >>= 7;
    }
}

pub struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub fn varint(&mut self) -> io::Result<i32> {
        let mut value: u32 = 0;
        for index in 0..5 {
            let byte = *self.bytes.get(self.at).ok_or_else(|| invalid("packet ends inside a VarInt"))?;
            self.at += 1;
            value |= u32::from(byte & 0x7f) << (7 * index);
            if byte & 0x80 == 0 {
                return Ok(value as i32);
            }
        }
        Err(invalid("VarInt longer than 5 bytes"))
    }

    pub fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let end = self.at.checked_add(count).filter(|end| *end <= self.bytes.len());
        let taken = &self.bytes[self.at..end.ok_or_else(|| invalid("packet too short"))?];
        self.at += count;
        Ok(taken)
    }

    /// How many bytes were read.
    pub fn position(&self) -> usize {
        self.at
    }

    /// What was not read yet.
    pub fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }

    /// The bytes of a length-prefixed string or array.
    pub fn prefixed(&mut self) -> io::Result<&'a [u8]> {
        let length = usize::try_from(self.varint()?).map_err(|_| invalid("negative length"))?;
        self.take(length)
    }
}
