//! Lifecycle rules that need no storage or network: when an empty server should stop.

mod idle;

pub use idle::{IdleVerdict, current_count, judge};
