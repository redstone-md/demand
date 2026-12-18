//! Each cloud drive's OAuth endpoints, scopes and quirks.

use crate::config::OAuthCredentials;
use crate::storage::domain::StorageKind;

/// A drive's OAuth app as the control plane uses it. The URLs are fields so tests can point them at a local
/// server.
#[derive(Clone)]
pub struct DriveApp {
    pub kind: StorageKind,
    pub credentials: OAuthCredentials,
    pub auth_url: String,
    pub token_url: String,
}

impl DriveApp {
    pub fn new(kind: StorageKind, credentials: OAuthCredentials) -> Self {
        let (auth_url, token_url) = endpoints(kind);
        Self { kind, credentials, auth_url: auth_url.into(), token_url: token_url.into() }
    }
}

fn endpoints(kind: StorageKind) -> (&'static str, &'static str) {
    match kind {
        StorageKind::Gdrive => ("https://accounts.google.com/o/oauth2/v2/auth", "https://oauth2.googleapis.com/token"),
        StorageKind::Dropbox => ("https://www.dropbox.com/oauth2/authorize", "https://api.dropboxapi.com/oauth2/token"),
        StorageKind::Onedrive => (
            "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            "https://login.microsoftonline.com/common/oauth2/v2.0/token",
        ),
        _ => ("https://oauth.yandex.com/authorize", "https://oauth.yandex.com/token"),
    }
}

/// What the app asks for. OneDrive and Yandex Disk get whole-drive scopes rather than their app-folder ones:
/// OpenDAL 0.59 addresses OneDrive as `/me/drive/root:` and Yandex Disk as `disk:/`, which app-folder tokens
/// cannot reach. Yandex takes its scopes from the app registration, so none are sent.
pub fn scopes(kind: StorageKind) -> &'static [&'static str] {
    match kind {
        StorageKind::Gdrive => &["https://www.googleapis.com/auth/drive.file"],
        StorageKind::Dropbox => {
            &["files.metadata.read", "files.content.read", "files.content.write", "account_info.read"]
        }
        StorageKind::Onedrive => &["Files.ReadWrite", "offline_access"],
        _ => &[],
    }
}

/// Extra authorization parameters that make each provider issue a refresh token.
pub fn offline_params(kind: StorageKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        StorageKind::Gdrive => &[("access_type", "offline"), ("prompt", "consent")],
        StorageKind::Dropbox => &[("token_access_type", "offline")],
        StorageKind::YandexDisk => &[("force_confirm", "yes")],
        _ => &[],
    }
}
