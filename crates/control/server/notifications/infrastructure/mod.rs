//! Telegram, Discord, storage and the rest of Demand, behind the notifications module.

mod discord;
#[cfg(feature = "sql")]
mod sql;
mod telegram;
mod ticker;
mod world;

use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{Client, redirect};

use crate::app::Services;
use crate::db::Database;

pub use discord::Discord;
#[cfg(feature = "sql")]
pub use sql::{SqlNotifications, migrations};
pub use telegram::{Chat, SearchFailure, Telegram};
pub use ticker::run;
pub use world::AppWorld;

const TIMEOUT: Duration = Duration::from_secs(15);

#[cfg(feature = "sql")]
pub fn store(services: &Services) -> Arc<SqlNotifications> {
    match &services.db {
        Database::Sql(db) => Arc::new(SqlNotifications::new(db.clone())),
    }
}

/// A client that goes only where it is sent: a redirect would carry the secret in the path elsewhere.
fn client() -> Client {
    Client::builder().timeout(TIMEOUT).redirect(redirect::Policy::none()).build().unwrap_or_default()
}

/// The `Retry-After` header in seconds, which may have a fraction.
fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    let seconds = headers.get(RETRY_AFTER)?.to_str().ok()?.trim().parse::<f64>().ok()?;
    Duration::try_from_secs_f64(seconds).ok()
}
