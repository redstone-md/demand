//! Valve's Source RCON over TCP: a password, one command, its answer.
//! <https://developer.valvesoftware.com/wiki/Source_RCON_Protocol>

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const TIMEOUT: Duration = Duration::from_secs(5);
/// The protocol names no end of an answer; after a full packet, silence for this long is one.
const QUIET: Duration = Duration::from_millis(500);
const AUTH: i32 = 3;
const AUTH_ANSWER: i32 = 2;
const COMMAND: i32 = 2;
const SIGN_IN: i32 = 1;
const ASK: i32 = 2;
/// Id and kind before the text, two zero bytes after it.
const AROUND: usize = 4 + 4 + 2;
/// Valve cuts answers at 4096 bytes; Unreal games send longer packets.
const FULL: usize = 3500;
const MAX_PACKET: usize = 64 * 1024;
/// Packets one exchange may take, those of other requests included.
const MAX_PACKETS: usize = 32;

/// Runs `command` and returns its answer. Errors never carry the password.
pub async fn run(address: SocketAddr, password: &str, command: &str) -> Result<String> {
    tokio::time::timeout(TIMEOUT, ask(address, password, command)).await.context("no answer in time")?
}

async fn ask(address: SocketAddr, password: &str, command: &str) -> Result<String> {
    let mut stream = TcpStream::connect(address).await.context("cannot reach RCON")?;
    stream.write_all(&packet(SIGN_IN, AUTH, password)).await?;
    // Some servers send an empty answer before the verdict.
    let mut verdict = receive(&mut stream).await?;
    if verdict.kind != AUTH_ANSWER {
        verdict = receive(&mut stream).await?;
    }
    ensure!(verdict.kind == AUTH_ANSWER && verdict.id == SIGN_IN, "RCON refused the password");
    stream.write_all(&packet(ASK, COMMAND, command)).await?;
    let mut answer: Option<Vec<u8>> = None;
    for _ in 0..MAX_PACKETS {
        let packet = match &answer {
            None => receive(&mut stream).await?,
            // Only the wait for a packet is short: one that has begun is part of the answer.
            Some(_) => match tokio::time::timeout(QUIET, stream.peek(&mut [0])).await {
                Ok(_) => receive(&mut stream).await?,
                Err(_) => break,
            },
        };
        // ARK sends keep-alives of its own between answers.
        if packet.id != ASK {
            continue;
        }
        let full = packet.text.len() >= FULL;
        answer.get_or_insert_default().extend(packet.text);
        if !full {
            return Ok(String::from_utf8_lossy(&answer.unwrap_or_default()).into_owned());
        }
    }
    match answer {
        Some(answer) => Ok(String::from_utf8_lossy(&answer).into_owned()),
        None => bail!("RCON did not answer the command"),
    }
}

struct Packet {
    id: i32,
    kind: i32,
    text: Vec<u8>,
}

fn packet(id: i32, kind: i32, text: &str) -> Vec<u8> {
    let size = i32::try_from(text.len() + AROUND).unwrap_or(i32::MAX);
    [&size.to_le_bytes(), &id.to_le_bytes(), &kind.to_le_bytes(), text.as_bytes(), &[0, 0]].concat()
}

async fn receive(stream: &mut TcpStream) -> Result<Packet> {
    let size = usize::try_from(stream.read_i32_le().await?).unwrap_or(0);
    ensure!((AROUND..=MAX_PACKET).contains(&size), "a packet of {size} bytes is not RCON");
    let (id, kind) = (stream.read_i32_le().await?, stream.read_i32_le().await?);
    let mut text = vec![0; size - 8];
    stream.read_exact(&mut text).await?;
    text.truncate(size - AROUND);
    Ok(Packet { id, kind, text })
}

#[cfg(test)]
pub mod tests {
    use tokio::net::TcpListener;

    use super::*;

    pub const PASSWORD: &str = "hunter2";

    /// A server that takes `PASSWORD` and answers every command with `packets`, after a keep-alive.
    pub async fn server(packets: Vec<String>) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let auth = receive(&mut stream).await.unwrap();
            let id = if auth.text == PASSWORD.as_bytes() { auth.id } else { -1 };
            stream.write_all(&packet(auth.id, 0, "")).await.unwrap();
            stream.write_all(&packet(id, AUTH_ANSWER, "")).await.unwrap();
            let Ok(command) = receive(&mut stream).await else { return };
            stream.write_all(&packet(0, 0, "Keep Alive")).await.unwrap();
            for text in packets {
                stream.write_all(&packet(command.id, 0, &text)).await.unwrap();
            }
            let _ = stream.read_u8().await;
        });
        address
    }

    #[tokio::test]
    async fn an_answer_in_several_packets_is_joined() {
        let long = "x".repeat(FULL);
        let address = server(vec![long.clone(), "end".into()]).await;
        assert_eq!(run(address, PASSWORD, "list").await.unwrap(), format!("{long}end"));
    }

    #[tokio::test]
    async fn a_refused_password_is_an_error_that_does_not_repeat_it() {
        let error = run(server(vec!["ok".into()]).await, "wrong-one", "list").await.unwrap_err();
        assert!(!format!("{error:#}").contains("wrong-one"));
    }

    #[tokio::test]
    async fn a_packet_beyond_the_limit_is_refused() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            stream.write_all(&i32::MAX.to_le_bytes()).await.unwrap();
            let _ = stream.read_u8().await;
        });
        assert!(run(address, PASSWORD, "list").await.unwrap_err().to_string().contains("is not RCON"));
    }
}
