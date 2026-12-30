//! Changes to whole folders of a server's data: moves, copies, archives, sizes and uploads in parts.
//!
//! Paths go through the capability handle like the file manager's (see `browse`), and none may pass through a
//! link, even one that stays inside the data directory.

mod append;
pub(super) mod archive;
mod copy;
mod measure;
mod moves;
mod pack;
pub(super) mod site;
#[cfg(test)]
mod tests;
mod unpack;

pub use append::append;
pub use copy::copy;
pub use measure::{Measure, add, measure};
pub use moves::move_all;
pub use pack::pack;
pub use unpack::unpack;

/// Folders nested deeper are refused: each level holds an open handle.
const MAX_DEPTH: usize = 128;
const TOO_DEEP: &str = "The folders are nested too deep.";

/// The name something is built under before it is put in place; hidden, so games and the panel skip it.
pub(super) fn unfinished(target: &std::path::Path, kind: &str) -> std::path::PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    target.with_file_name(format!(".{name}.{kind}"))
}
