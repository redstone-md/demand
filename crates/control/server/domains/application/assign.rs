//! A server's name: choosing it, changing it and removing it.

use std::net::{IpAddr, Ipv4Addr};

use voltrs::{Error, Result, log};

use super::reconcile::{Outcome, record};
use super::{DomainService, Target};
use crate::app::now;
use crate::domains::domain::{DnsZone, DomainStatus, ServerDomain, check_name, desired, fqdn};

impl DomainService {
    /// The server's name and its zone, if it has one.
    pub async fn assignment(&self, server_id: &str) -> Result<Option<(ServerDomain, DnsZone)>> {
        let Some(domain) = self.domains.get(server_id).await? else { return Ok(None) };
        Ok(self.zones.get(&domain.zone_id).await?.map(|zone| (domain, zone)))
    }

    /// The SRV services and public address the server's records would use, for previews.
    pub async fn target(&self, server_id: &str) -> Result<Target> {
        self.directory()?.target(server_id).await?.ok_or_else(Error::not_found)
    }

    /// Gives the server `name` in zone `zone_id` and applies its records at once. A name held by a record
    /// Demand did not create is refused and changes nothing. A previous name loses its records only once
    /// the new one is applied, or waits for the machine's address.
    pub async fn assign(&self, server_id: &str, zone_id: &str, name: &str) -> Result<ServerDomain> {
        let target = self.target(server_id).await?;
        let zone = match self.zones.get(zone_id).await? {
            Some(zone) if zone.owner_id == target.owner_id => zone,
            _ => return Err(Error::validation([("zoneId", "Choose one of the owner's zones.".to_owned())])),
        };
        let name = check_name(name)?;
        let host = fqdn(&name, &zone.name)?;
        let _changing = self.changing.lock().await;
        if self.domains.by_name(&zone.id, &name).await?.is_some_and(|other| other.server_id != server_id) {
            return Err(Error::validation([("name", format!("Another server already uses {host}."))]));
        }
        // Checked before any change, with a stand-in address when the machine is offline: the address
        // decides between A and AAAA, and both are refused alike.
        let address = target.address.as_ref();
        let ip = address.and_then(|address| address.host.as_deref()?.parse().ok());
        let ip = ip.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        let port = address.map_or(0, |address| address.port);
        self.claimed(&zone, server_id, &desired(&host, ip, port, &target.services)).await?;

        let previous = self.domains.get(server_id).await?;
        let same = previous.as_ref().is_some_and(|old| old.zone_id == zone.id && old.name == name);
        let mut domain = match previous.clone().filter(|_| same) {
            Some(domain) => domain,
            None => ServerDomain {
                server_id: server_id.to_owned(),
                zone_id: zone.id.clone(),
                name,
                record_ids: Vec::new(),
                applied_address: None,
                status: DomainStatus::Pending,
                message: None,
                updated_at: now(),
            },
        };
        // The new name is applied first: the old one keeps its records until the new one works.
        let outcome = self.apply(&zone, &mut domain, &target).await;
        let refused = match &outcome {
            // Created between the check and the change.
            Outcome::Conflict(message) => Some(Error::validation([("name", message.clone())])),
            Outcome::Failed(message) if !same => Some(Error::bad_request(message.clone())),
            _ => None,
        };
        if let Some(error) = refused {
            if !same && let Err(cleanup) = self.release(&zone, &domain, &target.services).await {
                log::warn(&format!("server {server_id}: records of the refused name kept: {}", cleanup.message()));
            }
            return Err(error);
        }
        record(&mut domain, outcome);
        domain.updated_at = now();
        self.domains.save(&domain).await?;
        if let Some(old) = previous.filter(|_| !same)
            && let Some(old_zone) = self.zones.get(&old.zone_id).await?
            && let Err(error) = self.release(&old_zone, &old, &target.services).await
        {
            // The new name stands; the old records carry the marker, so the operator can find them.
            log::warn(&format!("server {server_id}: records of {} kept: {}", old.name, error.message()));
        }
        Ok(domain)
    }

    /// Deletes the server's records and forgets its name.
    pub async fn unassign(&self, server_id: &str) -> Result<()> {
        let _changing = self.changing.lock().await;
        let Some(domain) = self.domains.get(server_id).await? else { return Ok(()) };
        if let Some(zone) = self.zones.get(&domain.zone_id).await? {
            let services = match self.directory()?.target(server_id).await? {
                Some(target) => target.services,
                None => Vec::new(),
            };
            self.release(&zone, &domain, &services).await?;
        }
        self.domains.delete(server_id).await
    }
}
