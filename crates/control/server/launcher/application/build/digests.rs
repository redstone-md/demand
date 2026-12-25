//! The SHA-256 of files on the web: known ones from the book, others by reading the file once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use futures_util::{StreamExt, TryStreamExt, stream};
use voltrs::Result;

use super::super::{Digested, LauncherService};
use super::base::Wanted;
use super::{BuildPhase, broken, failed};
use crate::launcher::domain::ContentFile;
use crate::packs::Packs;
use crate::packs::domain::RemoteFile;

/// Files read at once.
const AT_ONCE: usize = 8;

impl LauncherService {
    /// Completes `wanted` files; each comes with its SHA-1, when its publisher gives one.
    pub(super) async fn learn(
        &self,
        server_id: &str,
        wanted: Vec<Wanted>,
    ) -> Result<Vec<(ContentFile, Option<String>)>> {
        let mut published = Vec::with_capacity(wanted.len());
        for wanted in &wanted {
            published.push(key(&wanted.file).ok_or_else(|| failed(format!("{} has no checksum.", wanted.path)))?);
        }
        let mut known = self.digests.known(&published).await?;
        let unknown: HashMap<String, RemoteFile> = published
            .iter()
            .zip(&wanted)
            .filter(|(key, _)| !known.contains_key(*key))
            .map(|(key, wanted)| (key.clone(), wanted.file.clone()))
            .collect();
        let (done, total) = (AtomicU32::new(0), u32::try_from(unknown.len()).unwrap_or(u32::MAX));
        let reads: Vec<_> = unknown
            .into_iter()
            .map(|(key, file)| async {
                let read = self.read_once(key, file).await;
                let done = done.fetch_add(1, Ordering::Relaxed) + 1;
                self.phase(server_id, BuildPhase::Reading { done, total });
                read
            })
            .collect();
        let read: Vec<(String, Digested)> = stream::iter(reads).buffer_unordered(AT_ONCE).try_collect().await?;
        known.extend(read);
        let files = published.iter().zip(wanted).filter_map(|(key, wanted)| {
            let Digested { sha256, size } = known.get(key)?.clone();
            let Wanted { path, file, source, optional, extra } = wanted;
            Some((ContentFile { path, sha256, size, optional, extra, source, about: None }, file.sha1))
        });
        Ok(files.collect())
    }

    /// Noted at once, so a build that breaks off goes on from here.
    async fn read_once(&self, key: String, file: RemoteFile) -> Result<(String, Digested)> {
        let file = self.app()?.state::<Packs>().service().loadable(file).await?;
        // One hiccup among hundreds of files must not end the build.
        let digested = match self.web.digest(&file).await {
            Ok(digested) => digested,
            Err(_) => self.web.digest(&file).await.map_err(broken)?,
        };
        self.digests.learn(&key, &digested).await?;
        Ok((key, digested))
    }
}

/// The digest the file is known by.
fn key(file: &RemoteFile) -> Option<String> {
    file.sha512.as_ref().or(file.sha1.as_ref()).map(|digest| digest.to_ascii_lowercase())
}
