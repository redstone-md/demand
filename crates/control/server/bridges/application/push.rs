//! Telling machines what changed. Every push sends a whole set, so a lost or reordered message is fixed by
//! the next one, and an offline machine gets the current set when it connects.

use demand_protocol::v1::{ControlMessage, control_message};
use voltrs::{Result, log};

use super::BridgeService;
use crate::bridges::domain::Bridge;

impl BridgeService {
    /// Sends bridge machine `machine_id` every bridge it serves.
    pub(super) async fn push_bridges(&self, machine_id: &str) {
        let _turn = self.pushing.lock().await;
        let sent = async {
            let set = self.bridge_set(machine_id).await?;
            self.send(machine_id, control_message::Body::BridgeSet(set)).await
        };
        if let Err(error) = sent.await {
            log::error(&format!("bridges of machine {machine_id}: {}", error.message()));
        }
    }

    /// Sends game machine `host_id` the bridges it keeps links to.
    pub(super) async fn push_tunnels(&self, host_id: &str) {
        let _turn = self.pushing.lock().await;
        let sent = async {
            let set = self.tunnel_set(host_id).await?;
            self.send(host_id, control_message::Body::TunnelSet(set)).await
        };
        if let Err(error) = sent.await {
            log::error(&format!("tunnels of machine {host_id}: {}", error.message()));
        }
    }

    /// A machine that just connected gets its sets, bridges in front of its servers learn its state, and
    /// game machines that keep links to it learn its address.
    pub(super) async fn machine_connected(&self, machine_id: &str) -> Result<()> {
        let served = self.bridges.on_machine(machine_id).await?;
        if !served.is_empty() {
            self.push_bridges(machine_id).await;
        }
        let mut hosts = Vec::new();
        for bridge in &served {
            if let Some(host) = self.servers()?.find(&bridge.server_id).await?.and_then(|server| server.machine_id) {
                hosts.push(host);
            }
        }
        hosts.sort_unstable();
        hosts.dedup();
        for host in hosts.iter().filter(|host| host.as_str() != machine_id) {
            self.push_tunnels(host).await;
        }
        let hosted = self.hosted_on(machine_id).await?;
        // Even an empty set: until it comes, the agent does not know whether its servers have bridges.
        self.push_tunnels(machine_id).await;
        self.push_bridges_of(&hosted).await;
        Ok(())
    }

    /// A machine went away: bridges in front of its servers now treat them as sleeping.
    pub(super) async fn machine_disconnected(&self, machine_id: &str) -> Result<()> {
        let hosted = self.hosted_on(machine_id).await?;
        self.push_bridges_of(&hosted).await;
        Ok(())
    }

    /// A server's phase changed, or a job on its world began or ended: its bridge forwards, turns players away
    /// or wakes it accordingly, and a knock that waited for this starts it.
    pub(super) async fn server_moved_on(&self, server_id: &str) -> Result<()> {
        self.push_ways(server_id).await?;
        self.settle(server_id).await
    }

    /// Bridges whose server runs on `machine_id`.
    async fn hosted_on(&self, machine_id: &str) -> Result<Vec<Bridge>> {
        let mut hosted = Vec::new();
        for bridge in self.bridges.all().await? {
            let server = self.servers()?.find(&bridge.server_id).await?;
            if server.is_some_and(|server| server.machine_id.as_deref() == Some(machine_id)) {
                hosted.push(bridge);
            }
        }
        Ok(hosted)
    }

    /// Sends every machine that is a bridge of the server what it serves.
    pub(super) async fn push_ways(&self, server_id: &str) -> Result<()> {
        let bridges = self.bridges.of_server(server_id).await?;
        self.push_bridges_of(&bridges).await;
        Ok(())
    }

    pub(super) async fn push_bridges_of(&self, bridges: &[Bridge]) {
        let mut machines: Vec<&str> = bridges.iter().map(|bridge| bridge.machine_id.as_str()).collect();
        machines.sort_unstable();
        machines.dedup();
        for machine_id in machines {
            self.push_bridges(machine_id).await;
        }
    }

    /// Sends to a connected machine; an offline one gets the set when it connects.
    async fn send(&self, machine_id: &str, body: control_message::Body) -> Result<()> {
        let machines = self.machines()?;
        if machines.live().outbound(machine_id).is_none() {
            return Ok(());
        }
        machines.send(machine_id, ControlMessage { body: Some(body) }).await
    }
}
