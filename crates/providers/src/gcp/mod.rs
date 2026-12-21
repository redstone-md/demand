//! Google Compute Engine: machines are instances that boot Ubuntu LTS, run the agent's setup script once, and
//! are stopped between sessions so only their disk is billed.

mod api;
mod auth;
mod instance;
mod network;
mod offers;
mod prices;

use std::time::Duration;

use async_trait::async_trait;

use crate::{Catalog, ComputeProvider, Created, ProviderError, Result, SpotRate, VmHandle, VmSpec, VmState, VmStatus};
use api::Api;
pub use auth::GcpKey;
use instance::Instance;
use offers::OFFERS;

pub static CATALOG: Catalog = Catalog {
    regions: &prices::REGIONS,
    offers: OFFERS,
    // The size of Canonical's image.
    min_disk_gb: 10,
    priced_on: prices::PRICED_ON,
    price: prices::price,
};

/// The label on everything Demand creates, and the one that links a machine to its Demand machine.
const MANAGED: (&str, &str) = ("managed-by", "demand");
const MACHINE_LABEL: &str = "demand-machine";

/// A stockout or a quota shows within seconds; a machine that starts well may take longer.
const CREATE_LIMIT: Duration = Duration::from_secs(45);
const START_LIMIT: Duration = Duration::from_secs(20);

pub struct Gcp {
    api: Api,
    region: String,
}

impl Gcp {
    /// A client for the key's project; `endpoint` points it at a fake instead of Google.
    pub fn new(key: GcpKey, region: String, endpoint: Option<&str>) -> Result<Self> {
        Ok(Self { api: Api::new(key, endpoint)?, region })
    }

    async fn create_in(&self, zone: &str, body: &serde_json::Value, name: &str) -> Result<()> {
        // Google recognises a repeated request by this id and does not create a second machine.
        let path = format!("zones/{zone}/instances?requestId={}", uuid::Uuid::new_v4());
        let created = match self.api.post(&path, Some(body)).await {
            Ok(operation) => self.api.settle(&format!("zones/{zone}"), operation, CREATE_LIMIT).await,
            Err(error) => Err(error),
        };
        let Err(error) = created else { return Ok(()) };
        // The answer may be lost although the machine was made, and that one would bill unseen.
        match self.remove(zone, name).await {
            Ok(()) => Err(error),
            // Refused for the same reason as the creation: nothing was made.
            Err(ProviderError::Denied(_)) if matches!(error, ProviderError::Denied(_)) => Err(error),
            Err(left) => Err(ProviderError::Api(format!("{error}; {name} may be left in {zone}: {left}"))),
        }
    }

    async fn remove(&self, zone: &str, name: &str) -> Result<()> {
        match self.api.delete(&format!("zones/{zone}/instances/{name}")).await {
            Ok(_) | Err(ProviderError::Gone) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// The zone and name in a handle: names are unique only within a zone.
fn locate(vm: &VmHandle) -> Result<(&str, &str)> {
    vm.id.split_once('/').ok_or(ProviderError::Gone)
}

#[async_trait]
impl ComputeProvider for Gcp {
    /// Lists machines and reads the firewall rule, which need one role each.
    async fn verify(&self) -> Result<()> {
        self.api.get::<serde_json::Value>("aggregated/instances?maxResults=1").await?;
        network::check(&self.api).await
    }

    fn catalog(&self) -> &'static Catalog {
        &CATALOG
    }

    /// From the price list: a service account cannot ask Google for prices.
    async fn spot_rates(&self) -> Result<Vec<SpotRate>> {
        Ok(prices::spot_rates(&self.region))
    }

    /// Tries the region's zones in turn while they are out of machines of this type.
    async fn create(&self, spec: &VmSpec) -> Result<Created> {
        let missing = || ProviderError::Unsupported(format!("{} is not offered", spec.machine_type));
        let arch = CATALOG.offer(&spec.machine_type).ok_or_else(missing)?.arch;
        network::game_ports(&self.api).await?;
        let name = instance::name(&spec.machine_id);
        let mut full = missing();
        for zone in prices::zones(&self.region, arch) {
            match self.create_in(&zone, &instance::request(spec, arch, &zone), &name).await {
                Ok(()) => return Ok(Created { id: format!("{zone}/{name}"), zone: Some(zone) }),
                Err(error @ ProviderError::Capacity(_)) => full = error,
                // This zone does not have the type.
                Err(ProviderError::Gone) => {}
                Err(error) => return Err(error),
            }
        }
        Err(full)
    }

    async fn start(&self, vm: &VmHandle) -> Result<()> {
        let (zone, name) = locate(vm)?;
        let operation = self.api.post(&format!("zones/{zone}/instances/{name}/start"), None).await?;
        self.api.settle(&format!("zones/{zone}"), operation, START_LIMIT).await
    }

    async fn stop(&self, vm: &VmHandle) -> Result<()> {
        let (zone, name) = locate(vm)?;
        self.api.post(&format!("zones/{zone}/instances/{name}/stop"), None).await.map(drop)
    }

    async fn delete(&self, vm: &VmHandle) -> Result<()> {
        let (zone, name) = locate(vm)?;
        self.remove(zone, name).await
    }

    async fn status(&self, vm: &VmHandle) -> Result<VmStatus> {
        let (zone, name) = locate(vm)?;
        match self.api.get::<Instance>(&format!("zones/{zone}/instances/{name}")).await {
            Ok(instance) => Ok(instance.into_status()),
            Err(ProviderError::Gone) => Ok(VmStatus { state: VmState::Gone, public_ip: None }),
            Err(error) => Err(error),
        }
    }

    async fn forget(&self) -> Result<()> {
        network::forget(&self.api).await
    }
}
