//! Looks at the credits every ten minutes.

use std::time::Duration;

use voltrs::{AppHandle, log};

use crate::notifications::Notifications;

const EVERY: Duration = Duration::from_secs(10 * 60);

pub async fn run(app: AppHandle) {
    let service = app.state::<Notifications>().service.clone();
    loop {
        tokio::select! {
            _ = app.stopping() => break,
            _ = tokio::time::sleep(EVERY) => {}
        }
        if let Err(error) = service.check_budgets().await {
            log::error(&format!("notifications, credits: {}", error.message()));
        }
    }
}
