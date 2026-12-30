//! Players reaching a game through a bridge: on the same machine, and over links a game machine keeps open.

mod support;

use std::net::SocketAddr;
use std::time::Duration;

use demand_agent::bridge::Bridges;
use demand_agent::bridge::proxy::ProxiedPorts;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTransport, LoopbackUpstream, TunnelSet, bridge_spec,
};
use ppp::v2::{Addresses, Header};
use support::{Bridged, Pair, echo_game, free_port, no_containers, udp_echo_game};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};

const WAIT: Duration = Duration::from_secs(10);

/// Sends `payload` through the bridge's `port` and returns what comes back.
async fn round_trip(port: u16, payload: &[u8]) -> Vec<u8> {
    let mut player = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    player.write_all(payload).await.unwrap();
    let mut answer = vec![0; payload.len()];
    tokio::time::timeout(WAIT, player.read_exact(&mut answer)).await.unwrap().unwrap();
    answer
}

#[tokio::test]
async fn a_sleeping_server_is_woken_by_a_connection_that_is_forwarded_once_it_runs() {
    let game = echo_game().await;
    let port = free_port();
    let spec = |state: BridgeState| BridgeSpec {
        server_id: "server-1".into(),
        listen_port: u32::from(port),
        transport: BridgeTransport::Tcp.into(),
        upstream: Some(bridge_spec::Upstream::Loopback(LoopbackUpstream {
            port: u32::from(game),
            proxy_protocol: false,
            inside: false,
        })),
        state: state.into(),
        game: BridgeGame::Generic.into(),
        ..Default::default()
    };
    let (bridges, mut wakes) = Bridges::new(String::new(), ProxiedPorts::default(), None, no_containers());
    bridges.apply(BridgeSet { bridges: vec![spec(BridgeState::Sleeping)], ..Default::default() }).await;

    let player = tokio::spawn(round_trip(port, b"ping"));
    let woken = tokio::time::timeout(Duration::from_secs(5), wakes.recv()).await.unwrap();
    assert_eq!(woken.as_deref(), Some("server-1"));

    // Control saw the server come online and says so; the waiting player goes through.
    bridges.apply(BridgeSet { bridges: vec![spec(BridgeState::Running)], ..Default::default() }).await;
    assert_eq!(player.await.unwrap(), b"ping");
    assert_eq!(round_trip(port, b"ping").await, b"ping");
}

#[tokio::test]
async fn a_port_its_game_held_is_taken_over_once_that_stops_and_wakes_only_when_asked_to() {
    let holder = TcpListener::bind("0.0.0.0:0").await.unwrap();
    let port = holder.local_addr().unwrap().port();
    let upstream = LoopbackUpstream { port: u32::from(echo_game().await), proxy_protocol: false, inside: true };
    let spec = |state: BridgeState, no_wake| BridgeSpec {
        server_id: "server-1".into(),
        listen_port: u32::from(port),
        transport: BridgeTransport::Tcp.into(),
        upstream: Some(bridge_spec::Upstream::Loopback(upstream)),
        state: state.into(),
        no_wake,
        ..Default::default()
    };
    let (bridges, mut wakes) = Bridges::new(String::new(), ProxiedPorts::default(), None, no_containers());
    let set = |spec| BridgeSet { bridges: vec![spec], ..Default::default() };
    bridges.apply(set(spec(BridgeState::Running, false))).await;
    drop(holder);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(round_trip(port, b"ping").await, b"ping", "the game's container is reached inside");

    bridges.apply(set(spec(BridgeState::Sleeping, true))).await;
    let mut player = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    assert_eq!(player.read(&mut [0; 1]).await.unwrap(), 0, "turned away");
    assert!(wakes.try_recv().is_err());
}

#[tokio::test]
async fn one_link_carries_concurrent_players_of_two_servers_intact() {
    let servers = [Bridged::tcp("server-a", echo_game().await), Bridged::tcp("server-b", echo_game().await)];
    let pair = Pair::start(&servers, 1).await;
    let players = (0..8u8).map(|player| {
        let port = servers[usize::from(player % 2)].listen_port;
        // Distinct bytes per player, large enough to span many yamux frames.
        let payload: Vec<u8> = (0..200_000u32).map(|i| (i as u8).wrapping_mul(31).wrapping_add(player)).collect();
        tokio::spawn(async move { round_trip(port, &payload).await == payload })
    });
    for player in players.collect::<Vec<_>>() {
        assert!(player.await.unwrap(), "a player got other bytes back");
    }
    let traffic = pair.bridges.traffic().unwrap();
    assert_eq!(traffic.links, 1);
    assert!(traffic.bytes_sent >= 8 * 200_000 && traffic.bytes_received >= 8 * 200_000);
}

/// A game that reads a PROXY header first when `expect_header`, then sends back the source it names, or
/// the bytes it got.
async fn proxy_aware_game(expect_header: bool) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut received = vec![0; 512];
        let length = stream.read(&mut received).await.unwrap();
        received.truncate(length);
        let answer = if expect_header {
            match Header::try_from(received.as_slice()).map(|header| header.addresses) {
                Ok(Addresses::IPv4(ip)) => SocketAddr::from((ip.source_address, ip.source_port)).to_string(),
                other => format!("{other:?}"),
            }
        } else {
            String::from_utf8_lossy(&received).into_owned()
        };
        stream.write_all(answer.as_bytes()).await.unwrap();
    });
    port
}

#[tokio::test]
async fn the_game_sees_the_players_address_with_proxy_protocol_on_and_plain_bytes_with_it_off() {
    let mut on = Bridged::tcp("server-on", proxy_aware_game(true).await);
    on.proxy_protocol = true;
    let off = Bridged::tcp("server-off", proxy_aware_game(false).await);
    let _pair = Pair::start(&[on.clone(), off.clone()], 2).await;

    let mut player = TcpStream::connect(("127.0.0.1", on.listen_port)).await.unwrap();
    let me = player.local_addr().unwrap().to_string();
    player.write_all(b"hello").await.unwrap();
    let mut seen = String::new();
    tokio::time::timeout(WAIT, player.read_to_string(&mut seen)).await.unwrap().unwrap();
    assert_eq!(seen, me);

    let mut player = TcpStream::connect(("127.0.0.1", off.listen_port)).await.unwrap();
    player.write_all(b"hello").await.unwrap();
    let mut seen = String::new();
    tokio::time::timeout(WAIT, player.read_to_string(&mut seen)).await.unwrap().unwrap();
    assert_eq!(seen, "hello");
}

#[tokio::test]
async fn a_udp_flow_round_trips_through_a_link() {
    let mut server = Bridged::tcp("server-udp", udp_echo_game().await);
    server.transport = BridgeTransport::Udp;
    let _pair = Pair::start(std::slice::from_ref(&server), 1).await;

    let player = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    player.connect(("127.0.0.1", server.listen_port)).await.unwrap();
    let mut answer = vec![0; 2048];
    for datagram in [&b"first"[..], b"second", &[7u8; 1200]] {
        player.send(datagram).await.unwrap();
        let length = tokio::time::timeout(WAIT, player.recv(&mut answer)).await.unwrap().unwrap();
        assert_eq!(&answer[..length], datagram);
    }
}

#[tokio::test]
async fn links_come_back_after_the_bridge_restarts_its_listener() {
    let server = Bridged::tcp("server-1", echo_game().await);
    let pair = Pair::start(std::slice::from_ref(&server), 2).await;
    assert_eq!(round_trip(server.listen_port, b"before").await, b"before");

    pair.restart_bridge().await;
    assert!(pair.wait_for_links(2).await, "the links did not come back");
    assert_eq!(round_trip(server.listen_port, b"after").await, b"after");
}

/// A game leaves through the bridge for Steam's sign-in servers alone, and only from behind that bridge.
#[tokio::test]
async fn the_way_out_leads_to_steam_only() {
    let game = support::echo_game().await;
    let pair = Pair::start(&[Bridged::tcp("s1", game)], 1).await;
    let refused = pair.links.leave("s1", "127.0.0.1", game).await.expect("a bridge serves s1");
    assert_eq!(refused.unwrap_err().kind(), std::io::ErrorKind::ConnectionRefused);
    assert!(pair.links.leave("s2", "cm.steamserver.net", 443).await.is_none());

    // A bridge whose machine is offline is still one; only a server without any leaves from the game machine.
    pair.links.apply(TunnelSet { without_address: vec!["s1".into()], ..TunnelSet::default() });
    assert!(pair.links.leave("s1", "cm.steamserver.net", 443).await.is_some_and(|left| left.is_err()));
    pair.links.apply(TunnelSet::default());
    assert!(pair.links.leave("s1", "cm.steamserver.net", 443).await.is_none());
}
