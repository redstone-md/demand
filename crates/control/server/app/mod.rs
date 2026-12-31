//! Application wiring: the module contract, shared services and the start sequence.

mod bootstrap;
mod errors;
mod locale;
pub mod markup;
mod module;
mod notice;
mod query;

pub use bootstrap::Bootstrap;
pub use errors::{ResultExt, now, now_ms};
pub use locale::{localized, plain_locale};
pub use module::{Module, Services};
pub use notice::Notice;
pub use query::{page_number, page_query};
