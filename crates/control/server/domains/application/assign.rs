//! A server's name: choosing it, changing it and removing it.

use voltrs::{Error, Result, log};

use super::apply::ip_or_unspecified;
use super::reconcile::{Outcome, record};
use super::{DomainService, Target};
use crate::app::now;
use crate::domains::domain::{
    DnsZone, DomainStatus, RetiredName, ServerDomain, check_name, check_record_names, desired, fqdn,
};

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
        if let Some(mut domain) = previous.clone().filter(|old| old.zone_id == zone.id && old.name == name) {
            let outcome = self.apply(&zone, &mut domain, &target, None).await;
            let conflict = match &outcome {
                Outcome::Conflict(message) => Some(Error::validation([("name", message.clone())])),
                _ => None,
            };
            record(&mut domain, outcome);
            if domain.status == DomainStatus::Applied {
                self.clear_retired(&mut domain, &target.services).await;
            }
            domain.updated_at = now();
            self.domains.save(&domain).await?;
            return match conflict {
                Some(error) => Err(error),
                None => Ok((domain, zone)),
            };
        }

        // Until the new name is accepted, the stored row keeps the previous assignment and lists the new name
        // only as records to delete, so nothing that fails below can leave it applied by a later pass.
        let mut journal = previous.clone().unwrap_or_else(|| ServerDomain::cleanup(server_id, Vec::new(), now()));
        let matching = |old: &RetiredName| old.zone_id == zone.id && old.name == name;
        // A name the server gave up and takes back keeps the ids of the records it still has.
        let kept: Vec<String> =
            journal.retired.iter().find(|old| matching(old)).map(|old| old.record_ids.clone()).unwrap_or_default();
        if !journal.retired.iter().any(matching) {
            journal.retired.push(RetiredName { zone_id: zone.id.clone(), name: name.clone(), record_ids: Vec::new() });
        }
        self.domains.save(&journal).await?;

        let mut retired: Vec<RetiredName> = journal.retired.iter().filter(|old| !matching(old)).cloned().collect();
        retired.extend(previous.as_ref().filter(|old| !old.is_cleanup()).map(ServerDomain::retire));
        let mut domain = ServerDomain {
            server_id: server_id.to_owned(),
            zone_id: zone.id.clone(),
            name: name.clone(),
            record_ids: kept.clone(),
            applied_address: None,
            status: DomainStatus::Pending,
            message: None,
            retired,
            updated_at: now(),
        };
        let outcome = self.apply(&zone, &mut domain, &target, Some(&mut journal)).await;
        let refused = match &outcome {
            // Created between the check and the change.
            Outcome::Conflict(message) => Some(Error::validation([("name", message.clone())])),
            Outcome::Failed(message) => Some(Error::bad_request(message.clone())),
            _ => None,
        };
        record(&mut domain, outcome);
        domain.updated_at = now();
        // Accepted only once this save is: then the new name is the server's.
        let error = match refused {
            Some(error) => error,
            None => match self.domains.save(&domain).await {
                Ok(()) => {
                    if domain.status == DomainStatus::Applied {
                        self.clear_retired(&mut domain, &target.services).await;
                        domain.updated_at = now();
                        // The name is already the server's; the reconciler retries what is left to clean up.
                        if let Err(error) = self.domains.save(&domain).await {
                            log::error(&format!(
                                "server {server_id}: retired names cleared but not saved: {}",
                                error.message()
                            ));
                        }
                    }
                    return Ok((domain, zone));
                }
                Err(error) => error,
            },
        };
        let created: Vec<String> = domain.record_ids.iter().filter(|id| !kept.contains(id)).cloned().collect();
        self.roll_back(&zone, server_id, previous, &created, &name).await;
        Err(error)
    }

    /// Deletes the records this attempt created for a refused name, never those it had before, and puts the
    /// previous row back. When that fails the stored journal stays, so a later pass deletes them.
    async fn roll_back(
        &self,
        zone: &DnsZone,
        server_id: &str,
        previous: Option<ServerDomain>,
        created: &[String],
        name: &str,
    ) {
        let restored = async {
            self.delete_ours(zone, server_id, created).await?;
            match previous {
                Some(previous) => self.domains.save(&previous).await,
                None => self.domains.delete(server_id).await,
            }
        };
        if let Err(error) = restored.await {
            log::warn(&format!("server {server_id}: records of refused {name} kept for cleanup: {}", error.message()));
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
