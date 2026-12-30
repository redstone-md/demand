//! Minecraft players who join a server that sleeps, and get to it without joining again.

use std::time::Duration;

use demand_agent::bridge::Bridges;
use demand_agent::bridge::proxy::ProxiedPorts;
use demand_protocol::v1::{
    BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTransport, BridgeWaiting, LoopbackUpstream, WakeList,
    bridge_spec,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::UnboundedReceiver;

const WAIT: Duration = Duration::from_secs(20);
/// Minecraft 1.21.1, and its id of the packet that sends a player elsewhere.
const PROTOCOL: [u8; 2] = [0xff, 0x05];
const TRANSFER: u8 = 0x73;

/// A sleeping server behind a bridge, and the game that will answer for it.
struct Asleep {
    bridges: Bridges,
    wakes: UnboundedReceiver<String>,
    game: TcpListener,
    port: u16,
    waiting: BridgeWaiting,
    wake_list: Option<WakeList>,
}

impl Asleep {
    async fn new(waiting: BridgeWaiting) -> Self {
        Self::listing(waiting, None).await
    }

    async fn listing(waiting: BridgeWaiting, wake_list: Option<WakeList>) -> Self {
        let game = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
        let games: demand_agent::bridge::Games =
            std::sync::Arc::new(|_| Box::pin(async { Err(std::io::ErrorKind::Unsupported.into()) }));
        let (bridges, wakes) = Bridges::new(String::new(), ProxiedPorts::default(), None, games);
        let asleep = Self { bridges, wakes, game, port, waiting, wake_list };
        asleep.is(BridgeState::Sleeping).await;
        asleep
    }

    async fn is(&self, state: BridgeState) {
        self.describe(state, false).await;
    }

    async fn describe(&self, state: BridgeState, keeps_players: bool) {
        let upstream = LoopbackUpstream {
            port: self.game.local_addr().unwrap().port().into(),
            proxy_protocol: false,
            inside: false,
        };
        let spec = BridgeSpec {
            server_id: "server-1".into(),
            listen_port: self.port.into(),
            transport: BridgeTransport::Tcp.into(),
            upstream: Some(bridge_spec::Upstream::Loopback(upstream)),
            state: state.into(),
            game: BridgeGame::MinecraftJava.into(),
            waiting: self.waiting.into(),
            keeps_players,
            wake_list: self.wake_list.clone(),
            ..Default::default()
        };
        self.bridges.apply(BridgeSet { bridges: vec![spec], ..Default::default() }).await;
    }

    /// The knock arrived; the server starts and runs.
    async fn wakes_up(&mut self) {
        let woken = tokio::time::timeout(WAIT, self.wakes.recv()).await.unwrap();
        assert_eq!(woken.as_deref(), Some("server-1"));
        self.is(BridgeState::Starting).await;
        self.is(BridgeState::Running).await;
    }

    async fn join(&self, intent: u8) -> TcpStream {
        let mut player = TcpStream::connect(("127.0.0.1", self.port)).await.unwrap();
        player.write_all(&[hello(self.port, intent), start()].concat()).await.unwrap();
        player
    }
}

fn hello(port: u16, intent: u8) -> Vec<u8> {
    hello_of(PROTOCOL, port, intent)
}

fn hello_of(protocol: [u8; 2], port: u16, intent: u8) -> Vec<u8> {
    let [high, low] = port.to_be_bytes();
    [&[16, 0], &protocol[..], &[9], b"localhost", &[high, low, intent]].concat()
}

fn start() -> Vec<u8> {
    [&[22, 0, 4][..], b"Andy", &[7; 16]].concat()
}

/// Reads one packet: its id and data.
async fn packet(player: &mut TcpStream) -> (u8, Vec<u8>) {
    let read = async {
        let (mut length, mut shift) = (0usize, 0);
        loop {
            let byte = player.read_u8().await.unwrap();
            length |= usize::from(byte & 0x7f) << shift;
            shift += 7;
            if byte < 0x80 {
                break;
            }
        }
        let mut body = vec![0; length];
        player.read_exact(&mut body).await.unwrap();
        (body[0], body.split_off(1))
    };
    tokio::time::timeout(WAIT, read).await.unwrap()
}

/// Waits for a connection that reaches the game with a hello of `intent` and the start of a login.
async fn login_seen_by(game: &TcpListener, port: u16, intent: u8) {
    // The bridge may have looked whether the game takes connections, and hung up.
    loop {
        let (mut stream, _) = tokio::time::timeout(WAIT, game.accept()).await.unwrap().unwrap();
        let expected = [hello(port, intent), start()].concat();
        let mut seen = vec![0; expected.len()];
        if stream.read_exact(&mut seen).await.is_ok() {
            assert_eq!(seen, expected);
            stream.write_all(b"welcome").await.unwrap();
            return;
        }
    }
}

#[tokio::test]
async fn a_login_is_kept_open_and_begins_at_the_server_once_it_runs() {
    let mut server = Asleep::new(BridgeWaiting::Login).await;
    let mut player = server.join(2).await;
    let (id, question) = packet(&mut player).await;
    assert_eq!((id, question[0], &question[2..]), (4, 0, &b"demand:wait"[..]));
    server.wakes_up().await;
    // The client does not know the question. Its answer is not passed on.
    player.write_all(&[3, 2, 0, 0]).await.unwrap();

    login_seen_by(&server.game, server.port, 2).await;
    let mut answer = [0; 7];
    tokio::time::timeout(WAIT, player.read_exact(&mut answer)).await.unwrap().unwrap();
    assert_eq!(&answer, b"welcome");
}

#[tokio::test]
async fn a_player_in_the_room_is_sent_back_and_reaches_the_server_as_a_plain_login() {
    let mut server = Asleep::new(BridgeWaiting::Room).await;
    let mut player = server.join(2).await;
    let (id, done) = packet(&mut player).await;
    assert_eq!((id, &done[..21]), (2, &[&[7; 16][..], &[4], b"Andy"].concat()[..]));
    player.write_all(&[1, 3]).await.unwrap();
    while packet(&mut player).await.0 != 0x0e {}
    // It has the game's own data of this version, and is done once it got the rest.
    let packs = [&[24, 7, 1, 9][..], b"minecraft", &[4], b"core", &[6], b"1.21.1"].concat();
    player.write_all(&packs).await.unwrap();
    while packet(&mut player).await.0 != 3 {}
    player.write_all(&[1, 3]).await.unwrap();
    server.wakes_up().await;

    let destination = loop {
        let (id, data) = packet(&mut player).await;
        if id == TRANSFER {
            break data;
        }
    };
    assert_eq!(&destination[..10], b"\x09localhost");

    // The server list its client pings from the same address stays a ping.
    let _ping = server.join(1).await;
    login_seen_by(&server.game, server.port, 1).await;
    // It joins again and says that it was transferred, which the game must not hear.
    let _player = server.join(3).await;
    login_seen_by(&server.game, server.port, 2).await;
    // Whoever is transferred here next was sent by somebody else.
    let _stranger = server.join(3).await;
    login_seen_by(&server.game, server.port, 3).await;
}

#[tokio::test]
async fn a_player_of_a_crashed_server_that_comes_back_is_kept() {
    let mut server = Asleep::new(BridgeWaiting::Room).await;
    server.is(BridgeState::Running).await;
    let mut player = server.join(2).await;
    let mut game = loop {
        let (mut stream, _) = tokio::time::timeout(WAIT, server.game.accept()).await.unwrap().unwrap();
        let mut seen = vec![0; hello(server.port, 2).len()];
        if stream.read_exact(&mut seen).await.is_ok() && seen == hello(server.port, 2) {
            break stream;
        }
    };
    // From 256 bytes on packets are compressed; the login and the configuration end; the world begins.
    game.write_all(&[3, 3, 0x80, 2, 2, 0, 2, 2, 0, 3, 3, 0, 9, 9]).await.unwrap();
    // It crashes in the middle of a packet.
    game.write_all(&[50, 0, 9]).await.unwrap();
    let mut seen = [0; 14];
    tokio::time::timeout(WAIT, player.read_exact(&mut seen)).await.unwrap().unwrap();
    drop(game);
    server.describe(BridgeState::Sleeping, true).await;

    let (uncompressed, destination) = packet(&mut player).await;
    assert_eq!((uncompressed, &destination[..11]), (0, &b"\x73\x09localhost"[..]));
    // Back at the bridge it waits on the island, and does not start what starts by itself.
    let mut player = server.join(3).await;
    assert_eq!(packet(&mut player).await.0, 2);
    assert!(server.wakes.try_recv().is_err());
}

#[tokio::test]
async fn a_player_with_mods_sees_a_window_instead_of_a_world() {
    // Minecraft 1.21.6, the first version with windows for players who are not in a world.
    const WITH_WINDOWS: [u8; 2] = [0x83, 0x06];
    let mut server = Asleep::new(BridgeWaiting::Login).await;
    let mut player = TcpStream::connect(("127.0.0.1", server.port)).await.unwrap();
    player.write_all(&[hello_of(WITH_WINDOWS, server.port, 2), start()].concat()).await.unwrap();
    assert_eq!(packet(&mut player).await.0, 2);
    player.write_all(&[1, 3]).await.unwrap();
    let (id, window) = packet(&mut player).await;
    assert_eq!(id, 18);
    assert!(window.windows(16).any(|text| text == b"minecraft:notice"));
    server.wakes_up().await;
    let destination = loop {
        let (id, data) = packet(&mut player).await;
        if id == 11 {
            break data;
        }
    };
    assert_eq!(&destination[..10], b"\x09localhost");
}

#[tokio::test]
async fn only_a_listed_name_wakes_the_server_and_its_player_gets_in() {
    let list = |name: &str| Some(WakeList { names: vec![name.into()], steam_ids: Vec::new() });
    let mut server = Asleep::listing(BridgeWaiting::Login, list("Boris")).await;
    let mut stranger = server.join(2).await;
    let (id, reason) = packet(&mut stranger).await;
    assert_eq!(id, 0, "turned away");
    assert!(String::from_utf8_lossy(&reason).contains("Only players on its list can start it."));
    assert!(server.wakes.try_recv().is_err());

    server.wake_list = list("ANDY");
    server.is(BridgeState::Sleeping).await;
    let mut player = TcpStream::connect(("127.0.0.1", server.port)).await.unwrap();
    // The name arrives in two parts.
    let login = [hello(server.port, 2), start()].concat();
    let (first, rest) = login.split_at(hello(server.port, 2).len() + 4);
    player.write_all(first).await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    player.write_all(rest).await.unwrap();
    assert_eq!(packet(&mut player).await.0, 4, "kept while the server starts");
    server.wakes_up().await;
    player.write_all(&[3, 2, 0, 0]).await.unwrap();
    login_seen_by(&server.game, server.port, 2).await;
}
