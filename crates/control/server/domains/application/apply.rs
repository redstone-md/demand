//! Writing one server's records to the provider: only what differs from what its address asks for.

use std::net::IpAddr;

use voltrs::log;

use super::reconcile::{Outcome, conflict, host_ip};
use super::{DomainService, Target};
use crate::domains::domain::{
    DesiredRecord, DnsError, DnsProvider, DnsZone, ExistingRecord, Ownership, ServerDomain, check_record_names,
    desired, fqdn, marker, names, ownership, plan, publishable,
};

const WAITING: &str = "Waiting for the machine to connect; the records follow its address.";

/// Why a pass stopped before it finished.
enum Stop {
    Dns(DnsError),
    /// A record at this name stopped being Demand's, or was never Demand's.
    Taken(String),
    /// A created record's id could not be stored.
    Store(String),
}

impl From<DnsError> for Stop {
    fn from(error: DnsError) -> Self {
        Self::Dns(error)
    }
}

impl DomainService {
    /// Brings the server's records in `zone` to what `target` asks for and notes their ids in `domain`. Each
    /// created id is saved at once, and a failed save stops the change: on `domain`'s own row, or, for a name
    /// not yet accepted, on `journal`, the stored row that lists that name as records to delete.
    pub(super) async fn apply(
        &self,
        zone: &DnsZone,
        domain: &mut ServerDomain,
        target: &Target,
        journal: Option<&mut ServerDomain>,
    ) -> Outcome {
        if !target.ways.is_empty() {
            return self.hand_over(zone, domain, target).await;
        }
        let Some(address) = target.address.as_ref() else { return Outcome::Waiting(WAITING.to_owned()) };
        let Some(host) = address.host.as_deref() else { return Outcome::Waiting(WAITING.to_owned()) };
        let Some(ip) = host_ip(host) else {
            // The directory looks names up, so this one has no address right now.
            return Outcome::Waiting(format!("No IP was found for {host}, the server's address; the records follow."));
        };
        if !publishable(ip) {
            return Outcome::Failed(format!("The server's address {ip} cannot be reached from the internet."));
        }
        let port = address.port;
        let name = match fqdn(&domain.name, &zone.name).and_then(|name| {
            check_record_names(&name, &target.services)?;
            Ok(name)
        }) {
            Ok(name) => name,
            Err(error) => return Outcome::Failed(error.message().to_owned()),
        };
        let wanted = desired(&name, ip, port, &target.services);
        self.write(zone, domain, &name, &wanted, target, journal).await
    }

    /// Makes `wanted` the records of `host`, which then point where `target` does.
    pub(super) async fn write(
        &self,
        zone: &DnsZone,
        domain: &mut ServerDomain,
        host: &str,
        wanted: &[DesiredRecord],
        target: &Target,
        journal: Option<&mut ServerDomain>,
    ) -> Outcome {
        match self.change(zone, domain, host, wanted, &target.services, journal).await {
            Ok(ids) => {
                domain.record_ids = ids;
                domain.applied_address = target.points_at();
                Outcome::Applied
            }
            Err(Stop::Taken(name)) => Outcome::Conflict(conflict(&name)),
            Err(Stop::Dns(error)) => Outcome::Failed(error.to_string()),
            Err(Stop::Store(message)) => {
                Outcome::Failed(format!("A record was created but its id was not stored: {message}"))
            }
        }
    }

    async fn change(
        &self,
        zone: &DnsZone,
        domain: &mut ServerDomain,
        host: &str,
        wanted: &[DesiredRecord],
        services: &[String],
        mut journal: Option<&mut ServerDomain>,
    ) -> std::result::Result<Vec<String>, Stop> {
        let provider = self.provider(zone).map_err(|error| DnsError::Rejected(error.message().to_owned()))?;
        let provider = provider.as_ref();
        let mut at: Vec<String> = names(host, services);
        for record in wanted {
            if !at.contains(&record.name) {
                at.push(record.name.clone());
            }
        }
        let existing = self.existing(provider, zone, &at, domain).await?;
        let plan = plan(&domain.id, wanted, &existing).map_err(Stop::Taken)?;
        if !plan.is_empty() {
            log::info(&format!(
                "domain {}: {} DNS records to create, {} to update, {} to delete",
                domain.id,
                plan.create.len(),
                plan.update.len(),
                plan.delete.len() + plan.replace.len()
            ));
        }
        let comment = marker(&domain.id);
        let mut ids = plan.keep.clone();
        for (id, record) in &plan.update {
            // Read again just before the change: a record someone took over since the listing is left alone.
            // A change between this read and the write can still be overwritten; see the docs' limits.
            if !self.still_ours(provider, zone, id, &domain.id).await? {
                return Err(Stop::Taken(record.name.clone()));
            }
            provider.update(&zone.zone_id, id, record, &comment).await?;
            ids.push(id.clone());
        }
        self.delete_plan(provider, zone, &plan.replace, &domain.id).await?;
        for record in &plan.create {
            let id = provider.create(&zone.zone_id, record, &comment).await?;
            ids.push(id.clone());
            domain.record_ids.push(id.clone());
            // Nothing more is written once an id cannot be stored; the record still carries the marker,
            // so a later pass finds it by name.
            let row = match journal.as_deref_mut() {
                Some(row) => {
                    let entry =
                        row.retired.iter_mut().find(|old| old.zone_id == domain.zone_id && old.name == domain.name);
                    entry.into_iter().for_each(|entry| entry.record_ids.push(id.clone()));
                    &*row
                }
                None => &*domain,
            };
            self.domains.save(row).await.map_err(|error| Stop::Store(error.message().to_owned()))?;
        }
        self.delete_plan(provider, zone, &plan.delete, &domain.id).await?;
        Ok(ids)
    }

    async fn delete_plan(
        &self,
        provider: &dyn DnsProvider,
        zone: &DnsZone,
        ids: &[String],
        domain_id: &str,
    ) -> std::result::Result<(), DnsError> {
        for id in ids {
            if self.still_ours(provider, zone, id, domain_id).await? {
                provider.delete(&zone.zone_id, id).await?;
            }
        }
        Ok(())
    }

    pub(super) async fn still_ours(
        &self,
        provider: &dyn DnsProvider,
        zone: &DnsZone,
        id: &str,
        domain_id: &str,
    ) -> std::result::Result<bool, DnsError> {
        let record = provider.record(&zone.zone_id, id).await?;
        Ok(record.is_some_and(|record| ownership(&record, domain_id) == Ownership::Ours))
    }

    /// The records at `names`, and those it created elsewhere, such as under an SRV service its
    /// game no longer uses.
    async fn existing(
        &self,
        provider: &dyn DnsProvider,
        zone: &DnsZone,
        names: &[String],
        domain: &ServerDomain,
    ) -> std::result::Result<Vec<ExistingRecord>, DnsError> {
        let mut existing = Vec::new();
        for name in names {
            existing.extend(provider.records(&zone.zone_id, name).await?);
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
    pub(super) async fn claimed(
        &self,
        zone: &DnsZone,
        domain_id: &str,
        wanted: &[DesiredRecord],
    ) -> voltrs::Result<()> {
        let provider = self.provider(zone)?;
        let mut existing = Vec::new();
        let mut names: Vec<&str> = wanted.iter().map(|record| record.name.as_str()).collect();
        names.dedup();
        for name in names {
            existing.extend(provider.records(&zone.zone_id, name).await.map_err(super::dns)?);
        }
        plan(domain_id, wanted, &existing)
            .map(drop)
            .map_err(|name| voltrs::Error::validation([("name", conflict(&name))]))
    }
}

/// The stand-in used to check a name while the machine is offline: the address only picks A or AAAA, and
/// both are refused alike.
pub(super) fn ip_or_unspecified(target: &Target) -> (IpAddr, u16) {
    let address = target.address.as_ref();
    let ip = address.and_then(|address| host_ip(address.host.as_deref()?));
    (ip.unwrap_or(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED)), address.map_or(0, |address| address.port))
}
