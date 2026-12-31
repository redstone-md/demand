//! Ports the owner opens for what the game's settings do not name: a voice chat mod, a web map, a query of a plugin.

use voltrs::{Error, Result};

use super::ServerService;
use super::ports::keep_private;
use crate::app::now;
use crate::servers::domain::{MIN_PORT, OwnPort, Server, SettingsPart};

/// More than any mod list needs, few enough that a bridge can relay them all.
pub const MAX_OWN_PORTS: usize = 20;
const MAX_NAME: usize = 40;

impl ServerService {
    /// `server` with `port` opened for `name`, checked but not saved: its bridges have a say as well.
    pub async fn with_port(&self, server: &Server, port: &str, name: &str) -> Result<Server> {
        let fail = |field: &str, message: String| Err(Error::validation([(field.to_owned(), message)]));
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return fail("name", format!("Use 1 to {MAX_NAME} characters"));
        }
        let Some(port) = port.trim().parse::<u16>().ok().filter(|port| *port >= MIN_PORT) else {
            return fail("port", format!("Use {MIN_PORT} to 65535"));
        };
        if server.ports().contains_key(&port) {
            return fail("port", format!("The server already has port {port}"));
        }
        if server.own_ports.len() >= MAX_OWN_PORTS {
            return fail("port", format!("A server has at most {MAX_OWN_PORTS} ports of yours"));
        }
        let mut server = server.clone();
        server.own_ports.push(OwnPort { port, name });
        server.own_ports.sort_by_key(|own| own.port);
        keep_private(&server, false)?;
        match self.conflict(&server).await? {
            Some(conflict) => Err(conflict.error(false)),
            None => Ok(server),
        }
    }

    /// `server` without the port its owner opened.
    pub fn without_port(&self, server: &Server, port: u16) -> Result<Server> {
        let mut server = server.clone();
        let before = server.own_ports.len();
        server.own_ports.retain(|own| own.port != port);
        if server.own_ports.len() == before { Err(Error::not_found()) } else { Ok(server) }
    }

    pub async fn save_ports(&self, server: Server) -> Result<Server> {
        let server = Server { updated_at: now(), ..server };
        self.servers.update(&server, SettingsPart::Ports).await?;
        Ok(server)
    }
}
