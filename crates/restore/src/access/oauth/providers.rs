//! Each cloud drive's OAuth endpoints and scopes: the endpoints Demand's control plane signs in with, and
//! read-only scopes where the provider has one that still reaches the folders Demand wrote.

use demand_oauth_clients::DesktopClient;

/// A drive's OAuth endpoints.
pub struct Provider {
    /// The OpenDAL service, as the kit names it.
    pub service: &'static str,
    /// `DEMAND_RESTORE_<PREFIX>_CLIENT_ID` and `_CLIENT_SECRET` hold the desktop app's client.
    pub env_prefix: &'static str,
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub scopes: &'static [&'static str],
    /// The desktop client built into Demand, used when no other client is given.
    pub builtin: Option<&'static DesktopClient>,
}

impl Provider {
    pub fn find(service: &str) -> Option<&'static Self> {
        PROVIDERS.iter().find(|provider| provider.service == service)
    }

    /// The value of `DEMAND_RESTORE_<PREFIX>_<name>`, if set and not empty.
    pub fn env(&self, name: &str) -> Option<String> {
        std::env::var(format!("DEMAND_RESTORE_{}_{name}", self.env_prefix)).ok().filter(|value| !value.is_empty())
    }
}

/// Yandex takes its scopes from the app registration, so none are sent.
const PROVIDERS: [Provider; 4] = [
    Provider {
        service: "gdrive",
        env_prefix: "GDRIVE",
        auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
        token_url: "https://oauth2.googleapis.com/token",
        scopes: &["https://www.googleapis.com/auth/drive.file"],
        builtin: Some(&demand_oauth_clients::GDRIVE),
    },
    Provider {
        service: "dropbox",
        env_prefix: "DROPBOX",
        auth_url: "https://www.dropbox.com/oauth2/authorize",
        token_url: "https://api.dropboxapi.com/oauth2/token",
        scopes: &["files.metadata.read", "files.content.read", "account_info.read"],
        builtin: None,
    },
    Provider {
        service: "onedrive",
        env_prefix: "ONEDRIVE",
        auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
        token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
        scopes: &["Files.Read"],
        builtin: None,
    },
    Provider {
        service: "yandex-disk",
        env_prefix: "YANDEX_DISK",
        auth_url: "https://oauth.yandex.com/authorize",
        token_url: "https://oauth.yandex.com/token",
        scopes: &[],
        builtin: None,
    },
];
