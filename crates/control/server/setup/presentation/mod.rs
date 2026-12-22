//! HTTP side of the setup: the gate that leads a new instance to its wizard, the wizard's page and actions, and
//! the welcome of invited members.

mod actions;
mod cookie;
mod gate;
mod pages;
mod views;
mod welcome;

pub use cookie::SetupCookie;
pub use gate::gate;
pub use views::{ChecklistView, checklist};
