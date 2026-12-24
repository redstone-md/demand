//! What the player needs before the server's own mods count: the files of its pack.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use sha1::{Digest, Sha1};
use tokio::task::spawn_blocking;
use voltrs::{Error, Result};

use super::super::{Digested, LauncherService};
use super::{broken, failed};
use crate::app::ResultExt;
use crate::launcher::domain::{ContentFile, Missing, Source, accepts};
use crate::launcher::infrastructure::{Store, unpack};
use crate::packs::Packs;
use crate::packs::domain::{ClientPack, Engine, MissingFile, Origin, RemoteFile, ServerPack};

/// Where a server's files come from.
pub enum Recipe {
    /// A pack Demand installed.
    Pack(Box<ServerPack>),
    /// A pack of Feed The Beast, whoever installed it: its id and its version's.
    Ftb(u64, u64),
    /// No pack: only what is on the server's disk.
    Plain(Engine),
}

impl Recipe {
    /// Changes when the files to gather do.
    pub fn id(&self) -> String {
        match self {
            Self::Pack(pack) => format!("{} {}", pack.id(), pack.runtime.label()),
            Self::Ftb(pack, version) => format!("ftb:{pack}:{version}"),
            Self::Plain(engine) => format!("plain {}", engine.label()),
        }
    }
}

/// Files by path, with the SHA-1 the server's own jars are compared by.
pub struct Base {
    pub engine: Engine,
    pub files: BTreeMap<String, (ContentFile, Option<String>)>,
    pub missing: Vec<MissingFile>,
    /// Names of jars the player must not get.
    pub server_only: HashSet<String>,
}

/// A file on the web whose SHA-256 is still to be learned.
pub(super) struct Wanted {
    pub path: String,
    pub file: RemoteFile,
    pub source: Source,
    pub optional: bool,
    pub extra: bool,
}

impl LauncherService {
    pub(super) async fn base(&self, server_id: &str, recipe: Recipe) -> Result<Base> {
        match recipe {
            Recipe::Plain(engine) => {
                Ok(Base { engine, files: BTreeMap::new(), missing: Vec::new(), server_only: HashSet::new() })
            }
            Recipe::Ftb(pack, version) => self.ftb_base(pack, version).await,
            Recipe::Pack(pack) => {
                let client = self.app()?.state::<Packs>().service().client_pack(&pack).await?;
                self.pack_base(server_id, client).await
            }
        }
    }

    async fn ftb_base(&self, pack: u64, version: u64) -> Result<Base> {
        let pack = self.app()?.state::<Packs>().service().ftb_files(pack, version).await?;
        let server_only = pack.server_only();
        let files = pack.files.into_iter().filter(|file| !file.server_only).map(|file| {
            let source = Source::Web { url: file.url };
            let (path, sha256, size, optional) = (file.path, file.sha256, file.size, file.optional);
            let content = ContentFile { path: path.clone(), sha256, size, optional, extra: false, source, about: None };
            (path, (content, Some(file.sha1)))
        });
        Ok(Base { engine: pack.runtime.into(), files: files.collect(), missing: Vec::new(), server_only })
    }

    async fn pack_base(&self, server_id: &str, pack: ClientPack) -> Result<Base> {
        let wanted: Vec<Wanted> = pack
            .files
            .into_iter()
            .filter(|file| accepts(&file.path))
            .map(|file| Wanted {
                path: file.path,
                source: match file.origin {
                    Origin::Address => Source::Web { url: file.file.url.clone() },
                    Origin::Curseforge { project, file } => Source::Curseforge { project, file },
                },
                file: file.file,
                optional: file.optional,
                extra: false,
            })
            .collect();
        let mut files = BTreeMap::new();
        for (file, sha1) in self.learn(server_id, wanted).await? {
            files.insert(file.path.clone(), (file, sha1));
        }
        if let Some(archive) = pack.archive.filter(|_| !pack.overrides.is_empty()) {
            // The archive's files win over the listed ones, as every launcher has it.
            files.extend(self.unpacked(archive, pack.overrides).await?);
        }
        Ok(Base { engine: pack.runtime.into(), files, missing: pack.missing, server_only: pack.server_only })
    }

    async fn unpacked(
        &self,
        archive: RemoteFile,
        folders: Vec<String>,
    ) -> Result<Vec<(String, (ContentFile, Option<String>))>> {
        let scratch = self.store.scratch().await?;
        let path = scratch.path().join("pack.zip");
        let packs = self.app()?.state::<Packs>().service();
        let path = match packs.local(&archive) {
            Some(uploaded) => uploaded,
            None => {
                self.web.download(&packs.loadable(archive).await?, &path).await.map_err(broken)?;
                path
            }
        };
        let store = self.store.clone();
        let unpacked = spawn_blocking(move || {
            let mut files = Vec::new();
            unpack(&path, &folders, |path, content| {
                if accepts(&path) {
                    let kept = kept(&store, &content).map_err(|error| error.message().to_owned())?;
                    files.push((path.clone(), (stored(path, kept.0, false), Some(kept.1))));
                }
                Ok(())
            })?;
            drop(scratch);
            Ok::<_, String>(files)
        });
        unpacked.await.or_internal("the pack's archive could not be unpacked")?.map_err(broken)
    }
}

/// Keeps a file here; also gives its SHA-1.
pub(super) fn kept(store: &Arc<Store>, content: &[u8]) -> Result<(Digested, String)> {
    let digested = store.keep(content).map_err(|error| Error::internal(format!("cannot keep a file: {error}")))?;
    Ok((digested, hex::encode(Sha1::digest(content))))
}

pub(super) fn stored(path: String, file: Digested, extra: bool) -> ContentFile {
    ContentFile {
        path,
        sha256: file.sha256,
        size: file.size,
        optional: false,
        extra,
        source: Source::Kept,
        about: None,
    }
}

impl From<MissingFile> for Missing {
    fn from(file: MissingFile) -> Self {
        Self { name: file.about.name, url: file.about.url }
    }
}

/// Used by the parts of a build that ask other sites.
pub(super) fn no_engine() -> Error {
    failed("The server's loader and game version are not known yet. Start the server once.")
}
