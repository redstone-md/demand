//! Pterodactyl and Pelican eggs, the game definitions Demand runs.
//!
//! [`Egg::parse`] reads `PTDL_v2` and `PLCN_v1` to `PLCN_v3` files, JSON or YAML, into one
//! [`Egg`]. [`placeholders`] fills `{{...}}` templates the way Wings does, and [`Variable::check`]
//! validates a value against the variable's Laravel rules.

mod convert;
mod error;
pub mod identity;
mod model;
pub mod placeholders;
mod raw;
mod rules;

pub use error::EggError;
pub use model::{ConfigFile, Egg, Format, Image, Install, Parser, StartupCommand, Stop, StopSignal, Variable};
