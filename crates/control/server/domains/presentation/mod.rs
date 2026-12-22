//! HTTP side of the domains module: the Domains page and the Domain field of a server's settings.

mod server;
pub(crate) mod views;
mod zones;

pub use server::{panel, refresh_later};
pub use views::DomainPanel;
