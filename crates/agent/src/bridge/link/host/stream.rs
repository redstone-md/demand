//! One stream from a bridge: read which server it is for, reach that game on this machine, and pass the
//! player's PROXY header on or drop it, as the server's setting says.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpStream, UdpSocket};
use tokio::time::Instant;
use tokio_util::bytes::Bytes;
use tokio_yamux::StreamHandle;

use super::super::FLOW_IDLE;
use super::super::wire::{self, ACCEPTED, Opening, REFUSED};
use super::{Target, Targets};
use crate::bridge::proxy::Transport;

/// The bridge sends the opening at once; a stream without one in this time is dropped.
const OPENING_TIMEOUT: Duration = Duration::from_secs(10);
/// Larger than any datagram.
const BUFFER: usize = 65_536;

pub(super) async fn serve(mut stream: StreamHandle, targets: Targets) {
    let Ok(Ok(opening)) = tokio::time::timeout(OPENING_TIMEOUT, Opening::read(&mut stream)).await else { return };
    let target = targets.read().unwrap_or_else(std::sync::PoisonError::into_inner).get(&opening.server_id).copied();
    let Some(target) = target else { return refuse(stream).await };
    let header = if target.proxy_protocol { opening.proxy_header } else { Vec::new() };
    match opening.transport {
        Transport::Stream => tcp(stream, target.port, header).await,
        Transport::Datagram => udp(stream, target, header).await,
    }
}

/// Connects the stream to the game's TCP port, with the PROXY header first when the game wants it.
async fn tcp(mut stream: StreamHandle, port: u16, header: Vec<u8>) {
    let Ok(mut game) = TcpStream::connect(("127.0.0.1", port)).await else { return refuse(stream).await };
    let _ = game.set_nodelay(true);
    if game.write_all(&header).await.is_err() || accept(&mut stream).await.is_err() {
        return;
    }
    let _ = tokio::io::copy_bidirectional(&mut stream, &mut game).await;
}

/// Relays one UDP flow: each frame from the bridge is a datagram to the game, with the PROXY header in
/// front when the game wants it, and each datagram back becomes a frame.
async fn udp(mut stream: StreamHandle, target: Target, header: Vec<u8>) {
    let socket = match UdpSocket::bind(("127.0.0.1", 0)).await {
        Ok(socket) if socket.connect(("127.0.0.1", target.port)).await.is_ok() => socket,
        _ => return refuse(stream).await,
    };
    if accept(&mut stream).await.is_err() {
        return;
    }
    let mut frames = wire::datagrams(stream);
    let mut buffer = vec![0; BUFFER];
    let mut packet = header.clone();
    let mut last = Instant::now();
    loop {
        tokio::select! {
            frame = frames.next() => {
                let Some(Ok(frame)) = frame else { return };
                last = Instant::now();
                packet.truncate(header.len());
                packet.extend_from_slice(&frame);
                let _ = socket.send(&packet).await;
            }
            received = socket.recv(&mut buffer) => {
                // An error is the game's port refusing, reported by ICMP; the game may still come up.
                let Ok(length) = received else { continue };
                last = Instant::now();
                if frames.send(Bytes::copy_from_slice(&buffer[..length])).await.is_err() {
                    return;
                }
            }
            () = tokio::time::sleep_until(last + FLOW_IDLE) => return,
        }
    }
}

async fn accept(stream: &mut StreamHandle) -> std::io::Result<()> {
    stream.write_all(&[ACCEPTED]).await?;
    stream.flush().await
}

async fn refuse(mut stream: StreamHandle) {
    let _ = stream.write_all(&[REFUSED]).await;
    let _ = stream.shutdown().await;
}
