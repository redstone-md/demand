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
        tokio::fs::create_dir_all(&self.root)
            .await
            .with_context(|| format!("cannot create {}", self.root.display()))?;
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

    async fn write(&self, name: &str, text: &str, mode: u32) -> Result<()> {
        let path = self.file(name);
        tokio::fs::write(&path, text).await.with_context(|| format!("cannot write {}", path.display()))?;
        restrict(&path, mode).await
    }
}

#[cfg(unix)]
async fn restrict(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    tokio::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .await
        .with_context(|| format!("cannot set the mode of {}", path.display()))
}

#[cfg(not(unix))]
async fn restrict(_path: &Path, _mode: u32) -> Result<()> {
    Ok(())
}
