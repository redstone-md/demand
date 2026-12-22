//! Where each server lives, as control last said. Kept on the disk, so a machine that was away does not start
//! or keep running a server that moved on without it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use demand_protocol::v1::HomePlace;
use serde::{Deserialize, Serialize};

use super::hashes::write_whole;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Home {
    epoch: u64,
    here: bool,
}

pub struct Homes {
    file: PathBuf,
    known: Mutex<HashMap<String, Home>>,
}

impl Homes {
    pub fn open(file: PathBuf) -> Self {
        let known = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
        Self { file, known: Mutex::new(known.unwrap_or_default()) }
    }

    /// Whether a start of `epoch` may go on. 0 comes from a control plane that does not count homes.
    pub fn may_start(&self, id: &str, epoch: u64) -> bool {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.get(id).is_none_or(|home| epoch == 0 || epoch > home.epoch || (epoch == home.epoch && home.here))
    }

    /// Whether `epoch` is news, or repeats what is known; an older order is ignored.
    pub fn is_current(&self, id: &str, epoch: u64) -> bool {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.get(id).is_none_or(|home| epoch >= home.epoch)
    }

    /// Whether the server was made to live here at this very epoch.
    pub fn is_here(&self, id: &str, epoch: u64) -> bool {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.get(id) == Some(&Home { epoch, here: true })
    }

    pub fn learn(&self, id: &str, epoch: u64, place: HomePlace) -> std::io::Result<()> {
        let home = Home { epoch, here: place == HomePlace::Here };
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if known.get(id) == Some(&home) {
            return Ok(());
        }
        known.insert(id.to_owned(), home);
        self.save(&known)
    }

    pub fn forget(&self, id: &str) -> std::io::Result<()> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if known.remove(id).is_none() { Ok(()) } else { self.save(&known) }
    }

    fn save(&self, known: &HashMap<String, Home>) -> std::io::Result<()> {
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        write_whole(&self.file, &serde_json::to_vec(known)?)
    }
}
