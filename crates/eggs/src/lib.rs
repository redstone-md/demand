//! Pterodactyl and Pelican eggs, the game definitions Demand runs.
//!
//! [`Egg::parse`] reads `PTDL_v1`, `PTDL_v2` and `PLCN_v1` to `PLCN_v3` files, JSON or YAML, into one
//! [`Egg`]. [`placeholders`] fills `{{...}}` templates the way Wings does, and [`Variable::check`]
//! validates a value against the variable's Laravel rules, and [`with_identity`] copies an egg under a new UUID.

mod convert;
mod copy;
mod error;
pub mod identity;
mod model;
pub mod placeholders;
mod raw;
mod rules;

pub use copy::with_identity;
pub use error::EggError;
pub use model::{ConfigFile, Egg, Format, Image, Install, Parser, StartupCommand, Stop, StopSignal, Variable};
