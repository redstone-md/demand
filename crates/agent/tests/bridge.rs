//! Players reaching a game through a bridge: directly, and over a reverse tunnel the game host opened.

use std::time::Duration;

use demand_agent::bridge::Bridges;
use demand_agent::bridge::tunnel::{Credentials, Tunnels, sha256_hex};
use demand_protocol::bridge_server_name;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTransport, DirectUpstream, TunnelSet, TunnelSpec,
    TunnelUpstream, bridge_spec,
};
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// A TCP echo server on a free local port, standing in for the game.
async fn echo_game() -> u16 {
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

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn spec(port: u16, upstream: bridge_spec::Upstream, state: BridgeState) -> BridgeSpec {
    BridgeSpec {
        server_id: "server-1".into(),
        listen_port: u32::from(port),
        transport: BridgeTransport::Tcp.into(),
        upstream: Some(upstream),
        state: state.into(),
        game: BridgeGame::Generic.into(),
    }
}

async fn round_trip(port: u16) -> Vec<u8> {
    let mut player = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    player.write_all(b"ping").await.unwrap();
    let mut answer = [0; 4];
    tokio::time::timeout(Duration::from_secs(10), player.read_exact(&mut answer)).await.unwrap().unwrap();
    answer.to_vec()
}

#[tokio::test]
async fn a_sleeping_server_is_woken_by_a_connection_that_is_forwarded_once_it_runs() {
    let game = echo_game().await;
    let port = free_port();
    let direct = bridge_spec::Upstream::Direct(DirectUpstream { host: "127.0.0.1".into(), port: u32::from(game) });
    let (bridges, mut wakes) = Bridges::new(String::new());
    let sleeping = spec(port, direct.clone(), BridgeState::Sleeping);
    bridges.apply(BridgeSet { bridges: vec![sleeping], ..Default::default() }).await;

    let player = tokio::spawn(round_trip(port));
    let woken = tokio::time::timeout(Duration::from_secs(5), wakes.recv()).await.unwrap();
    assert_eq!(woken.as_deref(), Some("server-1"));

    // Control saw the server come online and says so; the waiting player goes through.
    bridges.apply(BridgeSet { bridges: vec![spec(port, direct, BridgeState::Running)], ..Default::default() }).await;
    assert_eq!(player.await.unwrap(), b"ping");
    assert_eq!(round_trip(port).await, b"ping");
}

/// The gateway authority and certificates signed by it, as control issues them.
struct Pki {
    ca_pem: String,
    issuer: Issuer<'static, KeyPair>,
}

impl Pki {
    fn new() -> Self {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.distinguished_name.push(DnType::CommonName, "test authority");
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign];
        let ca_pem = params.self_signed(&key).unwrap().pem();
        Self { ca_pem, issuer: Issuer::new(params, key) }
    }

    /// Certificate PEM, key PEM and the certificate's SHA-256.
    fn issue(&self, names: Vec<String>, usage: ExtendedKeyUsagePurpose) -> (String, String, String) {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(names).unwrap();
        params.extended_key_usages = vec![usage];
        let certificate = params.signed_by(&key, &self.issuer).unwrap();
        (certificate.pem(), key.serialize_pem(), sha256_hex(certificate.der()))
    }
}

#[tokio::test]
async fn a_host_behind_nat_serves_players_through_its_tunnel() {
    let pki = Pki::new();
    let bridge_name = bridge_server_name("bridge-1");
    let (bridge_pem, bridge_key, _) = pki.issue(vec![bridge_name.clone()], ExtendedKeyUsagePurpose::ServerAuth);
    let (host_pem, host_key, host_sha256) = pki.issue(Vec::new(), ExtendedKeyUsagePurpose::ClientAuth);
    let (game, port, tunnel_port) = (echo_game().await, free_port(), free_port());

    let (bridges, _wakes) = Bridges::new(pki.ca_pem.clone());
    let tunnel = bridge_spec::Upstream::Tunnel(TunnelUpstream { host_certificate_sha256: host_sha256 });
    let set = BridgeSet {
        bridges: vec![spec(port, tunnel, BridgeState::Running)],
        tunnel_port: u32::from(tunnel_port),
        tunnel_certificate_pem: bridge_pem,
        tunnel_key_pem: bridge_key,
    };
    bridges.apply(set).await;

    let credentials = Credentials { ca_pem: pki.ca_pem.clone(), certificate_pem: host_pem, key_pem: host_key };
    let tunnels = Tunnels::new(credentials);
    tunnels.apply(TunnelSet {
        tunnels: vec![TunnelSpec {
            server_id: "server-1".into(),
            bridge_address: format!("127.0.0.1:{tunnel_port}"),
            bridge_name,
            local_port: u32::from(game),
        }],
    });
    for _ in 0..100 {
        if bridges.hub().connected("server-1") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(bridges.hub().connected("server-1"), "the host's tunnel did not come up");
    assert_eq!(round_trip(port).await, b"ping");
    assert_eq!(round_trip(port).await, b"ping");
}
