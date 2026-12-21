//! The meter: estimated billing spans of each machine, opened and closed as Demand powers it and as the
//! cloud reports its state. A span keeps the price it opened with; when a spot price moves, the next look at
//! the machine ends the span and opens one at the new price.

use demand_providers::{Price, VmState};
use voltrs::{Result, log};

use super::CloudService;
use crate::app::now;
use crate::clouds::domain::{CloudAccount, CloudMachine, Usage, UsageKind};

/// Smaller moves of a spot price are not worth a new span.
const NOTABLE_CHANGE: f64 = 0.01;

impl CloudService {
    /// The estimated price of a machine type in the account's region.
    pub(super) fn price(&self, account: &CloudAccount, machine_type: &str) -> Option<Price> {
        let catalog = account.provider.catalog();
        (catalog.price)(&account.region, catalog.offer(machine_type)?)
    }

    /// Starts billing `kind` for the machine, unless it is billed already. The meter only estimates, so a
    /// failure is logged and never fails the power action that triggered it.
    pub(super) async fn meter_on(&self, machine: &CloudMachine, account: &CloudAccount, kind: UsageKind) {
        if let Err(error) = self.open_span(machine, account, kind).await {
            log::error(&format!("cannot meter machine {}: {}", machine.machine_id, error.message()));
        }
    }

    async fn open_span(&self, machine: &CloudMachine, account: &CloudAccount, kind: UsageKind) -> Result<()> {
        // Asked before the lock: the cloud may take seconds to answer.
        let spot = match kind {
            UsageKind::Running if machine.market.is_spot() => {
                self.spot_price(account, &machine.machine_type, &machine.zone).await
            }
            _ => None,
        };
        let _turn = self.metering.lock().await;
        if let Some(rate) = self.usage.open_rate(&machine.machine_id, kind).await? {
            if spot.is_none_or(|spot| (spot - rate).abs() < rate * NOTABLE_CHANGE) {
                return Ok(());
            }
            self.usage.close(&machine.machine_id, Some(kind), now()).await?;
        }
        let Some(price) = self.price(account, &machine.machine_type) else { return Ok(()) };
        let usd_per_hour = match kind {
            // An unknown spot price is metered as on-demand: too much rather than too little.
            UsageKind::Running => spot.unwrap_or(price.running_per_hour),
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
