//! What a TeamSpeak server consists of, and the ServerQuery text it is read from and changed with.

mod divider;
mod layout;
mod looks;
mod query;
mod room;
#[cfg(test)]
mod tests;

pub use divider::Divider;
pub use layout::{Language, Place, layout};
pub use looks::{Icon, VoiceLooks, design_url};
pub use query::{Command, Row, rows};
pub use room::{VoiceBan, VoiceChannel, VoiceGroup, VoicePerson, VoiceRoom};
