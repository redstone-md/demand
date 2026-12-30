//! The bridge's end of links: game machines dial in over mutual TLS and keep a few links open; every player
//! connection or UDP flow becomes a yamux stream on the least-loaded link of its game machine.

use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use demand_protocol::v1::BridgeTraffic;
use futures_util::StreamExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, Semaphore};
use tokio::task::AbortHandle;
use tokio_rustls::TlsAcceptor;
use tokio_yamux::{Control, Session, StreamHandle};

use super::metered::{Metered, Traffic};
use super::tls::sha256_hex;
use super::wire::{self, ACCEPTED, HELLO, Opening};
use super::{MAX_LINKS, drain, exit, session_config};
use crate::log;

/// How long a player waits for a link to come up, such as right after the game machine's agent started.
const LINK_WAIT: Duration = Duration::from_secs(10);
/// A game machine must finish TLS and its hello within this.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// The game machine answers a stream's opening once it reached the game.
const OPEN_TIMEOUT: Duration = Duration::from_secs(10);

/// A stream to the game, counted in the link's load and the bridge's traffic.
pub type LinkStream = Metered<StreamHandle>;

/// One link from a game machine.
struct Link {
    serial: u64,
    control: Control,
    driver: AbortHandle,
    /// Streams open on this link, for choosing the least-loaded one and for draining.
    streams: Arc<AtomicUsize>,
}

#[derive(Default)]
struct State {
    /// The servers each game machine may serve here, by the SHA-256 of its certificate.
    allowed: HashMap<String, HashSet<String>>,
    /// Links up, by the SHA-256 of the game machine's certificate.
    links: HashMap<String, Vec<Link>>,
    serial: u64,
}

/// Links by game machine. Cloned handles share it.
#[derive(Clone, Default)]
pub struct LinkHub {
    state: Arc<Mutex<State>>,
    arrived: Arc<Notify>,
    traffic: Arc<Traffic>,
}

impl LinkHub {
    /// Sets which game machine may serve which servers. Links of machines no longer allowed are drained:
    /// they take no new streams and close once their streams end.
    pub fn allow(&self, allowed: HashMap<String, HashSet<String>>) {
        let mut state = self.lock();
        let gone: Vec<String> = state.links.keys().filter(|sha| !allowed.contains_key(*sha)).cloned().collect();
        for sha in gone {
            for link in state.links.remove(&sha).unwrap_or_default() {
                drain(link.streams, link.driver);
            }
        }
        state.allowed = allowed;
    }

    /// Whether the game machine with this certificate has a link up.
    pub fn connected(&self, host_sha256: &str) -> bool {
        self.lock().links.get(host_sha256).is_some_and(|links| !links.is_empty())
    }

    /// Links up, streams open and bytes carried, for the heartbeat.
    pub fn traffic(&self) -> BridgeTraffic {
        let links = self.lock().links.values().map(Vec::len).sum::<usize>();
        BridgeTraffic {
            links: u32::try_from(links).unwrap_or(u32::MAX),
            streams: u32::try_from(self.traffic.streams.load(Ordering::Relaxed)).unwrap_or(u32::MAX),
            bytes_sent: self.traffic.sent.load(Ordering::Relaxed),
            bytes_received: self.traffic.received.load(Ordering::Relaxed),
        }
    }

    /// Opens a stream for `opening` to the game machine with this certificate, on its least-loaded link,
    /// waiting a little for a machine that is about to dial in.
    pub async fn open(&self, host_sha256: &str, opening: &Opening) -> io::Result<LinkStream> {
        let deadline = tokio::time::Instant::now() + LINK_WAIT;
        loop {
            let arrived = self.arrived.notified();
            let candidates = self.candidates(host_sha256, &opening.server_id)?;
            let mut failure = None;
            for (mut control, on_link) in candidates {
                let stream = match control.open_stream().await {
                    Ok(stream) => stream,
                    Err(error) => {
                        failure = Some(io::Error::other(format!("{error:?}")));
                        continue;
                    }
                };
                let mut stream = Metered::new(stream, self.traffic.clone(), on_link);
                match tokio::time::timeout(OPEN_TIMEOUT, wire::open(&mut stream, &opening.encode())).await {
                    Ok(Ok(())) => return Ok(stream),
                    // The game machine answered: the game is not there, and another link would say the same.
                    Ok(Err(error)) if error.kind() == io::ErrorKind::ConnectionRefused => return Err(error),
                    // A link that is draining or dying: try the next one.
                    Ok(Err(error)) => failure = Some(error),
                    Err(_) => failure = Some(io::Error::from(io::ErrorKind::TimedOut)),
                }
            }
            if let Some(error) = failure {
                return Err(error);
            }
            if tokio::time::timeout_at(deadline, arrived).await.is_err() {
                return Err(io::Error::new(io::ErrorKind::NotConnected, "the game machine has no link up"));
            }
        }
    }

    /// Whether the game machine with this certificate serves the server here.
    pub(super) fn serves(&self, host_sha256: &str, server_id: &str) -> bool {
        self.lock().allowed.get(host_sha256).is_some_and(|servers| servers.contains(server_id))
    }

    /// The machine's links, least loaded first; an error if it may not serve the server.
    fn candidates(&self, host_sha256: &str, server_id: &str) -> io::Result<Vec<(Control, Arc<AtomicUsize>)>> {
        let state = self.lock();
        if !state.allowed.get(host_sha256).is_some_and(|servers| servers.contains(server_id)) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "no game machine serves this server here"));
        }
        let mut links: Vec<_> = state.links.get(host_sha256).map(Vec::as_slice).unwrap_or_default().iter().collect();
        links.sort_by_key(|link| link.streams.load(Ordering::Relaxed));
        Ok(links.into_iter().map(|link| (link.control.clone(), link.streams.clone())).collect())
    }

    /// Accepts links on `listener` until the task is aborted; `acceptor` is read for each connection, so a
    /// new certificate applies without closing the port.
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
                    log(&format!("bridge: link from {peer} refused: {error}"));
                }
            });
        }
    }

    async fn accept(&self, stream: TcpStream, acceptor: TlsAcceptor) -> io::Result<()> {
        stream.set_nodelay(true)?;
        let mut tls = tokio::time::timeout(HANDSHAKE_TIMEOUT, async {
            let mut tls = acceptor.accept(stream).await?;
            let mut hello = [0; HELLO.len()];
            tls.read_exact(&mut hello).await?;
            if &hello != HELLO {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "not a Demand link"));
            }
            Ok(tls)
        })
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
        let presented = tls.get_ref().1.peer_certificates().and_then(|chain| chain.first()).map(|der| sha256_hex(der));
        let Some(sha) = presented.filter(|sha| self.lock().allowed.contains_key(sha)) else {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the machine hosts no server bridged here"));
        };
        tls.write_all(&[ACCEPTED]).await?;
        tls.flush().await?;
        let mut session = Session::new_server(tls, session_config());
        let control = session.control();
        let (serial, finished) = {
            let mut state = self.lock();
            // The set may have changed while the answer was on its way.
            if !state.allowed.contains_key(&sha) {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the machine was removed meanwhile"));
            }
            state.serial += 1;
            let serial = state.serial;
            let (hub, id) = (self.clone(), sha.clone());
            let streams: Arc<AtomicUsize> = Arc::default();
            let (on_link, exits) = (streams.clone(), Arc::new(Semaphore::new(exit::PER_LINK)));
            // The driver moves the session's frames; a stream the game machine opens leads to Steam.
            let driver = tokio::spawn(async move {
                while let Some(Ok(stream)) = session.next().await {
                    let Ok(permit) = exits.clone().try_acquire_owned() else { continue };
                    let stream = Metered::new(stream, hub.traffic.clone(), on_link.clone());
                    let (hub, id) = (hub.clone(), id.clone());
                    tokio::spawn(async move {
                        exit::serve(stream, hub, id).await;
                        drop(permit);
                    });
                }
                hub.forget(&id, serial);
            });
            let links = state.links.entry(sha.clone()).or_default();
            links.push(Link { serial, control, driver: driver.abort_handle(), streams });
            // A machine reconnecting may still have half-open links here; the oldest go first.
            while links.len() > MAX_LINKS {
                let old = links.remove(0);
                drain(old.streams, old.driver);
            }
            (serial, driver)
        };
        self.arrived.notify_waiters();
        log(&format!("bridge: link {serial} up from machine {}", &sha[..12.min(sha.len())]));
        let _ = finished.await;
        Ok(())
    }

    fn forget(&self, sha: &str, serial: u64) {
        let mut state = self.lock();
        if let Some(links) = state.links.get_mut(sha) {
            links.retain(|link| link.serial != serial);
            if links.is_empty() {
                state.links.remove(sha);
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
