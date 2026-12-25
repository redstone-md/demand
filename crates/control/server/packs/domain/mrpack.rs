//! Modrinth's pack format: <https://support.modrinth.com/en/articles/8802351-modrinth-modpack-format-mrpack>.

use std::collections::HashMap;

use serde::Deserialize;

use super::{Loader, Plan, PlanFile, RemoteFile, Runtime, download_allowed};

/// The file of the archive that lists what the pack needs.
pub const INDEX: &str = "modrinth.index.json";
/// Version 1 of the format, the only one so far.
pub(super) const FORMAT: u32 = 1;
const MAX_FILES: usize = 5000;

/// Whose files are asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Server,
    Client,
}

impl Side {
    /// The format's folders, in the order they apply.
    fn overrides(self) -> [&'static str; 2] {
        match self {
            Self::Server => ["overrides", "server-overrides"],
            Self::Client => ["overrides", "client-overrides"],
        }
    }
}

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

/// What a pack says about itself.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version_id: String,
    #[serde(default)]
    pub summary: Option<String>,
}

/// The longest name and version shown; both are the author's text and are stored.
const MAX_LABEL: usize = 100;

pub fn read_about(json: &str) -> Result<About, String> {
    let about: About = serde_json::from_str(json).map_err(|_| "The pack's index cannot be read.".to_owned())?;
    let short = |text: &str| -> String { text.trim().chars().filter(|c| !c.is_control()).take(MAX_LABEL).collect() };
    let name = Some(short(&about.name)).filter(|name| !name.is_empty()).unwrap_or_else(|| "Modpack".into());
    Ok(About { name, version_id: short(&about.version_id), ..about })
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
    #[serde(default)]
    client: String,
}

impl Env {
    fn of(&self, side: Side) -> &str {
        match side {
            Side::Server => &self.server,
            Side::Client => &self.client,
        }
    }

    fn one_sided(&self) -> bool {
        self.server == "unsupported" || self.client == "unsupported"
    }
}

/// Turns `modrinth.index.json` into a plan for one side. `entries` are the paths in the archive.
pub fn read_index(json: &str, archive: RemoteFile, entries: &[String], side: Side) -> Result<Plan, String> {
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
    // Many programs export every file as required on both sides, which says nothing.
    let sided = side == Side::Server && index.files.iter().filter_map(|file| file.env.as_ref()).any(Env::one_sided);
    for file in index.files {
        let env = file.env.as_ref().map(|env| env.of(side)).unwrap_or_default();
        if env == "unsupported" {
            left_out.push(name(&file.path));
            continue;
        }
        let optional = side == Side::Client && env == "optional";
        let url = file
            .downloads
            .into_iter()
            .find(|url| download_allowed(url))
            .ok_or_else(|| format!("{} comes from a site packs may not load files from.", file.path))?;
        let remote = RemoteFile { url, sha512: file.hashes.sha512, sha1: file.hashes.sha1, size: file.file_size };
        files.push(PlanFile { path: file.path.replace('\\', "/"), file: remote, optional });
    }
    if side == Side::Client {
        left_out
            .extend(entries.iter().filter(|entry| entry.starts_with("server-overrides/mods/")).map(|jar| name(jar)));
    }
    let overrides: Vec<String> = side
        .overrides()
        .into_iter()
        .filter(|folder| entries.iter().any(|entry| entry.starts_with(&format!("{folder}/"))))
        .map(str::to_owned)
        .collect();
    let packed = overrides.iter().map(|folder| super::manifest::mods_in(entries, folder)).sum::<usize>();
    let mods = files.iter().filter(|file| file.path.starts_with("mods/")).count() + packed;
    let archive = (!overrides.is_empty()).then_some(archive);
    Ok(Plan { archive, overrides, files, mods, left_out, sided, ..Plan::of(runtime) })
}

fn runtime(dependencies: &HashMap<String, String>) -> Result<Runtime, String> {
    let game_version = dependencies.get("minecraft").ok_or("The pack does not name its Minecraft version.")?.clone();
    [Loader::Neoforge, Loader::Forge, Loader::Fabric, Loader::Quilt]
        .into_iter()
        .find_map(|loader| {
            let loader_version = dependencies.get(loader.dependency())?.clone();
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
                "env":{{"client":"optional","server":"unsupported"}}}}]}}"#
        )
    }

    fn archive() -> RemoteFile {
        RemoteFile { url: "https://cdn.modrinth.com/p.mrpack".into(), sha512: None, sha1: None, size: 9 }
    }

    #[test]
    fn an_index_leaves_out_client_files_and_takes_the_server_folders() {
        let entries = [
            "modrinth.index.json",
            "overrides/mods/own.jar",
            "client-overrides/options.txt",
            "server-overrides/mods/s.jar",
        ]
        .map(Into::into);
        let plan = read_index(&index("https://cdn.modrinth.com/a"), archive(), &entries, Side::Server).unwrap();
        assert_eq!(plan.runtime.label(), "fabric 0.16.9 1.21.1");
        assert_eq!(plan.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["mods/a.jar"]);
        assert!(plan.sided);
        assert_eq!(
            (plan.left_out, plan.overrides, plan.mods),
            (vec!["hud.jar".into()], vec!["overrides".into(), "server-overrides".into()], 3)
        );
        let plan = read_index(&index("https://cdn.modrinth.com/a"), archive(), &entries, Side::Client).unwrap();
        let files: Vec<_> = plan.files.iter().map(|file| (file.path.as_str(), file.optional)).collect();
        assert_eq!(files, [("mods/a.jar", false), ("mods/hud.jar", true)]);
        assert_eq!(plan.overrides, ["overrides", "client-overrides"]);
        assert_eq!(plan.left_out, ["s.jar"]);
    }

    #[test]
    fn a_pack_that_needs_everything_everywhere_tells_nothing_about_sides() {
        let json = index("https://cdn.modrinth.com/a").replace("unsupported", "required");
        assert!(!read_index(&json, archive(), &[], Side::Server).unwrap().sided);
        let json = json.replacen("\"client\":\"required\"", "\"client\":\"unsupported\"", 1);
        assert!(read_index(&json, archive(), &[], Side::Server).unwrap().sided);
    }

    #[test]
    fn a_file_from_another_site_refuses_the_pack() {
        for url in ["https://evil.example/a.jar", "http://cdn.modrinth.com/a.jar"] {
            assert!(read_index(&index(url), archive(), &[], Side::Server).unwrap_err().contains("mods/a.jar"));
        }
    }
}
