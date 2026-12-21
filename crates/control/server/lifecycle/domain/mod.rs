//! Lifecycle rules that need no storage or network: when an empty server should stop, and the stages of
//! the on-demand cycle.

mod idle;
mod ondemand;

pub use idle::{IdleVerdict, current_count, judge};
pub use ondemand::{Activity, Cycle, DEFAULT_WAKE_MS, Stage};
