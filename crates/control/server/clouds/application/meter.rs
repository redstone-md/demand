//! The meter: estimated billing spans of each machine, opened and closed as Demand powers it and as the
//! cloud reports its state. Spans use the price when they open; price changes apply to the next span.

use demand_providers::aws::{OFFERS, price};
use demand_providers::{Price, VmState};
use voltrs::{Result, log};

use super::CloudService;
use crate::app::now;
use crate::clouds::domain::{CloudAccount, CloudMachine, CloudProvider, Usage, UsageKind};

impl CloudService {
    /// The estimated price of a machine type in the account's region.
    pub(super) fn price(&self, account: &CloudAccount, machine_type: &str) -> Option<Price> {
        match account.provider {
            CloudProvider::Aws => {
                OFFERS.iter().find(|offer| offer.name == machine_type).map(|offer| price(&account.region, offer))
            }
        }
    }

    /// Starts billing `kind` for the machine, unless it is billed already. The meter only estimates, so a
    /// failure is logged and never fails the power action that triggered it.
    pub(super) async fn meter_on(&self, machine: &CloudMachine, account: &CloudAccount, kind: UsageKind) {
        if let Err(error) = self.open_span(machine, account, kind).await {
            log::error(&format!("cannot meter machine {}: {}", machine.machine_id, error.message()));
        }
    }

    async fn open_span(&self, machine: &CloudMachine, account: &CloudAccount, kind: UsageKind) -> Result<()> {
        let _turn = self.metering.lock().await;
        if self.usage.is_open(&machine.machine_id, kind).await? {
            return Ok(());
        }
        let Some(price) = self.price(account, &machine.machine_type) else { return Ok(()) };
        let usd_per_hour = match kind {
            UsageKind::Running => price.running_per_hour,
            UsageKind::Disk => price.disk_per_hour(machine.disk_gb),
        };
        let usage = Usage {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: machine.owner_id.clone(),
            account_id: account.id.clone(),
            machine_id: machine.machine_id.clone(),
            kind,
            usd_per_hour,
            started_at: now(),
            ended_at: None,
        };
        self.usage.open(&usage).await
    }

    /// Stops billing `kind` for the machine, or everything when `kind` is `None`.
    pub(super) async fn meter_off(&self, machine_id: &str, kind: Option<UsageKind>) {
        if let Err(error) = self.usage.close(machine_id, kind, now()).await {
            log::error(&format!("cannot meter machine {machine_id}: {}", error.message()));
        }
    }

    /// Brings the meter in line with the state the cloud reports.
    pub(super) async fn follow(&self, machine: &CloudMachine, account: &CloudAccount, state: VmState) {
        match state {
            // The disk bills in every state but gone; this also meters machines older than the meter.
            VmState::Pending | VmState::Running => {
                self.meter_on(machine, account, UsageKind::Disk).await;
                self.meter_on(machine, account, UsageKind::Running).await;
            }
            VmState::Stopping | VmState::Stopped => {
                self.meter_on(machine, account, UsageKind::Disk).await;
                self.meter_off(&machine.machine_id, Some(UsageKind::Running)).await;
            }
            VmState::Gone => self.meter_off(&machine.machine_id, None).await,
        }
    }
}
