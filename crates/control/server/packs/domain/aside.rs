//! What another pack must not find on a server: the mods, settings and scripts of the one before.

use time::OffsetDateTime;

/// Folders packs fill. Worlds, plugins and the server's own settings are not among them.
const FOLDERS: [&str; 9] = [
    "mods",
    "coremods",
    "config",
    "defaultconfigs",
    "kubejs",
    "scripts",
    "openloader",
    "global_packs",
    "patchouli_books",
];
/// Where they go, one folder for each change.
const ASIDE: &str = "old-packs";

/// The moves that set the folders aside at `now`, from and to; those that are not there are skipped.
pub fn set_aside(now: i64) -> Vec<(String, String)> {
    let at = OffsetDateTime::from_unix_timestamp(now).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let (date, time) = (at.date(), at.time());
    let folder = format!("{ASIDE}/{date}_{:02}-{:02}-{:02}", time.hour(), time.minute(), time.second());
    FOLDERS.into_iter().map(|name| (name.to_owned(), format!("{folder}/{name}"))).collect()
}
