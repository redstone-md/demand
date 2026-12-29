//! The ports a server's container publishes on the machine.

use std::collections::HashMap;
use std::net::{Ipv4Addr, TcpListener, UdpSocket};

use bollard::models::PortBinding;
use demand_protocol::v1::ServerSpec;

use super::docker::Engine;

const EVERYWHERE: Ipv4Addr = Ipv4Addr::UNSPECIFIED;

/// The server's port and the game's other ones, each for TCP and UDP. Another one that is in use is left out with
/// a warning: the game runs without its entry in a server list, but not without its own port.
pub fn published(spec: &ServerSpec, engine: Engine) -> HashMap<String, Option<Vec<PortBinding>>> {
    let fronted = |port: &&u32| spec.fronted_ports.contains(port);
    let extra = spec.extra_ports.iter().filter(|port| **port != spec.port && !fronted(port)).filter(|port| {
        let free = u16::try_from(**port).is_ok_and(is_free);
        if !free {
            demand_agent::log(&format!(
                "server {}: port {port} is in use on this machine; the server starts without it",
                spec.id
            ));
        }
        free
    });
    std::iter::once(&spec.port)
        .filter(|port| !fronted(port))
        .chain(extra)
        .flat_map(|port| {
            ["tcp", "udp"].map(|protocol| (format!("{port}/{protocol}"), Some(vec![binding(*port, engine)])))
        })
        .collect()
}

/// Podman gets no address: its netavark 1.4, as on Ubuntu 24.04, forwards only what is sent to the address it is
/// given, and nobody sends to 0.0.0.0. Without one it listens everywhere on IPv4, as Docker does with it.
fn binding(port: u32, engine: Engine) -> PortBinding {
    let host_ip = (engine == Engine::Docker).then(|| EVERYWHERE.to_string());
    PortBinding { host_ip, host_port: Some(port.to_string()) }
}

fn is_free(port: u16) -> bool {
    TcpListener::bind((EVERYWHERE, port)).is_ok() && UdpSocket::bind((EVERYWHERE, port)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_extra_port_does_not_keep_the_server_from_starting() {
        let held = TcpListener::bind((EVERYWHERE, 0)).unwrap();
        let taken = u32::from(held.local_addr().unwrap().port());
        let spec = ServerSpec { port: taken, extra_ports: vec![taken], ..ServerSpec::default() };
        assert_eq!(published(&spec, Engine::Docker).len(), 2, "its own port is always published");
        let spec = ServerSpec { port: 1, extra_ports: vec![taken], ..ServerSpec::default() };
        assert!(!published(&spec, Engine::Docker).contains_key(&format!("{taken}/tcp")));
    }
}
