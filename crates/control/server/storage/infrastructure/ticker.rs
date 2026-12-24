//! Looks every five minutes whether the backup of a sleeping server is due for a check.

use voltrs::{AppHandle, log};

use crate::machines::Machines;
use crate::servers::Servers;
use crate::storage::Storage;
use crate::storage::application::CHECKS_EVERY;

pub async fn run(app: AppHandle) {
    let Some(storage) = app.state::<Storage>().service.clone() else { return };
    loop {
        tokio::select! {
            _ = app.stopping() => break,
            _ = tokio::time::sleep(CHECKS_EVERY) => {}
        }
        let (servers, machines) = (&app.state::<Servers>().service, &app.state::<Machines>().service);
        if let Err(error) = storage.check_due(servers, machines).await {
            log::error(&format!("cannot look for backups to check: {}", error.message()));
        }
    }
}
