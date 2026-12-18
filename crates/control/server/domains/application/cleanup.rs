//! Deleting records a server no longer needs: those of a name it gave up, of a refused name, or of a
//! deleted server. Only records carrying the server's marker are ever deleted.

use voltrs::{Result, log};

use super::DomainService;
use crate::domains::domain::{DnsZone, Ownership, RetiredName, ServerDomain, fqdn, names, ownership};

impl DomainService {
    /// Deletes the records of `name`: those noted in `ids`, and any at the name the server created and did
    /// not note, such as after a crash between a create and the save. Records of others are never deleted.
    pub(super) async fn release(
        &self,
        zone: &DnsZone,
        server_id: &str,
        name: &RetiredName,
        services: &[String],
    ) -> Result<()> {
        let provider = self.provider(zone)?;
        let host = fqdn(&name.name, &zone.name)?;
        let mut found = Vec::new();
        for id in &name.record_ids {
            found.extend(provider.record(&zone.zone_id, id).await.map_err(super::dns)?);
        }
        for name in names(&host, services) {
            found.extend(provider.records(&zone.zone_id, &name).await.map_err(super::dns)?);
        }
        let mut deleted = Vec::new();
        for record in found.iter().filter(|record| ownership(record, server_id) == Ownership::Ours) {
            if !deleted.contains(&record.id) {
                provider.delete(&zone.zone_id, &record.id).await.map_err(super::dns)?;
                deleted.push(record.id.clone());
            }
        }
        Ok(())
    }

    /// Deletes the records of one retired name; nothing is left to delete once its zone is gone.
    async fn release_retired(&self, server_id: &str, name: &RetiredName, services: &[String]) -> Result<()> {
        match self.zones.get(&name.zone_id).await? {
            Some(zone) => self.release(&zone, server_id, name, services).await,
            None => Ok(()),
        }
    }

    /// Deletes the records of the names the server gave up. A name whose cleanup fails stays on the row, so
    /// the next pass tries again; one that is the current name again is dropped without deleting anything.
    pub(super) async fn clear_retired(&self, domain: &mut ServerDomain, services: &[String]) {
        let mut kept = Vec::new();
        for name in std::mem::take(&mut domain.retired) {
            if name.zone_id == domain.zone_id && name.name == domain.name {
                continue;
            }
            if let Err(error) = self.release_retired(&domain.server_id, &name, services).await {
                log::warn(&format!("server {}: records of {} kept: {}", domain.server_id, name.name, error.message()));
                kept.push(name);
            }
        }
        domain.retired = kept;
    }

    /// Deletes every record the server has: its name's, when `zone` is still there, and its retired names'.
    /// Fails on the first error, so the row stays and the cleanup can be retried.
    pub(super) async fn release_all(
        &self,
        zone: Option<&DnsZone>,
        domain: &ServerDomain,
        services: &[String],
    ) -> Result<()> {
        if let Some(zone) = zone {
            self.release(zone, &domain.server_id, &domain.retire(), services).await?;
        }
        for name in &domain.retired {
            self.release_retired(&domain.server_id, name, services).await?;
        }
        Ok(())
    }
}
