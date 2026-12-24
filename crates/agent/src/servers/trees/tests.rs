use std::io::Write;
use std::path::{Path, PathBuf};

use demand_protocol::v1::unpack_archive::Source;
use demand_protocol::v1::{
    AppendFile, ArchiveEntry, ArchivePaths, CopyPath, MeasurePaths, MovePaths, PathMove, UnpackArchive, file_reply,
    file_request,
};
use file_request::Op;
use zip::write::SimpleFileOptions;

use super::unpack;
use crate::servers::browse::run;

/// Names and contents of an archive's files.
type Files<'a> = &'a [(&'a str, &'a [u8])];

/// A data directory of its own for one test, removed at the end.
struct Data(PathBuf);

impl Data {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("demand-trees-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn put(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn text(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(path)).ok()
    }

    fn zip(&self, path: &str, files: Files) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(self.0.join(path)).unwrap());
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap();
    }

    async fn unpack(&self, to: &str, holding: &str, max_bytes: u64) -> file_reply::Result {
        let source = Some(Source::Path("in.zip".into()));
        let request = UnpackArchive { source, to: to.into(), holding: holding.into(), max_bytes, max_files: 10 };
        unpack(self.0.clone(), request).await
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const DONE: file_reply::Result = file_reply::Result::Done(true);

fn error(result: file_reply::Result) -> String {
    match result {
        file_reply::Result::Error(message) => message,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn moves(root: &Path, steps: &[(&str, &str)], skip_missing: bool) -> file_reply::Result {
    let moves = steps.iter().map(|(from, to)| PathMove { from: (*from).into(), to: (*to).into() }).collect();
    run(root, Op::Move(MovePaths { moves, skip_missing }))
}

#[test]
fn a_failed_move_puts_everything_back() {
    let data = Data::new("moves");
    data.put("world/level.dat", "one");
    data.put("world_nether/region", "one");
    data.put("saves/b/world_nether/region", "two");
    let swap = [("world", "saves/a/world"), ("world_nether", "saves/b/world_nether")];
    assert!(error(moves(&data.0, &swap, false)).contains("already exists"));
    assert_eq!(data.text("world/level.dat").as_deref(), Some("one"));
    assert!(!data.0.join("saves/a").exists(), "a folder made for the move stayed");

    let swap = [("world", "saves/a/world"), ("world_the_end", "saves/a/world_the_end"), ("world_nether", "world")];
    assert!(error(moves(&data.0, &swap, false)).contains("does not exist"));
    assert_eq!(moves(&data.0, &swap, true), DONE);
    assert_eq!(data.text("saves/a/world/level.dat").as_deref(), Some("one"));
    assert_eq!(data.text("world/region").as_deref(), Some("one"));
}

#[test]
fn nothing_moves_or_copies_through_a_link() {
    let (data, outside) = (Data::new("links"), Data::new("links-out"));
    outside.put("secret", "host");
    data.put("world/level.dat", "game");
    std::os::unix::fs::symlink(&outside.0, data.0.join("world/out")).unwrap();
    std::os::unix::fs::symlink(data.0.join("world"), data.0.join("alias")).unwrap();
    assert!(error(moves(&data.0, &[("world/out/secret", "secret")], false)).contains("link"));
    assert!(error(moves(&data.0, &[("alias/level.dat", "level.dat")], false)).contains("link"));

    let copy = |from: &str, to: &str| run(&data.0, Op::Copy(CopyPath { from: from.into(), to: to.into() }));
    assert_eq!(copy("world", "saves/a/world"), DONE);
    assert_eq!(data.text("saves/a/world/level.dat").as_deref(), Some("game"));
    assert!(!data.0.join("saves/a/world/out").exists(), "a link was copied");
    assert!(error(copy("world", "world/inner")).contains("into itself"));

    let sizes = run(&data.0, Op::Measure(MeasurePaths { paths: vec!["world".into(), "gone".into()] }));
    let file_reply::Result::Sizes(sizes) = sizes else { panic!("not measured: {sizes:?}") };
    assert_eq!(sizes.paths.iter().map(|size| (size.path.as_str(), size.bytes)).collect::<Vec<_>>(), [("world", 4)]);
}

#[tokio::test]
async fn the_folder_with_the_world_is_taken_from_an_archive() {
    let data = Data::new("unpack");
    let files: Files = &[
        ("Readme.txt", b"hi"),
        ("My Map/world_nether/level.dat", b"nether"),
        ("My Map/world/level.dat", b"world"),
        ("My Map/world/region/r.0.0.mca", b"chunks"),
        ("My Map/world/datapacks/x/level.dat", b"deeper"),
        ("__MACOSX/level.dat", b"rubbish"),
    ];
    data.zip("in.zip", files);
    assert_eq!(data.unpack("saves/a", "level.dat", 0).await, DONE);
    assert_eq!(data.text("saves/a/level.dat").as_deref(), Some("world"));
    assert_eq!(data.text("saves/a/region/r.0.0.mca").as_deref(), Some("chunks"));
    assert!(!data.0.join("saves/a/Readme.txt").exists() && !data.0.join("in.zip").exists());
}

#[tokio::test]
async fn a_bad_archive_leaves_nothing_behind() {
    let data = Data::new("bad");
    let big = vec![0u8; 100_000];
    let cases: [(Files, &str, &str); 5] = [
        (&[("ok", b"x"), ("../evil", b"x")], "", "leads out"),
        (&[("a\\..\\..\\evil", b"x")], "", "leads out"),
        (&[("ok", b"x")], "level.dat", "holds no level.dat"),
        (&[("bomb", &big)], "", "unpacks to more"),
        (&[("a", b"x"), ("a/b", b"x")], "", "a"),
    ];
    for (files, holding, reason) in cases {
        data.zip("in.zip", files);
        let message = error(data.unpack("saves/a", holding, 50_000).await);
        assert!(message.contains(reason), "{message}");
        assert!(!data.0.join("saves/a").exists() && !data.0.join("saves/.a.part").exists(), "{reason}: leftovers");
        assert!(!data.0.join("evil").exists() && data.0.join("in.zip").exists());
    }
    data.put("in.zip", "not an archive");
    assert!(error(data.unpack("saves/a", "", 0).await).contains("not a ZIP"));
}

#[test]
fn an_upload_takes_its_parts_in_order() {
    let data = Data::new("append");
    let part = |offset: u64, content: &str| {
        let content = content.as_bytes().to_vec();
        run(&data.0, Op::Append(AppendFile { path: ".demand/uploads/a.zip".into(), offset, content }))
    };
    assert_eq!(part(0, "one"), DONE);
    assert!(error(part(2, "late")).contains("lost its place"));
    assert_eq!(part(3, "two"), DONE);
    assert_eq!(data.text(".demand/uploads/a.zip").as_deref(), Some("onetwo"));
    assert_eq!(part(0, "new"), DONE);
    assert_eq!(data.text(".demand/uploads/a.zip").as_deref(), Some("new"));
}

#[tokio::test]
async fn an_archive_holds_the_named_files_and_no_links() {
    let data = Data::new("pack");
    data.put("config/a/b.toml", "b");
    data.put("mods/x.jar", "jar");
    data.put("secret", "s");
    std::os::unix::fs::symlink("../secret", data.0.join("config/link")).unwrap();
    let entries = [("config", "overrides/config"), ("mods/x.jar", "overrides/mods/x.jar"), ("kubejs", "overrides/k")];
    let entries = entries.map(|(from, name)| ArchiveEntry { from: from.into(), name: name.into() });
    let request = |max_bytes| ArchivePaths { to: ".demand/out.zip".into(), entries: entries.to_vec(), max_bytes };
    assert!(matches!(run(&data.0, Op::Archive(request(3))), file_reply::Result::Error(_)));
    assert!(!data.0.join(".demand/out.zip").exists());

    assert_eq!(run(&data.0, Op::Archive(request(0))), DONE);
    let file = std::fs::File::open(data.0.join(".demand/out.zip")).unwrap();
    let archive = zip::ZipArchive::new(file).unwrap();
    let mut names: Vec<String> = archive.file_names().map(|name| name.unwrap().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["overrides/config/a/b.toml", "overrides/mods/x.jar"]);
}
