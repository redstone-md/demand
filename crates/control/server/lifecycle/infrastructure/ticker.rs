//! Runs the idle check every 15 seconds, so a server stops within that much of its `idle_after`.

use std::time::Duration;

use voltrs::AppHandle;

use crate::app::now_ms;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::servers::Servers;

const EVERY: Duration = Duration::from_secs(15);

pub async fn run(app: AppHandle) {
    let idle = app.state::<Lifecycle>().idle.clone();
    let ondemand = app.state::<Lifecycle>().ondemand.clone();
    let machines = app.state::<Machines>().service.clone();
    loop {
        tokio::select! {
            _ = app.stopping() => break,
            _ = tokio::time::sleep(EVERY) => {}
        }
        idle.tick(now_ms(), &app.state::<Servers>().service, &machines, &ondemand).await;
    }
}
