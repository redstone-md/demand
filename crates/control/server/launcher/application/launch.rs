//! What a server in the launcher starts with: it asks this instance, not Mojang, who its players are.

use std::collections::HashMap;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use demand_protocol::v1::{FilePatch, JavaAgent, RemoteFile};
use serde_json::{Value, json};
use url::Url;
use voltrs::{Result, log};

use super::LauncherService;
use crate::launcher::domain::LauncherServer;
use crate::machines::Machines;
use crate::room::Room;
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::domain::{LaunchDirectory, LaunchExtras, Server};

/// Where the login server answers below the panel's address.
pub const LOGIN_PATH: &str = "/api/yggdrasil";
const PROPERTIES: &str = "server.properties";
const ONLINE_MODE: &str = "online-mode";
/// Chat signed with Mojang's keys, which these players have none of.
const SECURE_CHAT: &str = "enforce-secure-profile";

/// authlib-injector 1.2.8, which points a server's check of its players at another address. The launcher runs the
/// same program on the player's side.
const INJECTOR: (&str, &str, u64) = (
    "https://authlib-injector.yushi.moe/artifact/56/authlib-injector-1.2.8.jar",
    "080cdb4868c45f9767fe1dd9717e62a7ecea1bc0655e5ea43edadc75ed578e5addd9527047a72699b022276c668ec54d4f48b637e8110d7cbd382ec0ef48463c",
    349_681,
);

/// Who the console names for a start from the launcher.
const ACTOR: &str = "Launcher";

impl LauncherService {
    /// Where games and servers ask about players.
    pub fn login_url(&self) -> String {
        format!("{}{LOGIN_PATH}", self.address)
    }

    /// What the login server says about itself.
    pub async fn login_meta(&self) -> Result<Value> {
        let host = Url::parse(&self.address).ok().and_then(|url| url.host_str().map(str::to_owned));
        let mut meta = json!({
            "meta": {
                "serverName": self.look().await?.name,
                "implementationName": "demand",
                "implementationVersion": env!("CARGO_PKG_VERSION"),
                "feature.non_email_login": true,
            },
            "skinDomains": host.into_iter().collect::<Vec<_>>(),
        });
        if let Some(signer) = self.signer().await {
            meta["signaturePublickey"] = signer.public_pem.as_str().into();
        }
        Ok(meta)
    }

    async fn java_agent(&self) -> Result<JavaAgent> {
        let (url, sha512, size) = INJECTOR;
        // Handed over with the start, so a server comes up while the panel cannot be reached.
        let meta = STANDARD.encode(self.login_meta().await?.to_string());
        Ok(JavaAgent {
            file: Some(RemoteFile { url: url.into(), sha512: sha512.into(), size, ..RemoteFile::default() }),
            argument: self.login_url(),
            options: vec![
                format!("-Dauthlibinjector.yggdrasil.prefetched={meta}"),
                "-Dauthlibinjector.noLogFile".into(),
            ],
        })
    }

    /// Whether the server's file asks for Mojang's check now; `None` when that cannot be read.
    pub async fn checks_accounts(&self, server: &Server) -> Option<bool> {
        let app = self.app().ok()?;
        let machines = &app.state::<Machines>().service;
        machines.live().outbound(server.machine_id.as_deref()?)?;
        let file = app.state::<Servers>().service.read_properties(server, machines).await.ok()?;
        let mode = file.entries.iter().find(|(key, _)| key == ONLINE_MODE).map(|(_, value)| value.trim() == "true");
        // The game's default, also for a server that has not written the file yet.
        Some(mode.unwrap_or(true))
    }

    /// Starts the server a player is about to join when it sleeps and its owner lets the launcher do that.
    pub async fn play(&self, id: &str) -> Result<()> {
        let Some(listed) = self.listed_server(id).await?.filter(|listed| listed.starts) else { return Ok(()) };
        let app = self.app()?;
        let (servers, machines) = (&app.state::<Servers>().service, &app.state::<Machines>().service);
        let Some(server) = servers.find(&listed.server_id).await? else { return Ok(()) };
        if servers.run(&server, machines).await?.is_some_and(|run| run.is_up()) {
            return Ok(());
        }
        let by = Starter { name: ACTOR.into(), actor: None, create_machine: false, restart: None };
        app.state::<Room>().service.start(&server, by).await?;
        log::info(&format!("server {id} started by a player in the launcher"));
        Ok(())
    }
}

#[async_trait]
impl LaunchDirectory for LauncherService {
    async fn extras_for(&self, server: &Server) -> Result<LaunchExtras> {
        let Some(listed) = self.servers.get(&server.id).await? else { return Ok(LaunchExtras::default()) };
        if listed.enabled {
            if listed.online_before.is_none() {
                // Read before the first start that changes it.
                let online_before = self.checks_accounts(server).await;
                self.servers.save(&LauncherServer { online_before, ..listed }).await?;
            }
            let values = [(ONLINE_MODE, "true"), (SECURE_CHAT, "false")];
            return Ok(LaunchExtras { java_agent: Some(self.java_agent().await?), files: vec![patch(&values)] });
        }
        let Some(before) = listed.online_before.filter(|_| listed.restore) else { return Ok(LaunchExtras::default()) };
        self.servers.save(&LauncherServer { online_before: None, restore: false, ..listed }).await?;
        let mode = if before { "true" } else { "false" };
        Ok(LaunchExtras { java_agent: None, files: vec![patch(&[(ONLINE_MODE, mode)])] })
    }
}

fn patch(values: &[(&str, &str)]) -> FilePatch {
    let values: HashMap<String, String> = values.iter().map(|(key, value)| ((*key).into(), (*value).into())).collect();
    FilePatch { path: PROPERTIES.into(), parser: "properties".into(), values }
}
