//! Settings read from the environment (`.env` files are loaded by `volt dev` and `volt start`).

use voltrs::{Error, Result};

/// OAuth app credentials of one provider, present only when both variables are set.
#[derive(Clone)]
pub struct OAuthCredentials {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Clone)]
pub struct Config {
    /// Public origin of the app, used in OAuth callbacks and links in emails.
    pub app_url: String,
    pub database_url: String,
    pub redis_url: Option<String>,
    /// `smtp://user:pass@host:587` or `smtps://…`; without it, emails are printed to the log.
    pub smtp_url: Option<String>,
    pub mail_from: String,
    pub github: Option<OAuthCredentials>,
    pub google: Option<OAuthCredentials>,
    pub discord: Option<OAuthCredentials>,
    /// Port of the agent gateway.
    pub gateway_port: u16,
    /// How agents reach the gateway, as shown in the join command: `https://host:port`.
    pub gateway_url: String,
    /// Port bridges accept reverse tunnels from game hosts on.
    pub bridge_tunnel_port: u16,
    /// Base64 of the 32-byte key that seals cloud secrets; without it, `master_key_file` holds one.
    pub master_key: Option<String>,
    pub master_key_file: String,
    /// Where cloud machines download the agent at first boot; `{arch}` is `amd64` or `arm64`.
    pub agent_download_url: String,
    /// Whether game artwork is fetched from Steam; `GAME_ART=off` keeps the panel from calling it.
    pub game_art: bool,
    /// Whether Minecraft skins are asked from Mojang; `PLAYER_HEADS=off` keeps the panel from calling it.
    pub player_heads: bool,
    /// Where fetched artwork and heads are kept; losing it only means fetching again.
    pub art_cache_dir: String,
    /// Files the launcher's players need that no site hands out, and each server's list; made again when lost.
    pub launcher_dir: String,
    /// Modpacks people uploaded, kept while a server uses them.
    pub packs_dir: String,
    /// An EC2 emulator such as LocalStack, for tests.
    pub ec2_endpoint: Option<String>,
    /// A fake of Compute Engine and its token endpoint, for tests.
    pub gcp_endpoint: Option<String>,
    /// The instance's CurseForge API key; without it, an admin enters one in the panel.
    pub curseforge_api_key: Option<String>,
    /// A fake of CurseForge's API, for tests.
    pub curseforge_api_url: Option<String>,
    /// OAuth apps of cloud drives and the managed "Demand storage" bucket.
    pub storage: crate::storage::config::StorageConfig,
}

impl Config {
    /// Whether cookies carry `Secure`. Browsers drop such cookies on a plain HTTP address other than localhost, so a
    /// panel on the home network could not keep anyone signed in.
    pub fn secure_cookies(&self) -> bool {
        self.app_url.starts_with("https://")
    }

    pub fn from_env() -> Result<Self> {
        let port = var("PORT").unwrap_or_else(|| "3000".into());
        let app_url = var("APP_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
        let database_url = var("DATABASE_URL")
            .or_else(default_database_url)
            .ok_or_else(|| Error::internal("set DATABASE_URL (sqlite://, postgres:// or mysql://)"))?;
        let gateway_port = match var("GATEWAY_PORT") {
            Some(port) => port.parse().map_err(|_| Error::internal("GATEWAY_PORT must be a port number"))?,
            None => demand_protocol::DEFAULT_GATEWAY_PORT,
        };
        let bridge_tunnel_port = match var("BRIDGE_TUNNEL_PORT") {
            Some(port) => port.parse().map_err(|_| Error::internal("BRIDGE_TUNNEL_PORT must be a port number"))?,
            None => demand_protocol::DEFAULT_TUNNEL_PORT,
        };
        let gateway_url = var("GATEWAY_URL").unwrap_or_else(|| default_gateway_url(&app_url, gateway_port));
        Ok(Self {
            app_url: app_url.trim_end_matches('/').to_owned(),
            database_url,
            redis_url: var("REDIS_URL"),
            smtp_url: var("SMTP_URL"),
            mail_from: var("MAIL_FROM").unwrap_or_else(|| "Demand <no-reply@localhost>".into()),
            github: credentials("GITHUB"),
            google: credentials("GOOGLE"),
            discord: credentials("DISCORD"),
            gateway_port,
            gateway_url: gateway_url.trim_end_matches('/').to_owned(),
            bridge_tunnel_port,
            master_key: var("MASTER_KEY"),
            master_key_file: var("MASTER_KEY_FILE").unwrap_or_else(|| "data/master.key".into()),
            agent_download_url: var("AGENT_DOWNLOAD_URL")
                .unwrap_or_else(|| format!("{}/downloads/demand-agent-linux-{{arch}}", app_url.trim_end_matches('/'))),
            game_art: !off("GAME_ART"),
            player_heads: !off("PLAYER_HEADS"),
            art_cache_dir: var("ART_CACHE_DIR").unwrap_or_else(|| "data/art-cache".into()),
            launcher_dir: var("LAUNCHER_DIR").unwrap_or_else(|| "data/launcher".into()),
            packs_dir: var("PACKS_DIR").unwrap_or_else(|| "data/packs".into()),
            ec2_endpoint: var("AWS_ENDPOINT_URL_EC2"),
            gcp_endpoint: var("GCP_ENDPOINT_URL"),
            curseforge_api_key: var("CURSEFORGE_API_KEY"),
            curseforge_api_url: var("CURSEFORGE_API_URL"),
            storage: crate::storage::config::StorageConfig::from_env()?,
        })
    }
}

/// The console's host on the gateway port: on a home server both are usually the same box.
fn default_gateway_url(app_url: &str, port: u16) -> String {
    let host = url::Url::parse(app_url).ok().and_then(|url| url.host_str().map(str::to_owned));
    format!("https://{}:{port}", host.as_deref().unwrap_or("localhost"))
}

/// A local SQLite file when that driver is compiled in, so `npm run dev` works with no setup.
fn default_database_url() -> Option<String> {
    cfg!(feature = "sqlite").then(|| "sqlite://data/app.db?mode=rwc".to_owned())
}

pub(crate) fn credentials(provider: &str) -> Option<OAuthCredentials> {
    Some(OAuthCredentials {
        client_id: var(&format!("{provider}_CLIENT_ID"))?,
        client_secret: var(&format!("{provider}_CLIENT_SECRET"))?,
    })
}

fn off(name: &str) -> bool {
    var(name).is_some_and(|value| matches!(value.trim(), "off" | "0" | "false"))
}

pub(crate) fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}
