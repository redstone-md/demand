//! Plugins and mods of a server: what its software loads, the catalogs of Modrinth and uMod, and the settings and
//! permissions of Rust plugins.

mod catalog;
mod console;
mod settings;
mod software;
mod source;
mod umod;

pub use catalog::{
    CATEGORIES, Project, SORTS, SearchHit, SearchPage, Version, default_version, is_update, safe_file_name,
    search_facets,
};
pub use console::{group_line, load_problems, permissions_in};
pub use settings::{SettingChange, SettingField, fields, patched};
pub use software::{ContentKind, FRAMEWORK, Platform, Software, exact_game_version, framework, version_from_history};
pub use source::{PluginSource, permission_of};
pub use umod::{UMOD_SORTS, UmodPage, UmodPlugin, newer};
