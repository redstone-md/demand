//! The owner's bridge settings for a server, checked: one of their machines that is online, a free port on
//! it, the protocols, how many links the game machine keeps, and whether the game reads PROXY headers.

use voltrs::{Error, Result};

use super::BridgeService;
use crate::app::now;
use crate::bridges::domain::{Bridge, BridgeTransport, DEFAULT_LINKS, MAX_LINKS};
use crate::servers::application::MIN_PORT;
use crate::servers::domain::Server;

/// Longest DNS name.
const MAX_HOST: usize = 253;

/// What the bridge form sends, as text. An empty machine turns the bridge off.
pub struct BridgeDraft {
    pub machine: String,
    pub port: String,
    pub transport: String,
    /// Empty takes the default.
    pub links: String,
    pub proxy_protocol: bool,
    /// A knock on a server without a machine may create one.
    pub create_machine: bool,
    pub public_host: String,
}

impl BridgeService {
    /// Sets, changes or removes the server's bridge, then tells the machines involved.
    pub async fn configure(&self, server: &Server, draft: BridgeDraft) -> Result<Option<Bridge>> {
        let previous = self.bridges.get(&server.id).await?;
        let machine_id = draft.machine.trim().to_owned();
        let bridge = if machine_id.is_empty() {
            self.bridges.delete(&server.id).await?;
            None
        } else {
            let bridge = self.check(server, machine_id, &draft).await?;
            self.bridges.save(&bridge).await?;
            Some(bridge)
        };
        let machines = previous.iter().chain(bridge.iter()).map(|bridge| bridge.machine_id.clone());
        let mut machines: Vec<String> = machines.collect();
        machines.dedup();
        for machine_id in machines {
            self.push_bridges(&machine_id).await;
        }
        if let Some(host) = &server.machine_id {
            self.push_tunnels(host).await;
        }
        Ok(bridge)
    }

    async fn check(&self, server: &Server, machine_id: String, draft: &BridgeDraft) -> Result<Bridge> {
        let mut errors: Vec<(String, String)> = Vec::new();
        let mut fail = |field: &str, message: &str| errors.push((field.into(), message.into()));
        let machines = self.machines()?;
        let owned = machines.get(&machine_id).await?.is_some_and(|machine| machine.owner_id == server.owner_id);
        if !owned {
            fail("machine", "Choose one of your machines");
        } else if machines.live().status(&machine_id).is_none() {
            fail("machine", "This machine is offline: start its agent first");
        }
        let transport = BridgeTransport::parse(draft.transport.trim()).unwrap_or_else(|| {
            fail("transport", "Choose TCP, UDP or both");
            BridgeTransport::Tcp
        });
        let links = match draft.links.trim() {
            "" => DEFAULT_LINKS,
            links => links.parse::<u8>().ok().filter(|links| (1..=MAX_LINKS).contains(links)).unwrap_or_else(|| {
                fail("links", &format!("Use 1 to {MAX_LINKS}"));
                DEFAULT_LINKS
            }),
        };
        let port = draft.port.trim().parse::<u16>().ok().filter(|port| *port >= MIN_PORT).unwrap_or_else(|| {
            fail("port", &format!("Use {MIN_PORT} to 65535"));
            0
        });
        let public_host = match draft.public_host.trim() {
            "" => None,
            host if host.len() <= MAX_HOST && url::Host::parse(host).is_ok() => Some(host.to_ascii_lowercase()),
            _ => {
                fail("publicHost", "Use a host name or an IP address");
                None
            }
        };
        if owned
            && port != 0
            && let Some(message) = self.port_taken(&server.id, &machine_id, port).await?
        {
            fail("port", message);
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
            updated_at: now(),
        })
    }

    /// Why `port` on the bridge machine cannot take this server's bridge, if it cannot.
    async fn port_taken(&self, server_id: &str, machine_id: &str, port: u16) -> Result<Option<&'static str>> {
        if port == self.tunnel_port {
            return Ok(Some("Bridges keep this port for links from game machines"));
        }
        // Includes this server itself when it runs on the bridge machine: game and bridge cannot share it.
        if self.servers()?.port_user(machine_id, port).await?.is_some() {
            return Ok(Some("A server on this machine uses this port"));
        }
        match self.bridges.port_user(machine_id, port).await? {
            Some(other) if other != server_id => Ok(Some("Another bridge on this machine uses this port")),
            _ => Ok(None),
        }
    }
}
