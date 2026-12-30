//! What travels on a link besides the players' bytes: the hello after TLS, the answer to it, and the header
//! at the start of each stream that says which server and protocol it is for.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_util::codec::{Framed, LengthDelimitedCodec};

use crate::bridge::proxy::{self, Transport};

/// Sent by the game machine right after TLS, so a stray client is told apart from an agent at once.
pub const HELLO: &[u8; 4] = b"DML1";
/// The answer to a hello, or to a stream header: go ahead.
pub const ACCEPTED: u8 = 1;
/// The answer to a stream header: this machine does not serve that server, or the game is not listening.
pub const REFUSED: u8 = 0;
/// Server ids are UUIDs; anything longer is not a Demand agent.
const MAX_SERVER_ID: usize = 64;
/// The first byte of a [`Leaving`]; an [`Opening`] starts with 1 or 2.
const LEAVING: u8 = 3;
/// No game datagram is larger than a UDP payload, so two length bytes are enough.
const FRAME_LENGTH: usize = 2;

/// The start of a stream: which server it is for, over which protocol, and the player's PROXY header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub transport: Transport,
    pub server_id: String,
    pub proxy_header: Vec<u8>,
}

impl Opening {
    pub fn encode(&self) -> Vec<u8> {
        let id = self.server_id.as_bytes();
        let kind = match self.transport {
            Transport::Stream => 1,
            Transport::Datagram => 2,
        };
        let mut bytes = Vec::with_capacity(2 + id.len() + self.proxy_header.len());
        bytes.push(kind);
        bytes.push(u8::try_from(id.len()).unwrap_or(0));
        bytes.extend_from_slice(id);
        bytes.extend_from_slice(&self.proxy_header);
        bytes
    }

    pub async fn read<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<Self> {
        let transport = match reader.read_u8().await? {
            1 => Transport::Stream,
            2 => Transport::Datagram,
            _ => return Err(invalid("unknown stream kind")),
        };
        let server_id = text(reader, MAX_SERVER_ID).await?;
        let proxy_header = proxy::read(reader).await?;
        Ok(Self { transport, server_id, proxy_header })
    }
}

/// The start of a stream the game machine opens: which server asks, and the host it wants to reach from the
/// bridge's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaving {
    pub server_id: String,
    pub host: String,
    pub port: u16,
}

impl Leaving {
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![LEAVING];
        for text in [&self.server_id, &self.host] {
            bytes.push(u8::try_from(text.len()).unwrap_or(0));
            bytes.extend_from_slice(text.as_bytes());
        }
        bytes.extend_from_slice(&self.port.to_be_bytes());
        bytes
    }

    pub async fn read<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<Self> {
        if reader.read_u8().await? != LEAVING {
            return Err(invalid("unknown stream kind"));
        }
        let server_id = text(reader, MAX_SERVER_ID).await?;
        let host = text(reader, usize::from(u8::MAX)).await?;
        Ok(Self { server_id, host, port: reader.read_u16().await? })
    }
}

/// A short text with its length in front.
async fn text<R: AsyncRead + Unpin>(reader: &mut R, longest: usize) -> io::Result<String> {
    let length = usize::from(reader.read_u8().await?);
    if length == 0 || length > longest {
        return Err(invalid("bad name"));
    }
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes).await?;
    String::from_utf8(bytes).map_err(|_| invalid("bad name"))
}

/// Writes the opening of a stream and waits for the other end's answer.
pub async fn open<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, opening: &[u8]) -> io::Result<()> {
    stream.write_all(opening).await?;
    stream.flush().await?;
    match stream.read_u8().await? {
        ACCEPTED => Ok(()),
        _ => Err(io::Error::new(io::ErrorKind::ConnectionRefused, "the other end refused the stream")),
    }
}

/// Datagrams on a stream, each with a two-byte length in front.
pub fn datagrams<S: AsyncRead + AsyncWrite>(stream: S) -> Framed<S, LengthDelimitedCodec> {
    LengthDelimitedCodec::builder().length_field_length(FRAME_LENGTH).new_framed(stream)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}
