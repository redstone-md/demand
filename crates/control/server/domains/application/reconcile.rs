//! Keeps each server's records equal to what its public address asks for, changing only what differs. Runs
//! after an owner's change, every few seconds for servers whose address moved or whose change is not done,
//! and on a slower beat for every server, to put back records edited in the provider's dashboard.

use std::net::{IpAddr, SocketAddr};

use voltrs::{Result, log};

use super::DomainService;
use crate::app::now;
use crate::domains::domain::{BY_COUNTRY, DomainStatus, ServerDomain, publishable};
use crate::servers::domain::PublicAddress;

/// What one pass did to a server's records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    /// Applied, but something is left for the owner to do.
    Partly(String),
    /// Nothing to point at yet, with why.
    Waiting(String),
    /// A record Demand did not create holds the name.
    Conflict(String),
    Failed(String),
}

/// How long a server whose last change failed waits before the quick beat tries it again.
const RETRY_AFTER: i64 = 60;

impl DomainService {
    /// One pass over every server with a name. `full` compares with the provider even when nothing seems to
    /// have changed. Each server is changed under its own lock, so an owner's save waits for one server at
    /// most; a server that fails is logged and the pass goes on.
    pub async fn reconcile_all(&self, full: bool) -> Result<()> {
        for domain in self.domains.all().await? {
            let (id, server_id) = (domain.id, domain.server_id);
            let _server = self.locks.server(&server_id).await;
            // Read again under the lock: an owner may have changed or removed it meanwhile.
            let domain = match self.domains.get(&id).await {
                Ok(Some(domain)) => domain,
                Ok(None) => continue,
                Err(error) => {
                    log::warn(&format!("server {server_id}: DNS row not read: {}", error.message()));
                    continue;
                }
            };
            if let Err(error) = self.reconcile(domain, full).await {
                log::warn(&format!("server {server_id}: DNS records not reconciled: {}", error.message()));
            }
        }
        Ok(())
    }

    /// Applies the records of one server's names now, such as after its placement or a bridge changed. A server
    /// without a name is left alone; one that fails does not keep the others from being applied.
    pub async fn refresh(&self, server_id: &str) -> Result<()> {
        let _server = self.locks.server(server_id).await;
        let mut failed = Ok(());
        for domain in self.domains.of_server(server_id).await? {
            if domain.leads_to.as_deref() == Some(BY_COUNTRY) {
                // Its bridges hear of the change first.
                self.hurry.notify_one();
                continue;
            }
            failed = failed.and(self.reconcile(domain, true).await);
        }
        failed
    }

    /// One name's pass; the caller holds the server's lock.
    async fn reconcile(&self, mut domain: ServerDomain, full: bool) -> Result<()> {
        if domain.is_cleanup() {
            // Only records to delete, by their ids: no live server is needed.
            self.release_all(None, &domain, &[]).await?;
            return self.domains.delete(&domain.id).await;
        }
        let zone = self.zones.get(&domain.zone_id).await?;
        let Some(target) = self.directory()?.target(&domain.server_id, domain.leads_to.as_deref()).await? else {
            // The server was deleted: its records go with it.
            self.release_all(zone.as_ref(), &domain, &[]).await?;
            log::info(&format!("removed the records of deleted server {}", domain.server_id));
            return self.domains.delete(&domain.id).await;
        };
        let Some(zone) = zone else {
            self.release_all(None, &domain, &target.services).await?;
            return self.domains.delete(&domain.id).await;
        };
        let address = target.points_at();
        let waits = now() - domain.updated_at < RETRY_AFTER;
        let settled = match domain.status {
            DomainStatus::Applied => {
                domain.retired.is_empty()
                    && (address.is_none() || address == domain.applied_address)
                    && (domain.message.is_none() || waits)
            }
            // Nothing to point at yet.
            DomainStatus::Pending => address.is_none(),
            DomainStatus::Error => waits,
        };
        if !full && settled {
            return Ok(());
        }
        let before = domain.clone();
        let outcome = self.apply(&zone, &mut domain, &target, None).await;
        record(&mut domain, outcome);
        if domain.status == DomainStatus::Applied {
            self.clear_retired(&mut domain, &target.services).await;
        }
        if domain != before || domain.status == DomainStatus::Error || domain.message.is_some() {
            domain.updated_at = now();
            self.domains.save(&domain).await?;
        }
        Ok(())
    }
}

/// Stores an outcome on the row. While the machine is offline, applied records stay applied: they still
/// point where the server last ran.
pub(super) fn record(domain: &mut ServerDomain, outcome: Outcome) {
    let (status, message) = match outcome {
        Outcome::Applied => (DomainStatus::Applied, None),
        Outcome::Partly(message) => (DomainStatus::Applied, Some(message)),
        Outcome::Waiting(_) if domain.status == DomainStatus::Applied => (DomainStatus::Applied, None),
        Outcome::Waiting(message) => (DomainStatus::Pending, Some(message)),
        Outcome::Conflict(message) | Outcome::Failed(message) => (DomainStatus::Error, Some(message)),
    };
    domain.status = status;
    domain.message = message;
}

/// The IP in a host, which may be an IPv6 address in brackets.
pub fn host_ip(host: &str) -> Option<IpAddr> {
    host.strip_prefix('[').and_then(|host| host.strip_suffix(']')).unwrap_or(host).parse().ok()
}

/// Whether records can point at `host`: an IP reachable from the internet.
pub fn reachable(host: &str) -> bool {
    host_ip(host).is_some_and(publishable)
}

/// The address as `applied_address` spells it; `None` while it is unknown.
pub fn endpoint(address: &PublicAddress) -> Option<String> {
    let host = address.host.as_deref()?;
    Some(match host_ip(host) {
        Some(ip) => SocketAddr::new(ip, address.port).to_string(),
        None => format!("{host}:{}", address.port),
    })
}

pub(super) fn conflict(name: &str) -> String {
    format!("{name} already has a record Demand did not create. Delete it in the DNS provider, or choose another name.")
}
