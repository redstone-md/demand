//! PROXY protocol v2, built and checked with `ppp`. The bridge puts a header with the player's real address
//! at the start of every stream it opens to a game machine; the game machine's agent hands it on to the game
//! or drops it, as the server's `proxy_protocol` setting says.

mod ports;

use std::io;
use std::net::SocketAddr;

use ppp::v2::{Addresses, Builder, Command, Header, Protocol, Version};
use tokio::io::{AsyncRead, AsyncReadExt};

pub use ports::ProxiedPorts;

/// The signature, version, family and length that start every v2 header.
const MINIMUM_LENGTH: usize = 16;
/// Addresses and TLVs past the fixed part; the bridge sends 12 or 36 bytes, so more is not a bridge.
const MAX_ADDRESS_PART: usize = 512;

/// Whether the player came over TCP or UDP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Stream,
    Datagram,
}

/// A header naming the player at `source` who reached the bridge at `destination`.
pub fn proxied(source: SocketAddr, destination: SocketAddr, transport: Transport) -> Vec<u8> {
    let (source, destination) = same_family(source, destination);
    let protocol = match transport {
        Transport::Stream => Protocol::Stream,
        Transport::Datagram => Protocol::Datagram,
    };
    build(Builder::with_addresses(Version::Two | Command::Proxy, protocol, (source, destination)))
}

/// A header for a connection the agent makes itself, such as a status ping: the game keeps the connection's
/// own address. Games that enforce the protocol still need a header on every connection.
pub fn local() -> Vec<u8> {
    build(Builder::with_addresses(Version::Two | Command::Local, Protocol::Unspecified, Addresses::Unspecified))
}

fn build(builder: Builder) -> Vec<u8> {
    // Building into a Vec only fails on a write error, which a Vec never returns.
    builder.build().unwrap_or_default()
}

/// Reads one header from the start of `reader` and returns its bytes, checked.
pub async fn read<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut header = vec![0; MINIMUM_LENGTH];
    reader.read_exact(&mut header).await?;
    let rest = usize::from(u16::from_be_bytes([header[14], header[15]]));
    if rest > MAX_ADDRESS_PART {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "PROXY header too long"));
    }
    header.resize(MINIMUM_LENGTH + rest, 0);
    reader.read_exact(&mut header[MINIMUM_LENGTH..]).await?;
    Header::try_from(header.as_slice())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("bad PROXY header: {error}")))?;
    Ok(header)
}

/// PPv2 carries one address family for both ends: a v4-mapped address becomes v4, and a v4 address facing
/// a v6 one becomes v4-mapped v6.
fn same_family(source: SocketAddr, destination: SocketAddr) -> (SocketAddr, SocketAddr) {
    let canonical = |address: SocketAddr| SocketAddr::new(address.ip().to_canonical(), address.port());
    let (source, destination) = (canonical(source), canonical(destination));
    let widen = |address: SocketAddr| match address {
        SocketAddr::V4(v4) => SocketAddr::new(v4.ip().to_ipv6_mapped().into(), v4.port()),
        v6 => v6,
    };
    if source.is_ipv4() == destination.is_ipv4() { (source, destination) } else { (widen(source), widen(destination)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_header_carries_both_addresses_and_reads_back_whole() {
        let source: SocketAddr = "203.0.113.7:51234".parse().unwrap();
        let destination: SocketAddr = "[::ffff:198.51.100.1]:25565".parse().unwrap();
        let mut bytes = proxied(source, destination, Transport::Stream);
        bytes.extend_from_slice(b"game data");
        let mut reader = bytes.as_slice();
        let header = read(&mut reader).await.unwrap();
        assert_eq!(reader, b"game data");
        let parsed = Header::try_from(header.as_slice()).unwrap();
        let expected: Addresses = (source, "198.51.100.1:25565".parse::<SocketAddr>().unwrap()).into();
        assert_eq!((parsed.command, parsed.addresses), (Command::Proxy, expected));
        assert!(read(&mut &b"GET / HTTP/1.1\r\n\r\n"[..]).await.is_err());
    }
}
