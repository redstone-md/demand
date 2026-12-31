//! The owner's bridge settings for a server, checked: an online machine of theirs or one lent to them, a free port on
//! it, the protocols, how many links the game machine keeps, and whether the game reads PROXY headers.

use voltrs::{Error, Result};

use super::BridgeService;
use crate::app::now;
use crate::bridges::domain::{Bridge, BridgeTransport, DEFAULT_LINKS, MAX_LINKS, WaitingRoom, WakeList};
use crate::mail::Lang;
use crate::servers::domain::MIN_PORT;
use crate::servers::domain::Server;

/// Longest DNS name.
const MAX_HOST: usize = 253;
/// An agent knows a server's bridge by the server.
pub(super) const TWICE: &str = "This machine is already a bridge of the server";
const BAD_HOST: &str = "Use a host name or an IP address";

/// What the bridge form sends, as text. An empty machine turns the bridge off.
#[derive(Default)]
pub struct BridgeDraft {
    pub machine: String,
    /// Whoever sets the bridge up manages the machine, so it may belong to another account than the server.
    pub lent: bool,
    pub port: String,
    pub transport: String,
    /// Empty takes the default.
    pub links: String,
    pub proxy_protocol: bool,
    /// A knock on a server without a machine may create one; only for a new bridge, a saved one keeps its own.
    pub create_machine: bool,
    pub public_host: String,
    /// `en` or `ru`; empty keeps the bridge's language.
    pub language: String,
}

impl BridgeDraft {
    /// A plain bridge for a Minecraft server on `machine_id`.
    pub fn on(machine_id: &str, port: u16, language: Lang) -> Self {
        Self {
            machine: machine_id.to_owned(),
            port: port.to_string(),
            transport: BridgeTransport::Tcp.as_str().into(),
            language: language.code().into(),
            ..Self::default()
        }
    }
}

/// A host name or address as typed: `Some(None)` for an empty one, `None` for one that is neither.
fn named_host(text: &str) -> Option<Option<String>> {
    match text.trim() {
        "" => Some(None),
        host if host.len() <= MAX_HOST && url::Host::parse(host).is_ok() => Some(Some(host.to_ascii_lowercase())),
        _ => None,
    }
}

/// The number of links as typed; empty takes the default.
pub(super) fn links_of(text: &str) -> Option<u8> {
    match text.trim() {
        "" => Some(DEFAULT_LINKS),
        links => links.parse().ok().filter(|links| (1..=MAX_LINKS).contains(links)),
    }
}

/// A port players can use, as typed.
pub(super) fn port_of(text: &str) -> Option<u16> {
    text.trim().parse().ok().filter(|port| *port >= MIN_PORT)
}

/// The public host of a form, checked.
pub(super) fn public_host(text: &str) -> Result<Option<String>> {
    named_host(text).ok_or_else(|| Error::validation([("publicHost", BAD_HOST)]))
}

impl BridgeService {
    /// Sets, changes or removes the server's bridge, then tells the machines involved.
    pub async fn configure(&self, server: &Server, draft: BridgeDraft) -> Result<Option<Bridge>> {
        let previous = self.bridges.get(&server.id).await?;
        let machine_id = draft.machine.trim().to_owned();
        let extras = self.extras(&server.id).await?;
        let bridge = if machine_id.is_empty() {
            if !extras.is_empty() {
                return Err(Error::validation([("machine", "Remove the server's other bridges first")]));
            }
            self.bridges.delete(&server.id).await?;
            self.knocks.forget(&server.id);
            None
        } else {
            let bridge = self.check(server, machine_id, &draft, previous.as_ref()).await?;
            self.bridges.save(&bridge).await?;
            Some(bridge)
        };
        let machines =
            previous.iter().chain(bridge.iter()).chain(extras.iter()).map(|bridge| bridge.machine_id.clone());
        let mut machines: Vec<String> = machines.collect();
        machines.sort_unstable();
        machines.dedup();
        for machine_id in machines {
            self.push_bridges(&machine_id).await;
        }
        if let Some(host) = &server.machine_id {
            self.push_tunnels(host).await;
        }
        Ok(bridge)
    }

    async fn check(
        &self,
        server: &Server,
        machine_id: String,
        draft: &BridgeDraft,
        previous: Option<&Bridge>,
    ) -> Result<Bridge> {
        let mut errors: Vec<(String, String)> = Vec::new();
        let mut fail = |field: &str, message: &str| errors.push((field.into(), message.into()));
        let machines = self.machines()?;
        // The server's owner may change a bridge on a machine someone lent, but not take another one.
        let lent = draft.lent || previous.is_some_and(|bridge| bridge.machine_id == machine_id);
        let machine = machines.get(&machine_id).await?;
        let owned = machine.is_some_and(|machine| lent || machine.owner_id == server.owner_id);
        if !owned {
            fail("machine", "Choose one of your machines");
        } else if machines.live().status(&machine_id).is_none() {
            fail("machine", "This machine is offline: start its agent first");
        }
        if self.extras(&server.id).await?.iter().any(|extra| extra.machine_id == machine_id) {
            fail("machine", TWICE);
        }
        let transport = BridgeTransport::parse(draft.transport.trim()).unwrap_or_else(|| {
            fail("transport", "Choose TCP, UDP or both");
            BridgeTransport::Tcp
        });
        let links = links_of(&draft.links).unwrap_or_else(|| {
            fail("links", &format!("Use 1 to {MAX_LINKS}"));
            DEFAULT_LINKS
        });
        let port = port_of(&draft.port).unwrap_or_else(|| {
            fail("port", &format!("Use {MIN_PORT} to 65535"));
            0
        });
        let public_host = named_host(&draft.public_host).unwrap_or_else(|| {
            fail("publicHost", BAD_HOST);
            None
        });
        if owned
            && port != 0
            && let Some(message) = self.port_taken(server, &machine_id, port).await?
        {
            fail("port", &message);
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        Ok(Bridge {
            server_id: server.id.clone(),
            machine_id,
            port,
            transport,
            links,
            proxy_protocol: draft.proxy_protocol,
            create_machine: draft.create_machine,
            public_host,
            language: match draft.language.trim() {
                "" => previous.map(|bridge| bridge.language).unwrap_or_default(),
                code => Lang::from_locale(code),
            },
            start_seconds: previous.map_or(0, |bridge| bridge.start_seconds),
            // A saved bridge keeps its own.
            waiting_room: WaitingRoom::default(),
            wake_list: WakeList::default(),
            // A bridge set up by hand is the owner's own arrangement.
            entrance: false,
            extra: None,
            countries: Vec::new(),
            wakes: true,
            updated_at: now(),
        })
    }

    /// Why `port` on the bridge machine cannot take this server's bridge, if it cannot.
    async fn port_taken(&self, server: &Server, machine_id: &str, port: u16) -> Result<Option<String>> {
        if port == self.tunnel_port {
            return Ok(Some("Bridges keep this port for links from game machines".into()));
        }
        // Includes this server itself when it runs on the bridge machine: game and bridge cannot share it.
        if self.servers()?.ports_on(machine_id).await?.contains(&port) {
            return Ok(Some("A server on this machine uses this port".into()));
        }
        if self.ports_at(machine_id, Some(&server.id)).await?.contains(&port) {
            return Ok(Some("Another bridge on this machine uses this port".into()));
        }
        self.opened(server, machine_id, port).await
    }
}
