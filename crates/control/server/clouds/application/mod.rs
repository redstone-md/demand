//! Use cases of clouds: connecting an account, creating a machine in it, and powering that machine so it
//! runs only while someone plays.

mod accounts;
mod bootstrap;
mod budget;
mod instances;
mod interruption;
mod meter;
mod planner;
mod rates;
mod sealing;
mod waker;

use std::sync::Arc;

use demand_providers::aws::{Aws, AwsKeys};
use demand_providers::{ComputeProvider, ProviderError, VmHandle, VmState, VmStatus};
use voltrs::{Error, Result};

pub use accounts::AccountDraft;
pub use budget::{BudgetDraft, Spending};
pub use instances::MachineDraft;
pub use planner::{OVERHEAD_MB, Placement, Quote, choose};
use rates::RateCache;
pub use sealing::Sealer;

use crate::access::domain::{Actor, Capability};
use crate::clouds::domain::{
    AccountRepository, BudgetRepository, CloudAccount, CloudMachine, CloudMachineRepository, CloudProvider,
    UsageRepository,
};
use crate::machines::application::MachineService;

const MAX_NAME: usize = 60;
/// The largest root disk Demand creates; a large modpack and its world fit. The cloud sets the smallest.
pub const MAX_DISK_GB: u32 = 200;

/// Where the clouds module keeps its records.
pub struct Stores {
    pub accounts: Arc<dyn AccountRepository>,
    pub machines: Arc<dyn CloudMachineRepository>,
    pub usage: Arc<dyn UsageRepository>,
    pub budgets: Arc<dyn BudgetRepository>,
}

pub struct CloudService {
    accounts: Arc<dyn AccountRepository>,
    machines: Arc<dyn CloudMachineRepository>,
    usage: Arc<dyn UsageRepository>,
    budgets: Arc<dyn BudgetRepository>,
    sealer: Sealer,
    fleet: Arc<MachineService>,
    /// Where new machines download the agent, with `{arch}`.
    download_url: String,
    /// An emulator, such as LocalStack, in place of the real EC2 endpoint.
    endpoint: Option<String>,
    /// Serialises the check and insert of a usage span, so two observations cannot open it twice.
    metering: tokio::sync::Mutex<()>,
    rates: RateCache,
}

impl CloudService {
    pub fn new(
        stores: Stores,
        sealer: Sealer,
        fleet: Arc<MachineService>,
        download_url: String,
        endpoint: Option<String>,
    ) -> Self {
        let Stores { accounts, machines, usage, budgets } = stores;
        Self {
            accounts,
            machines,
            usage,
            budgets,
            sealer,
            fleet,
            download_url,
            endpoint,
            metering: Default::default(),
            rates: RateCache::default(),
        }
    }

    /// The cloud machines of the actor and of owners who let them manage clouds, with their accounts.
    pub async fn machines(&self, actor: &Actor) -> Result<Vec<(CloudMachine, Option<CloudAccount>)>> {
        let mut found = Vec::new();
        for owner_id in managed_owners(actor) {
            let accounts = self.accounts.list(&owner_id).await?;
            for machine in self.machines.list(&owner_id).await? {
                let account = accounts.iter().find(|account| account.id == machine.account_id).cloned();
                found.push((machine, account));
            }
        }
        Ok(found)
    }

    /// The cloud machine behind `machine_id`, if the actor may manage its clouds.
    pub async fn machine(&self, actor: &Actor, machine_id: &str) -> Result<Option<(CloudMachine, CloudAccount)>> {
        let Some(machine) = self.machines.get(machine_id).await? else { return Ok(None) };
        if !actor.can(&machine.owner_id, Capability::CloudsManage, None) {
            return Ok(None);
        }
        let account = self.accounts.get(&machine.account_id).await?.ok_or_else(Error::not_found)?;
        Ok(Some((machine, account)))
    }

    /// Whether the machine's agent has enrolled, so the machine has its own page.
    pub async fn enrolled(&self, machine_id: &str) -> Result<bool> {
        Ok(self.fleet.get(machine_id).await?.is_some())
    }

    /// What the cloud says about the machine now; the meter follows it, so changes made in the cloud's
    /// own console are billed too.
    pub async fn status(&self, machine: &CloudMachine, account: &CloudAccount) -> Result<VmStatus> {
        let status = self.provider(account)?.status(&machine.handle()).await.map_err(cloud)?;
        self.follow(machine, account, status.state).await;
        self.end_leftovers(machine, account, status.state).await;
        Ok(status)
    }

    async fn account(&self, actor: &Actor, id: &str) -> Result<CloudAccount> {
        let account = self.accounts.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&account.owner_id, Capability::CloudsManage, None)?;
        Ok(account)
    }

    fn provider(&self, account: &CloudAccount) -> Result<Box<dyn ComputeProvider>> {
        let secret = self.sealer.open(&account.sealed_secret)?;
        Ok(match account.provider {
            CloudProvider::Aws => {
                let keys = AwsKeys {
                    access_key_id: account.key_id.clone(),
                    secret_access_key: secret,
                    region: account.region.clone(),
                };
                Box::new(Aws::new(keys, self.endpoint.as_deref()))
            }
        })
    }
}

/// Starts a stopped instance and tells whether it had to; one that is starting or running is left as it is.
async fn start(provider: &dyn ComputeProvider, vm: &VmHandle) -> Result<bool> {
    match provider.status(vm).await.map_err(cloud)?.state {
        VmState::Stopped => provider.start(vm).await.map(|()| true).map_err(cloud),
        VmState::Pending | VmState::Running => Ok(false),
        VmState::Stopping => Err(Error::bad_request("The machine is still stopping. Start again in a minute.")),
        VmState::Gone => Err(cloud(ProviderError::Gone)),
    }
}

fn checked_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return Err(invalid("name", &format!("Use 1 to {MAX_NAME} characters.")));
    }
    Ok(name.to_owned())
}

fn invalid(field: &str, message: &str) -> Error {
    Error::validation([(field, message.to_owned())])
}

/// A cloud failure the owner can read and act on.
fn cloud(error: ProviderError) -> Error {
    Error::bad_request(error.to_string())
}

/// The actor and every owner who lets them manage clouds.
fn managed_owners(actor: &Actor) -> Vec<String> {
    let granted = actor.reach(Capability::CloudsManage).map(|grant| grant.grantor_id.clone());
    std::iter::once(actor.id().to_owned()).chain(granted).collect()
}
