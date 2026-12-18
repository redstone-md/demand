//! Each cloud drive's OAuth endpoints, scopes and quirks.

use crate::config::OAuthCredentials;
use crate::storage::domain::StorageKind;

/// The loopback address the built-in Google Drive client redirects to. Google's desktop flow lets the app pick
/// any port; this one is fixed so the address is predictable, and nothing is expected to listen on it.
pub const LOOPBACK_ORIGIN: &str = "http://127.0.0.1:47913";

/// How the provider's answer gets back to the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Return {
    /// To `<APP_URL>/storage/oauth/<drive>/callback`: a web client the operator registered for this panel.
    Callback,
    /// To a loopback address that does not load; the owner copies it from the address bar into the Storage
    /// page. Used by the desktop clients built into Demand, which accept only loopback redirects.
    Paste,
}

/// A drive's OAuth app as the control plane uses it. The URLs are fields so tests can point them at a local
/// server.
#[derive(Clone)]
pub struct DriveApp {
    pub kind: StorageKind,
    pub credentials: OAuthCredentials,
    pub returns: Return,
    pub auth_url: String,
    pub token_url: String,
}

impl DriveApp {
    /// An app the operator registered, which redirects to this panel.
    pub fn new(kind: StorageKind, credentials: OAuthCredentials) -> Self {
        let (auth_url, token_url) = endpoints(kind);
        Self { kind, credentials, returns: Return::Callback, auth_url: auth_url.into(), token_url: token_url.into() }
    }

    /// The client built into Demand for `kind`, if there is one.
    pub fn builtin(kind: StorageKind) -> Option<Self> {
        let client = match kind {
            StorageKind::Gdrive => demand_oauth_clients::GDRIVE,
            _ => return None,
        };
        let credentials =
            OAuthCredentials { client_id: client.client_id.into(), client_secret: client.client_secret.into() };
        Some(Self { returns: Return::Paste, ..Self::new(kind, credentials) })
    }

    /// The operator's app when `configured` is set, else the built-in one.
    pub fn choose(kind: StorageKind, configured: Option<OAuthCredentials>) -> Option<Self> {
        match configured {
            Some(credentials) => Some(Self::new(kind, credentials)),
            None => Self::builtin(kind),
        }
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
