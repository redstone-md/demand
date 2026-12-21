//! Spot machines the cloud takes back: when it happened, and what is left to clean up afterwards.

use demand_providers::VmState;
use voltrs::{Result, log};

use super::CloudService;
use crate::app::now;
use crate::clouds::domain::{CloudAccount, CloudMachine, CloudProvider};
use crate::machines::domain::{InterruptionNotice, SpotMachine};

/// A machine created a moment ago may not be listed by its cloud yet; it is not gone.
const SETTLED_SECONDS: i64 = 10 * 60;

impl CloudService {
    pub(super) async fn spot_machine(&self, machine_id: &str) -> Result<Option<SpotMachine>> {
        let Some((machine, account)) = self.backing(machine_id).await? else { return Ok(None) };
        let notice = match account.provider {
            CloudProvider::Aws => InterruptionNotice::Aws,
            CloudProvider::Gcp => InterruptionNotice::Gcp,
        };
        Ok(machine.market.is_spot().then_some(SpotMachine { notice, interrupted_at: machine.interrupted_at }))
    }

    /// The owner started the machine again, so its last interruption is over.
    pub(super) async fn resumed(&self, machine: &CloudMachine) -> Result<()> {
        if machine.interrupted_at.is_none() {
            return Ok(());
        }
        self.machines.set_interrupted(&machine.machine_id, None).await
    }

    /// A spot machine deleted in the cloud's own console may be launched again by the request it came from,
    /// where nothing in Demand would show it: end that request too.
    pub(super) async fn end_leftovers(&self, machine: &CloudMachine, account: &CloudAccount, state: VmState) {
        if state != VmState::Gone || !machine.market.is_spot() || now() - machine.created_at < SETTLED_SECONDS {
            return;
        }
        let ended = match self.provider(account) {
            Ok(provider) => provider.delete(&machine.handle()).await.map_err(|error| error.to_string()),
            Err(error) => Err(error.message().to_owned()),
        };
        if let Err(error) = ended {
            log::error(&format!("machine {}: its spot request may still be open: {error}", machine.machine_id));
        }
    }
}
