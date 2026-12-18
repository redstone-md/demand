//! Cloud drives connected with OAuth 2.0 (authorization code with PKCE): Google Drive, Dropbox, OneDrive and
//! Yandex Disk. The control plane holds each drive's refresh token and hands agents short-lived access tokens.

mod client;
mod paste;
mod providers;
pub mod quota;
mod routes;
#[cfg(test)]
pub(crate) mod tests;

pub use client::{Authorization, DriveApps};
pub use providers::{DriveApp, Return};
