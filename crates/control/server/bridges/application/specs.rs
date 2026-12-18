//! The sets machines receive: what each bridge machine relays, and which bridges each game machine keeps
//! links to.

use demand_protocol::bridge_server_name;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, LoopbackUpstream, TunnelSet, TunnelSpec, TunnelUpstream, bridge_spec,
};
use voltrs::Result;

use super::BridgeService;
use crate::bridges::domain::{Bridge, BridgeTransport, bridge_state};
use crate::lifecycle::Lifecycle;
use crate::servers::application::java_properties;
use crate::servers::domain::Server;

impl BridgeService {
    /// Every bridge machine `machine_id` serves, with its servers' current state and upstream.
    pub(super) async fn bridge_set(&self, machine_id: &str) -> Result<BridgeSet> {
        let mut set = BridgeSet::default();
        for bridge in self.bridges.on_machine(machine_id).await? {
            let Some(server) = self.servers()?.find(&bridge.server_id).await? else { continue };
            set.bridges.push(self.spec(&bridge, &server).await?);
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
        Ok(BridgeSpec {
            server_id: server.id.clone(),
            listen_port: u32::from(bridge.port),
            transport: transport.into(),
            upstream,
            state: bridge_state(run.as_ref()).into(),
            game: self.game(server).await?.into(),
            starting_minutes: self.starting_minutes(server).await?,
        })
    }

    /// Minutes a start takes when it is a whole wake: the rest of one in flight, or for a server that must be
    /// placed first, what its last wake took. 0 for a plain start, which takes about a minute.
    async fn starting_minutes(&self, server: &Server) -> Result<u32> {
        let machines = self.machines()?;
        let needs_placement = self.servers()?.needs_placement(server, &machines).await?;
        let ondemand = &self.app()?.state::<Lifecycle>().ondemand;
        Ok(ondemand.minutes_left(&server.id, needs_placement).unwrap_or_default())
    }

    /// Minecraft Java servers get the bridge's own status and disconnect answers.
    async fn game(&self, server: &Server) -> Result<BridgeGame> {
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
            let Some(host) = self.bridge_host(&bridge)? else { continue };
            set.tunnels.push(TunnelSpec {
                server_id: server.id,
                bridge_address: join_host_port(&host, self.tunnel_port),
                bridge_name: bridge_server_name(&bridge.machine_id),
                local_port: u32::from(server.port),
                links: u32::from(bridge.links),
                proxy_protocol: bridge.proxy_protocol,
            });
        }
        Ok(set)
    }

    /// The host players, and game machines, reach the bridge at: the owner's name for it, else the address the
    /// bridge machine connects from. `None` while it is unknown.
    pub(super) fn bridge_host(&self, bridge: &Bridge) -> Result<Option<String>> {
        if let Some(host) = &bridge.public_host {
            return Ok(Some(host.clone()));
        }
        Ok(self.machines()?.address(&bridge.machine_id).map(|address| address.to_string()))
    }
}

/// `host:port`, with brackets around an IPv6 address.
fn join_host_port(host: &str, port: u16) -> String {
    if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}
