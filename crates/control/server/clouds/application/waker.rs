//! Cloud machines sleep between sessions: a server start wakes the instance, and the last server stop
//! puts it back to sleep, so the account pays only for the disk while nobody plays.

use async_trait::async_trait;
use voltrs::{Error, Result, StatusCode};

use super::{CloudService, cloud, start};
use crate::clouds::domain::{CloudAccount, CloudMachine, UsageKind};
use crate::machines::domain::{SpotMachine, Waker};

#[async_trait]
impl Waker for CloudService {
    async fn can_wake(&self, machine_id: &str) -> Result<bool> {
        Ok(self.machines.get(machine_id).await?.is_some())
    }

    async fn wake(&self, machine_id: &str) -> Result<bool> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(false) };
        let started = start(self.provider(&account)?.as_ref(), &machine.handle()).await;
        let started = started.inspect_err(|error| {
            // One that is still stopping starts a moment later.
            if error.status() != StatusCode::CONFLICT {
                self.tell_failed(&machine.owner_id, &machine.machine_id, &machine.name, error);
            }
        })?;
        if started {
            self.resumed(&machine).await?;
        }
        self.meter_on(&machine, &account, UsageKind::Running).await;
        Ok(true)
    }

    async fn sleep(&self, machine_id: &str) -> Result<()> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(()) };
        self.provider(&account)?.stop(&machine.handle()).await.map_err(cloud)?;
        self.meter_off(machine_id, Some(UsageKind::Running)).await;
        Ok(())
    }

    async fn removed(&self, machine_id: &str) -> Result<()> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(()) };
        self.provider(&account)?.delete(&machine.handle()).await.map_err(cloud)?;
        self.meter_off(machine_id, None).await;
        self.machines.delete(machine_id).await
    }

    async fn spot(&self, machine_id: &str) -> Result<Option<SpotMachine>> {
        self.spot_machine(machine_id).await
    }

    async fn interrupted(&self, machine_id: &str, at: i64) -> Result<()> {
        // It stops within two minutes, and nothing here may see that happen: the meter ends now.
        self.meter_off(machine_id, Some(UsageKind::Running)).await;
        self.machines.set_interrupted(machine_id, Some(at)).await
    }

    async fn returned(&self, machine_id: &str) -> Result<()> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(()) };
        self.meter_on(&machine, &account, UsageKind::Running).await;
        self.resumed(&machine).await
    }
}

impl CloudService {
    /// The machine was started, but its agent did not connect: its boot failed, or it has no internet.
    pub async fn never_came_up(&self, machine_id: &str, error: &Error) {
        if let Ok(Some((machine, _))) = self.backing(machine_id).await {
            self.tell_failed(&machine.owner_id, machine_id, &machine.name, error);
        }
    }

    /// The instance behind a machine and its account, whoever owns them: the fleet has checked access.
    pub(super) async fn backing(&self, machine_id: &str) -> Result<Option<(CloudMachine, CloudAccount)>> {
        let Some(machine) = self.machines.get(machine_id).await? else { return Ok(None) };
        let account = self.accounts.get(&machine.account_id).await?;
        Ok(account.map(|account| (machine, account)))
    }
}
