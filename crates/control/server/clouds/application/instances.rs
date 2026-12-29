//! Creating, powering and deleting the instances behind cloud machines.

use demand_providers::{ProviderError, VmSpec};
use voltrs::{Error, Result};

use super::{CloudService, MAX_DISK_GB, bootstrap, cloud, invalid, start};
use crate::access::domain::Actor;
use crate::app::now;
use crate::clouds::domain::{CloudAccount, CloudMachine, Market, UsageKind};

pub struct MachineDraft {
    pub account_id: String,
    pub name: String,
    pub machine_type: String,
    pub disk_gb: u32,
    pub market: Market,
}

impl CloudService {
    /// Creates an instance in a cloud account the actor may manage; it enrols itself as a machine of the
    /// account's owner at first boot. Returns its machine id.
    pub async fn create_machine(&self, actor: &Actor, draft: MachineDraft) -> Result<String> {
        let account =
            self.account(actor, &draft.account_id).await.map_err(|_| invalid("account", "Choose an account."))?;
        self.create_in(account, draft).await
    }

    /// Creates the instance in `account`, already checked by the caller.
    pub(super) async fn create_in(&self, account: CloudAccount, draft: MachineDraft) -> Result<String> {
        let provider = self.provider(&account)?;
        if self.price(&account, &draft.machine_type).is_none() {
            return Err(invalid("machineType", "Choose a machine type."));
        }
        let min_disk_gb = account.provider.catalog().min_disk_gb;
        if !(min_disk_gb..=MAX_DISK_GB).contains(&draft.disk_gb) {
            return Err(invalid("diskGb", &format!("Use {min_disk_gb} to {MAX_DISK_GB} GB.")));
        }
        let issued = self.fleet.issue(&account.owner_id, &draft.name).await?;
        let spec = VmSpec {
            name: format!("demand {}", issued.token.name),
            machine_type: draft.machine_type.clone(),
            disk_gb: draft.disk_gb,
            market: draft.market.into(),
            user_data: bootstrap::first_boot(&self.download_url, &issued.join),
            machine_id: issued.token.id.clone(),
            image: None,
        };
        let created = provider.create(&spec).await;
        let vm = match created {
            Ok(vm) => vm,
            Err(error) => {
                let _ = self.fleet.drop_token(&issued.token.id).await;
                if matches!(error, ProviderError::Plan(_)) {
                    self.left_out.note(&account.id, &draft.machine_type);
                }
                return Err(cloud(error));
            }
        };
        let machine = CloudMachine {
            machine_id: issued.token.id,
            owner_id: account.owner_id.clone(),
            account_id: account.id.clone(),
            name: issued.token.name,
            instance_id: vm.id,
            machine_type: draft.machine_type,
            disk_gb: draft.disk_gb,
            market: draft.market,
            zone: vm.zone.unwrap_or_default(),
            interrupted_at: None,
            created_at: now(),
        };
        if let Err(error) = self.machines.insert(&machine).await {
            // Without its record the instance could not be powered or deleted from Demand.
            if let Err(cleanup) = provider.delete(&machine.handle()).await {
                voltrs::log::error(&format!("instance {} left running: {cleanup}", machine.instance_id));
            }
            let _ = self.fleet.drop_token(&machine.machine_id).await;
            return Err(error);
        }
        self.meter_on(&machine, &account, UsageKind::Disk).await;
        self.meter_on(&machine, &account, UsageKind::Running).await;
        Ok(machine.machine_id)
    }

    /// Deletes the instance and its machine, whether or not the agent has enrolled yet.
    pub async fn delete_machine(&self, actor: &Actor, machine_id: &str) -> Result<()> {
        self.machine(actor, machine_id).await?.ok_or_else(Error::not_found)?;
        self.discard_machine(machine_id).await
    }

    /// Deletes a machine already checked by the caller, or created for a server that is gone.
    pub(super) async fn discard_machine(&self, machine_id: &str) -> Result<()> {
        if let Some(machine) = self.fleet.get(machine_id).await? {
            return self.fleet.discard(machine).await.map(drop);
        }
        match self.fleet.drop_token(machine_id).await {
            // The token expired before the agent enrolled: only the instance is left.
            Err(error) if error.status() == voltrs::StatusCode::NOT_FOUND => {
                crate::machines::domain::Waker::removed(self, machine_id).await
            }
            other => other,
        }
    }

    /// Starts or stops the instance by hand.
    pub async fn power(&self, actor: &Actor, machine_id: &str, on: bool) -> Result<()> {
        let (machine, account) = self.machine(actor, machine_id).await?.ok_or_else(Error::not_found)?;
        let provider = self.provider(&account)?;
        let vm = machine.handle();
        if on {
            if start(provider.as_ref(), &vm).await? {
                self.resumed(&machine).await?;
            }
            self.meter_on(&machine, &account, UsageKind::Running).await;
        } else {
            provider.stop(&vm).await.map_err(cloud)?;
            self.meter_off(&machine.machine_id, Some(UsageKind::Running)).await;
        }
        Ok(())
    }
}
