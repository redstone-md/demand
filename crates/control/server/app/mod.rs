//! Application wiring: the module contract, shared services and the start sequence.

mod bootstrap;
mod errors;
mod locale;
#[allow(dead_code)] // the modules that show modpacks and maps use it
pub mod markup;
mod module;
mod notice;
mod query;

pub use bootstrap::Bootstrap;
pub use errors::{ResultExt, now, now_ms};
pub use locale::{localized, plain_locale};
pub use module::{Module, Services};
pub use notice::Notice;
pub use query::page_query;
