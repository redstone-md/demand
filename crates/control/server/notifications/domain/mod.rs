//! What owners are told about, in which words, and where to.

mod channel;
mod event;
mod message;
mod messenger;
mod words;

pub use channel::{Channel, ChannelKind, ChannelRepository, EventChoice, MarkRepository, Preferences, Refusal};
pub use event::{About, Event, EventKind, What};
pub use message::Message;
pub use messenger::{Failure, Messenger};
