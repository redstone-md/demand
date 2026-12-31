//! Bridges: a machine of the owner that listens on a public port for one server running elsewhere, relays
//! players to it, and wakes it when they knock. Optional: a server without a bridge is reached at its
//! own machine's address.

mod clock;
mod entrance;
mod extra;
mod pending;
mod ports;
mod state;
mod waiting_room;
mod wake;
mod wake_list;

use async_trait::async_trait;
use voltrs::prelude::*;

use crate::mail::Lang;

pub use clock::{StartClock, StartTimes};
pub use entrance::{Entrance, EntranceRepository, is_public};
pub use extra::{ExtraBridge, MAX_EXTRA, codes};
pub use pending::PendingWakes;
pub use ports::{GAMES_FROM, PLAYERS_FROM, first_free};
pub use state::bridge_state;
pub use waiting_room::{Island, WaitingRoom};
pub use wake::{Knock, WakeLimiter, knock};
pub use wake_list::{PlayerIds, WakeList, Wakers};

/// Links a game machine keeps to a bridge when the owner sets none.
pub const DEFAULT_LINKS: u8 = 2;
/// The most links per game machine and bridge.
pub const MAX_LINKS: u8 = 4;

/// Which protocols the bridge relays on its port.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum BridgeTransport {
    #[default]
    Tcp,
    Udp,
    TcpUdp,
}

impl BridgeTransport {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tcp => "tcp",
            Self::Udp => "udp",
            Self::TcpUdp => "tcp_udp",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "tcp" => Some(Self::Tcp),
            "udp" => Some(Self::Udp),
            "tcp_udp" => Some(Self::TcpUdp),
            _ => None,
        }
    }
}

/// One server's bridge, as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub server_id: String,
    /// The owner's machine that listens for players.
    pub machine_id: String,
    /// The bridge machine's port players connect to.
    pub port: u16,
    pub transport: BridgeTransport,
    /// Links the game machine keeps to the bridge, 1 to `MAX_LINKS`; the largest among the servers of
    /// one game machine and bridge applies to all of them.
    pub links: u8,
    /// Whether the game reads the PROXY protocol v2 header the bridge sends; off strips it.
    pub proxy_protocol: bool,
    /// A knock on a server with no machine may create one through automatic placement, which spends money.
    pub create_machine: bool,
    /// The host name or IP players use; `None` takes the address the bridge connects to the gateway from.
    pub public_host: Option<String>,
    /// The language of what players read while the server does not run.
    pub language: Lang,
    /// Seconds the last start took, from the process starting to the server being online; 0 before the first.
    pub start_seconds: u32,
    /// The server's address at the owner's entrance: it stays there wherever the server goes, and carries the
    /// game's other ports as well.
    pub entrance: bool,
    /// Which of the server's further bridges this is; `None` for its first.
    pub extra: Option<String>,
    /// Countries whose players a name that leads by country sends to a further bridge, in upper case.
    pub countries: Vec<String>,
    /// A player's join starts the server.
    pub wakes: bool,
    pub waiting_room: WaitingRoom,
    /// Whose join counts, where `wakes`.
    pub wake_list: WakeList,
    /// Unix seconds.
    pub updated_at: i64,
}

#[async_trait]
pub trait BridgeRepository: Send + Sync {
    /// The server's first bridge.
    async fn get(&self, server_id: &str) -> Result<Option<Bridge>>;
    /// Every bridge of the server, the first one first.
    async fn of_server(&self, server_id: &str) -> Result<Vec<Bridge>>;
    /// Creates or replaces a further bridge.
    async fn save_extra(&self, extra: &ExtraBridge) -> Result<()>;
    async fn delete_extra(&self, id: &str) -> Result<()>;
    /// Creates or replaces the bridge of `bridge.server_id`; a replaced one keeps its measured start, its
    /// waiting room, its wake list and whether a join may create a machine.
    async fn save(&self, bridge: &Bridge) -> Result<()>;
    /// Changes whether a join may create a cloud machine; nothing without a bridge.
    async fn let_spend(&self, server_id: &str, on: bool) -> Result<()>;
    /// Records how many seconds the server's last start took; nothing without a bridge.
    async fn start_took(&self, server_id: &str, seconds: u32) -> Result<()>;
    /// Changes what waiting players see; nothing without a bridge.
    async fn furnish(&self, server_id: &str, room: &WaitingRoom) -> Result<()>;
    /// Changes whose join starts the server; nothing without a bridge.
    async fn choose_wakers(&self, server_id: &str, list: &WakeList) -> Result<()>;
    /// Keeps the whitelist just read, if the server still follows it; the owner's choice may have changed since.
    async fn keep_whitelist(&self, server_id: &str, whitelist: &[String]) -> Result<()>;
    /// Deletes every bridge of the server.
    async fn delete(&self, server_id: &str) -> Result<()>;
    /// Bridges that listen on `machine_id`.
    async fn on_machine(&self, machine_id: &str) -> Result<Vec<Bridge>>;
    /// Every bridge, for finding those whose game runs on a machine; servers move between machines.
    async fn all(&self) -> Result<Vec<Bridge>>;
}
