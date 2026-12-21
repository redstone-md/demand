//! Lifecycle rules that need no storage or network: when an empty server should stop, how often a crashed
//! one is restarted, and the stages of the on-demand cycle.

mod idle;
mod ondemand;
mod restart;

pub use idle::{IdleVerdict, current_count, judge};
pub use ondemand::{Activity, Cycle, Stage, minutes_left};
pub use restart::{MAX_RESTARTS, WINDOW_MS, next_restart};
