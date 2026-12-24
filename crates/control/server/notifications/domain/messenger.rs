//! A service that carries messages, as the notifications see it.

use std::time::Duration;

use async_trait::async_trait;

use super::{Message, Refusal};

/// Why a message did not go out. Holds no text of the HTTP client, whose errors contain the secret URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The service will not take messages for this channel again.
    Refused(Refusal),
    /// The service asked to wait this long.
    Later(Duration),
    /// The Telegram group got a new id.
    Moved(String),
    /// The service did not answer, or has trouble of its own.
    Unreachable,
    /// The service does not take this message; the HTTP status it answered with.
    Rejected(u16),
}

#[async_trait]
pub trait Messenger: Send + Sync {
    /// Sends `message` once. `secret` is the channel's token, `chat` where it writes when the token does not say.
    async fn send(&self, secret: &str, chat: &str, message: &Message) -> Result<(), Failure>;
}
