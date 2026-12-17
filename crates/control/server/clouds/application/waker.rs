//! Cloud machines sleep between sessions: a server start wakes the instance, and the last server stop
//! puts it back to sleep, so the account pays only for the disk while nobody plays.

use async_trait::async_trait;
use demand_providers::VmHandle;
use voltrs::Result;

use super::{CloudService, cloud, start};
use crate::clouds::domain::UsageKind;
use crate::machines::domain::Waker;

#[async_trait]
impl Waker for CloudService {
    async fn can_wake(&self, machine_id: &str) -> Result<bool> {
        Ok(self.machines.get(machine_id).await?.is_some())
    }

    async fn wake(&self, machine_id: &str) -> Result<bool> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(false) };
        start(self.provider(&account)?.as_ref(), &VmHandle(machine.instance_id.clone())).await?;
        self.meter_on(&machine, &account, UsageKind::Running).await;
        Ok(true)
    }

    async fn sleep(&self, machine_id: &str) -> Result<()> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(()) };
        self.provider(&account)?.stop(&VmHandle(machine.instance_id)).await.map_err(cloud)?;
        self.meter_off(machine_id, Some(UsageKind::Running)).await;
        Ok(())
    }

    async fn removed(&self, machine_id: &str) -> Result<()> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(()) };
        self.provider(&account)?.delete(&VmHandle(machine.instance_id)).await.map_err(cloud)?;
        self.meter_off(machine_id, None).await;
        self.machines.delete(machine_id).await
    }
}

impl CloudService {
    /// The instance behind a machine and its account, whoever owns them: the fleet has checked access.
    async fn backing(
        &self,
        machine_id: &str,
    ) -> Result<Option<(crate::clouds::domain::CloudMachine, crate::clouds::domain::CloudAccount)>> {
        let Some(machine) = self.machines.get(machine_id).await? else { return Ok(None) };
        let account = self.accounts.get(&machine.account_id).await?;
        Ok(account.map(|account| (machine, account)))
    }
}
