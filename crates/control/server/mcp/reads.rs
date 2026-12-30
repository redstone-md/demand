//! Which tools change nothing. An action is taken for one that does until it is listed here, so a new action
//! never slips into a connection that may only view.

/// Tools a connection that may only view gets, besides the two for pages.
const VIEW: [&str; 27] = [
    "first_server_options",
    "launcher_mods",
    "list_plugins",
    "list_save_folders",
    "list_saves",
    "list_server_snapshots",
    "map_catalog",
    "map_details",
    "pack_changelog",
    "pack_versions",
    "plan_pack",
    "plugin_dependencies",
    "plugin_jobs",
    "plugin_versions",
    "read_console",
    "read_pack",
    "read_player_lists",
    "read_plugin_permissions",
    "read_properties",
    "read_usage",
    "read_voice",
    "save_job",
    "search_maps",
    "search_packs",
    "search_plugins",
    "server_backup_jobs",
    "server_deletion",
];

/// Tools that change nothing either, but give away what opens other doors: any file of a server, the settings of a plugin with its keys, the password of
/// its backups, invite codes of the launcher.
const REVEALING: [&str; 5] =
    ["launcher_state", "launcher_studio", "read_file", "read_plugin_settings", "server_backup_password"];

pub fn viewable(name: &str) -> bool {
    VIEW.contains(&name)
}

/// Whether a tool only reads, so an app need not ask before it calls it.
pub fn reads(name: &str) -> bool {
    viewable(name) || REVEALING.contains(&name)
}

#[cfg(test)]
pub fn all() -> impl Iterator<Item = &'static str> {
    VIEW.into_iter().chain(REVEALING)
}
