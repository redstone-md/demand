//! Spot machines the cloud takes back. Their agent watches the cloud's metadata service and tells the panel
//! about two minutes ahead; another module then stops the servers and backs them up.

use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::PreemptionWatch;
use voltrs::{Result, log};

use super::MachineService;
use crate::app::now;
use crate::machines::domain::{InterruptionNotice, MachineFacts};

/// How long a machine its cloud started again stays up for someone to use before it sleeps.
const RETURN_GRACE: Duration = Duration::from_secs(30);

/// Told when the cloud announces it takes a machine back; called from a session task, so it returns quickly.
pub trait PreemptionObserver: Send + Sync {
    fn preempted(&self, machine_id: &str);
}

impl MachineService {
    pub fn set_preemption_observer(&self, observer: Arc<dyn PreemptionObserver>) {
        let _ = self.preemption_observer.set(observer);
    }

    /// What a connecting agent has to watch for. A machine that booted since its interruption was started by
    /// its cloud, not by Demand, so it is billed for nobody: it sleeps unless someone uses it at once.
    pub async fn preemption_watch(&self, id: &str, facts: &MachineFacts) -> PreemptionWatch {
        let Some(waker) = self.waker.get() else { return PreemptionWatch::Unspecified };
        let spot = match waker.spot(id).await {
            Ok(Some(spot)) => spot,
            Ok(None) => return PreemptionWatch::Unspecified,
            Err(error) => {
                log::error(&format!("machine {id}: cannot tell whether it is spot: {}", error.message()));
                return PreemptionWatch::Unspecified;
            }
        };
        if spot.interrupted_at.is_some_and(|at| facts.boot_time > at) {
            if let Err(error) = waker.returned(id).await {
                log::error(&format!("machine {id} came back: {}", error.message()));
            }
            if let Some(me) = self.me.upgrade() {
                let id = id.to_owned();
                tokio::spawn(async move {
                    tokio::time::sleep(RETURN_GRACE).await;
                    me.rest(&id);
                });
            }
        }
        match spot.notice {
            InterruptionNotice::Aws => PreemptionWatch::Aws,
            InterruptionNotice::Gcp => PreemptionWatch::Gcp,
        }
    }

    /// When the cloud last took this spot machine back; `None` since its next start, or on any other machine.
    pub async fn reclaimed_at(&self, id: Option<&str>) -> Result<Option<i64>> {
        match (id, self.waker.get()) {
            (Some(id), Some(waker)) => Ok(waker.spot(id).await?.and_then(|spot| spot.interrupted_at)),
            _ => Ok(None),
        }
    }

    /// The agent of machine `id` saw the notice. It repeats it after a reconnect, as when the panel was
    /// restarted meanwhile, so the observer hears it again but the time stays the first one.
    pub async fn preempted(&self, id: &str) -> Result<()> {
        let Some(waker) = self.waker.get() else { return Ok(()) };
        let Some(spot) = waker.spot(id).await? else { return Ok(()) };
        if spot.interrupted_at.is_none() {
            waker.interrupted(id, now()).await?;
            log::warn(&format!("machine {id}: its cloud takes it back"));
        }
        if let Some(observer) = self.preemption_observer.get() {
            observer.preempted(id);
        }
        Ok(())
    }
}
