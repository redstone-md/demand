//! Use cases of the lifecycle: stopping servers nobody plays on, and the on-demand cycle that releases
//! their machines and wakes them again.

mod idle;
mod ondemand;
mod restart;

pub use idle::IdleService;
pub use ondemand::OnDemandService;
pub use restart::{RestartService, RestartView};
