//! The machine that receives a copy: asks only for what it does not hold, checks what arrives and swaps the
//! new copy in once it is complete.

use std::collections::HashSet;

use anyhow::{Context, Result, bail};
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::transfer_frame::Body;
use demand_protocol::v1::{TransferBegin, TransferEntry, TransferKind, TransferWant, TransferWants};

use super::apply::{Have, assemble};
use super::hashes::Hashes;
use super::link::unexpected;
use super::stage::{Arrival, Stage};
use super::tree::{check, open_file, path_of};
use super::vault::{Copy, Vault};
use super::{BATCH, Link, MAX_ENTRIES, Progress, Summary, TRIES};
use crate::disks;

/// Left free for the machine itself and the server's first minutes.
const RESERVE: u64 = 512 << 20;

/// Receives the server's copy as its spare here.
pub fn receive(vault: &Vault, id: &str, link: &mut Link, progress: Progress) -> Result<Summary> {
    let received = Receiver::open(vault, id).and_then(|mut receiver| receiver.run(link, progress));
    if let Err(error) = &received {
        link.abort(&format!("{error:#}"));
    }
    received
}

struct Receiver<'a> {
    vault: &'a Vault,
    id: &'a str,
    earlier: Option<Dir>,
    hashes: Hashes,
    stage: Stage,
    entries: Vec<TransferEntry>,
    have: Vec<Have>,
    installed: bool,
}

impl<'a> Receiver<'a> {
    fn open(vault: &'a Vault, id: &'a str) -> Result<Self> {
        vault.recover(id)?;
        let earlier = match vault.path(id, Copy::Spare)? {
            path if path.is_dir() => Some(Dir::open_ambient_dir(path, ambient_authority())?),
            _ => None,
        };
        Ok(Self {
            vault,
            id,
            earlier,
            hashes: Hashes::open(vault.hashes(id, Some(Copy::Spare))?),
            stage: Stage::open(&vault.parts(id)?)?,
            entries: Vec::new(),
            have: Vec::new(),
            installed: false,
        })
    }

    fn run(&mut self, link: &mut Link, progress: Progress) -> Result<Summary> {
        let holds = self.earlier.is_some() || !self.stage.is_empty()?;
        link.send(Body::Begin(TransferBegin { holds }))?;
        self.list(link)?;
        let mut wants = self.compare()?;
        let mut total: u64 = wants.iter().map(|want| self.missing(want)).sum();
        self.fits(total)?;
        let mut sent = 0;
        let mut tries = 0;
        while !wants.is_empty() {
            ask(link, &wants)?;
            let mut again = Vec::new();
            for want in wants {
                let mut arrived = |bytes| {
                    sent += bytes;
                    progress(sent, total.max(sent));
                };
                if !self.take(&want, link, &mut arrived)? {
                    again.push(TransferWant { index: want.index, offset: 0 });
                }
            }
            tries += 1;
            // One more than the sender's own limit for files that keep changing.
            if !again.is_empty() && tries > TRIES {
                bail!("files arrive damaged; try again");
            }
            total += again.iter().map(|want| self.missing(want)).sum::<u64>();
            wants = again;
        }
        ask(link, &[])?;
        self.keep()?;
        link.send(Body::Finished(true))?;
        let kept = self.entries.iter().zip(&self.have);
        let files = kept.filter(|(entry, have)| entry.kind() == TransferKind::File && **have != Have::Nothing);
        let sizes: Vec<u64> = files.map(|(entry, _)| entry.size).collect();
        Ok(Summary { files: sizes.len() as u64, bytes: sizes.iter().sum(), sent })
    }

    fn list(&mut self, link: &mut Link) -> Result<()> {
        loop {
            let Body::Entries(batch) = link.next()? else { return unexpected() };
            self.entries.extend(batch.entries);
            if self.entries.len() > MAX_ENTRIES {
                bail!("the server has more than {MAX_ENTRIES} files");
            }
            if batch.last {
                self.installed = batch.installed;
                self.have = vec![Have::Nothing; self.entries.len()];
                return check(&self.entries);
            }
        }
    }

    /// Finds what is here already, and what has to come.
    fn compare(&mut self) -> Result<Vec<TransferWant>> {
        let mut wants = Vec::new();
        let mut parts = HashSet::new();
        for index in 0..self.entries.len() {
            if self.entries[index].kind() != TransferKind::File {
                continue;
            }
            if self.in_earlier(index)? {
                self.have[index] = Have::Earlier;
                continue;
            }
            let entry = &self.entries[index];
            parts.insert(Stage::name(&entry.path));
            let held = self.stage.held(&entry.path);
            let offset = match held {
                held if held == entry.size && held > 0 && self.stage.whole(&entry.path, &entry.sha256)? => {
                    self.have[index] = Have::Part;
                    continue;
                }
                held if held < entry.size => held,
                _ => 0,
            };
            wants.push(TransferWant { index: index as u32, offset });
        }
        self.stage.keep_only(&parts)?;
        Ok(wants)
    }

    fn in_earlier(&mut self, index: usize) -> Result<bool> {
        let entry = &self.entries[index];
        let Some(earlier) = self.earlier.as_ref().filter(|_| !entry.sha256.is_empty()) else { return Ok(false) };
        // A path that is something else here cannot be opened, and is then simply sent.
        let Ok(Some(mut file)) = open_file(earlier, &path_of(entry)?) else { return Ok(false) };
        Ok(file.metadata()?.len() == entry.size && self.hashes.of(&entry.path, &mut file)? == entry.sha256)
    }

    fn missing(&self, want: &TransferWant) -> u64 {
        self.entries[want.index as usize].size.saturating_sub(want.offset)
    }

    fn fits(&self, bytes: u64) -> Result<()> {
        let free = disks::space(self.vault.root()).map_or(u64::MAX, |space| space.free_bytes);
        if bytes.saturating_add(RESERVE) > free {
            let mib = |bytes: u64| bytes >> 20;
            bail!("not enough disk space: the copy needs {} MiB and {} MiB is free", mib(bytes + RESERVE), mib(free));
        }
        Ok(())
    }

    /// Returns whether the file is settled; otherwise it has to come again.
    fn take(&mut self, want: &TransferWant, link: &mut Link, arrived: &mut dyn FnMut(u64)) -> Result<bool> {
        let index = want.index as usize;
        let entry = &mut self.entries[index];
        match self.stage.take(want.index, &entry.path, want.offset, link, arrived)? {
            Arrival::Whole(end) => {
                (entry.sha256, entry.size, entry.modified_ns) = (end.sha256, end.size, end.modified_ns);
                self.have[index] = Have::Part;
                Ok(true)
            }
            Arrival::Gone => Ok(true),
            Arrival::Again => Ok(false),
        }
    }

    fn keep(&mut self) -> Result<()> {
        let tree = self.vault.fresh_tree(self.id)?;
        assemble(&tree, &self.entries, &self.have, &self.stage, self.earlier.as_ref(), &mut self.hashes)?;
        self.vault.replace_spare(self.id, self.installed).context("cannot keep the copy")?;
        let files = self.entries.iter().filter(|entry| entry.kind() == TransferKind::File);
        self.hashes.save(files.map(|entry| entry.path.clone()));
        Ok(())
    }
}

fn ask(link: &Link, wants: &[TransferWant]) -> Result<()> {
    for batch in wants.chunks(BATCH) {
        link.send(Body::Wants(TransferWants { files: batch.to_vec(), last: false }))?;
    }
    link.send(Body::Wants(TransferWants { files: Vec::new(), last: true }))
}
