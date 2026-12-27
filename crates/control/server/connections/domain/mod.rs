//! What a connected app is, independent of where it is stored.

mod records;
pub mod redirects;

pub use records::{Client, ConnectedApp, ConnectionRepository, Grant, IssuedTokens, Scope};
