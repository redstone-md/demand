//! The game host's end of reverse tunnels: for each server that a bridge cannot dial, the agent keeps a
//! TLS connection out to the bridge and connects every stream the bridge opens to the game's local port.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use demand_protocol::v1::{TunnelSet, TunnelSpec};
use futures_util::StreamExt;
use rustls_pki_types::ServerName;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::JoinHandle;
use tokio_yamux::{Config, Session, StreamHandle};

use super::hub::ACCEPTED;
use super::tls::{Credentials, connector};
use crate::log;

const FIRST_RETRY: Duration = Duration::from_secs(1);
const LAST_RETRY: Duration = Duration::from_secs(30);
const DIAL_TIMEOUT: Duration = Duration::from_secs(10);

/// The tunnels this machine keeps open, by server id.
pub struct Tunnels {
    credentials: Credentials,
    running: Mutex<HashMap<String, (TunnelSpec, JoinHandle<()>)>>,
}

impl Tunnels {
    pub fn new(credentials: Credentials) -> Self {
        Self { credentials, running: Mutex::default() }
    }

    /// Opens the tunnels in `set`, keeps those that did not change and closes the rest.
    pub fn apply(&self, set: TunnelSet) {
        let mut running = self.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let wanted: HashMap<String, TunnelSpec> =
            set.tunnels.into_iter().map(|spec| (spec.server_id.clone(), spec)).collect();
        running.retain(|id, (spec, task)| {
            let keep = wanted.get(id) == Some(spec);
            if !keep {
                task.abort();
            }
            keep
        });
        for (id, spec) in wanted {
            if running.contains_key(&id) {
                continue;
            }
            let task = tokio::spawn(keep_open(spec.clone(), self.credentials.clone()));
            running.insert(id, (spec, task));
        }
    }
}

/// Reconnects with backoff for as long as the tunnel is wanted.
async fn keep_open(spec: TunnelSpec, credentials: Credentials) {
    let mut retry = FIRST_RETRY;
    loop {
        let started = tokio::time::Instant::now();
        match serve(&spec, &credentials).await {
            Ok(()) => log(&format!("bridge: tunnel of server {} closed", spec.server_id)),
            Err(error) => log(&format!("bridge: tunnel of server {}: {error:#}", spec.server_id)),
        }
        if started.elapsed() > LAST_RETRY {
            retry = FIRST_RETRY;
        }
        tokio::time::sleep(retry).await;
        retry = (retry * 2).min(LAST_RETRY);
    }
}

/// One tunnel connection, until the bridge or the network ends it.
pub async fn serve(spec: &TunnelSpec, credentials: &Credentials) -> Result<()> {
    let connector = connector(credentials)?;
    let name = ServerName::try_from(spec.bridge_name.clone()).context("the bridge name is not a DNS name")?;
    let port = u16::try_from(spec.local_port).context("the game port is out of range")?;
    let id = spec.server_id.as_bytes();
    anyhow::ensure!(!id.is_empty() && id.len() <= 64, "the server id is not valid");
    let dialled = tokio::time::timeout(DIAL_TIMEOUT, async {
        let stream = TcpStream::connect(spec.bridge_address.as_str()).await?;
        stream.set_nodelay(true)?;
        let mut tls = connector.connect(name, stream).await?;
        tls.write_all(&[id.len() as u8]).await?;
        tls.write_all(id).await?;
        tls.flush().await?;
        let answer = tls.read_u8().await?;
        Ok::<_, std::io::Error>((tls, answer))
    })
    .await
    .context("the bridge did not answer in time")?;
    let (tls, answer) = dialled.with_context(|| format!("cannot reach the bridge at {}", spec.bridge_address))?;
    if answer != ACCEPTED {
        bail!("the bridge refused the tunnel");
    }
    log(&format!("bridge: tunnel of server {} open to {}", spec.server_id, spec.bridge_address));
    let mut session = Session::new_client(tls, Config::default());
    while let Some(stream) = session.next().await {
        tokio::spawn(relay(stream?, port));
    }
    Ok(())
}

/// Joins a player's stream to the game on this machine.
async fn relay(mut stream: StreamHandle, port: u16) {
    match TcpStream::connect(("127.0.0.1", port)).await {
        Ok(mut game) => {
            let _ = game.set_nodelay(true);
            let _ = tokio::io::copy_bidirectional(&mut stream, &mut game).await;
        }
        // The game is not listening yet or any more: closing the stream tells the bridge.
        Err(_) => {
            let _ = stream.shutdown().await;
        }
    }
}
