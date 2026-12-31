//! `demand-agent run`: keeps one session with the gateway open, reconnecting with backoff.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, bail};
use demand_agent::bridge::link::{Credentials, Links};
use demand_agent::bridge::proxy::ProxiedPorts;
use demand_agent::bridge::{Bridges, Games};
use demand_agent::names::Names;
use demand_agent::preemption::Preemption;
use demand_protocol::v1::gateway_client::GatewayClient;
use demand_protocol::v1::{
    AgentMessage, ControlMessage, Feature, Hello, Runtime, ServerUsages, WakeRequest, agent_message, control_message,
};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::Code;

use crate::facts::Probe;
use crate::servers::{Engine, Feeds, Supervisor, queries, usage};
use crate::state::StateDir;
use crate::tls::{self, Trust};

const FIRST_RETRY: Duration = Duration::from_secs(1);
const LAST_RETRY: Duration = Duration::from_secs(20);
/// A session that lasted this long resets the backoff.
const STABLE: Duration = Duration::from_secs(120);
const DEFAULT_HEARTBEAT: u32 = 30;
/// File uploads reach 8 MiB; tonic's default of 4 MiB would drop the session on one.
const MAX_MESSAGE: usize = 16 << 20;

const FEATURES: [Feature; 19] = [
    Feature::CrashReports,
    Feature::CrashSnapshots,
    Feature::DeleteRepository,
    Feature::RoomCheck,
    Feature::FileTrees,
    Feature::Packs,
    Feature::Copies,
    Feature::FrontDoor,
    Feature::SnapshotChecks,
    Feature::KeepsPlayers,
    Feature::JavaAgent,
    Feature::GatewayFiles,
    Feature::PackSources,
    Feature::Archives,
    Feature::Teamspeak,
    Feature::ServerUsage,
    Feature::WakeList,
    Feature::SteamExit,
    Feature::NameServer,
];

/// Bridges this machine serves, links it keeps to bridges, and its watch for being taken back; all outlive
/// gateway sessions.
struct Relays {
    bridges: Bridges,
    links: Arc<Links>,
    names: Names,
    /// Servers a player knocked on through a bridge here, for control to start.
    wakes: mpsc::UnboundedReceiver<String>,
    preemption: Preemption,
}

impl Relays {
    fn new(
        state: &StateDir,
        trust: &Trust,
        identity: &tls::ClientIdentity,
        proxied: &ProxiedPorts,
        games: Games,
    ) -> Self {
        let ca_pem = match trust {
            Trust::Authority(pem) => pem.clone(),
            Trust::Fingerprint(_) => String::new(),
        };
        let credentials = Credentials {
            ca_pem: ca_pem.clone(),
            certificate_pem: identity.certificate_pem.clone(),
            key_pem: identity.key_pem.clone(),
        };
        let (bridges, wakes) =
            Bridges::new(ca_pem, proxied.clone(), Some(state.path().join("bridge-statuses.json")), games);
        let links = Arc::new(Links::new(credentials, proxied.clone()));
        crate::servers::steam_door::lead_to(links.clone());
        Self { bridges, links, names: Names::new(), wakes, preemption: Preemption::default() }
    }
}

/// How one session ended.
enum Ended {
    /// The gateway or network dropped it; try again.
    Lost(String),
    /// The machine was removed; retrying cannot help.
    Revoked(String),
}

pub async fn run(state: &StateDir, data_dir: &std::path::Path, engine: Option<Engine>) -> Result<()> {
    let (enrolment, identity, trust) = state.load().await?;
    let mut probe = Probe::new(data_dir)?;
    let proxied = ProxiedPorts::default();
    let (supervisor, mut feeds) = Supervisor::new(data_dir, proxied.clone(), engine).await;
    let mut relays = Relays::new(state, &trust, &identity, &proxied, supervisor.games());
    let mut retry = FIRST_RETRY;
    log(&format!("machine {} ({}), gateway {}", enrolment.machine_name, enrolment.machine_id, enrolment.gateway));
    loop {
        let started = tokio::time::Instant::now();
        let ended = match tls::channel(&enrolment.gateway, trust.clone(), Some(&identity)).await {
            Ok(channel) => {
                let client = GatewayClient::new(channel).max_decoding_message_size(MAX_MESSAGE);
                crate::servers::reach_gateway(client.clone());
                session(client, &mut probe, &supervisor, &mut feeds, &mut relays).await
            }
            Err(error) => Ended::Lost(format!("{error:#}")),
        };
        match ended {
            Ended::Revoked(reason) => bail!("{reason}"),
            Ended::Lost(reason) => {
                if started.elapsed() >= STABLE {
                    retry = FIRST_RETRY;
                }
                log(&format!("disconnected: {reason}; retrying in {}s", retry.as_secs()));
                tokio::time::sleep(retry).await;
                retry = (retry * 2).min(LAST_RETRY);
            }
        }
    }
}

async fn session(
    mut client: GatewayClient<tonic::transport::Channel>,
    probe: &mut Probe,
    supervisor: &Supervisor,
    feeds: &mut Feeds,
    relays: &mut Relays,
) -> Ended {
    let (outbound, receiver) = mpsc::channel(16);
    let hello = Hello {
        agent_version: env!("CARGO_PKG_VERSION").to_owned(),
        facts: Some(probe.facts(supervisor.engine().map_or(Runtime::Unspecified, Engine::runtime))),
        watches_preemption: true,
        features: FEATURES.iter().map(|feature| i32::from(*feature)).collect(),
        player_queries: queries().map(i32::from).collect(),
    };
    let _ = outbound.send(AgentMessage { body: Some(agent_message::Body::Hello(hello)) }).await;
    let mut inbound = match client.connect(ReceiverStream::new(receiver)).await {
        Ok(response) => response.into_inner(),
        Err(status) => return ended(status),
    };
    let heartbeat = match inbound.message().await {
        Ok(Some(message)) => match message.body {
            Some(control_message::Body::Welcome(welcome)) => {
                log("connected");
                relays.preemption.watch(welcome.preemption_watch());
                welcome.heartbeat_seconds
            }
            _ => DEFAULT_HEARTBEAT,
        },
        Ok(None) => return Ended::Lost("the gateway closed the session".into()),
        Err(status) => return ended(status),
    };
    // Updates queued while disconnected are already in the crashes, statuses and lines sent here.
    while feeds.updates.try_recv().is_ok() {}
    let statuses = supervisor.statuses().into_iter().map(agent_message::Body::ServerStatus);
    let consoles = supervisor.consoles(&mut feeds.console).into_iter().map(agent_message::Body::ConsoleOutput);
    // Before the statuses: a server's crash explains the failure its status reports.
    let crashes = supervisor.crashes().into_iter().map(agent_message::Body::ServerCrash);
    for body in crashes.chain(statuses).chain(consoles) {
        let _ = outbound.send(AgentMessage { body: Some(body) }).await;
    }
    supervisor.report_asides();
    let mut notices = relays.preemption.notices();
    let mut ticker = tokio::time::interval(Duration::from_secs(u64::from(heartbeat.max(1))));
    let mut meter = tokio::time::interval(usage::EVERY);
    meter.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = ticker.tick() => {
                let mut beat = probe.heartbeat();
                beat.bridge_traffic = relays.bridges.traffic();
                let beat = AgentMessage { body: Some(agent_message::Body::Heartbeat(beat)) };
                if outbound.send(beat).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            _ = meter.tick() => {
                let servers = supervisor.usages();
                if servers.is_empty() {
                    continue;
                }
                let body = agent_message::Body::ServerUsages(ServerUsages { servers });
                if outbound.send(AgentMessage { body: Some(body) }).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            Some(body) = feeds.updates.recv() => {
                if outbound.send(AgentMessage { body: Some(body) }).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            Some(output) = feeds.console.recv() => {
                let body = agent_message::Body::ConsoleOutput(output);
                if outbound.send(AgentMessage { body: Some(body) }).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            Some(server_id) = relays.wakes.recv() => {
                let body = agent_message::Body::WakeRequest(WakeRequest { server_id });
                if outbound.send(AgentMessage { body: Some(body) }).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            notice = notices.next() => {
                let body = agent_message::Body::Preempted(notice);
                if outbound.send(AgentMessage { body: Some(body) }).await.is_err() {
                    return Ended::Lost("the session closed".into());
                }
            }
            message = inbound.message() => match message {
                Ok(Some(message)) => command(supervisor, relays, &client, message).await,
                Ok(None) => return Ended::Lost("the gateway closed the session".into()),
                Err(status) => return ended(status),
            },
        }
    }
}

/// Hands a gateway command to the supervisor, where each runs in its own task, so the session keeps
/// reading. Bridge sets are applied in place: they only open and close ports, and must apply in order.
async fn command(
    supervisor: &Supervisor,
    relays: &Relays,
    client: &GatewayClient<tonic::transport::Channel>,
    message: ControlMessage,
) {
    match message.body {
        Some(control_message::Body::StartServer(start)) => {
            if let Some(spec) = start.spec {
                supervisor.start(spec);
            }
        }
        Some(control_message::Body::StopServer(stop)) => supervisor.stop(stop.id, stop.kill),
        Some(control_message::Body::RemoveServer(remove)) => supervisor.remove(remove.id),
        Some(control_message::Body::ConsoleInput(input)) => supervisor.input(input.id, input.line),
        Some(control_message::Body::FileRequest(request)) => supervisor.file(request),
        Some(control_message::Body::BackupRequest(request)) => supervisor.backup(request),
        Some(control_message::Body::BackupToken(token)) => supervisor.backup_token(token),
        Some(control_message::Body::CopyCommand(copy)) => supervisor.copy(copy, client.clone()),
        Some(control_message::Body::ServerHomes(homes)) => supervisor.homes(homes),
        Some(control_message::Body::BridgeSet(set)) => relays.bridges.apply(set).await,
        Some(control_message::Body::TunnelSet(set)) => relays.links.apply(set),
        Some(control_message::Body::NameSet(set)) => relays.names.apply(set).await,
        Some(control_message::Body::Welcome(_)) | None => {}
    }
}

fn ended(status: tonic::Status) -> Ended {
    match status.code() {
        Code::PermissionDenied | Code::Unauthenticated => Ended::Revoked(status.message().to_owned()),
        _ => Ended::Lost(status.message().to_owned()),
    }
}

pub use demand_agent::log;
