//! The entrance: the owner's always-on machine where every server gets a public port for life, wherever it runs.

use async_trait::async_trait;
use voltrs::Result;

/// What the owner said about a machine as an entrance. Kept once it was one, for servers whose address is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entrance {
    pub machine_id: String,
    pub owner_id: String,
    /// New servers get their address there; at most one of an owner's machines is open.
    pub open: bool,
    /// The name or address players use; `None` takes the one the machine is seen at.
    pub public_host: Option<String>,
}

#[async_trait]
pub trait EntranceRepository: Send + Sync {
    async fn entrance(&self, machine_id: &str) -> Result<Option<Entrance>>;
    async fn entrances_of(&self, owner_id: &str) -> Result<Vec<Entrance>>;
    /// Creates or replaces what is known of the machine; opening it closes the owner's other ones.
    async fn save_entrance(&self, entrance: &Entrance) -> Result<()>;
}

/// Whether players anywhere could reach `host`: a full domain name or a public address, not one of a home network.
pub fn is_public(host: &str) -> bool {
    match url::Host::parse(host) {
        Ok(url::Host::Domain(name)) => {
            let local = [".local", ".lan", ".home", ".internal", ".localhost", ".localdomain", ".arpa", ".test"];
            name.contains('.') && !local.iter().any(|end| name.ends_with(end))
        }
        Ok(url::Host::Ipv4(ip)) => {
            let shared = ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]);
            !(ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || shared)
        }
        Ok(url::Host::Ipv6(ip)) => {
            !(ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local())
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_host_the_internet_can_reach_opens_an_entrance_by_itself() {
        for host in ["play.example.com", "203.0.113.7", "[2001:db8::1]"] {
            assert!(is_public(host), "{host}");
        }
        for host in ["localhost", "nas", "nas.local", "192.168.1.5", "100.100.1.1", "127.0.0.1", "[fd00::1]"] {
            assert!(!is_public(host), "{host}");
        }
    }
}
