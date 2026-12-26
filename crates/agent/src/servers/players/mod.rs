//! Counting players on online servers, so the control plane can stop a server nobody plays on.
//!
//! Only eggs with a known query method are polled. A server whose query fails sends no count: the control
//! plane then treats it as unknown and never stops the server for being empty.

mod a2s;
mod ark;
mod bedrock;
mod console;
mod games;
mod mumble;
mod palworld;
mod probe;
mod quake;
mod rcon;
mod satisfactory;
mod slp;
mod teamspeak;
mod web;

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use demand_agent::bridge::Games;
use demand_protocol::v1::{
    AskTeamspeak, PlayerCount, PlayerQuery, ServerPhase, TeamspeakAnswers, agent_message, file_reply,
};

pub use console::Question;
pub use probe::{Probe, queries};

use super::Supervisor;
use crate::session::log;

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
        let port = *probe.ports.first().context("no query port")?;
        let secret = self.secret(id, probe.secret.as_deref()).await?;
        let password = || secret.as_deref().context("the server has no password for its query");
        match probe.query {
            PlayerQuery::MinecraftSlp => {
                slp::query(self.within(id, port).await?, self.inner.proxied.contains(port)).await
            }
            PlayerQuery::BedrockPing => bedrock::query(self.within(id, port).await?).await,
            PlayerQuery::A2s => {
                let mut failure = None;
                for port in &probe.ports {
                    match a2s::query(self.within(id, *port).await?).await {
                        Ok(count) => return Ok(count),
                        Err(error) => failure = Some(error.context(format!("query port {port}"))),
                    }
                }
                Err(failure.context("no query port")?)
            }
            PlayerQuery::Palworld => palworld::query(self.within(id, port).await?, password()?).await,
            PlayerQuery::Satisfactory => satisfactory::query(self.within(id, port).await?, secret.as_deref()).await,
            PlayerQuery::ArkAscended => ark::query(self.within(id, port).await?, password()?).await,
            PlayerQuery::Teamspeak => teamspeak::query(self.within(id, port).await?, password()?).await,
            PlayerQuery::Mumble => mumble::query(self.within(id, port).await?).await,
            PlayerQuery::Quake => quake::query(self.within(id, port).await?).await,
            query @ (PlayerQuery::FactorioConsole
            | PlayerQuery::TerrariaConsole
            | PlayerQuery::TshockConsole
            | PlayerQuery::DontStarveConsole) => self.ask_console(id, query).await,
            PlayerQuery::Unspecified => bail!("no player query"),
        }
    }

    /// The password or token of the query, read from the container so that it is kept nowhere else.
    async fn secret(&self, id: &str, name: Option<&str>) -> Result<Option<String>> {
        let Some(name) = name else { return Ok(None) };
        let runtime = self.inner.runtime.as_ref().context("no container runtime")?;
        Ok(runtime.variable(id, name).await?.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty()))
    }

    /// Runs ServerQuery commands on a TeamSpeak server.
    pub(super) async fn ask_teamspeak(&self, id: &str, ask: AskTeamspeak) -> file_reply::Result {
        let answers = async {
            let port = u16::try_from(ask.port).context("no such port")?;
            let password = self.secret(id, Some(&ask.secret)).await?;
            let password = password.context("the server has no password for ServerQuery")?;
            teamspeak::run(self.within(id, port).await?, &password, ask.voice_port, &ask.commands).await
        };
        match answers.await {
            Ok(answers) => file_reply::Result::Teamspeak(TeamspeakAnswers { answers }),
            Err(error) => file_reply::Result::Error(format!("{error:#}")),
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
