//! Further bridges of a server, on other machines: players come in through whichever they can reach.

use demand_protocol::v1::Feature;
use voltrs::{Error, Result};

use super::BridgeService;
use super::settings::{TWICE, links_of, port_of, public_host};
use crate::app::now;
use crate::bridges::domain::{Bridge, DEFAULT_LINKS, ExtraBridge, MAX_EXTRA, MAX_LINKS, codes};
use crate::servers::domain::{MIN_PORT, PublicAddress, Server};

/// What the form of a further bridge sends, as text.
#[derive(Default)]
pub struct ExtraDraft {
    /// The one to change; empty adds one.
    pub id: String,
    pub machine: String,
    /// Whoever sets it up manages the machine, so it may belong to another account than the server.
    pub lent: bool,
    pub port: String,
    pub links: String,
    pub public_host: String,
    /// Codes with commas between them; `None` leaves them as they are.
    pub countries: Option<String>,
}

impl BridgeService {
    /// The server's further bridges, without its first.
    pub async fn extras(&self, server_id: &str) -> Result<Vec<Bridge>> {
        Ok(self.bridges.of_server(server_id).await?.into_iter().skip(1).collect())
    }

    /// Every bridge of the server, its first one first, with the host players reach it at.
    pub async fn ways(&self, server_id: &str) -> Result<Vec<(Bridge, Option<String>)>> {
        let mut ways = Vec::new();
        for bridge in self.bridges.of_server(server_id).await? {
            let host = self.bridge_host(&bridge).await?;
            ways.push((bridge, host));
        }
        Ok(ways)
    }

    /// Where players reach the server through its further bridge `id`; `None` when it is gone.
    pub async fn extra_address(&self, server_id: &str, id: &str) -> Result<Option<PublicAddress>> {
        let extras = self.extras(server_id).await?;
        let Some(bridge) = extras.iter().find(|bridge| bridge.extra.as_deref() == Some(id)) else { return Ok(None) };
        Ok(Some(PublicAddress { host: self.bridge_host(bridge).await?, port: bridge.port, bridged: true }))
    }

    /// Adds or changes a further bridge and tells the machines involved.
    pub async fn save_extra(&self, server: &Server, draft: ExtraDraft) -> Result<()> {
        let ways = self.bridges.of_server(&server.id).await?;
        let id = draft.id.trim();
        let previous = ways.iter().find(|way| !id.is_empty() && way.extra.as_deref() == Some(id));
        if ways.is_empty() {
            return Err(Error::bad_request("Set up the server's first bridge before another one."));
        }
        if previous.is_none() && !id.is_empty() {
            return Err(Error::not_found());
        }
        if previous.is_none() && ways.len() > MAX_EXTRA {
            return Err(Error::bad_request(format!("A server has at most {} bridges.", MAX_EXTRA + 1)));
        }
        let extra = self.check_extra(server, &draft, &ways, previous).await?;
        self.bridges.save_extra(&extra).await?;
        if let Some(old) = previous.filter(|old| old.machine_id != extra.machine_id) {
            self.push_bridges(&old.machine_id).await;
        }
        self.server_changed(&server.id, None).await
    }

    /// Removes a further bridge and closes its ports.
    pub async fn remove_extra(&self, server: &Server, id: &str) -> Result<()> {
        let extras = self.extras(&server.id).await?;
        let bridge = extras.iter().find(|bridge| bridge.extra.as_deref() == Some(id)).ok_or_else(Error::not_found)?;
        self.bridges.delete_extra(id).await?;
        self.push_bridges(&bridge.machine_id).await;
        self.server_changed(&server.id, None).await
    }

    /// Refuses a machine that is one of the server's further bridges as its first.
    pub(super) async fn not_an_extra(&self, server_id: &str, machine_id: &str) -> Result<()> {
        match self.extras(server_id).await?.iter().any(|extra| extra.machine_id == machine_id) {
            true => {
                Err(Error::bad_request("This machine is already one of the server's other bridges; remove it there."))
            }
            false => Ok(()),
        }
    }

    async fn check_extra(
        &self,
        server: &Server,
        draft: &ExtraDraft,
        ways: &[Bridge],
        previous: Option<&Bridge>,
    ) -> Result<ExtraBridge> {
        let mut errors: Vec<(String, String)> = Vec::new();
        let mut fail = |field: &str, message: &str| errors.push((field.into(), message.into()));
        let machines = self.machines()?;
        let machine_id = draft.machine.trim();
        // The server's owner may change a bridge on a machine someone lent, but not take another one.
        let lent = draft.lent || previous.is_some_and(|bridge| bridge.machine_id == machine_id);
        let machine = machines.get(machine_id).await?;
        let owned = machine.is_some_and(|machine| lent || machine.owner_id == server.owner_id);
        let elsewhere =
            ways.iter().any(|way| way.machine_id == machine_id && way.extra.as_deref() != Some(draft.id.trim()));
        if !owned {
            fail("machine", "Choose one of your machines");
        } else if elsewhere {
            fail("machine", TWICE);
        } else if machines.live().status(machine_id).is_none() {
            fail("machine", "This machine is offline: start its agent first");
        } else if machines.lacks(machine_id, Feature::FrontDoor) {
            fail("machine", "Update the agent on this machine first: this version cannot be a further bridge");
        }
        let links = links_of(&draft.links).unwrap_or_else(|| {
            fail("links", &format!("Use 1 to {MAX_LINKS}"));
            DEFAULT_LINKS
        });
        let public_host = public_host(&draft.public_host).unwrap_or_else(|_| {
            fail("publicHost", "Use a host name or an IP address");
            None
        });
        let port = port_of(&draft.port).unwrap_or_else(|| {
            fail("port", &format!("Use {MIN_PORT} to 65535"));
            0
        });
        // Its own game may share the port: the bridge answers on it wherever the game runs.
        if owned && port != 0 && self.others(server, machine_id).await?.contains(&port) {
            fail("port", "Something else on this machine uses this port");
        } else if owned
            && port != 0
            && let Some(message) = self.opened(server, machine_id, port).await?
        {
            fail("port", &message);
        }
        let countries = match &draft.countries {
            Some(list) => codes(list),
            None => previous.map(|bridge| bridge.countries.clone()).unwrap_or_default(),
        };
        let others = ways.iter().filter(|way| way.extra.as_deref() != Some(draft.id.trim()));
        if others.flat_map(|way| &way.countries).any(|code| countries.contains(code)) {
            fail("countries", "Another bridge of this server already has one of these countries");
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        let id = previous.and_then(|bridge| bridge.extra.clone()).unwrap_or_else(|| uuid::Uuid::now_v7().to_string());
        let (server_id, machine_id) = (server.id.clone(), machine_id.to_owned());
        Ok(ExtraBridge { id, server_id, machine_id, port, links, public_host, countries, updated_at: now() })
    }
}
