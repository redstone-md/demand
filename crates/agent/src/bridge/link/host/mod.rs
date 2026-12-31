//! The game machine's end of links: for each bridge in front of its servers the agent keeps a few links
//! open and connects every stream the bridge opens to the game it names.

mod keeper;
mod leave;
mod stream;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, RwLock};

use demand_protocol::v1::{TunnelSet, TunnelSpec};
use tokio::sync::watch;

use super::tls::Credentials;
use super::{DEFAULT_LINKS, MAX_LINKS};
use crate::bridge::proxy::ProxiedPorts;
use leave::Controls;

/// What a bridge may reach on this machine, by server id. A stream for any other server is refused.
pub(super) type Targets = Arc<RwLock<HashMap<String, Target>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub port: u16,
    pub proxy_protocol: bool,
    /// The server leaves for Steam from another bridge.
    pub extra: bool,
}

/// A bridge, as the machine dials it.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(super) struct Dial {
    pub address: String,
    pub name: String,
}

/// The links to one bridge: one keeper task per link.
struct Bridge {
    targets: Targets,
    controls: Controls,
    keepers: Vec<watch::Sender<bool>>,
}

impl Bridge {
    /// Tells every keeper to drain and stop.
    fn stop(self) {
        for keeper in self.keepers {
            let _ = keeper.send(true);
        }
    }
}

/// The links this machine keeps to bridges.
pub struct Links {
    credentials: Credentials,
    proxied: ProxiedPorts,
    bridges: Mutex<HashMap<Dial, Bridge>>,
    /// Servers whose bridge has no known address; `None` until the control server has said which bridges there are.
    without_address: Mutex<Option<HashSet<String>>>,
}

impl Links {
    pub fn new(credentials: Credentials, proxied: ProxiedPorts) -> Self {
        Self { credentials, proxied, bridges: Mutex::default(), without_address: Mutex::default() }
    }

    /// Keeps links to exactly the bridges in `set`. A bridge whose servers change keeps its links; links
    /// that are no longer wanted drain first.
    pub fn apply(&self, set: TunnelSet) {
        let wanted = group(&set.tunnels);
        let proxied = set.tunnels.iter().filter(|spec| spec.proxy_protocol);
        self.proxied.set("links", proxied.filter_map(|spec| u16::try_from(spec.local_port).ok()).collect());
        let mut bridges = self.bridges.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let gone: Vec<Dial> = bridges.keys().filter(|dial| !wanted.contains_key(*dial)).cloned().collect();
        for dial in gone {
            if let Some(bridge) = bridges.remove(&dial) {
                bridge.stop();
            }
        }
        for (dial, (targets, count)) in wanted {
            let bridge = bridges.entry(dial.clone()).or_insert_with(|| Bridge {
                targets: Targets::default(),
                controls: Controls::default(),
                keepers: Vec::new(),
            });
            *bridge.targets.write().unwrap_or_else(std::sync::PoisonError::into_inner) = targets;
            while bridge.keepers.len() > count {
                if let Some(extra) = bridge.keepers.pop() {
                    let _ = extra.send(true);
                }
            }
            while bridge.keepers.len() < count {
                let (stop, stopped) = watch::channel(false);
                let (targets, controls) = (bridge.targets.clone(), bridge.controls.clone());
                let keeper = keeper::Keeper::new(dial.clone(), targets, controls, self.credentials.clone());
                tokio::spawn(keeper.run(stopped));
                bridge.keepers.push(stop);
            }
        }
        let mut without_address = self.without_address.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *without_address = Some(set.without_address.into_iter().collect());
    }
}

/// Specs by bridge, with the servers each may reach and the number of links: the largest asked for.
fn group(specs: &[TunnelSpec]) -> HashMap<Dial, (HashMap<String, Target>, usize)> {
    let mut grouped: HashMap<Dial, (HashMap<String, Target>, usize)> = HashMap::new();
    for spec in specs {
        let Ok(port) = u16::try_from(spec.local_port) else { continue };
        let dial = Dial { address: spec.bridge_address.clone(), name: spec.bridge_name.clone() };
        let links = match usize::try_from(spec.links).unwrap_or(0) {
            0 => DEFAULT_LINKS,
            links => links.min(MAX_LINKS),
        };
        let entry = grouped.entry(dial).or_default();
        entry.0.insert(spec.server_id.clone(), Target { port, proxy_protocol: spec.proxy_protocol, extra: spec.extra });
        entry.1 = entry.1.max(links);
    }
    grouped
}
