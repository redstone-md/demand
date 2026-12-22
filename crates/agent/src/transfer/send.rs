//! The machine that holds the data: lists it, then sends the files the other machine asks for.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::transfer_frame::Body;
use demand_protocol::v1::{TransferEntries, TransferEntry, TransferFileEnd, TransferKind, TransferWant};
use sha2::{Digest, Sha256};

use super::hashes::{Hashes, modified_ns, unchanged};
use super::link::unexpected;
use super::tree::{excluded, open_file, path_of, walk};
use super::{BATCH, CHUNK, Link, Progress, Summary, TRIES};

/// The data to send.
pub struct Source {
    pub data: PathBuf,
    /// Where its hashes are remembered.
    pub hashes: PathBuf,
    pub exclude: Vec<String>,
    /// The egg's installer ran for it.
    pub installed: bool,
    /// The server runs: a file that keeps changing is sent as it was read.
    pub live: bool,
}

/// Sends `source` over `link`; returns once the other machine has checked and kept the copy.
pub fn send(source: &Source, link: &mut Link, progress: Progress) -> Result<Summary> {
    let sent = Sender::open(source).and_then(|mut sender| sender.run(link, progress));
    if let Err(error) = &sent {
        link.abort(&format!("{error:#}"));
    }
    sent
}

struct Sender<'a> {
    source: &'a Source,
    root: Dir,
    hashes: Hashes,
    entries: Vec<TransferEntry>,
    /// Times each file was sent and changed meanwhile.
    changed: HashMap<u32, u32>,
}

impl<'a> Sender<'a> {
    fn open(source: &'a Source) -> Result<Self> {
        let root = Dir::open_ambient_dir(&source.data, ambient_authority())
            .context("this machine has no files of the server")?;
        let entries = walk(&root, &excluded(&source.exclude)?)?;
        let hashes = Hashes::open(source.hashes.clone());
        Ok(Self { source, root, hashes, entries, changed: HashMap::new() })
    }

    fn run(&mut self, link: &mut Link, progress: Progress) -> Result<Summary> {
        let Body::Begin(begin) = link.next()? else { return unexpected() };
        if begin.holds {
            self.hash()?;
        }
        self.list(link)?;
        let mut summary = Summary {
            files: self.entries.iter().filter(|entry| entry.kind() == TransferKind::File).count() as u64,
            bytes: self.entries.iter().map(|entry| entry.size).sum(),
            sent: 0,
        };
        let mut total = 0;
        loop {
            let wants = wants(link)?;
            if wants.is_empty() {
                break;
            }
            for want in &wants {
                total += self.entry(want)?.size.saturating_sub(want.offset);
            }
            for want in wants {
                self.file(&want, link, &mut |bytes| {
                    summary.sent += bytes;
                    progress(summary.sent, total.max(summary.sent));
                })?;
            }
        }
        let Body::Finished(true) = link.next()? else { return unexpected() };
        let files = self.entries.iter().filter(|entry| entry.kind() == TransferKind::File);
        let keep: Vec<_> = files.map(|entry| entry.path.clone()).collect();
        self.hashes.save(keep.into_iter());
        Ok(summary)
    }

    /// Adds the hash of every file; one that cannot be read now has none and is asked for.
    fn hash(&mut self) -> Result<()> {
        for entry in &mut self.entries {
            if entry.kind() != TransferKind::File {
                continue;
            }
            if let Some(mut file) = open_file(&self.root, &path_of(entry)?)? {
                entry.sha256 = self.hashes.of(&entry.path, &mut file)?;
            }
        }
        Ok(())
    }

    fn list(&self, link: &Link) -> Result<()> {
        for batch in self.entries.chunks(BATCH) {
            link.send(Body::Entries(TransferEntries { entries: batch.to_vec(), last: false, installed: false }))?;
        }
        let installed = self.source.installed;
        link.send(Body::Entries(TransferEntries { entries: Vec::new(), last: true, installed }))
    }

    fn entry(&self, want: &TransferWant) -> Result<&TransferEntry> {
        let entry = self.entries.get(want.index as usize).filter(|entry| entry.kind() == TransferKind::File);
        entry.context("the other machine asked for a file this one did not list")
    }

    fn file(&mut self, want: &TransferWant, link: &Link, sent: &mut dyn FnMut(u64)) -> Result<()> {
        let entry = self.entry(want)?;
        let (path, bytes) = (path_of(entry)?, entry.path.clone());
        let Some(mut file) = open_file(&self.root, &path)? else {
            if !self.source.live {
                bail!("{} vanished during the copy", path.display());
            }
            return link.send(Body::End(TransferFileEnd { index: want.index, gone: true, ..Default::default() }));
        };
        let before = file.metadata()?;
        // No further than the length at the start: a log grows as fast as it is read.
        let mut left = before.len();
        let mut offset = want.offset.min(left);
        let mut sha = Sha256::new();
        let mut buffer = vec![0; CHUNK];
        while left > 0 {
            let room = usize::try_from(left).unwrap_or(CHUNK).min(CHUNK);
            let read = file.read(&mut buffer[..room])?;
            if read == 0 {
                break;
            }
            left -= read as u64;
            sha.update(&buffer[..read]);
            // What the other side has already is read for the hash only.
            let known = usize::try_from(offset).unwrap_or(read).min(read);
            offset -= known as u64;
            if known < read {
                link.send(Body::Chunk(buffer[known..read].to_vec()))?;
                sent((read - known) as u64);
            }
        }
        let after = file.metadata()?;
        let size = before.len() - left;
        let mut end = TransferFileEnd {
            index: want.index,
            sha256: sha.finalize().to_vec(),
            size,
            modified_ns: modified_ns(&after),
            gone: false,
        };
        if unchanged(&before, &after) {
            self.hashes.learn(&bytes, &before, &after, end.sha256.clone());
        } else {
            let tries = self.changed.entry(want.index).or_default();
            *tries += 1;
            if *tries < TRIES {
                // Without a hash the other side asks again.
                end.sha256.clear();
            } else if !self.source.live {
                bail!("{} keeps changing", path.display());
            }
        }
        link.send(Body::End(end))
    }
}

fn wants(link: &mut Link) -> Result<Vec<TransferWant>> {
    let mut wants = Vec::new();
    loop {
        let Body::Wants(batch) = link.next()? else { return unexpected() };
        wants.extend(batch.files);
        if wants.len() > super::MAX_ENTRIES {
            return unexpected();
        }
        if batch.last {
            return Ok(wants);
        }
    }
}
