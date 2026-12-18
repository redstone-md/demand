//! Reaching the kit's storage. The kit holds no storage credentials, so they are asked once per run, kept in
//! memory and used for every server of the kit.

mod oauth;
mod s3;

use anyhow::{Context, Result, bail};
use demand_backup_core::{Location, OAUTH_SERVICES, S3Location};

use crate::cli::Credentials;
use crate::console::Prompter;
use crate::kit::{KitServer, KitTarget};

/// The kit's storage with credentials, ready to open any of its repositories.
pub enum Storage {
    /// The bucket and keys; each repository sets its own root.
    S3(S3Location),
    /// The folder on this machine that now holds the repositories.
    Local {
        root: String,
    },
    Drive {
        service: String,
        access_token: String,
    },
}

impl Storage {
    pub fn connect(target: &KitTarget, credentials: &Credentials, prompter: &Prompter) -> Result<Self> {
        Ok(match target.service.as_str() {
            "s3" => Self::S3(s3::keys(target, credentials, prompter)?),
            "fs" => Self::Local { root: local_root(target, credentials, prompter)? },
            service if OAUTH_SERVICES.contains(&service) => Self::Drive {
                service: service.to_owned(),
                access_token: oauth::access_token(service, credentials, prompter)?,
            },
            service => bail!("the kit names storage `{service}`, which this tool cannot read"),
        })
    }

    /// Where `server`'s repository is.
    pub fn location(&self, target: &KitTarget, server: &KitServer) -> Location {
        match self {
            Self::S3(s3) => Location::S3(S3Location { root: server.repository.clone(), ..s3.clone() }),
            Self::Local { root } if *root == target.root => Location::Local { path: server.repository.clone() },
            Self::Local { root } => {
                Location::Local { path: format!("{}/{}", root.trim_end_matches('/'), server.below(&target.root)) }
            }
            Self::Drive { service, access_token } => Location::Drive {
                service: service.clone(),
                root: server.repository.clone(),
                access_token: access_token.clone(),
            },
        }
    }
}

/// A local backup folder may be mounted elsewhere on this machine, or copied from a NAS.
fn local_root(target: &KitTarget, credentials: &Credentials, prompter: &Prompter) -> Result<String> {
    let root = match &credentials.local_root {
        Some(root) => root.clone(),
        None if !prompter.interactive() => return Ok(target.root.clone()),
        None => prompter.text("Folder that holds the repositories", Some(&target.root), "--local-root")?,
    };
    // Repository locations must be absolute; `./backups` means the current directory's.
    let root = std::path::absolute(&root).with_context(|| format!("cannot resolve {root}"))?;
    root.into_os_string().into_string().map_err(|_| anyhow::anyhow!("the folder's path is not valid UTF-8"))
}
