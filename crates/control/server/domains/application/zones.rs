//! Zones: listing what a token can edit, connecting one, replacing its token, and removing it.

use std::collections::HashSet;

use voltrs::{Error, Result};

use super::{DomainService, dns};
use crate::access::domain::Actor;
use crate::app::now;
use crate::auth::domain::User;
use crate::domains::domain::{DnsProviderKind, DnsZone, DomainStatus, RetiredName, ServerDomain, ZoneInfo, check_zone};

/// Longer than any provider's tokens; bounds what is sealed and stored.
const MAX_TOKEN: usize = 512;

/// A connected zone with how many servers have a name in it.
pub struct ZoneUse {
    pub zone: DnsZone,
    pub servers: usize,
}

impl DomainService {
    /// The zones `token` can edit at `provider`, so the owner picks one.
    pub async fn available_zones(&self, provider: &str, token: &str) -> Result<Vec<ZoneInfo>> {
        let (kind, token) = checked(provider, token)?;
        let mut zones = self.providers.open(kind, token).zones().await.map_err(dns)?;
        zones.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(zones)
    }

    /// Connects zone `zone_id` with `token`, which must still edit it; the token is sealed before it is stored.
    pub async fn connect(&self, owner: &User, provider: &str, token: &str, zone_id: &str) -> Result<DnsZone> {
        let (kind, token) = checked(provider, token)?;
        let zones = self.providers.open(kind, token).zones().await.map_err(dns)?;
        let found = zones
            .into_iter()
            .find(|zone| zone.id == zone_id)
            .ok_or_else(|| Error::validation([("zoneId", "This token cannot see that zone.".to_owned())]))?;
        if self.zones.list(&owner.id).await?.iter().any(|zone| zone.provider == kind && zone.zone_id == found.id) {
            return Err(Error::conflict(format!("{} is already connected; replace its token instead.", found.name)));
        }
        let zone = DnsZone {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            provider: kind,
            name: check_zone(&found.name)?,
            zone_id: found.id,
            sealed_token: self.sealer.seal(token)?,
            created_at: now(),
        };
        self.zones.insert(&zone).await?;
        Ok(zone)
    }

    /// The owner's zones with their use, by name.
    pub async fn zones(&self, owner_id: &str) -> Result<Vec<ZoneUse>> {
        let mut zones = Vec::new();
        for zone in self.zones.list(owner_id).await? {
            let servers = servers(&self.domains.using(&zone.id).await?);
            zones.push(ZoneUse { zone, servers });
        }
        Ok(zones)
    }

    /// Swaps the zone's token, such as after it was rolled or expired. The new token must edit the same
    /// zone at the provider, so it cannot point the connection somewhere else.
    pub async fn replace_token(&self, actor: &Actor, id: &str, token: &str) -> Result<DnsZone> {
        let zone = self.visible_zone(actor, id).await?;
        let (kind, token) = checked(zone.provider.as_str(), token)?;
        let zones = self.providers.open(kind, token).zones().await.map_err(dns)?;
        if !zones.iter().any(|found| found.id == zone.zone_id) {
            return Err(Error::validation([("token", format!("This token cannot see {}.", zone.name))]));
        }
        let sealed_token = self.sealer.seal(token)?;
        self.zones.set_token(&zone.id, &sealed_token).await?;
        Ok(DnsZone { sealed_token, ..zone })
    }

    /// Removes the zone from Demand. While servers have names in it this is refused, unless `purge` asks to
    /// delete their records first; records stay in the zone when that fails, so the remove can be retried.
    /// Names servers gave up in the zone lose their records too. No server's records change meanwhile.
    pub async fn remove_zone(&self, actor: &Actor, id: &str, purge: bool) -> Result<DnsZone> {
        let zone = self.visible_zone(actor, id).await?;
        let _zones = self.locks.zones().await;
        let users = self.domains.using(&zone.id).await?;
        if !users.is_empty() && !purge {
            return Err(Error::conflict(format!(
                "{} servers have a name in {}. Remove their records first, or remove them with the zone.",
                servers(&users),
                zone.name
            )));
        }
        for domain in &users {
            for name in std::iter::once(domain.retire())
                .chain(domain.retired.iter().filter(|name| name.zone_id == zone.id).cloned())
            {
                self.release(&zone, &domain.id, &name, &[]).await?;
            }
            self.fall_back(domain).await?;
        }
        // Only this zone's records are touched: names in other zones keep theirs.
        for mut domain in self.domains.all().await? {
            let (here, others): (Vec<RetiredName>, _) =
                std::mem::take(&mut domain.retired).into_iter().partition(|name| name.zone_id == zone.id);
            domain.retired = others;
            if here.is_empty() {
                continue;
            }
            for name in &here {
                self.release(&zone, &domain.id, name, &[]).await?;
            }
            if domain.is_cleanup() && domain.retired.is_empty() {
                self.domains.delete(&domain.id).await?;
            } else {
                self.domains.save(&domain).await?;
            }
        }
        self.zones.delete(&zone.id).await?;
        Ok(zone)
    }
}

impl DomainService {
    /// After a server's name in a removed zone lost its records: a name it is leaving in another zone, whose
    /// records still exist, becomes its name again, for the reconciler to apply. Without one the row goes.
    async fn fall_back(&self, domain: &ServerDomain) -> Result<()> {
        let mut others: Vec<RetiredName> =
            domain.retired.iter().filter(|name| name.zone_id != domain.zone_id).cloned().collect();
        let Some(back) = others.pop() else { return self.domains.delete(&domain.id).await };
        let restored = ServerDomain {
            id: domain.id.clone(),
            server_id: domain.server_id.clone(),
            leads_to: domain.leads_to.clone(),
            zone_id: back.zone_id.clone(),
            name: back.name.clone(),
            record_ids: back.record_ids.clone(),
            applied_address: None,
            status: DomainStatus::Pending,
            message: None,
            retired: others.clone(),
            updated_at: now(),
        };
        match self.domains.save(&restored).await {
            Ok(()) => return Ok(()),
            Err(error) if !taken(&error) => return Err(error),
            Err(_) => {}
        }
        // Another server took the name meanwhile: its records are only deleted.
        others.push(back);
        self.domains.save(&ServerDomain::cleanup(&domain.id, &domain.server_id, others, now())).await
    }
}

/// How many servers the names belong to.
fn servers(names: &[ServerDomain]) -> usize {
    names.iter().map(|name| &name.server_id).collect::<HashSet<_>>().len()
}

/// The unique index on zone and name refused the save: another server holds the name.
fn taken(error: &Error) -> bool {
    error.field_errors().is_some_and(|fields| fields.contains_key("name"))
}

fn checked<'a>(provider: &str, token: &'a str) -> Result<(DnsProviderKind, &'a str)> {
    let kind = DnsProviderKind::parse(provider)
        .ok_or_else(|| Error::validation([("provider", "Choose a DNS provider.".to_owned())]))?;
    let token = token.trim();
    if token.is_empty() || token.len() > MAX_TOKEN || token.chars().any(char::is_whitespace) {
        return Err(Error::validation([("token", "Paste the API token.".to_owned())]));
    }
    Ok((kind, token))
}
