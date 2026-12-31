//! A bridge and a game machine in one process: the gateway authority, fake games, and the sets control
//! would send.

use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use demand_agent::bridge::Bridges;
use demand_agent::bridge::link::{Credentials, Links, sha256_hex};
use demand_agent::bridge::proxy::ProxiedPorts;
use demand_protocol::bridge_server_name;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTransport, TunnelSet, TunnelSpec, TunnelUpstream, bridge_spec,
};
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
};
use tokio::net::{TcpListener, UdpSocket};

pub const BRIDGE_ID: &str = "bridge-1";

/// A port no other test here gets. Below the ephemeral range (32768 and up on Linux), because the kernel
/// could hand an ephemeral one to another test's connection before the bridge binds it.
pub fn free_port() -> u16 {
    static NEXT: AtomicU16 = AtomicU16::new(20_000);
    loop {
        let port = NEXT.fetch_add(1, Ordering::Relaxed);
        if std::net::TcpListener::bind(("0.0.0.0", port)).is_ok()
            && std::net::UdpSocket::bind(("0.0.0.0", port)).is_ok()
        {
            return port;
        }
    }
}

/// Stands in for Docker: every server's container is this machine itself.
pub fn no_containers() -> demand_agent::bridge::Games {
    std::sync::Arc::new(|_| Box::pin(async { Ok(std::net::Ipv4Addr::LOCALHOST.into()) }))
}

/// A TCP echo server on a free local port, standing in for the game.
pub async fn echo_game() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (mut reader, mut writer) = stream.split();
                let _ = tokio::io::copy(&mut reader, &mut writer).await;
            });
        }
    });
    port
}

/// A UDP echo server on a free local port.
pub async fn udp_echo_game() -> u16 {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port();
    tokio::spawn(async move {
        let mut buffer = vec![0; 2048];
        while let Ok((length, from)) = socket.recv_from(&mut buffer).await {
            let _ = socket.send_to(&buffer[..length], from).await;
        }
    });
    port
}

/// Polls `condition` for up to ten seconds.
pub async fn eventually(mut condition: impl FnMut() -> bool) -> bool {
    for _ in 0..200 {
        if condition() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    condition()
}

/// The gateway authority and certificates signed by it, as control issues them.
pub struct Pki {
    pub ca_pem: String,
    issuer: Issuer<'static, KeyPair>,
}

impl Pki {
    pub fn new() -> Self {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.distinguished_name.push(DnType::CommonName, "test authority");
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign];
        let ca_pem = params.self_signed(&key).unwrap().pem();
        Self { ca_pem, issuer: Issuer::new(params, key) }
    }

    /// Certificate PEM, key PEM and the certificate's SHA-256.
    pub fn issue(&self, names: Vec<String>, usage: ExtendedKeyUsagePurpose) -> (String, String, String) {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(names).unwrap();
        params.extended_key_usages = vec![usage];
        let certificate = params.signed_by(&key, &self.issuer).unwrap();
        (certificate.pem(), key.serialize_pem(), sha256_hex(certificate.der()))
    }
}

/// One bridged server: its public port on the bridge and its game on the game machine.
#[derive(Clone)]
pub struct Bridged {
    pub server_id: &'static str,
    pub listen_port: u16,
    pub game_port: u16,
    pub transport: BridgeTransport,
    pub proxy_protocol: bool,
}

impl Bridged {
    pub fn tcp(server_id: &'static str, game_port: u16) -> Self {
        let transport = BridgeTransport::Tcp;
        Self { server_id, listen_port: free_port(), game_port, transport, proxy_protocol: false }
    }
}

/// A bridge machine and a game machine joined by links.
pub struct Pair {
    pub bridges: Bridges,
    /// Held so the game machine keeps its links open.
    pub links: Links,
    pub host_sha256: String,
    bridge_set: BridgeSet,
}

impl Pair {
    /// Applies both sets for `servers`, with `links` links, and waits until one is up.
    pub async fn start(servers: &[Bridged], links: u32) -> Self {
        let pki = Pki::new();
        let name = bridge_server_name(BRIDGE_ID);
        let (bridge_pem, bridge_key, _) = pki.issue(vec![name.clone()], ExtendedKeyUsagePurpose::ServerAuth);
        let (host_pem, host_key, host_sha256) = pki.issue(Vec::new(), ExtendedKeyUsagePurpose::ClientAuth);
        let link_port = free_port();
        let upstream = bridge_spec::Upstream::Tunnel(TunnelUpstream { host_certificate_sha256: host_sha256.clone() });
        let bridge_set = BridgeSet {
            bridges: servers
                .iter()
                .map(|server| BridgeSpec {
                    server_id: server.server_id.into(),
                    listen_port: u32::from(server.listen_port),
                    transport: server.transport.into(),
                    upstream: Some(upstream.clone()),
                    state: BridgeState::Running.into(),
                    game: BridgeGame::Generic.into(),
                    ..Default::default()
                })
                .collect(),
            tunnel_port: u32::from(link_port),
            tunnel_certificate_pem: bridge_pem,
            tunnel_key_pem: bridge_key,
        };
        let (bridges, _wakes) = Bridges::new(pki.ca_pem.clone(), ProxiedPorts::default(), None, no_containers());
        bridges.apply(bridge_set.clone()).await;
        let credentials = Credentials { ca_pem: pki.ca_pem.clone(), certificate_pem: host_pem, key_pem: host_key };
        let links_kept = Links::new(credentials, ProxiedPorts::default());
        links_kept.apply(TunnelSet {
            tunnels: servers
                .iter()
                .map(|server| TunnelSpec {
                    server_id: server.server_id.into(),
                    bridge_address: format!("127.0.0.1:{link_port}"),
                    bridge_name: name.clone(),
                    local_port: u32::from(server.game_port),
                    links,
                    proxy_protocol: server.proxy_protocol,
                    extra: false,
                })
                .collect(),
            ..TunnelSet::default()
        });
        let pair = Self { bridges, links: links_kept, host_sha256, bridge_set };
        assert!(pair.wait_for_links(links).await, "the links did not come up");
        pair
    }

    /// Waits until `count` links are up.
    pub async fn wait_for_links(&self, count: u32) -> bool {
        eventually(|| self.bridges.traffic().is_some_and(|traffic| traffic.links == count)).await
    }

    /// Stops serving every bridge, which closes the link port and the links, then serves them again.
    pub async fn restart_bridge(&self) {
        self.bridges.apply(BridgeSet::default()).await;
        assert!(eventually(|| !self.bridges.hub().connected(&self.host_sha256)).await, "the links stayed up");
        self.bridges.apply(self.bridge_set.clone()).await;
    }
}
