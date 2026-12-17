//! What enrolment leaves on disk: the gateway address, the machine id, its key and certificate, and
//! the gateway's authority. The key never leaves the machine.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::tls::{ClientIdentity, Trust};

#[derive(Serialize, Deserialize)]
pub struct Enrolment {
    pub gateway: String,
    pub machine_id: String,
    pub machine_name: String,
}

pub struct StateDir {
    root: PathBuf,
}

impl StateDir {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn is_enrolled(&self) -> bool {
        self.file("agent.json").exists()
    }

    pub async fn save(&self, enrolment: &Enrolment, identity: &ClientIdentity, ca_pem: &str) -> Result<()> {
        create_private_dir(&self.root).await?;
        self.write("key.pem", &identity.key_pem, 0o600).await?;
        self.write("cert.pem", &identity.certificate_pem, 0o644).await?;
        self.write("ca.pem", ca_pem, 0o644).await?;
        // Written last: its presence means enrolment finished.
        self.write("agent.json", &serde_json::to_string_pretty(enrolment)?, 0o644).await
    }

    pub async fn load(&self) -> Result<(Enrolment, ClientIdentity, Trust)> {
        let enrolment: Enrolment = serde_json::from_str(&self.read("agent.json").await?)
            .with_context(|| format!("{} is damaged", self.file("agent.json").display()))?;
        let identity =
            ClientIdentity { certificate_pem: self.read("cert.pem").await?, key_pem: self.read("key.pem").await? };
        Ok((enrolment, identity, Trust::Authority(self.read("ca.pem").await?)))
    }

    fn file(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    async fn read(&self, name: &str) -> Result<String> {
        let path = self.file(name);
        tokio::fs::read_to_string(&path).await.with_context(|| format!("cannot read {}", path.display()))
    }

    /// Writes `name` through a temporary file created with `mode`, then renames it into place, so
    /// the key is never readable by others and a failed write leaves no partial file.
    async fn write(&self, name: &str, text: &str, mode: u32) -> Result<()> {
        let path = self.file(name);
        let temporary = self.file(&format!(".{name}.tmp"));
        let written = write_new(&temporary, text.as_bytes(), mode).await;
        let renamed = match written {
            Ok(()) => tokio::fs::rename(&temporary, &path).await.map_err(anyhow::Error::from),
            Err(error) => Err(error),
        };
        if renamed.is_err() {
            let _ = tokio::fs::remove_file(&temporary).await;
        }
        renamed.with_context(|| format!("cannot write {}", path.display()))
    }
}

#[cfg(unix)]
async fn write_new(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(mode).open(path).await?;
    file.write_all(bytes).await?;
    file.sync_all().await?;
    Ok(())
}

#[cfg(not(unix))]
async fn write_new(path: &Path, bytes: &[u8], _mode: u32) -> Result<()> {
    Ok(tokio::fs::write(path, bytes).await?)
}

/// Only the agent's user may enter the state directory.
#[cfg(unix)]
async fn create_private_dir(path: &Path) -> Result<()> {
    let mut builder = tokio::fs::DirBuilder::new();
    builder.recursive(true).mode(0o700);
    builder.create(path).await.with_context(|| format!("cannot create {}", path.display()))
}

#[cfg(not(unix))]
async fn create_private_dir(path: &Path) -> Result<()> {
    tokio::fs::create_dir_all(path).await.with_context(|| format!("cannot create {}", path.display()))
}
