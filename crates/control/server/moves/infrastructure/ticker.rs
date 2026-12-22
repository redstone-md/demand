//! Looks every minute whether a server people play on needs a new spare copy.

use std::time::Duration;

use voltrs::AppHandle;

use crate::moves::Moves;

const EVERY: Duration = Duration::from_secs(60);

pub async fn run(app: AppHandle) {
    let moves = app.state::<Moves>().service.clone();
    loop {
        tokio::select! {
            _ = app.stopping() => break,
            _ = tokio::time::sleep(EVERY) => {}
        }
        moves.tick().await;
    }
}
