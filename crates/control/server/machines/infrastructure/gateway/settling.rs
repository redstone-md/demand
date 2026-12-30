//! The first moments after a start in a container. A connection an agent began before Docker had the port's rules
//! in place reaches the panel through Docker's own proxy, from the address of the container's gateway. The machine
//! would keep that address, which nobody can reach, for as long as the connection lasts.

use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

/// Attempts begun while the container was replaced arrive within seconds, as the system repeats them. After it such an address is how this installation
/// works, as with rootless Docker, and machines connect with it.
const SETTLING: Duration = Duration::from_secs(20);

pub struct Settling {
    until: Instant,
    gateway: Option<IpAddr>,
}

impl Settling {
    /// Starts now; `/proc/net/route` tells the gateway on Linux.
    pub fn start() -> Self {
        let routes = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
        Self { until: Instant::now() + SETTLING, gateway: default_gateway(&routes) }
    }

    /// Whether `address` stands for the container's gateway only until things settle.
    pub fn hides(&self, address: Option<IpAddr>) -> bool {
        address.is_some() && address == self.gateway && Instant::now() < self.until
    }
}

/// The gateway of the default route: the line whose destination is all zeros. The kernel prints addresses as
/// hexadecimal numbers in the machine's byte order.
fn default_gateway(routes: &str) -> Option<IpAddr> {
    routes.lines().skip(1).find_map(|line| {
        let mut columns = line.split_whitespace().skip(1);
        let (destination, gateway) = (columns.next()?, columns.next()?);
        let gateway = u32::from_str_radix(gateway, 16).ok().filter(|gateway| *gateway != 0)?;
        (destination == "00000000").then(|| Ipv4Addr::from(gateway.to_ne_bytes()).into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_containers_gateway_is_turned_away_and_only_at_first() {
        let raw = u32::from_ne_bytes([172, 18, 0, 1]);
        let routes = format!(
            "Iface\tDestination\tGateway\tFlags\neth0\t000012AC\t00000000\t0001\neth0\t00000000\t{raw:08X}\t0003\n"
        );
        let gateway: IpAddr = "172.18.0.1".parse().unwrap();
        assert_eq!(default_gateway(&routes), Some(gateway));

        let started = Settling { until: Instant::now() + SETTLING, gateway: Some(gateway) };
        assert!(started.hides(Some(gateway)));
        assert!(!started.hides("203.0.113.7".parse().ok()) && !started.hides(None));
        assert!(!Settling { until: Instant::now(), gateway: Some(gateway) }.hides(Some(gateway)));
    }
}
