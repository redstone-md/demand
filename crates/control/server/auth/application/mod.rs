//! Use cases of the auth module, independent of HTTP.

mod accounts;
mod oauth;
mod recovery;
pub mod secrets;
mod sessions;
mod tokens;
pub mod validation;

pub use accounts::{AccountService, INVITE_ONLY};
pub use oauth::{OAuthLinker, OAuthProfile};
pub use recovery::RecoveryService;
pub use sessions::{SESSION_TTL, SessionService};
pub use tokens::ApiTokenService;
