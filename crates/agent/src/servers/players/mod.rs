//! Counting players on online servers, so the control plane can stop a server nobody plays on.
//!
//! Only eggs with a known query method are polled. A server whose query fails sends no count: the control
//! plane then treats it as unknown and never stops the server for being empty.

mod a2s;
mod bedrock;
mod probe;
mod slp;

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use demand_agent::bridge::Games;
use demand_protocol::v1::{PlayerCount, PlayerQuery, ServerPhase, agent_message};

pub use probe::Probe;

use super::Supervisor;
use crate::session::log;

/// What the control plane may ask this agent for.
pub const PLAYER_QUERIES: [PlayerQuery; 3] = [PlayerQuery::MinecraftSlp, PlayerQuery::BedrockPing, PlayerQuery::A2s];

/// Matches the architecture's budget of one player query every 30 to 60 seconds.
const EVERY: Duration = Duration::from_secs(30);
/// The first query waits a little after start, while plugins finish loading.
const FIRST: Duration = Duration::from_secs(5);

impl Supervisor {
    /// Polls the server's players while it is online; the caller aborts it when the server's process exits.
    pub(super) async fn poll_players(self, id: String, probe: Probe) {
        tokio::time::sleep(FIRST).await;
        let mut failing = false;
        loop {
            if self.phase(&id) == Some(ServerPhase::Online) {
                match self.count_players(&id, &probe).await {
                    Ok(mut count) => {
                        failing = false;
                        count.server_id.clone_from(&id);
                        let _ = self.inner.updates.send(agent_message::Body::PlayerCount(count));
                    }
                    // Logged once per outage; the control plane sees the count go stale.
                    Err(error) if !failing => {
                        failing = true;
                        log(&format!("server {id}: cannot count players: {error:#}"));
                    }
                    Err(_) => {}
                }
            }
            tokio::time::sleep(EVERY).await;
        }
    }

    /// Queries go to the container's own address: the query port is often not published, a bridge may hold the
    /// game's own, and on the machine's address a wrong port could belong to another, empty server.
    async fn count_players(&self, id: &str, probe: &Probe) -> Result<PlayerCount> {
        match probe {
            Probe::MinecraftSlp { port } => {
                slp::query(self.within(id, *port).await?, self.inner.proxied.contains(*port)).await
            }
            Probe::BedrockPing { port } => bedrock::query(self.within(id, *port).await?).await,
            Probe::A2s { ports } => {
                let mut failure = None;
                for port in ports {
                    match a2s::query(self.within(id, *port).await?).await {
                        Ok(count) => return Ok(count),
                        Err(error) => failure = Some(error.context(format!("query port {port}"))),
                    }
                }
                Err(failure.context("no query port")?)
            }
        }
    }

    /// For bridges on this machine: how to reach the container of a server.
    pub fn games(&self) -> Games {
        let me = self.clone();
        Arc::new(move |id| {
            let me = me.clone();
            Box::pin(async move {
                me.within(&id, 0).await.map(|game| game.ip()).map_err(|error| io::Error::other(format!("{error:#}")))
            })
        })
    }

    async fn within(&self, id: &str, port: u16) -> Result<SocketAddr> {
        let runtime = self.inner.runtime.as_ref().context("no container runtime")?;
        Ok(SocketAddr::new(runtime.address(id).await?, port))
    }
}
