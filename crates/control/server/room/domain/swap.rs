//! A swap in progress, or the last one of a server when it failed.

use voltrs::prelude::*;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SwapStage {
    /// Waiting for the servers that make room to be offline.
    Stopping,
    /// They are; the new server was asked to start.
    Starting,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swap {
    /// The servers that make room, by id.
    pub stopping: Vec<String>,
    pub stage: SwapStage,
    /// Why it failed.
    pub error: Option<String>,
}
