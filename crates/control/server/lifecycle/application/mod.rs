//! Use cases of the lifecycle: stopping servers nobody plays on, and the on-demand cycle that releases
//! their machines and wakes them again.

mod again;
mod idle;
mod ondemand;
mod restart;

pub use idle::IdleService;
pub use ondemand::{NO_CLOUD_RIGHT, OnDemandService, files_stay};
pub use restart::{RestartService, RestartView};
