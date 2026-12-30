//! Outside services of the plugins module.

mod modrinth;
mod umod;

pub use modrinth::Modrinth;
pub use umod::{Download, MAX_SOURCE, Umod};
