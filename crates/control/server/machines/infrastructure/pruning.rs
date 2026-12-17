//! Deletes usage history older than its tier keeps, once an hour.

use std::time::Duration;

use voltrs::{AppHandle, log};

use crate::app::now;
use crate::machines::Machines;

const EVERY: Duration = Duration::from_secs(3600);

pub async fn run(app: AppHandle) {
    let service = app.state::<Machines>().service.clone();
    loop {
        if let Err(error) = service.history().prune(now()).await {
            log::error(&format!("cannot prune machine history: {}", error.message()));
        }
        tokio::select! {
            _ = app.stopping() => break,
            _ = tokio::time::sleep(EVERY) => {}
        }
    }
}
