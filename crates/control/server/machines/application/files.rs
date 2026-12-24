//! Files the panel holds that agents download through the gateway, such as uploaded modpacks.

use std::path::PathBuf;
use std::sync::Arc;

use super::MachineService;

/// A module that keeps such files.
pub trait SharedFiles: Send + Sync {
    /// Where the file with this SHA-512 is. The digest comes from a machine and may be anything.
    fn shared(&self, sha512: &str) -> Option<PathBuf>;
}

impl MachineService {
    pub fn share_files(&self, files: Arc<dyn SharedFiles>) {
        let _ = self.shared_files.set(files);
    }

    pub fn shared_file(&self, sha512: &str) -> Option<PathBuf> {
        self.shared_files.get()?.shared(sha512)
    }
}
