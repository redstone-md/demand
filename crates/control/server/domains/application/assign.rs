//! A server's name: choosing it, changing it and removing it.

use voltrs::{Error, Result, log};

use super::apply::ip_or_unspecified;
use super::reconcile::{Outcome, record};
use super::{DomainService, Target};
use crate::app::now;
use crate::domains::domain::{DnsZone, DomainStatus, ServerDomain, check_name, check_record_names, desired, fqdn};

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

    /// Gives the server `name` in zone `zone_id` and applies its records at once, returning what was
    /// stored. A name held by a record Demand did not create is refused and changes nothing. The new name is
    /// stored before any record is written; a previous name keeps its records until the new one is applied,
    /// which may wait for the machine's address.
    pub async fn assign(&self, server_id: &str, zone_id: &str, name: &str) -> Result<(ServerDomain, DnsZone)> {
        let name = check_name(name)?;
        let _server = self.locks.server(server_id).await;
        // Read under the lock too, so the owner and address match what this change writes.
        let target = self.target(server_id).await?;
        // Read under the lock, which a zone's removal waits for, so a removed zone is never written to.
        let zone = match self.zones.get(zone_id).await? {
            Some(zone) if zone.owner_id == target.owner_id => zone,
            _ => return Err(Error::validation([("zoneId", "Choose one of the owner's zones.".to_owned())])),
        };
        let host = fqdn(&name, &zone.name)?;
        check_record_names(&host, &target.services)?;
        if self.domains.by_name(&zone.id, &name).await?.is_some_and(|other| other.server_id != server_id) {
            return Err(Error::validation([("name", format!("Another server already uses {host}."))]));
        }
        let (ip, port) = ip_or_unspecified(&target);
        self.claimed(&zone, server_id, &desired(&host, ip, port, &target.services)).await?;

        let previous = self.domains.get(server_id).await?;
        let same = previous.as_ref().is_some_and(|old| old.zone_id == zone.id && old.name == name);
        let mut domain = match previous.clone() {
            Some(domain) if same => domain,
            previous => {
                let mut retired = previous.as_ref().map(|old| old.retired.clone()).unwrap_or_default();
                retired.extend(previous.as_ref().filter(|old| !old.is_cleanup()).map(ServerDomain::retire));
                retired.retain(|old| old.zone_id != zone.id || old.name != name);
                let domain = ServerDomain {
                    server_id: server_id.to_owned(),
                    zone_id: zone.id.clone(),
                    name,
                    record_ids: Vec::new(),
                    applied_address: None,
                    status: DomainStatus::Pending,
                    message: None,
                    retired,
                    updated_at: now(),
                };
                self.domains.save(&domain).await?;
                domain
            }
        };
        let outcome = self.apply(&zone, &mut domain, &target).await;
        let refused = match &outcome {
            // Created between the check and the change.
            Outcome::Conflict(message) => Some(Error::validation([("name", message.clone())])),
            Outcome::Failed(message) if !same => Some(Error::bad_request(message.clone())),
            _ => None,
        };
        record(&mut domain, outcome);
        if domain.status == DomainStatus::Applied {
            self.clear_retired(&mut domain, &target.services).await;
        }
        domain.updated_at = now();
        match refused {
            Some(error) if !same => {
                self.restore(&zone, domain, previous, &target).await?;
                Err(error)
            }
            Some(error) => {
                self.domains.save(&domain).await?;
                Err(error)
            }
            None => {
                self.domains.save(&domain).await?;
                Ok((domain, zone))
            }
        }
    }

    /// Puts back the assignment a refused rename replaced. The refused name's records are deleted now; when
    /// that fails they are kept on the row as a retired name: of the previous assignment, or of a row with no
    /// current name when there was none, so a later pass deletes them and the refused name is never applied.
    async fn restore(
        &self,
        zone: &DnsZone,
        refused: ServerDomain,
        previous: Option<ServerDomain>,
        target: &Target,
    ) -> Result<()> {
        let server_id = &refused.server_id;
        let cleanup = self.release(zone, server_id, &refused.retire(), &target.services).await;
        if let Err(error) = &cleanup {
            log::warn(&format!("server {server_id}: records of refused {} kept: {}", refused.name, error.message()));
        }
        match (previous, cleanup) {
            (Some(previous), Ok(())) => self.domains.save(&previous).await,
            (None, Ok(())) => self.domains.delete(server_id).await,
            (Some(mut previous), Err(_)) => {
                previous.retired.push(refused.retire());
                self.domains.save(&previous).await
            }
            (None, Err(_)) => {
                let retired = vec![refused.retire()];
                self.domains.save(&ServerDomain::cleanup(server_id, retired, now())).await
            }
        }
    }

    /// Deletes the server's records and forgets its name. The name stays when a record cannot be deleted,
    /// so the remove can be retried.
    pub async fn unassign(&self, server_id: &str) -> Result<()> {
        let _server = self.locks.server(server_id).await;
        let Some(domain) = self.domains.get(server_id).await? else { return Ok(()) };
        let zone = self.zones.get(&domain.zone_id).await?;
        let services = match self.directory()?.target(server_id).await? {
            Some(target) => target.services,
            None => Vec::new(),
        };
        self.release_all(zone.as_ref(), &domain, &services).await?;
        self.domains.delete(server_id).await
    }
}
