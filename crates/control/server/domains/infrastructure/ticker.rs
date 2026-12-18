//! Runs the reconciler: every 15 seconds for servers whose address moved, which covers a new placement, a
//! start on a woken machine and a cloud machine back with a new IP, and every 5 minutes, and at start, for
//! all of them, which puts back records changed by hand.

use std::time::Duration;

use voltrs::{AppHandle, log};

use crate::domains::Domains;

const EVERY: Duration = Duration::from_secs(15);
/// 20 beats of 15 seconds.
const FULL_EVERY: u32 = 20;

pub async fn run(app: AppHandle) {
    let Some(service) = app.state::<Domains>().service.clone() else { return };
    let mut beat = 0u32;
    loop {
        // A pass waits on providers; shutdown does not wait for it.
        let pass = async {
            if let Err(error) = service.reconcile_all(beat == 0).await {
                log::error(&format!("domains: {}", error.message()));
            }
            tokio::time::sleep(EVERY).await;
        };
        tokio::select! {
            _ = app.stopping() => break,
            _ = pass => {}
        }
        beat = (beat + 1) % FULL_EVERY;
    }
}
