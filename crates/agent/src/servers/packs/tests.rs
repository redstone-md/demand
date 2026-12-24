use std::io::Write;
use std::path::{Path, PathBuf};

use demand_protocol::v1::{Pack, PackFile, RemoteFile};
use sha1::{Digest, Sha1};
use zip::write::SimpleFileOptions;

use super::download::cached;
use super::marker::Installed;
use super::{adopt, download, installer, needs, put_in_place};

struct Server(PathBuf);

impl Server {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("demand-pack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(path)).ok()
    }

    /// A pack whose downloads are already in the cache, as after the first half of an install.
    fn pack(&self, version: &str, files: &[(&str, &str)], archive: &[(&str, &str)]) -> Pack {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, text) in archive {
            zip.start_file(*path, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        Pack {
            id: format!("modrinth:p:{version}"),
            archive: Some(self.cache(&zip.finish().unwrap().into_inner())),
            overrides: vec!["overrides".into(), "server-overrides".into()],
            files: files
                .iter()
                .map(|(path, text)| PackFile { path: (*path).into(), file: Some(self.cache(text.as_bytes())) })
                .collect(),
            ..Pack::default()
        }
    }

    fn cache(&self, content: &[u8]) -> RemoteFile {
        let sha1 = hex::encode(Sha1::digest(content));
        let remote = RemoteFile { url: "https://cdn.modrinth.com/x".into(), sha1, ..RemoteFile::default() };
        let path = self.0.join(cached(&remote));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
        remote
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn an_update_replaces_what_nobody_changed_and_keeps_the_rest() {
    let server = Server::new("update");
    server.write("server.properties", "from the installer");
    let first = server.pack(
        "1",
        &[("mods/a-1.jar", "a1"), ("mods/same.jar", "same"), ("mods/twin-of-same.jar", "same")],
        &[
            ("overrides/config/kept.toml", "pack"),
            ("overrides/config/plain.toml", "pack"),
            ("overrides/server.properties", "both"),
            ("server-overrides/server.properties", "server"),
            ("overrides/start.sh", "java"),
            ("overrides/map/level.dat", "seed"),
            ("client-overrides/options.txt", "client"),
        ],
    );
    let (report, _) = put_in_place(&server.0, &first).unwrap();
    assert_eq!((report.written, report.kept.len()), (7, 0));
    assert_eq!(server.read("server.properties").unwrap(), "server");
    assert_eq!(server.read("mods/same.jar"), server.read("mods/twin-of-same.jar"));
    assert!(server.read("start.sh").is_none() && server.read("options.txt").is_none());
    assert!(!needs(&server.0, &first).await.unwrap().files);

    server.write("config/kept.toml", "mine");
    server.write("map/level.dat", "played");
    let second = server.pack(
        "2",
        &[("mods/a-2.jar", "a2"), ("mods/same.jar", "same")],
        &[
            ("overrides/config/kept.toml", "new"),
            ("overrides/config/plain.toml", "new"),
            ("overrides/map/level.dat", "seed2"),
        ],
    );
    assert!(needs(&server.0, &second).await.unwrap().files);
    let (report, _) = put_in_place(&server.0, &second).unwrap();
    assert_eq!(report.kept, ["config/kept.toml"]);
    assert_eq!(server.read("config/kept.toml").unwrap(), "mine");
    assert_eq!(server.read("config/plain.toml").unwrap(), "new");
    assert_eq!(server.read("map/level.dat").unwrap(), "played");
    assert!(server.read("mods/a-1.jar").is_none() && server.read("server.properties").is_none());
    assert_eq!(
        (server.read("mods/a-2.jar").unwrap(), server.read("mods/same.jar").unwrap()),
        ("a2".into(), "same".into())
    );
    assert!(!server.0.join(download::CACHE).exists());
}

#[tokio::test]
async fn an_install_cut_short_knows_its_files_the_next_time() {
    let server = Server::new("resume");
    server.pack("1", &[("mods/a.jar", "a")], &[("overrides/config/c", "1")]);
    let pack = server.pack("1", &[("mods/a.jar", "a")], &[("overrides/config/c", "1"), ("overrides/blocked", "x")]);
    server.write("blocked/file", "in the way");
    assert!(put_in_place(&server.0, &pack).unwrap_err().contains("blocked"));
    let dir = download::open(&server.0).unwrap();
    assert!(Installed::read(&dir).id.is_empty());

    // Another version is chosen instead: what the first one wrote goes.
    std::fs::remove_dir_all(server.0.join("blocked")).unwrap();
    let other = server.pack("2", &[], &[("overrides/config/d", "2")]);
    put_in_place(&server.0, &other).unwrap();
    assert!(server.read("config/c").is_none() && server.read("mods/a.jar").is_none());
    assert_eq!(server.read("config/d").unwrap(), "2");
}

#[tokio::test]
async fn files_the_installer_brought_go_with_the_next_pack() {
    let server = Server::new("installer");
    put_in_place(&server.0, &server.pack("1", &[("mods/old.jar", "old")], &[("overrides/c", "c")])).unwrap();
    installer::prepare(&server.0).unwrap();
    assert!(server.read("mods/old.jar").is_none());

    server.write("mods/new.jar", "new");
    server.write("config/kept", "pack");
    server.write("libraries/forge.jar", "forge");
    server.write(".demand/installer.files", "./mods/new.jar\nconfig/kept\nlibraries/forge.jar\ngone\n");
    let brought =
        Pack { id: "technic:t:1".into(), loader: "technic 1".into(), from_installer: true, ..Pack::default() };
    adopt(&server.0, &brought).await.unwrap();
    assert!(!needs(&server.0, &brought).await.unwrap().files);

    // Another installer finds none of the loader's files, and one that is cut short leaves a list behind.
    server.write("config/kept", "mine");
    installer::prepare(&server.0).unwrap();
    assert!(server.read("mods/new.jar").is_none() && server.read("libraries/forge.jar").is_none());
    server.write("mods/new.jar", "new");
    server.write("libraries/forge.jar", "forge");
    server.write(".demand/installer.files", "mods/new.jar\nlibraries/forge.jar\n");
    put_in_place(&server.0, &server.pack("2", &[], &[("overrides/config/d", "2")])).unwrap();
    assert!(server.read("mods/new.jar").is_none());
    assert_eq!(server.read("config/kept").unwrap(), "mine");
    assert_eq!(server.read("libraries/forge.jar").unwrap(), "forge");
}

#[test]
fn a_pack_cannot_write_outside_or_through_a_link() {
    let server = Server::new("escape");
    let outside = Server::new("outside");
    std::os::unix::fs::symlink(&outside.0, server.0.join("config")).unwrap();
    let linked = server.pack("1", &[("config/evil.toml", "x")], &[]);
    assert!(put_in_place(&server.0, &linked).is_err());
    let climbing = server.pack("1", &[], &[("overrides/../../evil", "x")]);
    assert!(put_in_place(&server.0, &climbing).is_err());
    assert!(outside.read("evil.toml").is_none() && !Path::new(&server.0).parent().unwrap().join("evil").exists());
}
