//! Automatic placement: one of the owner's own machines offered to it, free, else the cheapest machine in
//! their clouds that fits a server and whose account has credits left.

use async_trait::async_trait;
use demand_protocol::container_memory_mb;
use demand_providers::Arch;
use demand_providers::aws::OFFERS;
use voltrs::{Error, Result};

use super::{CloudService, MachineDraft};
use crate::clouds::domain::CloudProvider;
use crate::machines::domain::{OwnMachine, Provisioner, best};

/// Memory the system, Docker and the agent need beside the game.
pub const OVERHEAD_MB: u32 = 512;
/// The disk of an automatic machine: Ubuntu, Docker, a Java image and a large world.
pub const AUTO_DISK_GB: u32 = 16;

/// A machine type in one of the owner's accounts, with its estimated price.
#[derive(Clone, Debug)]
pub struct Quote {
    pub account_id: String,
    pub account_name: String,
    pub provider: CloudProvider,
    pub region: String,
    pub machine_type: &'static str,
    pub cpus: u32,
    pub memory_mb: u32,
    /// While the machine runs, its address included.
    pub running_per_hour: f64,
    /// The disk of an automatic machine, per month, billed while it sleeps too.
    pub disk_per_month: f64,
}

/// Where a server goes: an own machine costs nothing and wins whenever one has room now.
#[derive(Debug)]
pub enum Placement<'a> {
    Own(&'a OwnMachine),
    Cloud(&'a Quote),
}

/// The own machine that suits `memory_mb` best, else the cheapest cloud quote.
pub fn choose<'a>(own: &'a [OwnMachine], quotes: &'a [Quote], memory_mb: u32) -> Option<Placement<'a>> {
    best(own, memory_mb).map(Placement::Own).or_else(|| cheapest(quotes, memory_mb).map(Placement::Cloud))
}

/// The cheapest quote with room for a server of `memory_mb`.
pub fn cheapest(quotes: &[Quote], memory_mb: u32) -> Option<&Quote> {
    quotes
        .iter()
        .filter(|quote| quote.memory_mb >= container_memory_mb(memory_mb).saturating_add(OVERHEAD_MB))
        .min_by(|a, b| a.running_per_hour.total_cmp(&b.running_per_hour))
}

impl CloudService {
    /// Every machine type in every account of the owner, cheapest first. Only x86 types: many game
    /// images, Steam servers above all, have no ARM build.
    pub async fn quotes(&self, owner_id: &str) -> Result<Vec<Quote>> {
        let mut quotes = Vec::new();
        for account in self.accounts.list(owner_id).await? {
            for offer in OFFERS.iter().filter(|offer| offer.arch == Arch::Amd64) {
                let Some(price) = self.price(&account, offer.name) else { continue };
                quotes.push(Quote {
                    account_id: account.id.clone(),
                    account_name: account.name.clone(),
                    provider: account.provider,
                    region: account.region.clone(),
                    machine_type: offer.name,
                    cpus: offer.cpus,
                    memory_mb: offer.memory_mb,
                    running_per_hour: price.running_per_hour,
                    disk_per_month: price.disk_gb_per_month * f64::from(AUTO_DISK_GB),
                });
            }
        }
        quotes.sort_by(|a, b| a.running_per_hour.total_cmp(&b.running_per_hour));
        Ok(quotes)
    }
}

#[async_trait]
impl Provisioner for CloudService {
    async fn can_provision(&self, owner_id: &str) -> Result<bool> {
        Ok(!self.accounts.list(owner_id).await?.is_empty())
    }

    async fn provision(&self, owner_id: &str, name: &str, memory_mb: u32) -> Result<String> {
        let quotes = self.affordable(owner_id).await?;
        let quote = cheapest(&quotes, memory_mb).ok_or_else(|| {
            Error::bad_request(format!(
                "No machine type in your clouds has room for {memory_mb} MiB. Lower the memory or connect another cloud."
            ))
        })?;
        let draft = MachineDraft {
            account_id: quote.account_id.clone(),
            name: name.to_owned(),
            machine_type: quote.machine_type.to_owned(),
            disk_gb: AUTO_DISK_GB,
        };
        let account = self.accounts.get(&draft.account_id).await?.ok_or_else(Error::not_found)?;
        self.create_in(account, draft).await
    }

    async fn release(&self, machine_id: &str) -> Result<()> {
        self.discard_machine(machine_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(id: &str, total_mb: u32, reserved_mb: u32, active_mb: u32) -> OwnMachine {
        OwnMachine { machine_id: id.into(), name: id.into(), total_mb, overhead_mb: 300, reserved_mb, active_mb }
    }

    fn quote(machine_type: &'static str, memory_mb: u32, running_per_hour: f64) -> Quote {
        Quote {
            account_id: machine_type.into(),
            account_name: String::new(),
            provider: CloudProvider::Aws,
            region: "eu-north-1".into(),
            machine_type,
            cpus: 2,
            memory_mb,
            running_per_hour,
            disk_per_month: 0.0,
        }
    }

    #[test]
    fn the_cheapest_type_with_room_for_the_server_and_the_system_wins() {
        let quotes = [quote("small", 2048, 0.02), quote("micro", 1024, 0.01), quote("medium", 4096, 0.04)];
        assert_eq!(cheapest(&quotes, 384).unwrap().machine_type, "micro");
        assert_eq!(cheapest(&quotes, 1280).unwrap().machine_type, "small");
        // 1.5 GiB plus the container's headroom and the system no longer fits 2 GiB.
        assert_eq!(cheapest(&quotes, 1536).unwrap().machine_type, "medium");
        assert_eq!(cheapest(&quotes, 2048).unwrap().machine_type, "medium");
        assert!(cheapest(&quotes, 8192).is_none());
    }

    #[test]
    fn an_own_machine_with_room_wins_over_any_quote_and_the_cloud_takes_the_rest() {
        let quotes = [quote("micro", 1024, 0.01), quote("large", 8192, 0.08)];
        let fleet = [own("busy", 2048, 1024, 1024), own("idle", 2048, 0, 0), own("full", 4096, 4096, 0)];
        let pick = |memory| match choose(&fleet, &quotes, memory) {
            Some(Placement::Own(machine)) => machine.machine_id.clone(),
            Some(Placement::Cloud(quote)) => quote.machine_type.to_owned(),
            None => String::new(),
        };
        assert_eq!(pick(512), "idle", "the least loaded own machine first");
        assert_eq!(pick(1280), "idle");
        assert_eq!(pick(2560), "full", "its servers are stopped, so there is room now");
        assert_eq!(pick(4096), "large", "no own machine fits: the cheapest quote that does");
        assert_eq!(pick(16_384), "");
    }
}
