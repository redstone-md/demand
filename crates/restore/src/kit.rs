//! The recovery kit Demand exports: where the repositories are and their passwords, never storage keys.
//! Its format is described in `docs/domains/storage.md`.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

const FORMAT: &str = "demand-recovery-kit";
/// The newest kit version this tool reads; a newer kit may need fields it does not know.
const SUPPORTED_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kit {
    pub format: String,
    pub version: u32,
    pub target: KitTarget,
    pub servers: Vec<KitServer>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KitTarget {
    #[serde(default)]
    pub name: String,
    /// `s3`, `local`, a drive, or `managed` for Demand storage.
    pub kind: String,
    /// The OpenDAL service that reads the storage.
    pub service: String,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub bucket: String,
    /// The folder that holds the repositories.
    pub root: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KitServer {
    pub server_id: String,
    pub server_name: String,
    /// The repository's folder from the storage's root.
    pub repository: String,
    pub password: String,
}

impl Kit {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        let kit: Self = serde_json::from_str(&text).context("this file is not a Demand recovery kit")?;
        if kit.format != FORMAT {
            bail!("this file is not a Demand recovery kit");
        }
        if kit.version > SUPPORTED_VERSION {
            bail!("the kit is version {}; this tool reads up to {SUPPORTED_VERSION}, update it", kit.version);
        }
        if kit.servers.is_empty() {
            bail!("the kit lists no servers");
        }
        Ok(kit)
    }

    /// The server with this id, or else this name, ignoring case.
    /// The server with id `wanted`, or the only one with that name; two servers can share a name.
    pub fn find(&self, wanted: &str) -> Result<&KitServer> {
        if let Some(server) = self.servers.iter().find(|server| server.server_id == wanted) {
            return Ok(server);
        }
        let named: Vec<&KitServer> =
            self.servers.iter().filter(|server| server.server_name.eq_ignore_ascii_case(wanted)).collect();
        match named.as_slice() {
            [only] => Ok(only),
            [] => anyhow::bail!("the kit has no server `{wanted}`"),
            many => {
                let ids: Vec<&str> = many.iter().map(|server| server.server_id.as_str()).collect();
                anyhow::bail!("{} servers are named `{wanted}`; pass one of their ids: {}", many.len(), ids.join(", "))
            }
        }
    }
}

impl KitTarget {
    /// Demand storage: an S3 bucket whose keys only the Demand operator can issue.
    pub fn is_managed(&self) -> bool {
        self.kind == "managed"
    }
}

impl KitServer {
    /// `server name (id)`, as lists show it.
    pub fn label(&self) -> String {
        format!("{} ({})", self.server_name, self.server_id)
    }

    /// The repository's folder below `root`, for storage whose root moved.
    pub fn below<'a>(&'a self, root: &str) -> &'a str {
        let root = root.trim_end_matches('/');
        self.repository.strip_prefix(root).unwrap_or(&self.repository).trim_start_matches('/')
    }
}
