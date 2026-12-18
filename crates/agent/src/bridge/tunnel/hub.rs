//! The bridge's end of reverse tunnels: game hosts dial in over mutual TLS, say which server they serve,
//! and the bridge opens one yamux stream per player connection over that tunnel.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::task::AbortHandle;
use tokio_rustls::TlsAcceptor;
use tokio_yamux::{Config, Control, Session, StreamHandle};

use super::tls::sha256_hex;
use crate::log;

/// How long a player connection waits for its host to dial in, such as right after the server started.
const TUNNEL_WAIT: Duration = Duration::from_secs(10);
/// A host must finish TLS and say which server it serves within this.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Server ids are UUIDs; anything longer is not a Demand agent.
const MAX_SERVER_ID: usize = 64;
/// Sent back once the host is accepted, so it can tell a refusal from a slow network.
pub const ACCEPTED: u8 = 1;

/// One host's open tunnel.
struct Tunnel {
    serial: u64,
    control: Control,
    driver: AbortHandle,
}

#[derive(Default)]
struct State {
    /// The host certificate allowed to serve each server, by server id.
    allowed: HashMap<String, String>,
    sessions: HashMap<String, Tunnel>,
    serial: u64,
}

/// Tunnels by server id. Cloned handles share it.
#[derive(Clone, Default)]
pub struct TunnelHub {
    state: Arc<Mutex<State>>,
    arrived: Arc<Notify>,
}

impl TunnelHub {
    /// Sets which host may serve which server; tunnels no longer allowed are closed.
    pub fn allow(&self, allowed: HashMap<String, String>) {
        let mut state = self.lock();
        state.sessions.retain(|id, session| {
            let keep = allowed.contains_key(id);
            if !keep {
                session.driver.abort();
            }
            keep
        });
        state.allowed = allowed;
    }

    /// Whether a host is connected for the server.
    pub fn connected(&self, server_id: &str) -> bool {
        self.lock().sessions.contains_key(server_id)
    }

    /// A new stream to the server's host, waiting a little for a host that is about to dial in.
    pub async fn open(&self, server_id: &str) -> io::Result<StreamHandle> {
        let deadline = tokio::time::Instant::now() + TUNNEL_WAIT;
        loop {
            let arrived = self.arrived.notified();
            let control = self.lock().sessions.get(server_id).map(|session| session.control.clone());
            if let Some(mut control) = control {
                return control.open_stream().await.map_err(|error| io::Error::other(format!("{error:?}")));
            }
            if tokio::time::timeout_at(deadline, arrived).await.is_err() {
                return Err(io::Error::new(io::ErrorKind::NotConnected, "the game host has no tunnel open"));
            }
        }
    }

    /// Accepts tunnels on `listener` until the task is aborted; `acceptor` is read for each connection, so
    /// a new certificate applies without closing the port.
    pub async fn serve(self, listener: TcpListener, acceptor: Arc<Mutex<TlsAcceptor>>) {
        loop {
            let (stream, peer) = match listener.accept().await {
                Ok(accepted) => accepted,
                // Out of file descriptors and the like: wait instead of spinning.
                Err(_) => {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    continue;
                }
            };
            let acceptor = acceptor.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            let hub = self.clone();
            tokio::spawn(async move {
                if let Err(error) = hub.accept(stream, acceptor).await {
                    log(&format!("bridge: tunnel from {peer} refused: {error}"));
                }
            });
        }
    }

    async fn accept(&self, stream: TcpStream, acceptor: TlsAcceptor) -> io::Result<()> {
        stream.set_nodelay(true)?;
        let (mut tls, server_id) = tokio::time::timeout(HANDSHAKE_TIMEOUT, async {
            let mut tls = acceptor.accept(stream).await?;
            let length = usize::from(tls.read_u8().await?);
            if length == 0 || length > MAX_SERVER_ID {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "bad server id"));
            }
            let mut id = vec![0; length];
            tls.read_exact(&mut id).await?;
            let id = String::from_utf8(id).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad server id"))?;
            Ok((tls, id))
        })
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
        let presented = tls.get_ref().1.peer_certificates().and_then(|chain| chain.first()).map(|der| sha256_hex(der));
        if presented.is_none() || self.lock().allowed.get(&server_id) != presented.as_ref() {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("not the host of server {server_id}")));
        }
        tls.write_all(&[ACCEPTED]).await?;
        tls.flush().await?;
        let mut session = Session::new_server(tls, Config::default());
        let control = session.control();
        let (serial, finished) = {
            let mut state = self.lock();
            state.serial += 1;
            let serial = state.serial;
            let hub = self.clone();
            let id = server_id.clone();
            // The driver moves the session's frames; streams the host opens are not part of the protocol.
            let driver = tokio::spawn(async move {
                while let Some(Ok(stream)) = session.next().await {
                    drop(stream);
                }
                hub.forget(&id, serial);
            });
            let replaced =
                state.sessions.insert(server_id.clone(), Tunnel { serial, control, driver: driver.abort_handle() });
            if let Some(old) = replaced {
                old.driver.abort();
            }
            (serial, driver)
        };
        self.arrived.notify_waiters();
        log(&format!("bridge: tunnel {serial} up for server {server_id}"));
        let _ = finished.await;
        Ok(())
    }

    fn forget(&self, server_id: &str, serial: u64) {
        let mut state = self.lock();
        if state.sessions.get(server_id).is_some_and(|session| session.serial == serial) {
            state.sessions.remove(server_id);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
