//! Where a repository lives, and the OpenDAL backend that reaches it.

use std::collections::BTreeMap;
use std::path::{Component, Path};
use std::sync::Arc;

use anyhow::{Result, bail};
use rustic_backend::OpenDALBackend;
use rustic_core::WriteBackend;

const DEFAULT_REGION: &str = "us-east-1";
/// Drives Demand connects with OAuth; each takes only `root` and a short-lived `access_token`.
pub const OAUTH_SERVICES: [&str; 4] = ["gdrive", "dropbox", "onedrive", "yandex-disk"];

/// An S3 or S3-compatible bucket and the folder in it that is the repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct S3Location {
    /// Empty for AWS itself.
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub root: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: String,
}

/// The storage of one repository: the folder named by `root` or `path` is the repository itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    S3(S3Location),
    /// An absolute folder on this machine.
    Local {
        path: String,
    },
    /// A cloud drive's OpenDAL service (one of [`OAUTH_SERVICES`]) with an access token.
    Drive {
        service: String,
        root: String,
        access_token: String,
    },
}

impl Location {
    /// Opens the backend; nothing is read or written yet.
    pub fn backend(&self) -> Result<Arc<dyn WriteBackend>> {
        let (service, options) = self.options()?;
        Ok(Arc::new(OpenDALBackend::new(service, options).map_err(|error| anyhow::anyhow!("{error}"))?))
    }

    /// The OpenDAL service and its settings.
    pub(crate) fn options(&self) -> Result<(&str, BTreeMap<String, String>)> {
        Ok(match self {
            Self::S3(s3) => ("s3", s3_options(s3)),
            Self::Local { path } => {
                let folder = Path::new(path);
                if !folder.is_absolute() || folder.components().any(|part| matches!(part, Component::ParentDir)) {
                    bail!("the backup folder must be an absolute path without `..`");
                }
                ("fs", BTreeMap::from([("root".to_owned(), path.clone())]))
            }
            Self::Drive { service, root, access_token } => {
                if !OAUTH_SERVICES.contains(&service.as_str()) {
                    bail!("unknown cloud drive `{service}`");
                }
                let options = BTreeMap::from([
                    ("root".to_owned(), absolute(root)),
                    ("access_token".to_owned(), access_token.clone()),
                ]);
                (service, options)
            }
        })
    }

    /// The storage's folder that holds this location, and the location's own name in it.
    pub(crate) fn split(&self) -> Option<(Self, String)> {
        let folder = match self {
            Self::S3(s3) => &s3.root,
            Self::Local { path } => path,
            Self::Drive { root, .. } => root,
        };
        let (parent, name) = folder.trim_end_matches('/').rsplit_once('/').unwrap_or(("", folder));
        let name = name.to_owned();
        let parent = match self {
            Self::S3(s3) => Self::S3(S3Location { root: parent.to_owned(), ..s3.clone() }),
            Self::Local { .. } => Self::Local { path: format!("{parent}/") },
            Self::Drive { service, access_token, .. } => {
                Self::Drive { service: service.clone(), root: parent.to_owned(), access_token: access_token.clone() }
            }
        };
        (!name.is_empty()).then_some((parent, name))
    }

    /// The same storage one folder deeper.
    pub fn child(&self, name: &str) -> Self {
        let deeper = |folder: &str| format!("{}/{name}", folder.trim_end_matches('/'));
        match self {
            Self::S3(s3) => Self::S3(S3Location { root: deeper(&s3.root), ..s3.clone() }),
            Self::Local { path } => Self::Local { path: deeper(path) },
            Self::Drive { service, root, access_token } => {
                Self::Drive { service: service.clone(), root: deeper(root), access_token: access_token.clone() }
            }
        }
    }
}

/// `/folder` without a trailing slash, as OpenDAL roots are written.
fn absolute(root: &str) -> String {
    format!("/{}", root.trim_matches('/'))
}

/// OpenDAL settings for an S3 location. Only what the user entered counts: by default OpenDAL would also read
/// the machine's `AWS_*` variables, `~/.aws` profile and EC2 metadata, so an AWS target (no endpoint) could
/// land at another endpoint or be signed with the machine's own credentials.
fn s3_options(s3: &S3Location) -> BTreeMap<String, String> {
    let region = if s3.region.is_empty() { DEFAULT_REGION } else { &s3.region };
    let mut options = BTreeMap::from([
        ("bucket".to_owned(), s3.bucket.clone()),
        ("root".to_owned(), absolute(&s3.root)),
        ("access_key_id".to_owned(), s3.access_key_id.clone()),
        ("secret_access_key".to_owned(), s3.secret_access_key.clone()),
        ("region".to_owned(), region.to_owned()),
        ("disable_config_load".to_owned(), "true".to_owned()),
        ("disable_ec2_metadata".to_owned(), "true".to_owned()),
    ]);
    if !s3.endpoint.is_empty() {
        options.insert("endpoint".into(), s3.endpoint.trim_end_matches('/').to_owned());
    }
    if !s3.session_token.is_empty() {
        options.insert("session_token".into(), s3.session_token.clone());
    }
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_ignores_the_machines_aws_configuration() {
        let location = S3Location { bucket: "b".into(), root: "/owner/server/".into(), ..S3Location::default() };
        let options = s3_options(&location);
        assert_eq!(options["disable_config_load"], "true");
        assert_eq!(options["disable_ec2_metadata"], "true");
        assert_eq!(options["root"], "/owner/server");
        assert_eq!(options["region"], DEFAULT_REGION);
        assert!(!options.contains_key("endpoint"));
    }
}
