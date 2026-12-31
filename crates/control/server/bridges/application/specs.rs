//! The sets machines receive: what each bridge machine relays, and which bridges each game machine keeps
//! links to.

use demand_protocol::bridge_server_name;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeWaiting, LoopbackUpstream, TunnelSet, TunnelSpec,
    TunnelUpstream, bridge_spec,
};
use voltrs::Result;

use super::BridgeService;
use super::knock::Standing;
use crate::app::now_ms;
use crate::bridges::domain::{Bridge, BridgeTransport, StartTimes, bridge_state};
use crate::games::domain::{Edition, EditionKind};
use crate::lifecycle::Lifecycle;
use crate::moves::Moves;
use crate::servers::application::java_properties;
use crate::servers::domain::Server;

impl BridgeService {
    /// Every bridge machine `machine_id` serves, with its servers' current state and upstream.
    pub(super) async fn bridge_set(&self, machine_id: &str) -> Result<BridgeSet> {
        let mut set = BridgeSet::default();
        for bridge in self.bridges.on_machine(machine_id).await? {
            let Some(server) = self.servers()?.find(&bridge.server_id).await? else { continue };
            let spec = self.spec(&bridge, &server).await?;
            for port in self.carried(&bridge, &server).await? {
                set.bridges.push(extra_spec(&spec, port));
            }
            set.bridges.push(spec);
        }
        let tunnelled = set.bridges.iter().any(|spec| matches!(spec.upstream, Some(bridge_spec::Upstream::Tunnel(_))));
        if tunnelled {
            let identity = self.machines()?.authority().await?.bridge_identity(machine_id)?;
            set.tunnel_port = u32::from(self.tunnel_port);
            set.tunnel_certificate_pem = identity.certificate_pem;
            set.tunnel_key_pem = identity.key_pem;
        }
        Ok(set)
    }

    async fn spec(&self, bridge: &Bridge, server: &Server) -> Result<BridgeSpec> {
        let machines = self.machines()?;
        let run = self.servers()?.run(server, &machines).await?;
        let upstream = match server.machine_id.as_deref() {
            None => None,
            // The same machine needs no link: the bridge reaches the game on loopback.
            Some(host) if host == bridge.machine_id => Some(bridge_spec::Upstream::Loopback(LoopbackUpstream {
                port: u32::from(server.port),
                proxy_protocol: bridge.proxy_protocol,
                inside: bridge.entrance,
            })),
            Some(host) => machines.get(host).await?.map(|machine| {
                bridge_spec::Upstream::Tunnel(TunnelUpstream { host_certificate_sha256: machine.certificate_sha256 })
            }),
        };
        let transport = match bridge.transport {
            BridgeTransport::Tcp => demand_protocol::v1::BridgeTransport::Tcp,
            BridgeTransport::Udp => demand_protocol::v1::BridgeTransport::Udp,
            BridgeTransport::TcpUdp => demand_protocol::v1::BridgeTransport::TcpUdp,
        };
        let saving = self.standing(server, bridge).await? == Standing::Saving;
        let times = self.start_times(server, bridge).await?;
        let state = match bridge_state(run.as_ref()) {
            // It is about to stop; whoever comes now waits for the next start.
            BridgeState::Running if self.about_to_stop(&server.id) => BridgeState::Sleeping,
            state => state,
        };
        let moves = &self.app()?.state::<Moves>().service;
        let moving = moves.progress(&server.id);
        Ok(BridgeSpec {
            server_id: server.id.clone(),
            listen_port: u32::from(bridge.port),
            transport: transport.into(),
            upstream,
            state: state.into(),
            game: self.game(server).await?.into(),
            starting_minutes: times.minutes_left(),
            start_elapsed_seconds: times.elapsed,
            start_seconds: times.expected,
            name: server.name.clone(),
            language: bridge.language.code().into(),
            saving,
            start_queued: self.knocks.waits(&server.id, now_ms()),
            no_wake: !bridge.wakes || moves.waits_for_owner(server).await?,
            waiting: waiting(&server.egg_name).into(),
            // While it still runs, too: its players are on their way here.
            keeps_players: self.comes_back(&server.id)?,
            island: bridge.waiting_room.island as u32,
            waiting_title: bridge.waiting_room.title.clone(),
            waiting_hint: bridge.waiting_room.hint.clone(),
            wake_list: self.wake_list(server, bridge).await?,
            moving_percent: moving.map(|progress| progress.percent().unwrap_or_default()),
        })
    }

    /// How long the start in flight runs and how long it takes: a whole wake for a server that is being placed
    /// or must be, else what the server's last start took.
    async fn start_times(&self, server: &Server, bridge: &Bridge) -> Result<StartTimes> {
        let machines = self.machines()?;
        let needs_placement = self.servers()?.needs_placement(server, &machines).await?;
        let ondemand = &self.app()?.state::<Lifecycle>().ondemand;
        if let Some((elapsed, expected)) = ondemand.wake_times(&server.id, needs_placement) {
            return Ok(StartTimes::of_wake(elapsed, expected));
        }
        Ok(match self.clock.elapsed(&server.id, now_ms()) {
            // An install downloads the game: the last start says nothing about it.
            Some((elapsed, true)) => StartTimes { elapsed, expected: 0 },
            Some((elapsed, false)) => StartTimes { elapsed, expected: bridge.start_seconds },
            None => StartTimes { elapsed: 0, expected: bridge.start_seconds },
        })
    }

    /// Minecraft Java servers get the bridge's own status and disconnect answers.
    pub(super) async fn game(&self, server: &Server) -> Result<BridgeGame> {
        let egg = self.games()?.catalog.egg(&server.egg_id).await?;
        let java = egg.as_ref().is_some_and(|egg| java_properties(egg).is_some());
        Ok(if java { BridgeGame::MinecraftJava } else { BridgeGame::Generic })
    }

    /// The servers on game machine `host_id` whose bridge runs on another machine; the agent keeps links
    /// to each such bridge, shared by its servers there.
    pub(super) async fn tunnel_set(&self, host_id: &str) -> Result<TunnelSet> {
        let mut set = TunnelSet::default();
        for bridge in self.bridges.all().await?.into_iter().filter(|bridge| bridge.machine_id != host_id) {
            let Some(server) = self.servers()?.find(&bridge.server_id).await? else { continue };
            if server.machine_id.as_deref() != Some(host_id) {
                continue;
            }
            let Some(host) = self.bridge_host(&bridge).await? else {
                // Steam only waits for the first one.
                if bridge.extra.is_none() {
                    set.without_address.push(server.id);
                }
                continue;
            };
            let tunnel = TunnelSpec {
                server_id: server.id.clone(),
                bridge_address: join_host_port(&host, self.tunnel_port),
                bridge_name: bridge_server_name(&bridge.machine_id),
                local_port: u32::from(server.port),
                links: u32::from(bridge.links),
                proxy_protocol: bridge.proxy_protocol,
                extra: bridge.extra.is_some(),
            };
            for port in self.carried(&bridge, &server).await? {
                let server_id = extra_id(&tunnel.server_id, port);
                let local_port = u32::from(port);
                set.tunnels.push(TunnelSpec { server_id, local_port, proxy_protocol: false, ..tunnel.clone() });
            }
            set.tunnels.push(tunnel);
        }
        Ok(set)
    }

    /// The host players, and game machines, reach the bridge at: the owner's name for it, else the address the
    /// bridge machine connects from. `None` while it is unknown.
    pub(super) async fn bridge_host(&self, bridge: &Bridge) -> Result<Option<String>> {
        if let Some(host) = &bridge.public_host {
            return Ok(Some(host.clone()));
        }
        if bridge.entrance {
            return self.entrance_host(&bridge.machine_id).await;
        }
        Ok(self.machines()?.address(&bridge.machine_id).map(|address| address.to_string()))
    }
}

/// Where players wait while the server starts. Clients of Forge and its kin may refuse a world without their
/// mods, so they wait without one; so do those of programs Demand does not know.
pub(super) fn waiting(egg_name: &str) -> BridgeWaiting {
    let edition = Edition::of(egg_name);
    match edition.map(|edition| (edition.kind, edition.software)) {
        Some((EditionKind::Vanilla | EditionKind::Plugins, _) | (_, Some("fabric" | "quilt"))) => BridgeWaiting::Room,
        _ => BridgeWaiting::Login,
    }
}

/// The name agents know another port of the game by; the same id with a port never starts the server.
fn extra_id(server_id: &str, port: u16) -> String {
    format!("{server_id}:{port}")
}

/// What the bridge does on another port of the server it relays with `main`.
fn extra_spec(main: &BridgeSpec, port: u16) -> BridgeSpec {
    let upstream = match &main.upstream {
        Some(bridge_spec::Upstream::Loopback(here)) => Some(bridge_spec::Upstream::Loopback(LoopbackUpstream {
            port: u32::from(port),
            proxy_protocol: false,
            ..*here
        })),
        elsewhere => elsewhere.clone(),
    };
    BridgeSpec {
        server_id: extra_id(&main.server_id, port),
        listen_port: u32::from(port),
        transport: demand_protocol::v1::BridgeTransport::TcpUdp.into(),
        upstream,
        game: BridgeGame::Generic.into(),
        no_wake: true,
        ..main.clone()
    }
}

/// `host:port`, with brackets around an IPv6 address.
fn join_host_port(host: &str, port: u16) -> String {
    if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_players_without_forge_like_mods_wait_in_the_world() {
        for name in ["Vanilla Minecraft", "Paper", "Fabric"] {
            assert_eq!(waiting(name), BridgeWaiting::Room, "{name}");
        }
        for name in ["NeoForge", "Forge Minecraft", "Modrinth Generic", "FTB Modpack"] {
            assert_eq!(waiting(name), BridgeWaiting::Login, "{name}");
        }
    }
}
