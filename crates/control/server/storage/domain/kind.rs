//! The kinds of storage a target can be.

use voltrs::prelude::*;

/// A kind of storage. SFTP, Box and Mega are not offered: OpenDAL 0.59 has no Box or Mega service.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StorageKind {
    /// Amazon S3 or an S3-compatible service: R2, B2, MinIO, Wasabi, Yandex Object Storage.
    S3,
    /// A folder on the machine that runs the server, such as a mounted NAS share.
    Local,
    Gdrive,
    Dropbox,
    Onedrive,
    YandexDisk,
    /// "Demand storage": the operator's bucket, one folder per account, limited by a quota.
    Managed,
}

impl StorageKind {
    /// The drives connected with OAuth, in the order the Storage page shows them.
    pub const DRIVES: [StorageKind; 4] = [Self::Gdrive, Self::Dropbox, Self::Onedrive, Self::YandexDisk];

    /// The stored name; also the drive's id in OAuth routes and the OpenDAL service of drives.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::S3 => "s3",
            Self::Local => "local",
            Self::Gdrive => "gdrive",
            Self::Dropbox => "dropbox",
            Self::Onedrive => "onedrive",
            Self::YandexDisk => "yandex-disk",
            Self::Managed => "managed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::S3, Self::Local, Self::Managed].into_iter().chain(Self::DRIVES).find(|kind| kind.as_str() == value)
    }

    /// Whether the target is a consumer drive whose sealed secret is an OAuth refresh token.
    pub fn is_drive(self) -> bool {
        Self::DRIVES.contains(&self)
    }

    /// The name people know the service by.
    pub fn title(self) -> &'static str {
        match self {
            Self::S3 => "S3",
            Self::Local => "Local disk",
            Self::Gdrive => "Google Drive",
            Self::Dropbox => "Dropbox",
            Self::Onedrive => "OneDrive",
            Self::YandexDisk => "Yandex Disk",
            Self::Managed => "Demand storage",
        }
    }

    /// The folder in a drive that holds one repository per server. Dropbox apps see only their app folder,
    /// so the folder is its root.
    pub fn drive_folder(self) -> &'static str {
        match self {
            Self::Dropbox => "",
            _ => "Demand",
        }
    }
}
