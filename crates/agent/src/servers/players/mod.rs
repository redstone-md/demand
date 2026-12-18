//! Counting players on online servers, so the control plane can stop a server nobody plays on.
//!
//! Only eggs with a known query method are polled. Others send no counts: the control plane then treats
//! the count as unknown and never stops them for being empty.

mod slp;

use std::time::Duration;

use demand_protocol::v1::{PlayerQuery, ServerPhase, ServerSpec, agent_message};

use super::Supervisor;
use crate::session::log;

/// Matches the architecture's budget of one player query every 30 to 60 seconds.
const EVERY: Duration = Duration::from_secs(30);
/// The first query waits a little after start, while plugins finish loading.
const FIRST: Duration = Duration::from_secs(5);

/// How to count a server's players; kept on its container so an adopted server is polled the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    MinecraftSlp { port: u16 },
}

impl Probe {
    pub fn of(spec: &ServerSpec) -> Option<Self> {
        let port = u16::try_from(spec.port).ok()?;
        match spec.players() {
            PlayerQuery::MinecraftSlp => Some(Self::MinecraftSlp { port }),
            PlayerQuery::Unspecified => None,
        }
    }

    /// The label value written on the container.
    pub fn label(self) -> String {
        match self {
            Self::MinecraftSlp { port } => format!("minecraft-slp:{port}"),
        }
    }

    pub fn parse(label: &str) -> Option<Self> {
        let (kind, port) = label.split_once(':')?;
        let port = port.parse().ok()?;
        (kind == "minecraft-slp").then_some(Self::MinecraftSlp { port })
    }
}

impl Supervisor {
    /// Polls the server's players while it is online; the caller aborts it when the server's process exits.
    pub(super) async fn poll_players(self, id: String, probe: Probe) {
        tokio::time::sleep(FIRST).await;
        let mut failing = false;
        loop {
            if self.phase(&id) == Some(ServerPhase::Online) {
                let Probe::MinecraftSlp { port } = probe;
                match slp::query(port, self.inner.proxied.contains(port)).await {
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
}
