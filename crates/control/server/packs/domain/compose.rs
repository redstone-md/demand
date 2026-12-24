//! An `.mrpack` made of a server: which of its files go in, and the index that lists the rest.

use std::collections::BTreeMap;

use serde::Serialize;

use super::mrpack::FORMAT;
use super::{RemoteFile, Runtime};

/// Folders and files of a server that belong to its pack rather than to its world or its owner.
pub const PACK_PATHS: [&str; 12] = [
    "config",
    "defaultconfigs",
    "kubejs",
    "scripts",
    "openloader",
    "global_packs",
    "patchouli_books",
    "coremods",
    "datapacks",
    "resources",
    "structures",
    "options.txt",
];
/// Like `PACK_PATHS`, but their files may be on the web, so each is looked at.
pub const PACK_SHELVES: [&str; 2] = ["resourcepacks", "shaderpacks"];

/// Who needs a file: `required`, `optional` or `unsupported`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Needs {
    pub client: &'static str,
    pub server: &'static str,
}

impl Needs {
    pub const BOTH: Self = Self { client: "required", server: "required" };
    pub const SERVER: Self = Self { client: "unsupported", server: "required" };

    pub fn client(optional: bool) -> Self {
        Self { client: if optional { "optional" } else { "required" }, server: "unsupported" }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Index<'a> {
    format_version: u32,
    game: &'a str,
    version_id: &'a str,
    name: &'a str,
    files: Vec<IndexFile>,
    dependencies: BTreeMap<&'static str, &'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexFile {
    path: String,
    hashes: BTreeMap<&'static str, String>,
    env: Needs,
    downloads: [String; 1],
    file_size: u64,
}

impl IndexFile {
    /// `None` for a file without both digests, which the format asks for.
    pub fn new(path: String, file: &RemoteFile, env: Needs) -> Option<Self> {
        let hashes = [("sha1", file.sha1.clone()?), ("sha512", file.sha512.clone()?)];
        Some(Self { path, hashes: hashes.into(), env, downloads: [file.url.clone()], file_size: file.size })
    }
}

/// The text of `modrinth.index.json`.
pub fn write_index(name: &str, version: &str, runtime: &Runtime, files: Vec<IndexFile>) -> String {
    let dependencies =
        [("minecraft", runtime.game_version.as_str()), (runtime.loader.dependency(), runtime.loader_version.as_str())];
    let index = Index {
        format_version: FORMAT,
        game: "minecraft",
        version_id: version,
        name,
        files,
        dependencies: dependencies.into(),
    };
    serde_json::to_string_pretty(&index).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::super::{Loader, Side, read_about, read_index};
    use super::*;

    #[test]
    fn a_written_index_reads_back_for_both_sides() {
        let file = |name: &str| RemoteFile {
            url: format!("https://cdn.modrinth.com/{name}"),
            sha512: Some("bb".into()),
            sha1: Some("aa".into()),
            size: 5,
        };
        let listed = |name: &str, needs| IndexFile::new(format!("mods/{name}"), &file(name), needs).unwrap();
        let files = vec![
            listed("both.jar", Needs::BOTH),
            listed("map.jar", Needs::client(true)),
            listed("chunks.jar", Needs::SERVER),
        ];
        let runtime = Runtime { loader: Loader::Quilt, loader_version: "0.27.1".into(), game_version: "1.20.1".into() };
        let json = write_index("Mine", "2", &runtime, files);
        let about = read_about(&json).unwrap();
        assert_eq!((about.name.as_str(), about.version_id.as_str()), ("Mine", "2"));

        let paths = |side| {
            let plan = read_index(&json, file("pack"), &["overrides/config/a".into()], side).unwrap();
            assert_eq!(plan.runtime, runtime);
            assert_eq!(plan.overrides, ["overrides"]);
            plan.files.into_iter().map(|file| (file.path, file.optional)).collect::<Vec<_>>()
        };
        let named = |name: &str, optional| (format!("mods/{name}"), optional);
        assert_eq!(paths(Side::Server), [named("both.jar", false), named("chunks.jar", false)]);
        assert_eq!(paths(Side::Client), [named("both.jar", false), named("map.jar", true)]);

        let unsigned = RemoteFile { sha512: None, ..file("x") };
        assert!(IndexFile::new("mods/x.jar".into(), &unsigned, Needs::BOTH).is_none());
    }
}
