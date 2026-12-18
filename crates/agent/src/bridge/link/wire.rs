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
        let length = usize::from(reader.read_u8().await?);
        if length == 0 || length > MAX_SERVER_ID {
            return Err(invalid("bad server id"));
        }
        let mut id = vec![0; length];
        reader.read_exact(&mut id).await?;
        let server_id = String::from_utf8(id).map_err(|_| invalid("bad server id"))?;
        let proxy_header = proxy::read(reader).await?;
        Ok(Self { transport, server_id, proxy_header })
    }
}

/// Writes the opening of a stream and waits for the game machine's answer.
pub async fn open<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, opening: &Opening) -> io::Result<()> {
    stream.write_all(&opening.encode()).await?;
    stream.flush().await?;
    match stream.read_u8().await? {
        ACCEPTED => Ok(()),
        _ => Err(io::Error::new(io::ErrorKind::ConnectionRefused, "the game machine refused the stream")),
    }
}

/// Datagrams on a stream, each with a two-byte length in front.
pub fn datagrams<S: AsyncRead + AsyncWrite>(stream: S) -> Framed<S, LengthDelimitedCodec> {
    LengthDelimitedCodec::builder().length_field_length(FRAME_LENGTH).new_framed(stream)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}
