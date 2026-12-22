//! Modrinth's pack format: <https://support.modrinth.com/en/articles/8802351-modrinth-modpack-format-mrpack>.

use std::collections::HashMap;

use serde::Deserialize;

use super::{Loader, Plan, PlanFile, RemoteFile, Runtime, download_allowed};

/// Version 1 of the format, the only one so far.
const FORMAT: u32 = 1;
const MAX_FILES: usize = 5000;
/// The format's folders for a server, in the order they apply.
const OVERRIDES: [&str; 2] = ["overrides", "server-overrides"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index {
    format_version: u32,
    #[serde(default)]
    files: Vec<IndexFile>,
    #[serde(default)]
    dependencies: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexFile {
    path: String,
    #[serde(default)]
    hashes: Hashes,
    env: Option<Env>,
    #[serde(default)]
    downloads: Vec<String>,
    #[serde(default)]
    file_size: u64,
}

#[derive(Default, Deserialize)]
struct Hashes {
    sha1: Option<String>,
    sha512: Option<String>,
}

#[derive(Deserialize)]
struct Env {
    #[serde(default)]
    server: String,
}

/// Turns `modrinth.index.json` into a plan. `entries` are the paths in the archive.
pub fn read_index(json: &str, archive: RemoteFile, entries: &[String]) -> Result<Plan, String> {
    let index: Index = serde_json::from_str(json).map_err(|_| "The pack's index cannot be read.".to_owned())?;
    if index.format_version != FORMAT {
        return Err("The pack uses a newer format than this version of Demand reads.".into());
    }
    if index.files.len() > MAX_FILES {
        return Err("The pack lists too many files.".into());
    }
    let runtime = runtime(&index.dependencies)?;
    let mut files = Vec::with_capacity(index.files.len());
    let mut left_out = Vec::new();
    for file in index.files {
        if file.env.is_some_and(|env| env.server == "unsupported") {
            left_out.push(name(&file.path));
            continue;
        }
        let url = file
            .downloads
            .into_iter()
            .find(|url| download_allowed(url))
            .ok_or_else(|| format!("{} comes from a site packs may not load files from.", file.path))?;
        let remote = RemoteFile { url, sha512: file.hashes.sha512, sha1: file.hashes.sha1, size: file.file_size };
        files.push(PlanFile { path: file.path.replace('\\', "/"), file: remote });
    }
    let overrides: Vec<String> = OVERRIDES
        .iter()
        .filter(|folder| entries.iter().any(|entry| entry.starts_with(&format!("{folder}/"))))
        .map(|folder| (*folder).to_owned())
        .collect();
    let packed = overrides.iter().map(|folder| super::manifest::mods_in(entries, folder)).sum::<usize>();
    let mods = files.iter().filter(|file| file.path.starts_with("mods/")).count() + packed;
    let archive = (!overrides.is_empty()).then_some(archive);
    Ok(Plan { runtime, archive, overrides, files, mods, left_out, server_pack: false, blocked: Vec::new() })
}

fn runtime(dependencies: &HashMap<String, String>) -> Result<Runtime, String> {
    let game_version = dependencies.get("minecraft").ok_or("The pack does not name its Minecraft version.")?.clone();
    let names = [
        ("neoforge", Loader::Neoforge),
        ("forge", Loader::Forge),
        ("fabric-loader", Loader::Fabric),
        ("quilt-loader", Loader::Quilt),
    ];
    names
        .into_iter()
        .find_map(|(name, loader)| {
            let loader_version = dependencies.get(name)?.clone();
            Some(Runtime { loader, loader_version, game_version: game_version.clone() })
        })
        .ok_or_else(|| "The pack has no mod loader Demand can install.".into())
}

fn name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(url: &str) -> String {
        format!(
            r#"{{"formatVersion":1,"game":"minecraft","versionId":"1","name":"P",
            "dependencies":{{"minecraft":"1.21.1","fabric-loader":"0.16.9"}},
            "files":[
              {{"path":"mods/a.jar","hashes":{{"sha1":"aa","sha512":"bb"}},"downloads":["{url}"],"fileSize":5,
                "env":{{"client":"required","server":"required"}}}},
              {{"path":"mods/hud.jar","hashes":{{"sha1":"cc"}},"downloads":["https://cdn.modrinth.com/h"],"fileSize":5,
                "env":{{"client":"required","server":"unsupported"}}}}]}}"#
        )
    }

    fn archive() -> RemoteFile {
        RemoteFile { url: "https://cdn.modrinth.com/p.mrpack".into(), sha512: None, sha1: None, size: 9 }
    }

    #[test]
    fn an_index_leaves_out_client_files_and_takes_the_server_folders() {
        let entries = ["modrinth.index.json", "overrides/mods/own.jar", "client-overrides/options.txt"].map(Into::into);
        let plan = read_index(&index("https://cdn.modrinth.com/a"), archive(), &entries).unwrap();
        assert_eq!(plan.runtime.label(), "fabric 0.16.9 1.21.1");
        assert_eq!(plan.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["mods/a.jar"]);
        assert_eq!(
            (plan.left_out, plan.overrides, plan.mods),
            (vec!["hud.jar".to_owned()], vec!["overrides".to_owned()], 2)
        );
    }

    #[test]
    fn a_file_from_another_site_refuses_the_pack() {
        for url in ["https://evil.example/a.jar", "http://cdn.modrinth.com/a.jar"] {
            assert!(read_index(&index(url), archive(), &[]).unwrap_err().contains("mods/a.jar"));
        }
    }
}
