//! Copies of a server's data between two machines. The sender lists its files, the receiver asks for those it
//! does not hold, checks every one against its SHA-256 and puts the copy together only once all are there, so
//! the copy it had before stays whole until then. See `docs/domains/copies.md`.
//!
//! Everything here blocks on the disk and runs on a blocking thread; frames come and go through channels.
//! The agent is root and the files are a game's: links are passed on as they are and never followed.

mod apply;
mod hashes;
mod homes;
mod link;
mod receive;
mod send;
mod stage;
mod tree;
mod vault;

pub use homes::Homes;
pub use link::Link;
pub use receive::receive;
pub use send::{Source, send};
pub use vault::{Copy, Vault};

/// Told how many bytes were moved of how many.
pub type Progress<'a> = &'a mut dyn FnMut(u64, u64);

/// What a finished copy comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub files: u64,
    pub bytes: u64,
    /// The part that travelled.
    pub sent: u64,
}

/// Bytes of a file in one frame.
const CHUNK: usize = 256 * 1024;
/// List items in one frame, far below the gateway's message limit even with long paths.
const BATCH: usize = 500;
/// A server with more files than this is refused instead of filling the memory of a small machine.
const MAX_ENTRIES: usize = 1_000_000;
/// How often a file that changed while it was read, or arrived damaged, is taken again.
const TRIES: u32 = 3;
