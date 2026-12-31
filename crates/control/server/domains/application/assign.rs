//! A server's name: choosing it, changing it and removing it.

use voltrs::{Error, Result, log};

use super::apply::ip_or_unspecified;
use super::by_country::check_by_country;
use super::reconcile::{Outcome, record};
use super::{DomainService, Target};
use crate::app::now;
use crate::domains::domain::{
    DnsZone, DomainStatus, MAX_NAMES, RetiredName, ServerDomain, check_name, check_record_names, desired, fqdn,
};

/// Which of a server's names a change is about.
#[derive(Clone, Copy, Debug)]
pub enum Which<'a> {
    /// Its oldest one, made if it has none.
    First,
    This(&'a str),
    New,
}

impl<'a> From<Option<&'a str>> for Which<'a> {
    fn from(id: Option<&'a str>) -> Self {
        id.map_or(Self::First, Self::This)
    }
}

/// A name as an owner asks for it.
#[derive(Clone, Copy, Debug)]
pub struct NameDraft<'a> {
    pub id: Which<'a>,
    pub zone_id: &'a str,
    /// The labels before the zone.
    pub name: &'a str,
    /// The further bridge it points at, or `BY_COUNTRY`; `None` for the server's own address.
    pub leads_to: Option<&'a str>,
}

impl DomainService {
    /// The server's names with their zones, oldest first.
    pub async fn assignments(&self, server_id: &str) -> Result<Vec<(ServerDomain, DnsZone)>> {
        let mut found = Vec::new();
        for domain in self.domains.of_server(server_id).await? {
            if let Some(zone) = self.zones.get(&domain.zone_id).await? {
                found.push((domain, zone));
            }
        }
        Ok(found)
    }

    /// The further bridge the server's name `which` leads to now.
    pub async fn leads_to(&self, server_id: &str, which: Which<'_>) -> Result<Option<String>> {
        Ok(self.chosen(server_id, which).await?.and_then(|domain| domain.leads_to))
    }

    /// The SRV services and public address the server's records would use, for previews.
    pub async fn target(&self, server_id: &str, leads_to: Option<&str>) -> Result<Target> {
        self.directory()?.target(server_id, leads_to).await?.ok_or_else(Error::not_found)
    }

    /// Gives the server a name, or changes the one `draft` says, and applies its records at once, returning what was
    /// stored. A name held by a record Demand did not create is refused and changes nothing. The new name is
    /// stored before any record is written; a previous name keeps its records until the new one is applied,
    /// which may wait for the machine's address.
    pub async fn assign(&self, server_id: &str, draft: NameDraft<'_>) -> Result<(ServerDomain, DnsZone)> {
        let name = check_name(draft.name)?;
        let leads_to = draft.leads_to.map(str::to_owned);
        let _server = self.locks.server(server_id).await;
        let previous = self.chosen(server_id, draft.id).await?;
        let id = match &previous {
            Some(domain) => domain.id.clone(),
            None if self.domains.of_server(server_id).await?.is_empty() => server_id.to_owned(),
            None => uuid::Uuid::now_v7().to_string(),
        };
        let id = id.as_str();
        // Read under the lock too, so the owner and address match what this change writes.
        let target = self.target(server_id, draft.leads_to).await?;
        // Read under the lock, which a zone's removal waits for, so a removed zone is never written to.
        let zone = match self.zones.get(draft.zone_id).await? {
            Some(zone) if zone.owner_id == target.owner_id => zone,
            _ => return Err(Error::validation([("zoneId", "Choose one of the owner's zones.".to_owned())])),
        };
        let host = fqdn(&name, &zone.name)?;
        check_record_names(&host, &target.services)?;
        if let Some(other) = self.domains.by_name(&zone.id, &name).await?.filter(|other| other.id != id) {
            let message = match other.server_id == server_id {
                true => "This server already has this name.".to_owned(),
                false => format!("Another server already uses {host}."),
            };
            return Err(Error::validation([("name", message)]));
        }
        let wanted = if target.ways.is_empty() {
            let (ip, port) = ip_or_unspecified(&target);
            desired(&host, ip, port, &target.services)
        } else {
            check_by_country(&name)?;
            target.hand_over_of(&host)
        };
        self.claimed(&zone, id, &wanted).await?;

        if let Some(mut domain) = previous.clone().filter(|old| old.zone_id == zone.id && old.name == name) {
            domain.leads_to = leads_to;
            let outcome = self.first(&zone, &mut domain, &target, None).await;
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
        let mut journal = previous.clone().unwrap_or_else(|| ServerDomain::cleanup(id, server_id, Vec::new(), now()));
        let matching = |old: &RetiredName| old.zone_id == zone.id && old.name == name;
        // A name the server gave up and takes back keeps the ids of the records it still has.
        let kept: Vec<String> =
            journal.retired.iter().find(|old| matching(old)).map(|old| old.record_ids.clone()).unwrap_or_default();
        if !journal.retired.iter().any(matching) {
            journal.retired.push(RetiredName {
                zone_id: zone.id.clone(),
                name: name.clone(),
                record_ids: Vec::new(),
                leads_to: leads_to.clone(),
            });
        }
        self.domains.save(&journal).await?;

        let mut retired: Vec<RetiredName> = journal.retired.iter().filter(|old| !matching(old)).cloned().collect();
        retired.extend(previous.as_ref().filter(|old| !old.is_cleanup()).map(ServerDomain::retire));
        let mut domain = ServerDomain {
            id: id.to_owned(),
            server_id: server_id.to_owned(),
            leads_to,
            zone_id: zone.id.clone(),
            name: name.clone(),
            record_ids: kept.clone(),
            applied_address: None,
            status: DomainStatus::Pending,
            message: None,
            retired,
            updated_at: now(),
        };
        let outcome = self.first(&zone, &mut domain, &target, Some(&mut journal)).await;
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
        self.roll_back(&zone, id, previous, &created, &name).await;
        Err(error)
    }

    /// Deletes the records this attempt created for a refused name, never those it had before, and puts the
    /// previous row back. When that fails the stored journal stays, so a later pass deletes them.
    async fn roll_back(
        &self,
        zone: &DnsZone,
        id: &str,
        previous: Option<ServerDomain>,
        created: &[String],
        name: &str,
    ) {
        let restored = async {
            self.delete_ours(zone, id, created).await?;
            match previous {
                Some(previous) => self.domains.save(&previous).await,
                None => self.domains.delete(id).await,
            }
        };
        if let Err(error) = restored.await {
            log::warn(&format!("domain {id}: records of refused {name} kept for cleanup: {}", error.message()));
        }
    }

    /// Deletes the records of the server's name `id`, or of its first one, and forgets it. The name stays when a
    /// record cannot be deleted, so the remove can be retried.
    pub async fn unassign(&self, server_id: &str, id: Option<&str>) -> Result<()> {
        let _server = self.locks.server(server_id).await;
        let Some(domain) = self.chosen(server_id, Which::from(id)).await? else { return Ok(()) };
        let zone = self.zones.get(&domain.zone_id).await?;
        let services = match self.directory()?.target(server_id, None).await? {
            Some(target) => target.services,
            None => Vec::new(),
        };
        self.release_all(zone.as_ref(), &domain, &services).await?;
        self.domains.delete(&domain.id).await
    }

    /// The row `which` means; `None` when a new one is to be made. Not found for one of another server.
    async fn chosen(&self, server_id: &str, which: Which<'_>) -> Result<Option<ServerDomain>> {
        let mut own = self.domains.of_server(server_id).await?;
        match which {
            Which::First => {
                let named = own.iter().position(|domain| !domain.is_cleanup()).unwrap_or_default();
                Ok((!own.is_empty()).then(|| own.remove(named)))
            }
            Which::This(id) => own.into_iter().find(|domain| domain.id == id).map(Some).ok_or_else(Error::not_found),
            // A row that only waits for its records to be deleted is no name.
            Which::New if own.iter().filter(|domain| !domain.is_cleanup()).count() >= MAX_NAMES => {
                Err(Error::validation([("name", format!("A server has at most {MAX_NAMES} names."))]))
            }
            Which::New => Ok(None),
        }
    }
}
