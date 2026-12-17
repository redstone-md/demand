//! Use cases of clouds: connecting an account, creating a machine in it, and powering that machine so it
//! runs only while someone plays.

mod bootstrap;
mod sealing;
mod waker;

use std::sync::Arc;

use demand_providers::aws::{Aws, AwsKeys};
use demand_providers::{ComputeProvider, ProviderError, VmHandle, VmSpec, VmState, VmStatus};
use voltrs::{Error, Result};

pub use sealing::Sealer;

use crate::app::now;
use crate::auth::domain::{Role, User};
use crate::clouds::domain::{AccountRepository, CloudAccount, CloudMachine, CloudMachineRepository, CloudProvider};
use crate::machines::application::MachineService;

const MAX_NAME: usize = 60;
/// Ubuntu with Docker needs 8 GB; a large modpack and its world fit in 200.
pub const DISK_GB: std::ops::RangeInclusive<u32> = 8..=200;

pub struct AccountDraft {
    pub provider: String,
    pub name: String,
    pub region: String,
    pub key_id: String,
    pub secret: String,
}

pub struct MachineDraft {
    pub account_id: String,
    pub name: String,
    pub machine_type: String,
    pub disk_gb: u32,
}

pub struct CloudService {
    accounts: Arc<dyn AccountRepository>,
    machines: Arc<dyn CloudMachineRepository>,
    sealer: Sealer,
    fleet: Arc<MachineService>,
    /// Where new machines download the agent, with `{arch}`.
    download_url: String,
    /// An emulator, such as LocalStack, in place of the real EC2 endpoint.
    endpoint: Option<String>,
}

impl CloudService {
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        machines: Arc<dyn CloudMachineRepository>,
        sealer: Sealer,
        fleet: Arc<MachineService>,
        download_url: String,
        endpoint: Option<String>,
    ) -> Self {
        Self { accounts, machines, sealer, fleet, download_url, endpoint }
    }

    /// Checks the keys with the cloud, then stores them sealed.
    pub async fn add_account(&self, owner: &User, draft: AccountDraft) -> Result<CloudAccount> {
        let provider = CloudProvider::parse(&draft.provider).ok_or_else(|| invalid("provider", "Choose a cloud."))?;
        let name = checked_name(&draft.name)?;
        let region = draft.region.trim().to_owned();
        if region.is_empty() || !region.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(invalid("region", "Choose a region."));
        }
        let (key_id, secret) = (draft.key_id.trim().to_owned(), draft.secret.trim().to_owned());
        if key_id.is_empty() {
            return Err(invalid("keyId", "Paste the access key ID."));
        }
        if secret.is_empty() {
            return Err(invalid("secret", "Paste the secret access key."));
        }
        let account = CloudAccount {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            provider,
            name,
            region,
            key_id,
            sealed_secret: self.sealer.seal(&secret)?,
            created_at: now(),
        };
        self.provider(&account)?.verify().await.map_err(|error| invalid("secret", &error.to_string()))?;
        self.accounts.insert(&account).await?;
        Ok(account)
    }

    pub async fn accounts(&self, owner: &User) -> Result<Vec<CloudAccount>> {
        self.accounts.list(&owner.id).await
    }

    pub async fn remove_account(&self, viewer: &User, id: &str) -> Result<CloudAccount> {
        let account = self.account(viewer, id).await?;
        if self.machines.count_in(&account.id).await? > 0 {
            return Err(Error::bad_request("Delete the machines of this account first."));
        }
        self.accounts.delete(&account.id).await?;
        Ok(account)
    }

    /// Creates an instance that enrols itself as a machine of `owner` at first boot; returns its machine id.
    pub async fn create_machine(&self, owner: &User, draft: MachineDraft) -> Result<String> {
        let account =
            self.account(owner, &draft.account_id).await.map_err(|_| invalid("account", "Choose an account."))?;
        let provider = self.provider(&account)?;
        if !provider.offers().iter().any(|offer| offer.name == draft.machine_type) {
            return Err(invalid("machineType", "Choose a machine type."));
        }
        if !DISK_GB.contains(&draft.disk_gb) {
            return Err(invalid("diskGb", &format!("Use {} to {} GB.", DISK_GB.start(), DISK_GB.end())));
        }
        let issued = self.fleet.issue(owner, &draft.name).await?;
        let spec = VmSpec {
            name: format!("demand {}", issued.token.name),
            machine_type: draft.machine_type.clone(),
            disk_gb: draft.disk_gb,
            user_data: bootstrap::first_boot(&self.download_url, &issued.join),
            machine_id: issued.token.id.clone(),
            image: None,
        };
        let created = provider.create(&spec).await;
        let vm = match created {
            Ok(vm) => vm,
            Err(error) => {
                let _ = self.fleet.revoke_token(owner, &issued.token.id).await;
                return Err(cloud(error));
            }
        };
        let machine = CloudMachine {
            machine_id: issued.token.id,
            owner_id: owner.id.clone(),
            account_id: account.id,
            name: issued.token.name,
            instance_id: vm.0,
            machine_type: draft.machine_type,
            disk_gb: draft.disk_gb,
            created_at: now(),
        };
        self.machines.insert(&machine).await?;
        Ok(machine.machine_id)
    }

    /// The owner's cloud machines with their accounts, newest first.
    pub async fn machines(&self, owner: &User) -> Result<Vec<(CloudMachine, Option<CloudAccount>)>> {
        let accounts = self.accounts.list(&owner.id).await?;
        let machines = self.machines.list(&owner.id).await?;
        Ok(machines
            .into_iter()
            .map(|machine| {
                let account = accounts.iter().find(|account| account.id == machine.account_id).cloned();
                (machine, account)
            })
            .collect())
    }

    /// The cloud machine behind `machine_id`, if the viewer may see it.
    pub async fn machine(&self, viewer: &User, machine_id: &str) -> Result<Option<(CloudMachine, CloudAccount)>> {
        let Some(machine) = self.machines.get(machine_id).await? else { return Ok(None) };
        if !owns(viewer, &machine.owner_id) {
            return Ok(None);
        }
        let account = self.accounts.get(&machine.account_id).await?.ok_or_else(Error::not_found)?;
        Ok(Some((machine, account)))
    }

    /// Whether the machine's agent has enrolled, so the machine has its own page.
    pub async fn enrolled(&self, machine_id: &str) -> Result<bool> {
        Ok(self.fleet.get(machine_id).await?.is_some())
    }

    /// What the cloud says about the machine now.
    pub async fn status(&self, machine: &CloudMachine, account: &CloudAccount) -> Result<VmStatus> {
        self.provider(account)?.status(&VmHandle(machine.instance_id.clone())).await.map_err(cloud)
    }

    /// Deletes the instance and its machine, whether or not the agent has enrolled yet.
    pub async fn delete_machine(&self, viewer: &User, machine_id: &str) -> Result<()> {
        self.machine(viewer, machine_id).await?.ok_or_else(Error::not_found)?;
        if self.fleet.get(machine_id).await?.is_some() {
            return self.fleet.remove(viewer, machine_id).await.map(drop);
        }
        match self.fleet.revoke_token(viewer, machine_id).await {
            // The token expired before the agent enrolled: only the instance is left.
            Err(error) if error.status() == voltrs::StatusCode::NOT_FOUND => {
                crate::machines::domain::Waker::removed(self, machine_id).await
            }
            other => other,
        }
    }

    /// Starts or stops the instance by hand.
    pub async fn power(&self, viewer: &User, machine_id: &str, on: bool) -> Result<()> {
        let (machine, account) = self.machine(viewer, machine_id).await?.ok_or_else(Error::not_found)?;
        let provider = self.provider(&account)?;
        let vm = VmHandle(machine.instance_id);
        if on { start(provider.as_ref(), &vm).await } else { provider.stop(&vm).await.map_err(cloud) }
    }

    async fn account(&self, viewer: &User, id: &str) -> Result<CloudAccount> {
        match self.accounts.get(id).await? {
            Some(account) if owns(viewer, &account.owner_id) => Ok(account),
            _ => Err(Error::not_found()),
        }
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

/// Starts a stopped instance; one that is starting or running is left as it is.
async fn start(provider: &dyn ComputeProvider, vm: &VmHandle) -> Result<()> {
    match provider.status(vm).await.map_err(cloud)?.state {
        VmState::Stopped => provider.start(vm).await.map_err(cloud),
        VmState::Pending | VmState::Running => Ok(()),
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

fn owns(viewer: &User, owner_id: &str) -> bool {
    viewer.id == owner_id || viewer.role == Role::Admin
}
