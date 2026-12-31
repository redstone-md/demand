//! Runs the reconciler: every 15 seconds for servers whose address moved, which covers a new placement, a
//! start on a woken machine and a cloud machine back with a new IP, and every 5 minutes, and at start, for
//! all of them, which puts back records changed by hand. A change of a name by country does not wait for the beat.

use std::time::Duration;

use voltrs::{AppHandle, log};

use crate::domains::Domains;

const EVERY: Duration = Duration::from_secs(15);
/// Agents open their port within this time of hearing of their first name.
const HEARD: Duration = Duration::from_millis(500);
/// 20 beats of 15 seconds.
const FULL_EVERY: u32 = 20;

pub async fn run(app: AppHandle) {
    let Some(service) = app.state::<Domains>().service.clone() else { return };
    let mut beat = 0u32;
    loop {
        // A pass waits on providers; shutdown does not wait for it.
        let pass = async {
            // First, so the bridges answer for a name before it is handed over to them.
            match service.publish().await {
                Ok(true) => tokio::time::sleep(HEARD).await,
                Ok(false) => {}
                Err(error) => log::error(&format!("names by country: {}", error.message())),
            }
            if let Err(error) = service.reconcile_all(beat == 0).await {
                log::error(&format!("domains: {}", error.message()));
            }
            let _ = tokio::time::timeout(EVERY, service.hurry.notified()).await;
        };
        tokio::select! {
            _ = app.stopping() => break,
            _ = pass => {}
        }
        beat = (beat + 1) % FULL_EVERY;
    }
}
