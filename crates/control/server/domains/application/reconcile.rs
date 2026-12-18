//! Keeps each server's records equal to what its public address asks for, changing only what differs. Runs
//! after an owner's change, every few seconds for servers whose address moved, and on a slower beat for
//! every server, to put back records edited in the provider's dashboard.

use std::net::{IpAddr, SocketAddr};

use voltrs::{Result, log};

use super::{DomainService, Target};
use crate::app::now;
use crate::domains::domain::{
    DesiredRecord, DnsError, DnsProvider, DnsZone, DomainStatus, ExistingRecord, Ownership, ServerDomain, desired,
    fqdn, marker, names, ownership, plan, publishable,
};
use crate::servers::domain::PublicAddress;

/// What one pass did to a server's records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    /// Nothing to point at yet, with why.
    Waiting(String),
    /// A record Demand did not create holds the name.
    Conflict(String),
    Failed(String),
}

const WAITING: &str = "Waiting for the machine to connect; the records follow its address.";

impl DomainService {
    /// One pass over every server with a name. `full` compares with the provider even when the address
    /// did not move; otherwise only servers whose address changed are touched. A server that fails is
    /// logged and the pass goes on, so one broken zone does not stall every other server.
    pub async fn reconcile_all(&self, full: bool) -> Result<()> {
        let _changing = self.changing.lock().await;
        for domain in self.domains.all().await? {
            let server_id = domain.server_id.clone();
            if let Err(error) = self.reconcile(domain, full).await {
                log::warn(&format!("server {server_id}: DNS records not reconciled: {}", error.message()));
            }
        }
        Ok(())
    }

    /// Applies one server's records now, such as after its placement or bridge changed. A server without a
    /// name is left alone.
    pub async fn refresh(&self, server_id: &str) -> Result<()> {
        let _changing = self.changing.lock().await;
        match self.domains.get(server_id).await? {
            Some(domain) => self.reconcile(domain, true).await,
            None => Ok(()),
        }
    }

    /// One server's pass; the caller holds `changing`.
    async fn reconcile(&self, mut domain: ServerDomain, full: bool) -> Result<()> {
        let Some(zone) = self.zones.get(&domain.zone_id).await? else {
            return self.domains.delete(&domain.server_id).await;
        };
        let Some(target) = self.directory()?.target(&domain.server_id).await? else {
            // The server was deleted: its records go with it.
            self.release(&zone, &domain, &[]).await?;
            log::info(&format!("removed the records of deleted server {}", domain.server_id));
            return self.domains.delete(&domain.server_id).await;
        };
        let address = target.address.as_ref().and_then(endpoint);
        if !full && (address.is_none() || address == domain.applied_address) {
            return Ok(());
        }
        let before = domain.clone();
        let outcome = self.apply(&zone, &mut domain, &target).await;
        record(&mut domain, outcome);
        if domain != before {
            domain.updated_at = now();
            self.domains.save(&domain).await?;
        }
        Ok(())
    }

    /// Brings the server's records in `zone` to what `target` asks for and notes their ids in `domain`.
    pub(super) async fn apply(&self, zone: &DnsZone, domain: &mut ServerDomain, target: &Target) -> Outcome {
        let Some(address) = target.address.as_ref() else { return Outcome::Waiting(WAITING.to_owned()) };
        let Some(host) = address.host.as_deref() else { return Outcome::Waiting(WAITING.to_owned()) };
        let Ok(ip) = host.parse::<IpAddr>() else {
            return Outcome::Failed(format!("The server's address is the host name {host}; records need an IP."));
        };
        if !publishable(ip) {
            return Outcome::Failed(format!("The server's address {ip} cannot be reached from the internet."));
        }
        let port = address.port;
        let name = match fqdn(&domain.name, &zone.name) {
            Ok(name) => name,
            Err(error) => return Outcome::Failed(error.message().to_owned()),
        };
        let wanted = desired(&name, ip, port, &target.services);
        let result = async {
            let provider = self.provider(zone).map_err(|error| DnsError::Rejected(error.message().to_owned()))?;
            let existing = self.existing(provider.as_ref(), zone, &name, &target.services, domain).await?;
            let plan = match plan(&domain.server_id, &wanted, &existing) {
                Ok(plan) => plan,
                Err(name) => return Ok(Err(name)),
            };
            let comment = marker(&domain.server_id);
            if !plan.is_empty() {
                log::info(&format!(
                    "server {}: {} DNS records to create, {} to update, {} to delete",
                    domain.server_id,
                    plan.create.len(),
                    plan.update.len(),
                    plan.delete.len()
                ));
            }
            let mut ids = plan.keep.clone();
            for (id, record) in &plan.update {
                provider.update(&zone.zone_id, id, record, &comment).await?;
                ids.push(id.clone());
            }
            for record in &plan.create {
                ids.push(provider.create(&zone.zone_id, record, &comment).await?);
            }
            for id in &plan.delete {
                provider.delete(&zone.zone_id, id).await?;
            }
            Ok::<_, DnsError>(Ok(ids))
        }
        .await;
        match result {
            Ok(Ok(ids)) => {
                domain.record_ids = ids;
                domain.applied_address = Some(SocketAddr::new(ip, port).to_string());
                Outcome::Applied
            }
            Ok(Err(name)) => Outcome::Conflict(conflict(&name)),
            Err(error) => Outcome::Failed(error.to_string()),
        }
    }

    /// The records at the server's names, and those it created elsewhere, such as under an SRV service its
    /// game no longer uses.
    async fn existing(
        &self,
        provider: &dyn DnsProvider,
        zone: &DnsZone,
        host: &str,
        services: &[String],
        domain: &ServerDomain,
    ) -> std::result::Result<Vec<ExistingRecord>, DnsError> {
        let mut existing = Vec::new();
        for name in names(host, services) {
            existing.extend(provider.records(&zone.zone_id, &name).await?);
        }
        for id in &domain.record_ids {
            if !existing.iter().any(|record| &record.id == id)
                && let Some(record) = provider.record(&zone.zone_id, id).await?
            {
                existing.push(record);
            }
        }
        Ok(existing)
    }

    /// Whether a record Demand did not create for this server holds one of `wanted`'s names.
    pub(super) async fn claimed(&self, zone: &DnsZone, server_id: &str, wanted: &[DesiredRecord]) -> Result<()> {
        let provider = self.provider(zone)?;
        let mut existing = Vec::new();
        for record in wanted {
            existing.extend(provider.records(&zone.zone_id, &record.name).await.map_err(super::dns)?);
        }
        plan(server_id, wanted, &existing)
            .map(drop)
            .map_err(|name| voltrs::Error::validation([("name", conflict(&name))]))
    }

    /// Deletes the server's records: those it noted, and any at its host name it created and did not note,
    /// such as after a crash between a create and the save. Records of others are never deleted.
    pub(super) async fn release(&self, zone: &DnsZone, domain: &ServerDomain, services: &[String]) -> Result<()> {
        let provider = self.provider(zone)?;
        let host = fqdn(&domain.name, &zone.name)?;
        let mut found = Vec::new();
        for id in &domain.record_ids {
            found.extend(provider.record(&zone.zone_id, id).await.map_err(super::dns)?);
        }
        for name in names(&host, services) {
            found.extend(provider.records(&zone.zone_id, &name).await.map_err(super::dns)?);
        }
        let mut deleted = Vec::new();
        for record in found.iter().filter(|record| ownership(record, &domain.server_id) == Ownership::Ours) {
            if !deleted.contains(&record.id) {
                provider.delete(&zone.zone_id, &record.id).await.map_err(super::dns)?;
                deleted.push(record.id.clone());
            }
        }
        Ok(())
    }
}

/// Stores an outcome on the row. While the machine is offline, applied records stay applied: they still
/// point where the server last ran.
pub(super) fn record(domain: &mut ServerDomain, outcome: Outcome) {
    let (status, message) = match outcome {
        Outcome::Applied => (DomainStatus::Applied, None),
        Outcome::Waiting(_) if domain.status == DomainStatus::Applied => (DomainStatus::Applied, None),
        Outcome::Waiting(message) => (DomainStatus::Pending, Some(message)),
        Outcome::Conflict(message) | Outcome::Failed(message) => (DomainStatus::Error, Some(message)),
    };
    domain.status = status;
    domain.message = message;
}

/// The address as `applied_address` spells it; `None` while it is unknown.
pub(super) fn endpoint(address: &PublicAddress) -> Option<String> {
    let host = address.host.as_deref()?;
    Some(match host.parse::<IpAddr>() {
        Ok(ip) => SocketAddr::new(ip, address.port).to_string(),
        Err(_) => format!("{host}:{}", address.port),
    })
}

fn conflict(name: &str) -> String {
    format!("{name} already has a record Demand did not create. Delete it in the DNS provider, or choose another name.")
}
