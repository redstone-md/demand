//! The servers the reconciler keeps records for, read from the servers, games and machines modules.

use async_trait::async_trait;
use voltrs::{AppHandle, Result};

use crate::domains::application::{ServerDirectory, Target};
use crate::domains::domain::srv_services;
use crate::games::Games;
use crate::machines::Machines;
use crate::servers::Servers;

pub struct AppDirectory {
    app: AppHandle,
}

impl AppDirectory {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

#[async_trait]
impl ServerDirectory for AppDirectory {
    async fn target(&self, server_id: &str) -> Result<Option<Target>> {
        let servers = &self.app.state::<Servers>().service;
        let Some(server) = servers.find(server_id).await? else { return Ok(None) };
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        let services = egg.as_ref().map(srv_services).unwrap_or_default();
        let address = servers.public_address(&server, &self.app.state::<Machines>().service).await?;
        Ok(Some(Target { owner_id: server.owner_id, address, services }))
    }
}
