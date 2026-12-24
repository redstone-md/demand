//! Where players wait for a server that starts. In the room they stand on an island and see how far the start
//! is; once the server runs, their client is told to connect again and reaches it. A client with mods gets a
//! window instead of the island. On the login screen, for older ones, their connection is kept, and becomes the
//! connection to the server. See `docs/domains/bridges.md`.

mod login;
mod relay;
mod room;
mod rooms;
mod text;
mod window;
mod words;

use std::collections::HashMap;
use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use demand_protocol::v1::{BridgeState, BridgeWaiting};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::{Semaphore, watch};

use super::{Handshake, Learned};
use crate::bridge::Context;
use crate::bridge::route::{Peers, Route};
pub use relay::relay;
use rooms::Room;

/// Players waiting on this machine at once; more are turned away with the usual message. Nobody has proved who
/// they are yet, so their number is limited.
const PLACES: usize = 200;
/// Longer than any start, a new cloud machine with a large backup included.
const PATIENCE: Duration = Duration::from_secs(30 * 60);
/// A server that still sleeps this long after a knock is not going to start.
const ASLEEP: Duration = Duration::from_secs(45);
/// A player sent on connects again within this time.
const RETURN: Duration = Duration::from_secs(60);
/// How long a client may take to hang up after its last packet.
const LAST_WORDS: Duration = Duration::from_secs(5);
/// 1.13, the first version whose login can be kept open by asking the client questions.
const FIRST_KEPT_LOGIN: i32 = 393;
/// The server says it is online a moment before it always takes players.
const DIALS: u32 = 10;

/// How a player waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manner {
    Room,
    Window,
    Login,
}

/// The players waiting on this machine.
#[derive(Clone)]
pub struct Limbo {
    places: Arc<Semaphore>,
    /// Players sent on to a server who have not come back yet, by their address and the server's port.
    sent: Arc<Mutex<HashMap<(IpAddr, u16), Sent>>>,
    /// When a server that comes back was last down, by its port: it sent its players here itself.
    kept: Arc<Mutex<HashMap<u16, Instant>>>,
}

struct Sent {
    players: u32,
    last: Instant,
}

impl Default for Limbo {
    fn default() -> Self {
        Self { places: Arc::new(Semaphore::new(PLACES)), sent: Arc::default(), kept: Arc::default() }
    }
}

impl Limbo {
    /// How this player can wait for the server; `None` when they are turned away.
    pub fn manner(&self, route: &Route, hello: &Handshake, learned: Option<&Learned>) -> Option<Manner> {
        // A server of another version may still take this client, with a plugin; only it can tell.
        let same_version = learned.is_none_or(|learned| learned.protocol == hello.protocol);
        match route.waiting {
            _ if !route.wakes && !route.keeps_players && route.state != BridgeState::Starting => None,
            BridgeWaiting::Unspecified => None,
            BridgeWaiting::Room if same_version && Room::exists(hello.protocol) => Some(Manner::Room),
            _ if hello.protocol >= window::FIRST && Room::exists(hello.protocol) => Some(Manner::Window),
            _ => (hello.protocol >= FIRST_KEPT_LOGIN).then_some(Manner::Login),
        }
    }

    /// Keeps the player until the server runs, and gets them there.
    pub async fn wait(
        self,
        player: TcpStream,
        hello: Handshake,
        manner: Manner,
        returned: bool,
        routes: watch::Receiver<Route>,
        context: &Context,
    ) -> io::Result<()> {
        let wait = Wait::new(routes);
        let Ok(_place) = self.places.clone().try_acquire_owned() else {
            return login::turn_away(player, &wait).await;
        };
        match manner {
            Manner::Login => login::keep(player, hello.framed(returned), wait, context).await,
            Manner::Room => room::host(player, hello, wait, &self, context).await,
            Manner::Window => window::host(player, hello, wait, &self, context).await,
        }
    }

    /// The server on `port` goes down and comes back; until then its players are sent here.
    pub fn keeps(&self, port: u16) {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).insert(port, Instant::now());
    }

    /// Whether somebody from this address was sent on to this server and is still to come.
    pub fn expects(&self, peers: &Peers) -> bool {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner).get(&peers.bridge.port()).copied();
        if kept.is_some_and(|last| last.elapsed() < RETURN) {
            return true;
        }
        let mut sent = self.lock();
        sent.retain(|_, sent| sent.players > 0 && sent.last.elapsed() < RETURN);
        sent.contains_key(&place(peers))
    }

    /// Whether this connection is one of those; each is recognised once.
    pub fn returns(&self, peers: &Peers, hello: &Handshake) -> bool {
        let expected = hello.transferred() && self.expects(peers);
        if expected && let Some(sent) = self.lock().get_mut(&place(peers)) {
            sent.players = sent.players.saturating_sub(1);
        }
        expected
    }

    fn note_sent(&self, peers: &Peers) {
        let mut sent = self.lock();
        let sent = sent.entry(place(peers)).or_insert(Sent { players: 0, last: Instant::now() });
        sent.players += 1;
        sent.last = Instant::now();
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<(IpAddr, u16), Sent>> {
        self.sent.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn place(peers: &Peers) -> (IpAddr, u16) {
    (peers.player.ip(), peers.bridge.port())
}

/// Ends a connection so that the client surely reads the last packet: one closed with unread bytes is reset.
async fn part(mut player: TcpStream) -> io::Result<()> {
    player.shutdown().await?;
    let _ = tokio::time::timeout(LAST_WORDS, tokio::io::copy(&mut player, &mut tokio::io::sink())).await;
    Ok(())
}

/// What became of the server a player waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Waiting,
    Runs,
    /// It is not going to start.
    Failed,
}

/// The wait of one player, watched through the server's route.
struct Wait {
    routes: watch::Receiver<Route>,
    since: Instant,
    asleep_since: Option<Instant>,
}

impl Wait {
    fn new(routes: watch::Receiver<Route>) -> Self {
        Self { routes, since: Instant::now(), asleep_since: None }
    }

    fn route(&self) -> Route {
        self.routes.borrow().clone()
    }

    fn outcome(&mut self) -> Outcome {
        let route = self.route();
        if route.state == BridgeState::Running {
            return Outcome::Runs;
        }
        let asleep = route.state != BridgeState::Starting && !route.saving && !route.keeps_players;
        self.asleep_since = asleep.then(|| self.asleep_since.unwrap_or_else(Instant::now));
        let gave_up = self.asleep_since.is_some_and(|since| since.elapsed() > ASLEEP);
        // The listener was closed: the server is gone or has moved to another entrance.
        let closed = self.routes.has_changed().is_err();
        if gave_up || closed || self.since.elapsed() > PATIENCE { Outcome::Failed } else { Outcome::Waiting }
    }

    /// Returns when the route changed, or after `at_most`.
    async fn news(&mut self, at_most: Duration) {
        if let Ok(Err(_)) = tokio::time::timeout(at_most, self.routes.changed()).await {
            tokio::time::sleep(at_most).await;
        }
    }

    /// Reaches the game, which may need a moment more than it said.
    async fn dial(&self, context: &Context, peers: Option<Peers>) -> io::Result<Box<dyn crate::bridge::route::Io>> {
        let mut tries = 0;
        loop {
            tries += 1;
            match self.route().dial(context, peers).await {
                Err(_) if tries < DIALS => tokio::time::sleep(Duration::from_millis(500)).await,
                result => return result,
            }
        }
    }
}
